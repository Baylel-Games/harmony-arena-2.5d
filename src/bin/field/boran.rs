//! Boran's local character studies. The Arena launcher reuses the same
//! clips and combat controllers with the game's camera, HUD and opponent.
use super::*;
use std::{ffi::OsStr, path::Path};
use susuki::ui::{Ui, UiInput};

pub(crate) mod blast;
mod trial;
pub(crate) use trial::Trial;
use trial::Visual;
pub(crate) mod clap;
mod clap_fx;
pub(crate) mod clap_sound;
pub(crate) mod cry;
pub(crate) mod cry_sound;
mod depth_fx;
mod depth_pass;
pub(crate) mod fists;
mod fists_fx;
pub(crate) fn palm_track(name: &str) -> Option<&'static [[[f32; 3]; 2]]> {
    fists_fx::MARKS.get(name).map(Vec::as_slice)
}
pub(crate) mod fists_sound;
mod leap_fx;
pub(crate) mod leap_sound;
pub(crate) mod motion;
mod practice;
pub(crate) mod primal;
pub(crate) mod storm;
mod storm_fx;
pub(crate) mod storm_sound;
mod targets;
#[cfg(not(target_arch = "wasm32"))]
pub(super) mod teaser;
pub(crate) use motion::{Body, Clip, Study};
pub(crate) use storm::{Form, Storm};

const DIRS: &[&str] = &["assets/boran", "assets/boran_fists", "assets/attacks"];
const COMPARISON: &[&str] = &["assets/roster", "assets/varek", "assets/boran"];

pub(super) fn arena_launcher(exe: Option<&OsStr>) -> bool {
    exe.and_then(|p| Path::new(p).file_stem())
        .is_some_and(|name| name.eq_ignore_ascii_case(OsStr::new("AFOR-Boran")))
}

pub(super) fn dirs(scene: Option<&str>, _exe: Option<&OsStr>) -> Option<&'static [&'static str]> {
    match scene {
        Some("boran-compare") => Some(COMPARISON),
        Some(
            "boran" | "boran-idle" | "boran-walk" | "boran-run" | "boran-storm" | "boran-forms"
            | "boran-blast" | "boran-combo" | "boran-clap" | "boran-leap" | "boran-cry",
        ) => Some(DIRS),
        _ => None,
    }
}

