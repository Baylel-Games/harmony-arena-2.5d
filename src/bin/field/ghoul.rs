//! Playable, local Master Ghoul practice room. The feature keeps this experimental
//! kit, asset pack and control scheme out of the networked roster.
use super::*;
use std::collections::HashMap;
use susuki::ui::{Ui, UiInput};
mod fx;
mod hud;
mod minions;
mod rake;
mod sound;
mod spar;
use fx::{particle, Burst, Kind};
use minions::{Imp, Pet};
use sound::{Cue, Sounds};
use spar::Foe;

pub(super) const DIRS: &[&str] = &["assets/roster", "assets/techniques", "assets/ghoul"];
const PADS: [V; 2] = [[946., 1090.], [1054., 1090.]];
// Action IDs are shared with the floor shader and the HUD.
const LENGTH: [f32; 11] = [
    0., 0.64, 0.64, 0.76, 0.60, 0.82, 2.2, 1.50, 0.78, 2.65, 0.38,
];
const CLIPS: [&str; 11] = [
    "gh-idle",
    "gh-left",
    "gh-right",
    "gh-call",
    "gh-point",
    "gh-grasp",
    "gh-swarm",
    "gh-sink",
    "gh-jump",
    "gh-scream",
    "gh-hit",
];
fn add(a: V, b: V) -> V {
    [a[0] + b[0], a[1] + b[1]]
}
fn sub(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1]]
}
fn mul(v: V, k: f32) -> V {
    [v[0] * k, v[1] * k]
}
fn len(v: V) -> f32 {
    v[0].hypot(v[1])
}
fn unit(v: V) -> V {
    mul(v, 1. / len(v).max(0.0001))
}
fn dir(yaw: f32) -> V {
    [-yaw.sin(), yaw.cos()]
}
fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let u = ((x - a) / (b - a)).clamp(0., 1.);
    u * u * (3. - 2. * u)
}
fn decay(t: &mut f32, dt: f32) {
    *t = (*t - dt).max(0.)
}
// Shared by the body, ghost silhouettes and trails at their own sample times.
fn swarm_transform(yaw: f32, t: f32) -> (f32, f32) {
    let altitude = 87. * smooth(0.16, 0.56, t) * (1. - smooth(1.72, 2.05, t));
    (altitude, yaw + TAU * 2. * smooth(0.19, 1.99, t))
}
fn sample(n: usize, u: f32, looped: bool) -> usize {
    if looped {
        ((u.rem_euclid(1.) * n as f32) as usize) % n
    } else {
        (u.clamp(0., 1.) * (n - 1) as f32).round() as usize
    }
}
// The baker emits three weight levels at each of twelve stride phases.
fn transition(phase: f32, level: usize, frames: usize) -> f32 {
    debug_assert!((1..=3).contains(&level));
    let phases = frames / 3;
    let frame = (phase * phases as f32).round() as usize % phases * 3 + level - 1;
    frame as f32 / (frames - 1) as f32
}
type Tracks = HashMap<String, Vec<Vec<[f32; 3]>>>;
struct Practice {
    world: World,
    tracks: Tracks,
    sounds: Sounds,
    pos: V,
    yaw: f32,
    heading: f32,
    aim: V,
    goal: V,
    summon: V,
    hp: f32,
    flash: f32,
    foes: [Foe; 2],
    pet: Option<Pet>,
    imps: Vec<Imp>,
    fx: Vec<Burst>,
    pending_mark: Option<usize>,
    mark: Option<usize>,
    hunt: f32,
    bonus: bool,
    action: usize,
    elapsed: f32,
    next_right: bool,
    cd: [f32; 8],
    buffer: Option<(usize, f32)>,
    gait: usize,
    stride: f32,
    stride_weight: f32,
    jumps: u8,
    from_z: f32,
    time: f32,
    spar: bool,
    film: bool,
    motion_study: bool,
    creature_study: bool,
    frames: u32,
    angle: f32,
    tilt: f32,
    zoom: f32,
    screen_scale: f32,
    closer: bool,
}

