//! Standalone claw and locomotion study. This does not allocate a network hero ID.
use super::*;
use susuki::ui::{Ui, UiInput};
#[path = "ze/grapple.rs"]
mod grapple;
use grapple::{Hook, TERRAIN};

pub(super) const DIRS: &[&str] = &["assets/ze", "assets/attacks", "assets/meadow"];
const NAMES: [&str; 12] = [
    "ze-idle",
    "ze-walk",
    "ze-run",
    "ze-rush",
    "ze-dash",
    "ze-jump",
    "ze-slash-1",
    "ze-slash-2",
    "ze-slash-3",
    "ze-slash-4",
    "ze-swing-left",
    "ze-swing-right",
];
const LENGTH: [f32; 12] = [
    2., 0.72, 0.4, 0.35, 0.18, 0.6, 0.23, 0.23, 0.23, 0.41, 0.65, 0.65,
];
const DASH: usize = 4;
const JUMP: usize = 5;
const ATTACK: usize = 6;
const PADS: [V; 2] = [[1088., 1006.], [890., 960.]];
const HP: u32 = 210;
const REACH: f32 = 104.;

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Practice,
    Study,
    Demo,
    Grapple,
}

#[derive(Clone, Copy)]
struct Dummy {
    hp: u32,
    age: f32,
    damage: u32,
    hits: u32,
}
impl Dummy {
    fn take_hit(&mut self, damage: u32) {
        self.damage = damage;
        self.hp = self.hp.saturating_sub(damage);
        self.hits += 1;
        self.age = 0.;
    }
}
#[derive(Clone, Copy)]
struct Fighter {
    pos: V,
    yaw: f32,
    clip: usize,
    phase: f32,
    rush: f32,
    next: usize,
    chain: f32,
    buffered: f32,
    pads: [Dummy; 2],
    hook: Option<Hook>,
    glide: V,
    slide: f32,
}
impl Default for Fighter {
    fn default() -> Self {
        Self {
            pos: HOME,
            yaw: 0.,
            clip: 0,
            phase: 0.,
            rush: 0.,
            next: 0,
            chain: 0.,
            buffered: 0.,
            hook: None,
            glide: [0.; 2],
            slide: 0.,
            pads: [Dummy {
                hp: HP,
                age: 5.,
                damage: 0,
                hits: 0,
            }; 2],
        }
    }
}
fn delta(p: V, q: V) -> V {
    [p[0] - q[0], p[1] - q[1]]
}
fn length(v: V) -> f32 {
    v[0].hypot(v[1])
}