pub(super) fn make(args: &Args, assets: &Assets) -> Result<Setup, String> {
    let study = match args.scene.as_deref() {
        Some("boran-idle") => Study::Idle,
        Some("boran-walk") => Study::Walk,
        Some("boran-run") => Study::Run,
        Some("boran-compare") => Study::Compare,
        Some("boran-forms") => Study::Forms,
        Some("boran-storm") => Study::Storm,
        Some("boran-blast") => Study::Blast,
        Some("boran-combo") => Study::Combo,
        Some("boran-clap") => Study::Clap,
        Some("boran-leap") => Study::Leap,
        Some("boran-cry") => Study::Cry,
        _ => Study::Loop,
    };
    let get = |name| assets.def(name).ok_or_else(|| format!("Missing {name}"));
    let clips = [
        get("boran-idle")?,
        get("boran-walk")?,
        get("boran-run")?,
        get("boran-drop")?,
        get("boran-settle")?,
        get("boran-brake")?,
        get("boran-bound")?,
        get("boran-rise")?,
    ];
    let active = [
        get("boran-storm-idle")?,
        get("boran-storm-walk")?,
        get("boran-storm-run")?,
        get("boran-storm-drop")?,
        get("boran-storm-settle")?,
        get("boran-storm-brake")?,
        get("boran-storm-bound")?,
        get("boran-storm-rise")?,
    ];
    let mut storm = Storm::default();
    if study == Study::Storm && !args.bench && !args.script {
        storm.form = Form::Charged;
    }
    let others = if study == Study::Compare {
        Some([get("ice-idle")?, get("varek-idle")?])
    } else {
        None
    };
    let scripted = args.bench || args.script;
    let interactive = !matches!(study, Study::Forms | Study::Compare);
    let court = match study {
        Study::Blast if scripted => Some(blast::Court::new(Form::film(0.).1.pos)),
        Study::Combo => Some(blast::Court::spar(HOME, 0.)),
        _ if interactive && !scripted => Some(blast::Court::spar(HOME, 0.)),
        _ => None,
    };
    let mut scene = meadow::arena().scene;
    let mut demo = Demo {
        world: meadow::court_bounds(Vec::new(), []),
        body: Body::new(),
        clips,
        active,
        shifts: [
            get("boran-storm-awaken")?,
            get("boran-storm-release")?,
            get("boran-storm-gather")?,
            get("boran-storm-relax")?,
        ],
        storm,
        volume: Default::default(),
        depth_pass: Default::default(),
        sounds: Default::default(),
        court,
        combo: Default::default(),
        clap: Default::default(),
        cry: Default::default(),
        cry_sound: Default::default(),
        chest: interactive
            .then(|| CastClips::load(assets, "cry"))
            .transpose()?,
        palms: interactive
            .then(|| CastClips::load(assets, "clap"))
            .transpose()?,
        leap: Default::default(),
        jumps: interactive
            .then(|| CastClips::load(assets, "primal"))
            .transpose()?,
        hands: interactive
            .then(|| fists::Clips::load(assets))
            .transpose()?,
        pointer: None,
        wide: 0.,
        daruma: assets.def("daruma"),
        shake: args.shake,
        others,
        study,
        time: 0.,
        angle: args.turn.to_radians(),
        offset: args.turn.to_radians(),
        tilt: args.tilt.unwrap_or(20.).clamp(app::MIN_TILT, 90.),
        fixed_tilt: args.tilt.map(|t| t.clamp(app::MIN_TILT, 90.)),
        view: [args.size.0 as f32, args.size.1 as f32],
        zoom: 1.,
        close: false,
        overview: false,
        framing: 0.,
        low: 0.,
        scripted,
        legend: args.ui.as_deref() != Some("none"),
    };
    demo.draw(&mut scene, assets);
    Ok(Setup {
        tilt: demo.tilt,
        scale: 2.,
        play: Some(Box::new(demo)),
        lighting: Some(
            [
                include_str!("siege.wgsl"),
                include_str!("arena.wgsl"),
                include_str!("field_light.wgsl"),
                &storm_fx::SHADE.replace("fn shade(", "fn storm_shade("),
                &fists_fx::SHADE.replace("fn shade(", "fn fist_shade("),
                &clap_fx::SHADE.replace("fn shade(", "fn clap_shade("),
                leap_fx::SHADE,
            ]
            .concat(),
        ),
        ..Setup::new(scene)
    })
}

// A two-form attack with four alternate starts from the gallop.
pub(crate) struct CastClips([[usize; 5]; 2]);
impl CastClips {
    pub(crate) fn load(assets: &Assets, name: &str) -> Result<Self, String> {
        let mut ids = [[0; 5]; 2];
        for (row, prefix) in ids.iter_mut().zip(["boran-", "boran-storm-"]) {
            for (i, id) in row.iter_mut().enumerate() {
                let key = match i {
                    0 => format!("{prefix}{name}"),
                    1 => format!("{prefix}run-{name}"),
                    _ => format!("{prefix}run-{name}-{}", i - 1),
                };
                *id = assets.def(&key).ok_or_else(|| format!("Missing {key}"))?;
            }
        }
        Ok(Self(ids))
    }
    pub(crate) fn pose(&self, form: Form, entry: usize, f: f32, join: f32, end: f32) -> (usize, f32) {
        let index = if f.round() < join { entry } else { 0 };
        (
            self.0[usize::from(form == Form::Charged)][index],
            f / if index > 0 { join - 1. } else { end },
        )
    }
}