pub(super) fn make(args: &Args, assets: &Assets) -> Result<Setup, String> {
    let mut scene = meadow::arena().scene;
    let mut game = Practice::new(args.scene.as_deref() == Some("ghoul-film"));
    if args.bench && args.scene.as_deref() == Some("ghoul-motion") {
        game.motion_study = true;
        game.pos = [530., 455.];
    }
    if args.bench && args.scene.as_deref() == Some("ghoul-creatures") {
        game.creature_study = true;
        game.pos = [540., 460.];
    }
    game.draw(&mut scene, assets);
    let court = include_str!("arena.wgsl").replace("v.x-180.,u.y+26.", "v.x-54.,u.y-90.");
    let base = include_str!("field_light.wgsl").replace("fn shade(", "fn original_shade(");
    Ok(Setup {
        tilt: TILT,
        scale: 2.,
        play: Some(Box::new(game)),
        lighting: Some(
            [
                include_str!("siege.wgsl"),
                &court,
                &base,
                include_str!("ghoul/light.wgsl"),
            ]
            .concat(),
        ),
        ..Setup::new(scene)
    })
}

impl Practice {
    fn new(film: bool) -> Self {
        Self {
            world: meadow::court_bounds(Vec::new(), PADS),
            tracks: serde_json::from_str(include_str!("../../../assets/ghoul/tracks.json"))
                .unwrap(),
            sounds: Sounds::default(),
            pos: [1000., if film { 695. } else { 895. }],
            yaw: 0.,
            heading: 0.,
            aim: [1000., 1090.],
            goal: HOME,
            summon: HOME,
            hp: 235.,
            flash: 0.,
            foes: PADS.map(Foe::new),
            pet: None,
            imps: Vec::new(),
            fx: Vec::new(),
            pending_mark: None,
            mark: None,
            hunt: 0.,
            bonus: false,
            action: 0,
            elapsed: 0.,
            next_right: false,
            cd: [0.; 8],
            buffer: None,
            gait: 0,
            stride: 0.,
            stride_weight: 0.,
            jumps: 0,
            from_z: 0.,
            time: 0.,
            spar: false,
            film,
            motion_study: false,
            creature_study: false,
            frames: 0,
            angle: 0.,
            tilt: TILT,
            zoom: 1.,
            screen_scale: 1.2,
            closer: false,
        }
    }
    fn shadow(&self) -> f32 {
        if self.action == 7 {
            smooth(0.05, 0.24, self.elapsed) * (1. - smooth(1.24, 1.47, self.elapsed))
        } else {
            0.
        }
    }
    fn height(&self) -> f32 {
        let t = self.elapsed;
        match self.action {
            6 => swarm_transform(self.yaw, t).0,
            7 => -82. * self.shadow(),
            8 => {
                let u = ((t - 0.06) / 0.634).clamp(0., 1.);
                self.from_z * (1. - u) + 263. * u * (1. - u)
            }
            _ => 0.,
        }
    }
    fn pose(&self) -> (&'static str, f32, bool, f32, f32) {
        let t = self.elapsed;
        let z = self.height();
        if self.action == 0 {
            let level = (self.stride_weight * 4.).round() as usize;
            if level == 0 {
                return ("gh-idle", self.time / 2.5, true, 0., self.yaw);
            }
            let walking = self.gait == 1;
            if level < 4 {
                // Three partial poses per phase, shared by starts and stops.
                let clip = if walking {
                    "gh-walk-ease"
                } else {
                    "gh-run-ease"
                };
                return (
                    clip,
                    transition(self.stride, level, self.tracks[clip].len()),
                    false,
                    0.,
                    self.yaw,
                );
            }
            return (
                if walking { "gh-walk" } else { "gh-run" },
                self.stride,
                true,
                0.,
                self.yaw,
            );
        }
        if self.action == 7 {
            return if t < 1.24 {
                ("gh-sink", t / 0.24, false, z, self.yaw)
            } else {
                ("gh-rise", (t - 1.24) / 0.26, false, z, self.yaw)
            };
        }
        let yaw = if self.action == 6 {
            swarm_transform(self.yaw, t).1
        } else {
            self.yaw
        };
        (CLIPS[self.action], t / LENGTH[self.action], false, z, yaw)
    }
    fn socket(
        &self,
        clip: &str,
        u: f32,
        looped: bool,
        index: usize,
        pos: V,
        z: f32,
        yaw: f32,
    ) -> [f32; 3] {
        let seq = &self.tracks[clip];
        let [x, y, h] = seq[sample(seq.len(), u, looped)][index];
        let (s, c) = yaw.sin_cos();
        [pos[0] + c * x - s * y, pos[1] + s * x + c * y, z + h]
    }
    fn actor(
        &self,
        sc: &mut Scene,
        a: &Assets,
        clip: &str,
        u: f32,
        looped: bool,
        pos: V,
        z: f32,
        yaw: f32,
    ) {
        let f = sample(self.tracks[clip].len(), u, looped);
        sc.objects.push(Object {
            def: a.def(clip).unwrap(),
            pos,
            turn: yaw,
            alt: z,
            roll: 0.0001,
            phase: f as f32 / 60.,
            speed: 0.,
            motion: Motion::Free,
            ..Default::default()
        });
    }
    // Clear the sight line when a heavy body passes between camera and player.
    // Use the current elevation so a jump can naturally clear the obstruction.
    fn visibility(&self, pos: V, height: f32, width: f32) -> f32 {
        let [x, front] = screen_to_world(sub(pos, self.pos), -self.angle);
        let clearance = height - self.height() - front * self.tilt.to_radians().tan();
        let overlap = (1. - smooth(width * 0.52, width + 14., x.abs()))
            * smooth(0., 24., front)
            * smooth(9., 52., clearance);
        1. - 0.68 * overlap * (1. - self.shadow())
    }
    fn draw(&mut self, sc: &mut Scene, a: &Assets) {
        sc.objects.clear();
        self.draw_foes(sc, a);
        self.draw_minions(sc, a);
        let (clip, u, lo, z, yaw) = self.pose();
        if self.shadow() < 1. {
            self.actor(sc, a, clip, u, lo, self.pos, z, yaw);
            sc.objects.last_mut().unwrap().flash = self.flash;
        }
        if matches!(self.action, 1 | 2) {
            self.rake(sc, a)
        }
        self.effects(sc, a);
        // As in the duel camera, transform the moving stacks around the lens and
        // leave the shader, simulation, and target projection in world coordinates.
        self.zoom = self.screen_scale * self.lens();
        let center = self.focus().map(f32::round);
        for o in &mut sc.objects {
            o.pos = add(center, mul(sub(o.pos, center), self.zoom));
            o.scale *= self.zoom;
            o.alt *= self.zoom * self.tilt.to_radians().cos();
        }
        sc.lights[0].pos = add(center, mul(sub(self.pos, center), self.zoom));
        sc.lights[0].radius = 126. * self.zoom;
        sc.lights[0].strength = 1.6;
    }
    fn struck(&mut self, pet: bool) {
        if pet {
            let Some(p) = &mut self.pet else { return };
            p.flash = 1.;
            p.hp -= 15.;
            let pos = p.pos;
            if p.hp <= 0. {
                self.pet = None;
                self.cd[1] = 12.;
                self.burst(pos, 22., Kind::Blast)
            }
            self.burst(pos, 57., Kind::Hit)
        } else {
            if self.shadow() >= 1. || self.height() > 48. {
                return;
            }
            self.hp -= 15.;
            self.flash = 0.8;
            if self.action == 0 {
                self.action = 10;
                self.elapsed = 0.
            }
            self.burst(self.pos, 37., Kind::Hit)
        }
        self.sounds.play(Cue::Impact)
    }
    fn clear_hunt(&mut self) {
        self.mark = None;
        self.hunt = 0.;
        self.bonus = false;
    }
    fn cast(&mut self, slot: usize) {
        let aim = if slot == 2 {
            let Some(i) = self.pending_mark else { return };
            self.foes[i].pos
        } else {
            self.aim
        };
        let d = sub(aim, self.pos);
        self.heading = if len(d) > 1. && slot != 5 && slot != 6 {
            facing(d)
        } else {
            self.yaw
        };
        self.action = if slot == 0 {
            let a = if self.next_right { 2 } else { 1 };
            self.next_right = !self.next_right;
            a
        } else {
            slot + 2
        };
        self.elapsed = 0.;
        self.cd[slot] = [0.64, 0., 4., 7., 12., 6., 0., 36.][slot];
        let cue = match self.action {
            1 => Cue::SwipeLeft,
            2 => Cue::SwipeRight,
            3 => {
                let side = mul(dir(self.heading + PI * 0.5), 82.);
                self.summon = self.world.move_circle(self.pos, side, 21., HEIGHT).pos;
                if self.pet.is_some() {
                    Cue::Recall
                } else {
                    Cue::Summon
                }
            }
            4 => Cue::Command,
            5 => {
                self.goal = add(self.pos, mul(unit(d), len(d).min(320.)));
                Cue::Root
            }
            6 => Cue::Swarm,
            7 => Cue::ShadowIn,
            8 => {
                self.jumps += 1;
                self.burst(self.pos, self.from_z + 2., Kind::Dust);
                Cue::Jump
            }
            _ => Cue::Scream,
        };
        self.sounds.play(cue);
    }
    fn control(&mut self, k: &Keys) {
        if k.hero.reset || self.hp <= 0. {
            *self = Self::new(self.film);
        }
        if k.hero.spar {
            self.spar = !self.spar;
        }
        if k.hero.jump
            && self.action == 8
            && self.jumps == 1
            && (0.10..0.66).contains(&self.elapsed)
        {
            self.from_z = self.height();
            self.cast(6);
            return;
        }
        let pressed = [
            k.primary,
            k.skills[2],
            k.hero.giant,
            k.skills[0],
            k.skills[1],
            k.hero.dash,
            k.hero.jump,
            k.secondary,
        ];
        if let Some(slot) = pressed.iter().position(|v| *v) {
            if self.cd[slot] <= 0.15 {
                if slot == 2 {
                    // Keep the same victim through both the input buffer and the pointing pose.
                    self.pending_mark = (0..self.foes.len())
                        .filter(|&i| self.foes[i].hp > 0.)
                        .min_by(|&i, &j| {
                            len(sub(self.foes[i].pos, self.aim))
                                .total_cmp(&len(sub(self.foes[j].pos, self.aim)))
                        });
                    if self.pending_mark.is_none() {
                        return;
                    }
                }
                self.buffer = Some((slot, 0.17))
            }
        }
    }
    fn events(&mut self, prev: f32) {
        let t = self.elapsed;
        let crossed = |v: f32| prev < v && t >= v;
        match self.action {
            1 | 2 if crossed(0.29) => {
                let v = dir(self.yaw);
                for i in 0..2 {
                    let d = sub(self.foes[i].pos, self.pos);
                    if self.foes[i].hp > 0.
                        && len(d) <= 110.
                        && v[0] * d[0] + v[1] * d[1] >= len(d) * 0.258819
                    {
                        let marked = self.mark == Some(i) && self.bonus;
                        if marked {
                            self.bonus = false
                        }
                        self.damage(i, if marked { 19. } else { 14. });
                        self.burst(self.foes[i].pos, 44., Kind::Hit);
                        self.sounds.play(Cue::Impact);
                    }
                }
            }
            3 if crossed(0.32) && self.cd[1] == 0. => {
                if let Some(p) = &mut self.pet {
                    p.pos = self.summon;
                    p.yaw = self.yaw;
                    p.emerge = 0.72;
                } else {
                    self.pet = Some(Pet::new(self.summon, self.yaw))
                }
                self.burst(self.summon, 2., Kind::Summon)
            }
            4 if crossed(0.27) => {
                if let Some(i) = self.pending_mark.take() {
                    self.mark = Some(i);
                    self.hunt = 4.;
                    self.bonus = true;
                }
            }
            5 if crossed(0.45) => {
                for claw in [1, 2] {
                    let [x, y, _] = self.socket(
                        "gh-grasp",
                        0.45 / LENGTH[5],
                        false,
                        claw,
                        self.pos,
                        0.,
                        self.yaw,
                    );
                    self.burst([x, y], 1., Kind::Dust);
                }
                self.burst(self.goal, 4., Kind::Root);
                for i in 0..2 {
                    if len(sub(self.goal, self.foes[i].pos)) <= 68. && self.foes[i].hp > 0. {
                        self.foes[i].root = 1.1;
                        self.damage(i, 15.);
                    }
                }
            }
            6 => {
                if crossed(0.59) {
                    self.spawn_imps()
                }
                if crossed(2.05) {
                    self.sounds.play(Cue::Land);
                    self.burst(self.pos, 2., Kind::Punch);
                }
            }
            7 if crossed(1.24) => {
                self.sounds.play(Cue::ShadowOut);
                self.burst(self.pos, 3., Kind::Summon)
            }
            8 if crossed(0.694) => {
                self.sounds.play(Cue::Land);
                self.burst(self.pos, 1., Kind::Dust)
            }
            9 if (0.6..2.25).contains(&t) => {
                let pulse = (0..4).any(|j| crossed(0.60 + j as f32 * 0.4125));
                if pulse {
                    let [x, y, h] =
                        self.socket("gh-scream", t / LENGTH[9], false, 5, self.pos, 0., self.yaw);
                    self.burst([x, y], h, Kind::Voice)
                }
                for i in 0..2 {
                    if len(sub(self.pos, self.foes[i].pos)) <= 180. && self.foes[i].hp > 0. {
                        self.foes[i].stun = 2.25 - t;
                        if pulse {
                            self.damage(i, 4.)
                        }
                    }
                }
            }
            _ => {}
        }
    }
    fn step(&mut self, k: &Keys, dt: f32) {
        self.time += dt;
        for t in &mut self.cd {
            decay(t, dt)
        }
        decay(&mut self.flash, dt * 6.);
        decay(&mut self.hunt, dt);
        if self.mark.is_some() && self.hunt == 0. {
            self.clear_hunt();
        }
        for e in &mut self.fx {
            e.age += dt
        }
        self.fx.retain(|e| e.age < 0.65);
        if self.action == 0 {
            if let Some((slot, _)) = self.buffer {
                if self.cd[slot] <= 0. {
                    self.buffer = None;
                    self.cast(slot)
                }
            } else if k.hero.attack_held && self.cd[0] == 0. {
                self.cast(0)
            }
        }
        if let Some((_, t)) = &mut self.buffer {
            *t -= dt;
            if *t <= 0. {
                self.buffer = None
            }
        }
        let prev = self.elapsed;
        self.elapsed += dt;
        // Commit the aim on press. Turn through the wind-up, never during contact.
        if matches!(self.action, 1..=6 | 9) && prev < 0.145 {
            let d = self.heading - self.yaw;
            self.yaw += d.sin().atan2(d.cos()) * (dt / (0.145 - prev)).min(1.);
        }
        self.sparring(dt);
        self.events(prev);
        let speed = match self.action {
            0 if k.sprint => 100.,
            0 | 8 => 240.,
            7 if self.shadow() >= 1. => 300.,
            _ => 0.,
        };
        let v = screen_to_world(k.mv, self.angle);
        let old = self.pos;
        if speed > 0. && len(v) > 0.01 {
            let d = facing(v) - self.yaw;
            self.yaw += d.sin().atan2(d.cos()).clamp(-21. * dt, 21. * dt);
            self.pos = self
                .world
                .move_circle(self.pos, mul(unit(v), speed * dt), RADIUS, HEIGHT)
                .pos;
        }
        let d = len(sub(self.pos, old));
        if self.action != 0 {
            self.stride_weight = 0.;
            self.gait = 0;
        } else if d < 0.01 {
            // Keep the last moving phase through the follow-through, even
            // against a wall. Movement itself stops on the input frame.
            decay(&mut self.stride_weight, dt / 0.115);
            if self.stride_weight == 0. {
                self.gait = 0;
            }
        } else {
            self.gait = if speed < 150. { 1 } else { 2 };
            self.stride_weight = (self.stride_weight + dt / 0.086).min(1.);
            let last = self.stride;
            let (clip, stride) = if self.gait == 1 {
                ("gh-walk", 66.)
            } else {
                ("gh-run", 108.)
            };
            let next = last + d / stride;
            if next >= 1. || (last < 0.5 && next >= 0.5) {
                // Contacts occur at phase zero and half a cycle. Place the
                // scuff under the actual arriving heel even during a turn.
                let (phase, index) = if next >= 1. { (0., 7) } else { (0.5, 8) };
                let [x, y, _] = self.socket(clip, phase, true, index, self.pos, 0., self.yaw);
                let back = (next - phase).fract() * stride;
                self.sounds.play(Cue::Step);
                self.burst(sub([x, y], mul(unit(v), back)), 1., Kind::Dust);
            }
            self.stride = next.fract();
        }
        if self.action != 0 && self.elapsed + 0.00001 >= LENGTH[self.action] {
            self.action = 0;
            self.elapsed = 0.;
            self.from_z = 0.;
            self.jumps = 0;
        }
        self.minions(dt);
        if (self.time - dt) / 4.3 < (self.time / 4.3).floor() || self.time <= dt {
            self.sounds.play(Cue::Aura);
        }
        if self.action == 0 && self.gait == 0 && (self.time - 0.15).rem_euclid(7.5) < dt {
            self.sounds.play(Cue::Idle);
        }
    }
    fn advance(&mut self, sc: &mut Scene, a: &Assets, k: &Keys, dt: f32) {
        self.control(k);
        let mut left = dt.min(0.12);
        while left > 0.000001 {
            let delta = left.min(STEP);
            self.step(k, delta);
            left -= delta;
        }
        self.frames += 1;
        self.draw(sc, a);
    }
}