impl Fighter {
    fn height(&self) -> f32 {
        if self.clip == JUMP {
            4. * 58. * self.phase * (1. - self.phase)
        } else if let Some(h) = self.hook {
            if h.index.is_some() {
                (9. + 4. * (h.angle * 2.).sin()) * h.travel()
            } else {
                0.
            }
        } else if self.slide > 0. {
            9. * (self.slide / grapple::SLIDE).min(1.)
        } else {
            0.
        }
    }
    fn strike(&mut self) {
        let hit = self.clip - ATTACK;
        let (s, c) = self.yaw.sin_cos();
        for (pad, at) in self.pads.iter_mut().zip(PADS) {
            let d = delta(at, self.pos);
            let r = length(d);
            if pad.hp > 0 && r <= REACH && d[1] * c - d[0] * s >= 0.5 * r {
                pad.take_hit([7, 7, 7, 15][hit]);
            }
        }
    }
    // Discrete inputs are sampled once. Split motion on clip boundaries so the
    // 155-unit dash and attack contacts are independent of the frame rate.
    fn update(&mut self, world: &World, keys: &Keys, aim: Option<f32>, dt: f32) {
        if keys.hero.reset {
            *self = Self::default();
            return;
        }
        if keys.primary {
            self.buffered = tempo::BUFFER_TIME;
        }
        if keys.hero.giant && self.hook.is_none() {
            self.rush = if self.rush > 0. { 0. } else { 6. };
        }
        let speed = length(keys.mv);
        let walking = speed > 0.05;
        let dir = keys.mv.map(|x| x / speed.max(1.));
        let movement = walking.then(|| facing(dir));
        if self.slide > 0.
            && (keys.primary || keys.hero.attack_held || keys.hero.dash || keys.hero.jump)
        {
            self.slide = 0.;
            self.glide = [0.; 2];
            self.clip = 0;
            self.phase = 0.;
        }
        if keys.skills[1] && (self.clip < DASH || self.slide > 0.) {
            self.fire(aim.or(movement).unwrap_or(self.yaw), dir);
        }
        if self.clip < DASH && (keys.hero.dash || keys.hero.jump) {
            self.clip = if keys.hero.dash { DASH } else { JUMP };
            self.phase = 0.;
            self.yaw = movement.or(aim).unwrap_or(self.yaw);
        }
        let mut left = dt.min(0.1);
        while left > 1e-6 {
            if self.clip < DASH {
                if self.buffered > 0. || keys.hero.attack_held {
                    self.clip = ATTACK + self.next;
                    self.buffered = 0.;
                    self.phase = 0.;
                    self.rush = 0.;
                    self.yaw = aim.or(movement).unwrap_or(self.yaw);
                } else {
                    let gait = if !walking {
                        0
                    } else if self.rush > 0. {
                        3
                    } else if keys.sprint {
                        1
                    } else {
                        2
                    };
                    if gait != self.clip {
                        self.phase = 0.;
                        self.clip = gait;
                    }
                    if let Some(yaw) = movement.or(aim) {
                        let turn = (yaw - self.yaw + PI).rem_euclid(TAU) - PI;
                        self.yaw += turn.clamp(-18. * left.min(STEP), 18. * left.min(STEP));
                    }
                }
            }
            let span = LENGTH[self.clip];
            let step = if self.hook.is_some() || self.slide > 0. {
                left.min(STEP)
            } else {
                left.min(STEP).min((1. - self.phase) * span)
            };
            left -= step;
            self.buffered = (self.buffered - step).max(0.);
            self.rush = (self.rush - step).max(0.);
            self.chain = (self.chain - step).max(0.);
            if self.chain == 0. {
                self.next = 0;
            }
            for pad in &mut self.pads {
                pad.age += step;
                if pad.age >= 2. {
                    pad.hp = HP;
                }
            }
            if self.hook.is_some() {
                self.sail(world, keys, dir, step);
                continue;
            }
            if self.slide > 0. {
                self.coast(world, dir, step);
                continue;
            }
            let advance = match self.clip {
                DASH => [-self.yaw.sin(), self.yaw.cos()].map(|x| x * 155. * step / span),
                other => {
                    let rate = match other {
                        1 => WALK,
                        3 => 378.,
                        ATTACK.. => 214.,
                        _ => 252.,
                    };
                    dir.map(|x| x * rate * step)
                }
            };
            self.pos = world.move_circle(self.pos, advance, 13., [0., 78.]).pos;
            let last = self.phase;
            self.phase += step / span;
            if self.clip >= ATTACK && last < 0.48 && self.phase >= 0.48 {
                self.strike();
            }
            if self.phase >= 1. - 1e-6 {
                self.phase = 0.;
                if self.clip >= ATTACK {
                    self.next = (self.clip - ATTACK + 1) % 4;
                    self.chain = 0.35;
                }
                if self.clip >= DASH {
                    self.clip = 0;
                }
            }
        }
    }
}

struct Practice {
    mode: Mode,
    actor: Fighter,
    world: World,
    defs: [usize; 12],
    props: [usize; 2],
    follow: V,
    dummy: usize,
    view: V,
    zoom: f32,
    close: bool,
    tilt: f32,
    fixed_tilt: Option<f32>,
    turn: f32,
    pointer: Option<V>,
    look: Option<f32>,
    legend: bool,
    time: f64,
}

pub(super) fn make(args: &Args, assets: &Assets) -> Result<Setup, String> {
    let mode = match args.scene.as_deref() {
        Some("ze-study") => Mode::Study,
        Some("ze-demo") => Mode::Demo,
        Some("ze-grapple") => Mode::Grapple,
        _ => Mode::Practice,
    };
    let get = |id: &str| assets.def(id).ok_or_else(|| format!("Missing {id}"));
    let mut defs = [0; 12];
    for (def, id) in defs.iter_mut().zip(NAMES) {
        *def = get(id)?;
    }
    let mut p = Practice {
        mode,
        actor: Fighter::default(),
        world: grapple::court(),
        props: [get("rock@2.5")?, get("maple@1.8")?],
        follow: HOME,
        defs,
        dummy: get("daruma")?,
        view: [args.size.0 as f32, args.size.1 as f32],
        zoom: 1.,
        close: mode == Mode::Study,
        tilt: 0.,
        fixed_tilt: args.tilt,
        turn: args.turn.to_radians(),
        pointer: None,
        look: None,
        legend: args.ui.as_deref() != Some("none"),
        time: 0.,
    };
    let mut scene = meadow::arena().scene;
    p.draw(&mut scene, assets);
    Ok(Setup {
        tilt: p.tilt,
        scale: 2.,
        play: Some(Box::new(p)),
        lighting: Some(
            [
                include_str!("siege.wgsl"),
                include_str!("arena.wgsl"),
                include_str!("field_light.wgsl"),
                include_str!("ze/slash.wgsl"),
            ]
            .concat(),
        ),
        ..Setup::new(scene)
    })
}