struct Demo {
    world: World,
    body: Body,
    clips: [usize; 8],
    active: [usize; 8],
    shifts: [usize; 4],
    storm: Storm,
    volume: Vec<depth_pass::Vertex>,
    depth_pass: depth_pass::Pass,
    sounds: storm_sound::StormSound,
    court: Option<blast::Court>,
    hands: Option<fists::Clips>,
    combo: fists::Combo,
    clap: clap::Clap,
    cry: cry::Cry,
    cry_sound: cry_sound::CrySound,
    chest: Option<CastClips>,
    palms: Option<CastClips>,
    leap: primal::Leap,
    jumps: Option<CastClips>,
    pointer: Option<V>,
    wide: f32,
    daruma: Option<usize>,
    shake: bool,
    others: Option<[usize; 2]>,
    study: Study,
    time: f64,
    angle: f32,
    offset: f32,
    tilt: f32,
    fixed_tilt: Option<f32>,
    view: V,
    zoom: f32,
    close: bool,
    overview: bool,
    framing: f32,
    low: f32,
    scripted: bool,
    legend: bool,
}

impl Demo {
    fn pulse(&self) -> f32 {
        if let Form::Awaken(t) = self.storm.form {
            motion::ease(t, 0.22, blast::IMPACT)
                * (1. - motion::ease(t, blast::IMPACT + 0.12, 1.48))
        } else {
            0.
        }
    }

    fn paired(&self) -> bool {
        self.study == Study::Forms
    }

    fn location(&self, side: f32) -> V {
        let shift = screen_to_world([side * 101., 0.], self.angle);
        std::array::from_fn(|i| self.body.pos[i] + shift[i])
    }