impl Practice {
    fn lens(&self) -> f32 {
        if self.creature_study {
            return if !self.imps.is_empty() { 6.8 } else { 2.45 };
        }
        if self.motion_study {
            return 2.85 - 0.62 * smooth(0., 2., self.frames as f32 / 60.);
        }
        if !self.film {
            return if self.closer { 1.96 } else { 1.08 };
        }
        let t = self.frames as f32 / 60.;
        // A single continuous camera move. Allow enough room to see the outer spawns.
        3.25 - 1.21 * smooth(0.35, 2.4, t) - 0.25 * smooth(3., 4., t) + 0.16 * smooth(5., 6.5, t)
            - 0.74 * smooth(7.4, 8.3, t)
            + 0.23 * smooth(10.9, 11.8, t)
            - 0.49 * smooth(12.4, 13.4, t)
            + 0.75 * smooth(14.15, 15.35, t)
            - 0.26 * smooth(16.65, 17.1, t)
            + 0.69 * smooth(21., 22.8, t)
    }
}
impl Play for Practice {
    fn hero_controls(&self) -> bool {
        true
    }
    fn update(&mut self, sc: &mut Scene, a: &Assets, k: &Keys, angle: f32, dt: f32) {
        self.angle = angle;
        self.advance(sc, a, k, dt);
    }
    fn auto(&mut self, sc: &mut Scene, a: &Assets, _: f32, dt: f32) {
        let mut k = Keys::default();
        let n = self.frames;
        let t = n as f32 / 60.;
        if self.creature_study {
            // Track a real command and first contact. The last shot runs the
            // simulation at quarter speed to inspect the imp's short stride.
            self.aim = PADS[0];
            self.angle = -0.5 - 0.9 * smooth(0.7, 3.4, t) + 1.65 * smooth(3.55, 5.6, t);
            self.tilt = 21.;
            match n {
                0 => {
                    self.aim = add(self.pos, [0., 1.5]);
                    k.skills[2] = true;
                }
                75..=212 => k.mv = screen_to_world([0., 1.], -self.angle),
                218 => k.hero.giant = true,
                420..=519 => k.mv = screen_to_world([1., 0.], -self.angle),
                540 => k.skills[1] = true,
                576.. => self.angle = 1.53,
                _ => {}
            }
            return self.advance(sc, a, &k, if n >= 576 { dt * 0.25 } else { dt });
        }
        if self.motion_study {
            // Fixed travel in world space, independently of the camera orbit.
            self.angle = -0.36 - 1.21 * smooth(0.9, 3.8, t) + 1.73 * smooth(6.6, 10.4, t);
            self.tilt = 21. + 12. * smooth(4.5, 6.6, t);
            if (24..438).contains(&n) || (474..605).contains(&n) {
                let yaw = -1.57 * smooth(5.15, 5.51, t) - 1.57 * smooth(6.61, 7., t)
                    + 2.36 * smooth(7.76, 8.15, t);
                k.mv = screen_to_world(dir(yaw), -self.angle);
                k.sprint = n < 156 || n >= 539;
            }
            return self.advance(sc, a, &k, dt);
        }
        self.angle = -0.64
            + 0.86 * smooth(0., 3.5, t)
            + 2.37 * smooth(3.45, 5.85, t)
            + 1.12 * smooth(5.55, 9.3, t)
            - 0.58 * smooth(9.25, 12.35, t)
            + 0.48 * smooth(12.2, 15.75, t)
            + 0.71 * smooth(15.4, 18.9, t)
            + 1.66 * smooth(19., 21.8, t);
        self.tilt = 21. + 19. * smooth(2., 4., t) - 4. * smooth(5., 6.4, t)
            + 6. * smooth(7.2, 9.2, t)
            - 17. * smooth(10., 11.6, t)
            + 18. * smooth(11.9, 13.38, t)
            - 12. * smooth(14.25, 16., t)
            - 11. * smooth(17.25, 22., t);
        if !self.film {
            self.angle = 0.;
            self.tilt = TILT;
        }
        self.aim = [1000., 1090.];
        match n {
            125 => k.skills[2] = true,
            200..=249 if self.film => k.mv = screen_to_world([0., 1.], -self.angle),
            252 => {
                self.aim = PADS[0];
                k.hero.giant = true
            }
            291..=321 => k.mv = screen_to_world([0., 1.], -self.angle),
            328 | 369 | 410 => k.primary = true,
            450..=472 => k.mv = screen_to_world([0., -1.], -self.angle),
            479 => {
                self.aim = PADS[1];
                k.skills[0] = true
            }
            578 => k.hero.dash = true,
            593..=652 => k.mv = screen_to_world([1., 0.], -self.angle),
            676..=754 => {
                k.hero.jump = n == 676 || n == 704;
                k.mv = screen_to_world([-300., 86.], -self.angle)
            }
            795 => k.skills[1] = true,
            987 => k.secondary = true,
            1154..=1225 => k.mv = screen_to_world([0., -1.], -self.angle),
            1228 => k.skills[2] = true,
            _ => {}
        }
        self.advance(sc, a, &k, dt)
    }
    fn done(&self) -> bool {
        self.frames
            >= if self.motion_study {
                660
            } else if self.creature_study {
                795
            } else {
                1380
            }
    }
    fn report(&self, _: bool) -> bool {
        println!(
            "Ghoul practice, {} frames, HP {:.0}, targets {:.0} / {:.0}",
            self.frames, self.hp, self.foes[0].hp, self.foes[1].hp
        );
        self.pos.iter().all(|v| v.is_finite())
    }
    fn focus(&self) -> V {
        let time = self.frames as f32 / 60.;
        if self.creature_study {
            let (at, height) = if let Some(imp) = self.imps.first() {
                (imp.pos, 14.)
            } else {
                let pet = self.pet.map_or(self.summon, |p| p.pos);
                let frame = smooth(4.9, 5.95, time);
                (add(pet, mul(sub(PADS[0], pet), 0.32 * frame)), 51.)
            };
            return add(
                at,
                screen_to_world([0., -height / self.tilt.to_radians().tan()], self.angle),
            );
        }
        let height = if self.film {
            41. + 19. * smooth(11.25, 11.9, time) - 19. * smooth(12., 12.7, time)
                + 13. * smooth(1., 2., time)
                - 16. * smooth(3.2, 5.4, time)
                - 13. * smooth(12.8, 13.8, time)
                + 28. * smooth(14.1, 15.5, time)
                - 20. * smooth(15.7, 16.9, time)
                + 10. * smooth(18.9, 21., time)
        } else {
            37. + self.height().max(0.) * 0.49
        };
        let mut center = self.pos;
        if self.film {
            let pet_pan =
                smooth(1.1, 2.4, time) * (1. - smooth(3.5, 4.7, time)) + smooth(20., 21.4, time);
            center = add(center, mul([-82., 0.], 0.43 * pet_pan));
            center[1] += 24. * smooth(4., 5.6, time) * (1. - smooth(8.7, 9.8, time));
        }
        let kick = self.fx.iter().map(|b| b.kick()).fold(0., f32::max);
        let v = [
            (self.time * 108.).cos() * kick,
            -height / self.tilt.to_radians().tan() + kick * (self.time * 144.).sin(),
        ];
        add(center, screen_to_world(v, self.angle))
    }
    fn camera(&self) -> Option<(V, f32)> {
        Some((self.focus(), self.angle))
    }
    fn tilt(&self) -> Option<f32> {
        Some(self.tilt)
    }
    fn toggle_view(&mut self) {
        self.closer = !self.closer;
        self.tilt = if self.closer { 22. } else { TILT }
    }
    fn has_sound(&self) -> bool {
        true
    }
    fn sound(&mut self, _: &Scene, audio: &mut susuki::sound::Sound, _: f32) {
        self.sounds.flush(audio);
    }
    fn frame(&mut self, f: &mut Frame) {
        let g = &mut f.globals;
        g.view[3] = self.zoom;
        g.light[0] = -0.54;
        g.light[1] = 0.60;
        g.ground2 = [self.pos[0], self.pos[1], meadow::LIMIT, 0x469cff as f32];
        g.shadow[1] = 0.;
        let (clip, u, lo, z, yaw) = self.pose();
        let bone = |index| self.socket(clip, u, lo, index, self.pos, z, yaw);
        let eye = bone(0);
        let claw = bone(if self.action == 1 { 2 } else { 1 });
        let rake = if matches!(self.action, 1 | 2) {
            smooth(0.1, 0.28, self.elapsed) * (1. - smooth(0.34, 0.52, self.elapsed))
        } else {
            0.
        };
        let hit = self
            .fx
            .iter()
            .rev()
            .find(|e| e.kick() > 0.)
            .map_or([0.; 4], |e| e.light());
        g.pushers[2] = [self.pos[0], self.pos[1], z, self.time];
        g.pushers[3] = [self.action as f32, self.elapsed, self.yaw, self.shadow()];
        g.pushers[4] = [self.goal[0], self.goal[1], self.summon[0], self.summon[1]];
        g.pushers[5] = self
            .pet
            .map_or([0.; 4], |p| [p.pos[0], p.pos[1], 1., p.flash]);
        g.pushers[6] = [eye[0], eye[1], eye[2], 0.];
        g.pushers[7] = [claw[0], claw[1], claw[2], rake];
        g.pushers[8] = hit;
        g.ground = [self.pos[0], self.pos[1], z + 31., 0.39 + 0.22 * rake];
        g.bg = [hit[0], hit[1], hit[2], hit[3] * 0.55];
    }
    fn ui(&mut self, ui: &mut Ui, input: &UiInput) -> app::Ask {
        self.screen_scale = (ui.size[0] / 800.).min(ui.size[1] / 450.);
        if self.creature_study {
            return app::Ask::Nothing;
        }
        let saved = ui.zoom;
        ui.zoom *= self.zoom;
        if let Some(p) = input.pointer {
            let q = mul(sub(p, ui.over(self.pos, 0.)), 1. / ui.zoom);
            self.aim = add(
                self.pos,
                screen_to_world([q[0], q[1] / ui.view.squash.max(0.1)], ui.view.angle),
            );
            for foe in self.foes {
                if len(sub(p, ui.over(foe.pos, 37. / susuki::scene::SLICE_THICK))) < 39. * ui.zoom {
                    self.aim = foe.pos
                }
            }
        }
        hud::draw(
            ui,
            self.pos,
            self.hp,
            self.pet.map(|p| (p.pos, p.hp)),
            self.foes.map(|f| (f.pos, f.hp, f.root, f.stun)),
            self.cd,
            self.action,
            self.spar,
            self.film || self.motion_study,
        );
        ui.zoom = saved;
        app::Ask::Nothing
    }
}

#[cfg(test)]
mod tests;