impl Practice {
    fn draw(&mut self, scene: &mut Scene, assets: &Assets) {
        let a = &self.actor;
        let [w, h] = self.view;
        self.tilt = self
            .fixed_tilt
            .unwrap_or(if self.close { 16. } else { 40. })
            .clamp(app::MIN_TILT, 90.);
        self.zoom = if self.close {
            (w / 199.).min(h / 138.)
        } else {
            (w / 640.).min(h / 362.)
        };
        let focus = self.focus();
        let center = app::whole(focus);
        let at = |p: V| std::array::from_fn(|i| center[i] + (p[i] - focus[i]) * self.zoom);
        let def = self.defs[a.clip];
        let model = &assets.defs[def];
        let frame = (a.phase * (model.paints[0].frames.len() - 1) as f32).round();
        scene.objects.clear();
        scene.objects.push(Object {
            def,
            pos: at(a.pos),
            turn: a.yaw,
            motion: Motion::Free,
            scale: self.zoom,
            alt: a.height() * self.zoom * self.tilt.to_radians().cos(),
            roll: 0.0001,
            speed: 0.,
            phase: frame / model.fps,
            ..Default::default()
        });
        scene.lights[0].pos = at(a.pos);
        scene.lights[0].radius = 132. * self.zoom;
        if self.mode == Mode::Study {
            return;
        }
        for (i, p) in TERRAIN.iter().enumerate() {
            scene.objects.push(Object {
                def: self.props[p.object],
                pos: at(p.at),
                turn: i as f32 * 2.4,
                scale: self.zoom * if p.object == 0 { 1.22 } else { 1. },
                motion: Motion::Free,
                roll: 0.0001,
                ..Default::default()
            });
        }
        for (pad, p) in a.pads.iter().zip(PADS) {
            let t = pad.age;
            scene.objects.push(Object {
                def: self.dummy,
                pos: at(p),
                turn: facing(delta(a.pos, p)),
                motion: Motion::Free,
                scale: self.zoom * 0.78,
                roll: 0.0001,
                pitch: -0.56 * (t * 32.).sin() * (-t * 9.).exp(),
                flash: (0.86 - 6. * t).max(0.),
                opacity: if pad.hp == 0 { 0.36 } else { 1. },
                ..Default::default()
            });
        }
    }

    fn project(&self, point: V, z: f32) -> V {
        let [x, y] = screen_to_world(delta(point, self.focus()), -self.turn);
        let (s, c) = self.tilt.to_radians().sin_cos();
        [
            self.view[0] * 0.5 + x * self.zoom,
            self.view[1] * 0.5 + (y * s - z * c) * self.zoom,
        ]
    }

    fn aim(&self, pointer: V) -> Option<f32> {
        for p in grapple::pins() {
            let d = delta(pointer, self.project(p.at, p.height));
            let size = if p.object == 1 {
                [34., 51.]
            } else {
                [p.radius + 7., 32.]
            };
            if (d[0] / size[0]).hypot(d[1] / size[1]) <= self.zoom {
                return Some(facing(delta(p.at, self.actor.pos)));
            }
        }
        let [x, y] = delta(pointer, self.project(self.actor.pos, 30.));
        (x.hypot(y) > 5.).then(|| {
            facing(screen_to_world(
                [x, y / self.tilt.to_radians().sin()],
                self.turn,
            ))
        })
    }