    fn draw(&mut self, scene: &mut Scene, assets: &Assets) {
        let [w, h] = self.view;
        // Change only the lens. Comparison actors share a baseline and the
        // exact same pixels per world unit, including during the idle breath.
        self.zoom = if self.others.is_some() {
            (w / 315.).min(h / 168.)
        } else if self.paired() {
            (w / 272.).min(h / 169.)
        } else {
            let power = self.storm.form.power();
            // In a gallop the highest crest tip trails the planted hands.
            // Leave room for it through the follow camera's settling time.
            let span = 178. - 48. * self.low + (13. + 13. * self.low) * power;
            let close = 1. + self.framing * (0.31 - power * 0.18);
            let normal = (h / span * close).min(w / (150. + power * 28.));
            let lift = self.combo.lift();
            let (sin, cos) = self.tilt.to_radians().sin_cos();
            let size = self.storm.form.scale();
            let span = (147. + 27. * power + 96. * sin).max(
                2. * ((fists::OFFSET + fists::RADIUS + 10.) * size * sin
                    + (38. + 18. * power) * cos),
            );
            let fight = (h / (span + 29. * lift) * (close - (close - 1.) * lift))
                .min(w / (340. * fists::AREA_SCALE * size));
            let normal = normal + (fight - normal) * self.wide;
            let normal = if let Some(frame) = self.clap.framing(self.angle, self.tilt) {
                let fit = (w / frame.span[0]).min(h / frame.span[1]).min(normal);
                normal / (1. + frame.weight * (normal / fit - 1.))
            } else {
                normal
            };
            let wide = (h / (202. + self.tilt.to_radians().sin() * 82.))
                .min(w / (2. * blast::RADIUS + 54.));
            let normal = self.leap.lens(
                normal + (wide - normal) * self.pulse(),
                self.view,
                self.tilt,
            );
            let normal = if let Some(f) = self.cry.frame() {
                // Pull back with the breath, early enough to fit the crest.
                let radius = cry::radius(self.storm.form);
                let fit = (w / (2. * radius + 44.))
                    .min(h / (2. * radius * sin + 116. * cos + 28.));
                let weight = motion::ease(f, 33., 53.) * (1. - motion::ease(f, 60., cry::END));
                normal / (1. + weight * (normal / fit - 1.).max(0.))
            } else {
                normal
            };
            if self.overview {
                normal
                    .min(w / (2. * primal::RANGE + 96.))
                    .min(h / (2. * primal::RANGE * sin + 174.))
            } else {
                normal
            }
        };
        let focus = self.focus();
        let center = app::whole(focus);
        let actor = |def: usize, side: f32, phase: f32, looping: bool, scale: f32| {
            let model = &assets.defs[def];
            let count = model.paints[0].frames.len() as f32;
            let index = if looping {
                (phase * count + 0.0001).floor().rem_euclid(count)
            } else {
                (phase.clamp(0., 1.) * (count - 1.)).round()
            };
            let p = self.location(side);
            Object {
                def,
                motion: Motion::Free,
                pos: std::array::from_fn(|i| center[i] + (p[i] - focus[i]) * self.zoom),
                turn: self.body.yaw,
                scale: self.zoom * scale,
                // Use solid slabs for enlarged stacks, as in the main game.
                roll: 0.0001,
                phase: index / model.fps,
                speed: 0.,
                ..Object::default()
            }
        };
        let (clip, phase) = self.body.pose();
        scene.objects.clear();
        let form = self.storm.form;
        if self.paired() {
            scene
                .objects
                .push(actor(self.clips[0], -0.65, phase, true, 1.));
            scene.objects.push(actor(
                self.active[0],
                0.56,
                phase,
                true,
                Form::Charged.scale(),
            ));
        } else if let Some((i, t)) = self.storm.take() {
            scene
                .objects
                .push(actor(self.shifts[i], 0., t, false, form.scale()));
        } else if let Some((def, t)) = self.chest.as_ref().and_then(|clips| self.cry.pose(clips)) {
            scene.objects.push(actor(def, 0., t, false, form.scale()));
        } else if let Some((def, t)) = self.jumps.as_ref().and_then(|clips| self.leap.pose(clips)) {
            let mut jumper = actor(def, 0., t, false, form.scale());
            jumper.alt = self.leap.height() * self.tilt.to_radians().cos().max(0.) * self.zoom;
            scene.objects.push(jumper);
        } else if let Some((def, t)) = self.palms.as_ref().and_then(|clips| self.clap.pose(clips)) {
            scene.objects.push(actor(def, 0., t, false, form.scale()));
        } else if let Some((def, t)) = self
            .hands
            .as_ref()
            .and_then(|hands| self.combo.pose(hands, form == Form::Charged))
        {
            scene.objects.push(actor(def, 0., t, false, form.scale()));
        } else {
            let set = if form == Form::Charged {
                &self.active
            } else {
                &self.clips
            };
            scene.objects.push(actor(
                set[clip as usize],
                0.,
                phase,
                matches!(clip, Clip::Idle | Clip::Walk | Clip::Run),
                form.scale(),
            ));
        }
        if let Some([ice, varek]) = self.others {
            let idle = (self.time / 2.5).fract() as f32;
            scene.objects.push(actor(ice, -1., idle, true, 1.));
            scene.objects.push(actor(varek, 1., idle, true, 1.));
        }
        self.draw_targets(scene);
        scene.lights[0].pos = if self.paired() {
            std::array::from_fn(|i| (scene.objects[0].pos[i] + scene.objects[1].pos[i]) * 0.5)
        } else {
            scene.objects[0].pos
        };
        scene.lights[0].radius = if self.others.is_some() || self.paired() {
            230.
        } else {
            118. * form.scale()
        } * self.zoom;
    }
}

impl Play for Demo {
    fn has_sound(&self) -> bool {
        true
    }
    fn sound(&mut self, _: &Scene, audio: &mut susuki::sound::Sound, _: f32) {
        self.sounds.update(self.storm.form, audio);
        self.combo.audio.play(audio);
        self.clap.audio.play(audio);
        self.leap.audio.play(audio);
        self.cry_sound
            .update(self.cry.frame(), self.storm.form == Form::Charged, audio);
    }
    fn hero_controls(&self) -> bool {
        true
    }