    // Keep both ends visible without spinning the camera round the hook.
    fn track(&mut self, dt: f32) {
        let a = &self.actor;
        let goal = if let Some(h) = a.hook.filter(|h| h.index.is_some()) {
            [0, 1].map(|i| a.pos[i] + (h.target[i] - a.pos[i]) * 0.46 * h.travel())
        } else {
            a.pos
        };
        let blend = 1. - (-dt * 15.).exp();
        self.follow = [0, 1].map(|i| self.follow[i] + (goal[i] - self.follow[i]) * blend);
    }
    fn grapple_demo(&mut self, dt: f32) {
        let t = self.time;
        let edge = |at: f64| t >= at && t - at < f64::from(dt);
        let mut k = Keys::default();
        let mut aim = None;
        for (start, end, p, side) in [
            (0.45, 0.51, PADS[0], [0., -1.]),
            (1.9, 3.22, TERRAIN[3].at, [1., 0.]),
            (4.45, 5.12, PADS[0], [0., 1.]),
        ] {
            if edge(start) {
                k.skills[1] = true;
                aim = Some(facing(delta(p, self.actor.pos)));
                k.mv = side;
            }
            if (start..end).contains(&t) {
                k.hero.e_held = true;
            }
        }
        k.hero.guard_held = (2.43..3.22).contains(&t);
        self.actor.update(&self.world, &k, aim, dt);
    }

    // The same controller and collision checks as the playable court.
    fn demo(&mut self, dt: f32) {
        let t = self.time as f32;
        let edge = |at: f64| self.time >= at && self.time - at < f64::from(dt);
        let mut k = Keys::default();
        k.mv = match t {
            2.3..2.49 => [0., 1.],
            2.55..3.05 => [1., 0.],
            3.1..3.7 => [-1., 0.],
            3.75..4.15 => [0., -1.],
            _ => [0.; 2],
        };
        k.hero.dash = edge(2.3);
        k.hero.jump = edge(3.1);
        k.hero.giant = edge(3.75);
        k.hero.attack_held = (1.0..2.04).contains(&t) || (4.5..5.54).contains(&t);
        let aim = if (0.82..2.3).contains(&t) {
            facing(delta(PADS[0], self.actor.pos))
        } else if (4.2..5.9).contains(&t) {
            facing(delta(PADS[1], self.actor.pos))
        } else {
            0.
        };
        self.actor.update(&self.world, &k, Some(aim), dt);
    }

    fn study(&mut self) {
        let a = &mut self.actor;
        let t = self.time as f32;
        a.yaw = TAU * (t / 4.).min(1.) - 1.12 * ((t - 4.).max(0.) * 0.65).sin();
        let mut elapsed = t;
        for (id, loops) in [2., 2., 3., 3., 1., 1., 1., 1., 1., 1.]
            .into_iter()
            .enumerate()
        {
            let span = LENGTH[id] * loops;
            if elapsed < span {
                a.clip = id;
                a.phase = (elapsed / LENGTH[id]).fract();
                return;
            }
            elapsed -= span;
        }
        a.clip = 0;
        a.phase = elapsed / LENGTH[0];
    }
}