    fn update(&mut self, sc: &mut Scene, assets: &Assets, keys: &Keys, angle: f32, dt: f32) {
        let destination = if keys.hero.giant && !keys.hero.reset {
            self.pointer.map(|p| {
                primal::ground(p, self.view, self.zoom, self.focus(), self.angle, self.tilt)
            })
        } else {
            None
        };
        self.angle = angle;
        self.time += f64::from(dt);
        if keys.hero.reset {
            self.body = Body::new();
            self.storm = Storm::default();
            self.combo = Default::default();
            self.clap = Default::default();
            self.leap = Default::default();
            self.cry = Default::default();
            self.wide = 0.;
            self.low = 0.;
            if self.court.is_some() {
                self.court = Some(blast::Court::spar(HOME, 0.));
            }
        }
        if self.others.is_none() && !self.paired() {
            if keys.hero.camera_preset {
                self.overview = !self.overview;
            }
            if keys.hero.spar
                && self.storm.form.take().is_none()
                && !self.clap.busy()
                && !self.leap.busy()
            {
                self.court = if self.court.is_some() {
                    None
                } else {
                    Some(blast::Court::spar(self.body.pos, self.body.yaw))
                };
            }
            if keys.hero.interact && !keys.hero.reset {
                if let Some(court) = &mut self.court {
                    court.moving = !court.moving;
                }
            }
            if keys.hero.change && !keys.hero.reset {
                self.cry.absorb(20.);
            }
            if keys.secondary && !keys.hero.reset {
                self.storm.request();
            }
            if keys.primary && !keys.hero.reset {
                self.combo.press();
            }
            let aim = self.aim(keys.hero.click_at.or(self.pointer));
            if let Some(goal) =
                destination.filter(|_| !self.storm.busy() && !self.clap.busy() && !self.cry.busy())
            {
                self.leap.request(goal);
            }
            if keys.skills[2]
                && !keys.hero.reset
                && !self.storm.busy()
                && !self.leap.busy()
                && !self.cry.busy()
            {
                self.clap.request(aim.unwrap_or(self.body.yaw));
            }
            if keys.skills[0]
                && !keys.hero.reset
                && !self.storm.busy()
                && !self.leap.busy()
                && !self.clap.busy()
            {
                self.cry.request(self.body.pos, self.storm.form, self.court.as_ref());
            }
            self.control(
                screen_to_world(keys.mv, angle),
                aim,
                keys.sprint,
                keys.hero.attack_held && !keys.hero.reset,
                dt,
            );
        } else {
            self.body.phase = (self.time / 4.).fract() as f32;
        }
        let follow = 1. - (-dt * 9.).exp();
        let target = if self.close { 1. } else { 0. };
        self.framing += (target - self.framing) * follow;
        self.low += (self.body.drop - self.low) * follow;
        self.draw(sc, assets);
    }

    fn auto(&mut self, sc: &mut Scene, assets: &Assets, _: f32, dt: f32) {
        if matches!(
            self.study,
            Study::Combo | Study::Clap | Study::Leap | Study::Cry
        ) {
            match self.study {
                Study::Cry => self.demo_cry(dt),
                Study::Leap => self.demo_leap(dt),
                Study::Clap => self.demo_clap(dt),
                _ => self.demo_combo(dt),
            }
            self.draw(sc, assets);
            self.time += f64::from(dt);
            return;
        }
        let (body, angle, low) = if matches!(self.study, Study::Storm | Study::Blast) {
            let (form, b, a, l) = Form::film(self.time as f32);
            self.storm.form = form;
            if let Some(court) = &mut self.court {
                court.update(form, b.pos, dt);
            }
            let view = if self.study == Study::Blast {
                0.18 - 0.32 * motion::ease(self.time as f32, 0., 4.5)
            } else {
                a
            };
            (b, view, l)
        } else {
            self.study.sample(self.time as f32)
        };
        self.body = body;
        self.angle = angle + self.offset;
        self.low = low;
        self.draw(sc, assets);
        self.time += f64::from(dt);
    }

    fn done(&self) -> bool {
        self.time >= self.study.seconds()
    }

    fn report(&self, _: bool) -> bool {
        if self.study == Study::Cry {
            println!(
                "War Cry  {} nearby  {:.0} shield  {:.2}s left",
                self.cry.count(),
                self.cry.shield(),
                self.cry.remaining()
            );
        }
        if let Some(court) = &self.court {
            for target in &court.targets {
                println!("Silver Storm target   {:.1} HP   {} hits", target.hp, target.hits);
            }
        }
        println!(
            "Silver Storm  {:?}  {:.2}s  {:.2}x",
            self.study, self.time, self.zoom
        );
        self.body.pos.iter().all(|v| v.is_finite()) && self.zoom.is_finite() && self.zoom > 0.
    }

    fn focus(&self) -> V {
        let height = if self.paired() {
            54.
        } else {
            43. - self.low * 16. + self.storm.form.power() * (18. + self.low * 5.) - 5. * self.wide
                + 17. * self.combo.lift()
                - 12. * self.pulse()
        };
        let look = screen_to_world([0., -height / self.tilt.to_radians().tan()], self.angle);
        let lag = self.combo.follow_offset();
        let look = if let Some(frame) = self.clap.framing(self.angle, self.tilt) {
            std::array::from_fn(|i| look[i] + frame.weight * (frame.look[i] - look[i]))
        } else {
            look
        };
        let jump = self.leap.focus(self.angle, self.tilt);
        std::array::from_fn(|i| self.body.pos[i] + look[i] - lag[i] + jump[i])
    }

    fn camera(&self) -> Option<(V, f32)> {
        Some((app::whole(self.focus()), self.angle))
    }

    fn tilt(&self) -> Option<f32> {
        Some(self.tilt)
    }

    fn toggle_view(&mut self) {
        self.overview = false;
        self.close = !self.close;
    }

    fn frame(&mut self, frame: &mut Frame) {
        let g = &mut frame.globals;
        // Match the exact tracking point used for the stacks. Rounding just
        // the court would make the floor swim under planted feet at high zoom.
        g.cam[..2].copy_from_slice(&self.focus());
        g.view[3] = self.zoom;
        g.light[..2].copy_from_slice(&[-0.54, 0.60]);
        g.ground = [0.; 4];
        g.bg = [0.; 4];
        // The group court hides the training pads and draws contact shadows.
        g.ground2 = [0., 0., -1., 0.];
        g.world[2] = 3.;
        let sides: &[f32] = if self.paired() {
            &[-0.65, 0.56]
        } else if self.others.is_some() {
            &[0., -1., 1.]
        } else {
            &[0.]
        };
        for (i, &side) in sides.iter().enumerate() {
            let [x, y] = self.location(side);
            g.pushers[10 + i] = [
                x,
                y,
                1. - motion::ease(self.leap.height(), 0., 72.) * 0.67,
                0.,
            ];
        }
        if let Some(court) = &self.court {
            for (i, t) in court.targets.iter().enumerate() {
                g.pushers[11 + i] = [t.pos[0], t.pos[1], if t.hp > 0. { 1. } else { 0. }, 0.];
            }
        }
        self.volume.clear();
        Visual {
            body: &self.body,
            storm: &self.storm,
            combo: &self.combo,
            clap: &self.clap,
            leap: &self.leap,
            spring_height: None,
            cry: &self.cry,
            time: self.time as f32,
            zoom: self.zoom,
            low: self.low,
            volume: &mut self.volume,
        }
        .render(g, &frame.scene.objects[0]);
    }

    fn has_pass(&self) -> bool {
        !self.volume.is_empty()
    }

    fn pass(
        &mut self,
        stage: susuki::render::Stage,
        encoder: &mut wgpu::CommandEncoder,
        views: &susuki::render::Views,
    ) {
        if stage == susuki::render::Stage::Picture {
            self.depth_pass.draw(&self.volume, encoder, views);
        }
    }