impl Play for Practice {
    fn hero_controls(&self) -> bool {
        true
    }
    fn update(&mut self, sc: &mut Scene, assets: &Assets, keys: &Keys, angle: f32, dt: f32) {
        if self.mode != Mode::Practice {
            self.auto(sc, assets, angle, dt);
            return;
        }
        self.turn = angle;
        // Z/X should rotate around an idle model, even when the pointer is
        // resting inside the window. Only track an actively moving cursor.
        if length(keys.mv) > 0.05 || keys.hero.reset {
            self.look = None;
        }
        let aim = keys
            .hero
            .click_at
            .or(keys.hero.dash_at)
            .or(self.pointer)
            .filter(|_| {
                keys.skills[1]
                    || keys.primary
                    || keys.hero.attack_held
                    || keys.hero.dash
                    || self.actor.buffered > 0.
            })
            .and_then(|at| self.aim(at))
            .or(self.look);
        let keys = Keys {
            mv: screen_to_world(keys.mv, angle),
            ..*keys
        };
        self.actor.update(&self.world, &keys, aim, dt);
        if keys.hero.reset {
            self.follow = HOME;
        }
        self.track(dt);
        self.draw(sc, assets);
    }
    fn auto(&mut self, sc: &mut Scene, assets: &Assets, angle: f32, dt: f32) {
        self.turn = angle;
        if self.done() {
            self.actor = Fighter::default();
            self.follow = HOME;
            self.time = 0.;
        }
        match self.mode {
            Mode::Study => self.study(),
            Mode::Demo => self.demo(dt),
            Mode::Grapple => self.grapple_demo(dt),
            Mode::Practice => self.actor.update(&self.world, &Keys::default(), None, dt),
        }
        self.track(dt);
        self.draw(sc, assets);
        self.time += dt as f64;
    }
    fn done(&self) -> bool {
        self.time
            >= match self.mode {
                Mode::Demo => 7.,
                Mode::Grapple => 6.,
                _ => 10.,
            }
    }
    fn report(&self, cut: bool) -> bool {
        let hits = self.actor.pads.map(|p| p.hits);
        println!(
            "Ze  {}  {:.2}s  hits {:?}",
            NAMES[self.actor.clip], self.time, hits
        );
        self.zoom.is_finite() && (self.mode != Mode::Demo || cut || hits == [4, 4])
    }
    fn focus(&self) -> V {
        let up = 36. + self.actor.height() * 0.87;
        let look = screen_to_world([0., -up / self.tilt.to_radians().tan()], self.turn);
        [0, 1].map(|i| {
            (if self.close {
                self.actor.pos[i]
            } else {
                self.follow[i]
            }) + look[i]
        })
    }
    fn tilt(&self) -> Option<f32> {
        Some(self.tilt)
    }
    fn toggle_view(&mut self) {
        self.close = !self.close;
    }
    fn camera(&self) -> Option<(V, f32)> {
        Some((app::whole(self.focus()), self.turn))
    }
    fn frame(&mut self, frame: &mut Frame) {
        let g = &mut frame.globals;
        let a = &self.actor;
        g.cam[..2].copy_from_slice(&self.focus());
        g.view[3] = self.zoom;
        g.light[..2].copy_from_slice(&[-0.54, 0.60]);
        g.ground = [0.; 4];
        g.bg = [0.; 4];
        g.ground2 = [0., 0., -1., 0.];
        g.world[2] = 3.;
        g.pushers[10] = [a.pos[0], a.pos[1], 1., 0.];
        if self.mode != Mode::Study {
            for (i, p) in PADS.iter().enumerate() {
                g.pushers[11 + i] = [p[0], p[1], 1., 0.];
            }
        }
        let (s, c) = (a.yaw + self.turn).sin_cos();
        let [x, y] = self.project(a.pos, 0.);
        g.pushers[5] = [x, y, c, s];
        g.pushers[6] = [a.phase, a.clip as f32, REACH, 0.];
        self.draw_cable(&mut g.pushers);
    }
    fn ui(&mut self, ui: &mut Ui, input: &UiInput) -> app::Ask {
        if self.pointer.is_some() && self.pointer != input.pointer {
            self.look = input.pointer.and_then(|p| self.aim(p));
        }
        self.pointer = input.pointer;
        self.view = ui.size;
        if !self.legend || self.mode == Mode::Study {
            return app::Ask::Nothing;
        }
        let [w, h] = ui.size;
        let font = (h / 360.).floor().clamp(1., 3.);
        let teal = [110, 244, 222, 255];
        for (pad, p) in self.actor.pads.iter().zip(PADS) {
            let [x, y] = self.project(p, 72.).map(f32::round);
            let width = 44. * font;
            if (x - w * 0.5).abs() > w * 0.5 + width || y < 0. || y > h + width {
                continue;
            }
            let left = x - width * 0.5;
            ui.rect(
                left - 1.,
                y - 1.,
                width + 2.,
                3. * font + 2.,
                [24, 20, 30, 244],
            );
            ui.rect(
                left,
                y,
                width * pad.hp as f32 / HP as f32,
                3. * font,
                [250, 108, 89, 255],
            );
            if pad.age < 0.6 {
                ui.label(
                    x - 7. * font,
                    y - (11. + 14. * pad.age) * font,
                    font,
                    teal,
                    &format!("-{}", pad.damage),
                );
            }
        }
        if self.mode == Mode::Practice {
            let status = if let Some(h) = self.actor.hook {
                if h.index.is_none() {
                    "MISS".into()
                } else if h.travel() < 1. {
                    "GRAPPLING CLAW".into()
                } else if h.reel {
                    "REEL IN".into()
                } else if h.hit {
                    "CLAW STRIKE".into()
                } else {
                    "SWING".into()
                }
            } else if self.actor.slide > 0. {
                "LAUNCH".into()
            } else if self.actor.rush > 0. {
                format!("WILD RUSH   {:.1}", self.actor.rush)
            } else {
                NAMES[self.actor.clip][3..].to_ascii_uppercase()
            };
            let label = format!("ZE   /   {status}");
            ui.rect(
                10.,
                10.,
                (label.len() * 6 + 14) as f32 * font,
                17. * font,
                [12, 22, 33, 222],
            );
            ui.label(10. + 7. * font, 10. + 5. * font, font, teal, &label);
            let text = if self.actor.hook.is_some_and(|h| h.tap) && w >= 395. {
                "HALF TURN    RMB REEL IN    LMB CUT"
            } else if self.actor.hook.is_some() && w >= 395. {
                "WASD STEER    RMB REEL IN    RELEASE E LAUNCH    LMB CUT"
            } else if w >= 637. {
                "WASD MOVE   HOLD E GRAPPLE   RMB REEL   LMB SHRED   SHIFT DASH   C RUSH   SPACE JUMP   V ZOOM   BKSP RESET"
            } else if w >= 415. {
                "WASD MOVE   HOLD E GRAPPLE   RMB REEL   LMB SHRED   V ZOOM"
            } else {
                "HOLD E GRAPPLE    RMB REEL    V ZOOM"
            };
            let width = text.len() as f32 * 6.;
            ui.rect(
                ((w - width) * 0.5).floor() - 7.,
                h - 27.,
                width + 14.,
                17.,
                [12, 22, 33, 222],
            );
            ui.centred(h - 22., 1., [255, 235, 188, 255], text);
        }
        app::Ask::Nothing
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn practice_clips_match_the_baked_model() {
        let manifest: serde_json::Value =
            serde_json::from_str(include_str!("../../../assets/ze/objects.json")).unwrap();
        let clips = manifest["objects"].as_array().unwrap();
        assert_eq!(clips.len(), NAMES.len());
        for (index, clip) in clips.iter().enumerate() {
            assert_eq!(clip["id"], NAMES[index]);
            assert_eq!(clip["loop"].as_f64().unwrap() as f32, LENGTH[index]);
            let frames = clip["paints"][0]["frames"].as_array().unwrap();
            assert!(frames.len() > 1);
            let fps = clip["fps"].as_f64().unwrap() as f32;
            assert!((fps * LENGTH[index] - frames.len() as f32).abs() < 0.001);
        }
    }
    #[test]
    fn hold_chains_once_per_swing_and_respects_facing_and_reach() {
        let world = meadow::court_bounds(Vec::new(), PADS);
        for fps in [30, 60, 120, 144] {
            let mut a = Fighter::default();
            let mut k = Keys::default();
            k.hero.attack_held = true;
            let dt = 1. / fps as f32;
            for _ in 0..fps {
                a.update(&world, &k, Some(-PI / 2.), dt);
            }
            assert_eq!(a.pads.map(|p| p.hits), [4, 0]);
            assert_eq!(a.pads[0].hp, HP - 36);
            assert_eq!(a.clip, ATTACK + 3);
            for _ in 0..fps {
                a.update(&world, &k, Some(PI / 2.), dt);
            }
            assert_eq!(a.pads.map(|p| p.hits), [4, 0]);
            for _ in 0..fps {
                a.update(&world, &Keys::default(), None, dt);
            }
            assert_eq!(a.pads[0].hp, HP);
        }
    }
    #[test]
    fn dash_jump_and_rush_have_distinct_travel_and_recover() {
        let world = meadow::court_bounds(Vec::new(), PADS);
        let mut a = Fighter::default();
        let mut k = Keys {
            mv: [0., 1.],
            ..Keys::default()
        };
        k.hero.dash = true;
        a.update(&world, &k, None, 0.08);
        a.update(&world, &Keys::default(), None, 0.1);
        assert!((a.pos[1] - HOME[1] - 155.).abs() < 0.01);
        assert_eq!(a.clip, 0);
        k.hero.dash = false;
        k.hero.jump = true;
        a.update(&world, &k, None, 0.1);
        for _ in 0..2 {
            a.update(&world, &Keys::default(), None, 0.1);
        }
        assert!((a.height() - 58.).abs() < 0.01);
        for _ in 0..3 {
            a.update(&world, &Keys::default(), None, 0.1);
        }
        assert_eq!(a.height(), 0.);
        k.hero.jump = false;
        k.hero.giant = true;
        let from = a.pos;
        a.update(&world, &k, None, 0.1);
        assert!((a.pos[1] - from[1] - 37.8).abs() < 0.01);
        a.update(
            &world,
            &Keys {
                primary: true,
                ..Default::default()
            },
            None,
            STEP,
        );
        assert_eq!(a.clip, ATTACK);
        assert_eq!(a.rush, 0.);
    }
}