    fn ui(&mut self, ui: &mut Ui, input: &UiInput) -> app::Ask {
        self.view = ui.size;
        self.pointer = input.pointer;
        if self.legend {
            self.target_hud(ui);
            self.shield_hud(ui);
        }
        if self.legend && !self.scripted {
            let text = if self.others.is_some() {
                "COLOSSUS    SILVER STORM    VAREK       Z/X  ROTATE"
            } else if self.paired() {
                "SILVER STORM    /    WRATH OF THE STORM       Z/X  ROTATE"
            } else if self.storm.form.take().is_some() {
                "WRATH OF THE STORM"
            } else if self.view[0] < 435. {
                "LMB COMBO  RMB CLAP  C LEAP  Q CRY  R FORM"
            } else if self.view[0] < 835. {
                "LMB COMBO  RMB CLAP  C LEAP  Q WAR CRY  K VIEW  R FORM  Y/G TARGETS"
            } else if self.storm.form == Form::Charged {
                "LMB COMBO  RMB THUNDERCLAP  C PRIMAL LEAP  Q WAR CRY  R REVERT  Y TARGETS  G STRAFE  WASD RUN  CTRL WALK  Z/X ROTATE  V ZOOM  K WIDE"
            } else {
                "LMB COMBO  RMB THUNDERCLAP  C PRIMAL LEAP  Q WAR CRY  R STORM  Y TARGETS  G STRAFE  WASD RUN  CTRL WALK  Z/X ROTATE  V ZOOM  K WIDE"
            };
            let width = text.len() as f32 * 6.;
            let x = ((ui.size[0] - width) / 2.).floor();
            let y = ui.size[1] - 23.;
            ui.rect(x - 9., y - 5., width + 18., 17., [11, 20, 29, 198]);
            ui.label(x, y, 1., [238, 224, 192, 255], text);
            if self.clap.cooldown > 0. || self.leap.cooldown > 0. || self.cry.cooldown() > 0. {
                let cd = [
                    ("THUNDERCLAP", self.clap.cooldown),
                    ("PRIMAL LEAP", self.leap.cooldown),
                    ("WAR CRY", self.cry.cooldown()),
                ]
                .into_iter()
                .filter(|(_, t)| *t > 0.)
                .map(|(name, t)| format!("{name}  {:.1}", (t * 10.).ceil() / 10.))
                .collect::<Vec<_>>()
                .join("    ");
                let x = (ui.size[0] * 0.5 - cd.len() as f32 * 3.).floor();
                ui.rect(
                    x - 6.,
                    y - 24.,
                    cd.len() as f32 * 6. + 12.,
                    15.,
                    [17, 10, 37, 220],
                );
                ui.label(x, y - 20., 1., [219, 182, 255, 255], &cd);
            }
        }
        app::Ask::Nothing
    }
}

#[test]
fn boran_is_in_the_arena_atlas_and_explicit_scenes_still_override_the_launcher() {
    let exe = Some(OsStr::new("AFOR-Boran.exe"));
    assert!(arena_launcher(exe));
    assert_eq!(dirs(None, exe), None);
    assert_eq!(dirs(Some("boran-run"), None), Some(DIRS));
    assert_eq!(dirs(Some("boran-storm"), None), Some(DIRS));
    assert_eq!(dirs(Some("boran-blast"), None), Some(DIRS));
    assert_eq!(dirs(Some("boran-combo"), None), Some(DIRS));
    assert_eq!(dirs(Some("boran-clap"), None), Some(DIRS));
    assert_eq!(dirs(Some("boran-leap"), None), Some(DIRS));
    assert_eq!(dirs(Some("boran-cry"), None), Some(DIRS));
    assert_eq!(dirs(Some("boran-forms"), None), Some(DIRS));
    assert_eq!(dirs(Some("boran-compare"), None), Some(COMPARISON));
    assert_eq!(dirs(Some("ghoul"), exe), None);
    assert_eq!(dirs(None, Some(OsStr::new("AFOR.exe"))), None);
    for pack in ["assets/boran", "assets/boran_fists"] {
        assert_eq!(crate::DIRS.iter().filter(|&&dir| dir == pack).count(), 1);
    }
}
