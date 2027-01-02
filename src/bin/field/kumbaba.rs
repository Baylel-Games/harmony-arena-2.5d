//! Kumbaba in the practice field. All simulation, including hit windows,
//! runs on the fixed clock. Baked frames and the grip track share one index.
use super::{
    combat::Combat,
    fire::{Fire, Point},
    meadow::TARGETS,
    *,
};
use crate::roster as kit;
use serde::Deserialize;
use std::collections::HashMap;
#[path = "sand_fx.rs"]
mod fx;
use fx::{Art, Effect, Kind::*};

#[derive(Deserialize)]
struct Track {
    duration: f32,
    sockets: Vec<[Point; 3]>,
    #[serde(skip)]
    def: usize,
}
impl Track {
    fn frame(&self, time: f32, cycle: bool) -> usize {
        let n = self.sockets.len();
        if cycle {
            ((time / self.duration).rem_euclid(1.) * n as f32) as usize % n
        } else {
            ((time / self.duration).clamp(0., 1.) * (n - 1) as f32).round() as usize
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Action {
    Guard,
    Whirl,
    Eruption,
    Mirage,
    Flurry,
    Rush,
    Cyclone,
    Blades,
    Slash(u8),
    Recover(u8),
    Free,
}
use Action::*;
const ACTIVE: [Action; 8] = [
    Guard, Whirl, Eruption, Mirage, Flurry, Rush, Cyclone, Blades,
];
const CD: [f32; 8] = [14., 6., 8., 10., 25., 8., 4., 2.5];
// The same radius controls forward reach, lateral reach and the sand arc.
// The target's own body and the forward step do not scale with the blade.
const SLASH_SCALE: f32 = 1.5;
const CLEAVE: f32 = 0.40;
const SLASH_INTERVAL: f32 = 0.40;
const SWINGS: [&str; 3] = ["slash1", "slash2", "slash3"];
const NAMES: [&str; 8] = [
    "SANDSTORM GUARD",
    "SANDWHIRL",
    "SAND ERUPTION",
    "MIRAGE",
    "SAND FLURRY",
    "RUSH",
    "SAND CYCLONE",
    "SAND BLADES",
];
// Distances from AM_Kumbaba_FlurryCast. The five impacts use montage time.
pub(crate) const FLURRY_RANGE: f32 = tempo::court(975.) * 1.30;
const FLURRY_RADIUS: f32 = tempo::court(330.);
const FLURRY_CUT_DAMAGE: f32 = 10.35;
// Only the windup runs faster. The dash, five cuts, camera and recovery
// continue on the baked animation clock after its launch marker.
const FLURRY_LAUNCH: f32 = 0.50;
const FLURRY_WINDUP: f32 = 0.15;
const FLURRY_LEAVE: f32 = 1.79;
const GHOST_LEAD: f32 = 0.07;

fn ghost_at(index: usize) -> f32 {
    0.68 + index as f32 * 0.16 + if index == 4 { 0.20 } else { 0. }
}
const GHOST_DASH: f32 = 0.13;

// SwordSand.cpp, SlashShapes. Store angles once so the finale can
// re-light the exact same four lines without replaying their damage.
const CUTS: [(f32, f32, f32); 5] = [
    (38., 0.12, 14.),
    (-44., -0.10, -18.),
    (82., -0.05, 8.),
    (-78., 0.08, -10.),
    (0., 0., 0.),
];
fn slash_line(center: V, direction: V, i: usize) -> (V, V, f32) {
    let (yaw, aside, tilt) = CUTS[i];
    let d = dir(facing(direction) + yaw.to_radians());
    (
        along(center, side(d), -aside * FLURRY_RADIUS),
        d,
        -tilt.to_radians(),
    )
}
const LEAP: f32 = 0.86;
const SHOT: f32 = 0.38333 / 1.35;
// Pose clocks and distances use the original clip times. Only traversal
// advances faster. Cooldowns, invulnerability and hit windows use real time.
const WHIRL_DURATION: f32 = 0.91 * 1.30;
const WHIRL_START: f32 = 0.17 * WHIRL_DURATION;
const WHIRL_END: f32 = 0.87 * WHIRL_DURATION;
const WHIRL_SPEED: f32 = tempo::court(4020.);
const WHIRL_RANGE: f32 = tempo::court(3250.);
// Widen the existing disk and its sand effects by 20% without extending travel.
const WHIRL_RADIUS_SCALE: f32 = 1.183_216 * 1.20;
const WHIRL_DAMAGE: f32 = 24.;
const WHIRL_RADIUS: f32 = tempo::court(204.) * WHIRL_RADIUS_SCALE;
const RUSH_RANGE: f32 = tempo::court(6000.);
const MOMENTUM_RANGE: f32 = tempo::court(7000.);
const RIDGE_SPIKE_SCALE: f32 = 1.30;
const RIDGE_RADIUS_SCALE: f32 = RIDGE_SPIKE_SCALE * 1.25 * 1.20;
const MIRAGE_SPEED: f32 = tempo::court(1820.);
const MIRAGE_REACH: f32 = tempo::court(110.);
const MIRAGE_LIFE: f32 = 2.2;
const CYCLONE_DURATION: f32 = 0.66;
// Boost both components of the second leap without changing the first
// jump, the attack window, or the time at which air blades become usable.
const CYCLONE_BOOST: f32 = 1.5;
const BLADES_RANGE: f32 = tempo::court(2100.) * 3.;
const BLADE_SPEED: f32 = tempo::court(4200.) * 1.25;
const BLADE_RADIUS_SCALE: f32 = 1.095_445_2; // sqrt(1.20) for 20% more impact area

// SwordAscensionMotion::Travel integrates a decelerating ascent.
// On a directional second jump the source vector is (up + input * .48).
fn cyclone_travel(seconds: f32) -> f32 {
    let t = seconds.clamp(0., CYCLONE_DURATION);
    let horizontal = 0.48 / 1_f32.hypot(0.48);
    tempo::body((1820. - 640. * t / CYCLONE_DURATION) * t * horizontal) * CYCLONE_BOOST
}
fn whirl_travel(t: f32) -> f32 {
    ((t - WHIRL_START) * WHIRL_SPEED).clamp(0., WHIRL_RANGE)
}
const UNIT: V = [0., 1.];
fn add(a: V, b: V) -> V {
    [a[0] + b[0], a[1] + b[1]]
}
fn sub(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1]]
}
fn mul(a: V, x: f32) -> V {
    a.map(|q| q * x)
}
fn along(p: V, d: V, t: f32) -> V {
    add(p, mul(d, t))
}
fn dot(a: V, b: V) -> f32 {
    a[0] * b[0] + a[1] * b[1]
}
fn len(a: V) -> f32 {
    a[0].hypot(a[1])
}
fn unit(a: V) -> V {
    mul(a, 1. / len(a).max(0.001))
}
fn side(d: V) -> V {
    [d[1], -d[0]]
}
fn dir(yaw: f32) -> V {
    [-yaw.sin(), yaw.cos()]
}
fn point(p: V, z: f32) -> Point {
    [p[0], p[1], z]
}
fn crossed(t: f32, at: f32) -> bool {
    t >= at && t - STEP < at
}
fn sat(t: f32) -> f32 {
    t.clamp(0., 1.)
}
fn clear(world: &World, p: V, to: V, r: f32) -> bool {
    let v = sub(to, p);
    let n = ((len(v) - 17.).max(0.) / 5.).floor() as usize;
    (1..=n).all(|i| world.depth(along(p, unit(v), i as f32 * 5.), r, HEIGHT) < 0.01)
}
fn travel(world: &World, p: &mut V, d: V, ds: f32) -> bool {
    let old = *p;
    *p = world.move_circle(*p, mul(d, ds), RADIUS, HEIGHT).pos;
    dot(sub(*p, old), d) + 0.01 >= ds
}

#[derive(Clone, Copy, Default)]
struct FlurryLocks {
    held: crate::HitMask,
    missed: crate::HitMask,
}

#[derive(Clone)]
pub struct Ward {
    tracks: Arc<HashMap<String, Track>>,
    pub(crate) targets: Vec<V>,
    pub(crate) hidden_targets: crate::HitMask,
    pub(crate) hero_targets: crate::HitMask,
    art: Art,
    act: Action,
    time: f32,
    axis: V,
    origin: V,
    goal: V,
    struck: crate::HitMask,
    pending: tempo::InputBuffer<(Action, V)>,
    jump_buffer: f32,
    buffer: f32,
    terrain: World,
    air: f32,
    air_start: f32,
    arc: f32,
    air_span: f32,
    drift: V,
    pub height: f32,
    vanish: f32,
    pub(crate) private_blade: Option<Object>,
    flash: f32,
    pub(crate) boons: kit::Boons,
    reflected: bool,
    perfect_guard: bool,
    marked: [f32; MAX_TARGETS],
    rewind: Option<(V, f32)>,
    returning: Option<V>,
    repeat_blades: bool,
    cyclone_landing: bool,
    pub(crate) lift_center: Option<V>,
    pub(crate) sand_burst: Option<(V, f32, f32)>,
    momentum: f32,
    slash_charge: Option<f32>,
    still: f32,
    pub(crate) cooldown: [f32; 8],
    casts: [u32; 8],
    swings: [u32; 3],
    reflects: u32,
    pub(super) received: f32,
    pub(super) last_hit: V,
    pub(super) stunned: [f32; MAX_TARGETS],
    flurry_locks: FlurryLocks,
    flurry_center: V,
    flurry_exit: V,
    effects: Vec<Effect>,
    previous: Option<[Point; 3]>,
    pub spar: bool,
    reload: f32,
    shooter: usize,
}
impl Ward {
    pub(super) fn sync_terrain(&mut self, world: &World) {
        self.terrain = World::new(world.colliders.clone());
    }
    pub fn new(assets: &Assets, world: &World) -> Result<Self, String> {
        let get = |id: &str| {
            assets
                .def(&format!("kum-{id}"))
                .ok_or_else(|| format!("Missing kum-{id}"))
        };
        let mut tracks: HashMap<String, Track> =
            serde_json::from_str(include_str!("../../../assets/kumbaba/tracks.json"))
                .map_err(|e| e.to_string())?;
        for (name, t) in &mut tracks {
            t.def = get(name)?;
            if t.sockets.len() != assets.defs[t.def].paints[0].frames.len() || t.sockets.is_empty()
            {
                return Err(format!("Invalid socket count {name}"));
            }
        }
        Ok(Self {
            tracks: Arc::new(tracks),
            targets: TARGETS.to_vec(),
            hidden_targets: 0,
            // Practice dummies stand in for enemy heroes. Matches rebuild
            // this mask from the live occupants of the stable target slots.
            hero_targets: (1 << TARGETS.len()) - 1,
            art: Art::new(get)?,
            act: Free,
            time: 0.,
            axis: UNIT,
            origin: HOME,
            goal: HOME,
            struck: 0,
            pending: Default::default(),
            jump_buffer: 0.,
            buffer: 0.,
            // The training targets block walking, but not a line of rising rock.
            terrain: World::new(
                world
                    .colliders
                    .iter()
                    .copied()
                    .filter(|c| !(c.tag == usize::MAX && TARGETS.contains(&c.pos)))
                    .collect(),
            ),
            air: 0.,
            air_span: LEAP,
            air_start: 0.,
            arc: 54.,
            drift: [0.; 2],
            height: 0.,
            vanish: 0.,
            private_blade: None,
            flash: 0.,
            boons: Default::default(),
            reflected: false,
            perfect_guard: false,
            marked: [0.; MAX_TARGETS],
            rewind: None,
            returning: None,
            repeat_blades: false,
            cyclone_landing: false,
            lift_center: None,
            sand_burst: None,
            momentum: 0.,
            slash_charge: None,
            still: 0.,
            cooldown: [0.; 8],
            casts: [0; 8],
            swings: [0; 3],
            reflects: 0,
            received: 0.,
            last_hit: [0.; 2],
            stunned: [0.; MAX_TARGETS],
            flurry_locks: FlurryLocks::default(),
            flurry_center: HOME,
            flurry_exit: HOME,
            effects: Vec::with_capacity(96),
            previous: None,
            spar: false,
            reload: 0.,
            shooter: 1,
        })
    }
    fn value(&self, slot: usize) -> f32 {
        self.boons.value(Hero::Kumbaba, slot)
    }
    fn cooldown_time(&self, i: usize) -> f32 {
        match i {
            1 | 5 | 6 => self.value(i + 1),
            _ => CD[i],
        }
    }
    fn cut_time(&self, j: usize) -> f32 {
        let n = self.value(kit::R) as usize;
        if j == n - 1 {
            ghost_at(4)
        } else if n == 5 {
            ghost_at(j)
        } else {
            0.68 + j as f32 * 0.64 / (n - 1) as f32
        }
    }
    pub(crate) fn parry_upgrade(&mut self, projectile: bool) -> bool {
        if !self.guarding() {
            return false;
        }
        if !projectile && self.boons.has(kit::B) && self.time <= 0.3001 && !self.perfect_guard {
            self.momentum = 1.;
            self.still = 0.;
            self.perfect_guard = true;
        }
        projectile && !std::mem::replace(&mut self.reflected, true)
    }
    pub(crate) fn clear_mark(&mut self, slot: usize) {
        self.marked[slot] = 0.;
    }
    fn consume_mark(&mut self, i: usize) -> f32 {
        if std::mem::take(&mut self.marked[i]) > 0. {
            24.
        } else {
            0.
        }
    }
    pub fn input(&mut self, k: &Keys, angle: f32) {
        if k.hero.spar {
            self.spar = !self.spar;
            self.reload = 0.;
        }
        // Discard new commands throughout the cast, including the windup.
        if self.flurry_active() {
            return;
        }
        if k.hero.jump || k.primary {
            self.pending.clear();
        }
        if k.hero.jump {
            self.jump_buffer = if self.air > 0. {
                STEP
            } else {
                tempo::JUMP_BUFFER
            };
        }
        if k.primary {
            self.buffer = 0.26
        }
        let actions = [
            k.skills[2],
            k.hero.giant,
            k.skills[0],
            k.skills[1],
            k.secondary,
            k.hero.dash,
        ];
        if let Some(i) = actions.iter().position(|x| *x) {
            self.pending.clear();
            self.jump_buffer = 0.;
            if self.cooldown[i] <= tempo::BUFFER_TIME || (i == 1 && self.rewind.is_some()) {
                self.pending
                    .press((ACTIVE[i], unit(screen_to_world(k.mv, angle))));
            }
        }
    }
    fn start(&mut self, act: Action, p: V, d: V) {
        self.flurry_locks = FlurryLocks::default();
        self.origin = p;
        self.axis = d;
        self.struck = 0;
        self.slash_charge = None;
        self.act = act;
        if act == Guard {
            self.reflected = false;
            self.perfect_guard = false;
        }
        self.returning = None;
        self.time = 0.;
        self.previous = None;
        if let Some(i) = ACTIVE.iter().position(|&a| a == act) {
            self.cooldown[i] = self.cooldown_time(i);
            self.casts[i] += 1
        }
        if let Slash(i) = act {
            self.swings[i as usize] += 1
        }
    }
    pub(super) fn interrupt(&mut self) {
        self.finish();
        self.pending.clear();
        self.jump_buffer = 0.;
        self.buffer = 0.;
        self.vanish = 0.;
        self.air = 0.;
        self.height = 0.;
        self.drift = [0.; 2];
        self.private_blade = None;
        self.repeat_blades = false;
        self.cyclone_landing = false;
        self.rewind = None;
        self.returning = None;
    }
    fn finish(&mut self) {
        self.flurry_locks = FlurryLocks::default();
        self.slash_charge = None;
        self.act = Free;
        self.time = 0.;
        self.previous = None;
    }
    fn pose(&self, gait: Gait, phase: f32) -> (&str, usize) {
        let t = self.time;
        let (key, time, cycle) = match self.act {
            Slash(i) => (SWINGS[i as usize], t, false),
            Recover(i) => (if i == 0 { "recover1" } else { "recover2" }, t, false),
            Guard => ("guard", t, true),
            Rush => ("rush", t, true),
            Whirl => (
                "whirl",
                t * self.tracks["whirl"].duration / WHIRL_DURATION,
                false,
            ),
            Cyclone => ("cyclone", t, false),
            Blades => ("air", t, false),
            Eruption => ("eruption", t, false),
            Mirage => ("mirage", t, false),
            Flurry if t < 1.62 => ("flurry", t, false),
            Flurry => ("finish", t - 1.62, false),
            Free if self.air > 0. => ("jump", LEAP - self.air, false),
            Free => {
                let key = ["idle", "walk", "run"][gait as usize];
                (key, phase * self.tracks[key].duration, true)
            }
        };
        (key, self.tracks[key].frame(time, cycle))
    }
    pub fn hero(&self, o: &mut Object, gait: Gait, phase: f32, tilt: f32) {
        let (key, i) = self.pose(gait, phase);
        o.def = self.tracks[key].def;
        o.phase = i as f32 / 24. + 0.0001;
        if self.act == Blades {
            o.turn += 2. * std::f32::consts::TAU * sat(self.time / 0.59);
        }
        o.alt = self.height * tilt.to_radians().cos();
        o.opacity = self.alpha();
        o.flash = self.flash;
    }
    /// Stable counters in the HUD's LMB, RMB, C, Q, E, R, Shift, Space order.
    pub(crate) fn action_counts(&self) -> [u32; 8] {
        let c = &self.casts;
        [
            self.swings.iter().sum::<u32>() + c[7],
            c[0],
            c[1],
            c[2],
            c[3],
            c[4],
            c[5],
            c[6],
        ]
    }
    pub(crate) fn slash_step(&self) -> usize {
        match self.act {
            Slash(i) => i as usize,
            _ => 0,
        }
    }
    fn slash_radius(step: u8, charge: f32) -> f32 {
        (75. + step as f32 * 4.) * SLASH_SCALE * (1. + 0.34 * charge)
    }
    // Holding attack during a swing requests the next cut. Plan using the
    // blade alone, leaving the target's body and the forward step as margin.
    pub(crate) fn next_slash_radius(&self) -> f32 {
        let next = match self.act {
            Slash(i) if i < 2 => i + 1,
            Recover(i) if self.time < 0.24 => i + 1,
            _ => 0,
        };
        Self::slash_radius(next, self.momentum)
    }
    pub(crate) fn action_detail(&self) -> (bool, bool, u32) {
        (
            self.act == Blades,
            self.air > 0. && self.act != Cyclone,
            self.reflects,
        )
    }
    pub(crate) fn flurry_active(&self) -> bool {
        self.act == Flurry
    }
    pub(crate) fn flurry_cuts(&self) -> u32 {
        if self.act != Flurry {
            return 0;
        }
        (0..self.value(kit::R) as usize - 1)
            .take_while(|&i| self.time >= self.cut_time(i))
            .count() as u32
    }
    pub(crate) fn final_cut(&self) -> bool {
        self.act == Flurry && self.time >= ghost_at(4)
    }
    pub(crate) fn flurry_holds(&self) -> crate::HitMask {
        if self.act == Flurry {
            self.flurry_locks.held & self.hero_targets
        } else {
            0
        }
    }
    pub(crate) fn miss_flurry(&mut self, slot: usize) {
        if self.act == Flurry && slot < MAX_TARGETS {
            let bit = 1 << slot;
            self.flurry_locks.held &= !bit;
            self.flurry_locks.missed |= bit;
            self.stunned[slot] = 0.;
        }
    }
    pub(crate) fn rushing(&self) -> bool {
        self.act == Rush
    }
    pub(crate) fn guarding(&self) -> bool {
        self.act == Guard
    }
    pub(crate) fn can_rewind(&self) -> bool {
        self.rewind.is_some()
    }
    pub(crate) fn whirling(&self) -> bool {
        self.act == Whirl
    }
    pub(crate) fn concealed(&self) -> bool {
        self.vanish > 0.
    }
    pub(crate) fn phasing(&self) -> bool {
        self.act == Flurry && self.alpha() < 0.5
    }
    fn alpha(&self) -> f32 {
        match self.act {
            Flurry if (FLURRY_LAUNCH..1.88).contains(&self.time) => 0.,
            _ if self.vanish > 0. => 0.24,
            _ => 1.,
        }
    }
    fn charge(&mut self, ds: f32) {
        if ds > 0.001 {
            self.momentum = (self.momentum + ds / MOMENTUM_RANGE).min(1.);
            self.still = 0.;
        } else {
            self.still += STEP;
            if self.still > 0.6 {
                self.momentum = (self.momentum - STEP * 0.3).max(0.)
            }
        }
    }
    fn launch(&mut self, duration: f32) {
        self.air = duration;
        self.air_span = duration;
        self.air_start = self.height;
        self.arc = if self.act == Cyclone {
            65. * CYCLONE_BOOST
        } else {
            54.
        };
    }
    fn leap(&mut self, p: V, mv: V) {
        self.repeat_blades = self.act == Rush && self.boons.has(kit::SHIFT);
        self.launch(LEAP);
        self.drift = if self.act == Rush {
            mul(self.axis, tempo::court(1450.) * MOBILITY)
        } else {
            mul(mv, Hero::Kumbaba.move_speed(RUN))
        };
        self.finish();
        self.spawn(Pulse, p, UNIT, 0.42);
    }
    // The last hit notify ends before the montage. Once it has fired,
    // movement or another cast may replace the recovery, even at high FPS.
    fn past_hit(&self) -> bool {
        match self.act {
            Slash(i) => self.time >= [0.42, 0.44, 0.34][i as usize] / 1.25,
            Eruption => self.time >= 0.52 / 1.35,
            _ => false,
        }
    }
    fn control(&mut self, p: V, d: V, mv: V, combat: &Combat) {
        let jump = self.jump_buffer > 0.;
        self.jump_buffer = (self.jump_buffer - STEP).max(0.);
        let action = self.pending.tick();
        // On the last frames of Sandwhirl the forward drive has finished.
        // Let the next attack or dodge interrupt only that recovery.
        let free = matches!(self.act, Free | Recover(_))
            || (self.act == Whirl && self.time >= WHIRL_END)
            || self.past_hit();
        if jump && (free || self.act == Rush) {
            self.jump_buffer = 0.;
            if self.air <= 0. {
                self.leap(p, mv)
            } else if self.cooldown[6] <= 0. {
                self.start(Cyclone, p, mv);
                if self.boons.has(kit::JUMP) {
                    self.lift_center = Some(p);
                    self.cyclone_landing = true;
                }
                self.launch(CYCLONE_DURATION / MOBILITY + 0.39);
                self.drift = mul(mv, tempo::body(540. * 0.48) * MOBILITY * CYCLONE_BOOST);
            }
            return;
        }
        if let Some((a, saved)) = action {
            // A parry is a hold. Never raise it late after a button release.
            if a == Whirl && free && self.air <= 0. {
                if let Some((at, _)) = self.rewind.take() {
                    self.pending.clear();
                    self.origin = p;
                    self.axis = unit(sub(at, p));
                    self.returning = Some(at);
                    self.struck = 0;
                    self.act = Whirl;
                    self.time = WHIRL_START;
                    return;
                }
            }
            if a == Guard {
                self.pending.clear();
            }
            let i = ACTIVE.iter().position(|&v| a == v).unwrap();
            if free && self.cooldown[i] <= 0. && (self.air <= 0. || matches!(a, Eruption | Mirage))
            {
                self.pending.clear();
                // A troop or an empty click cannot spend R or break stealth.
                // The live target masks have been refreshed by this substep.
                if a == Flurry && self.flurry_target(p, d).is_none() {
                    return;
                }
                let wish = if mv == [0.; 2] { saved } else { mv };
                let dir = if a == Rush && wish != [0.; 2] {
                    wish
                } else {
                    d
                };
                self.start(a, p, dir);
                self.buffer = 0.;
                if a != Rush {
                    self.vanish = 0.;
                } else if !self.concealed() {
                    self.spawn(Pulse, p, dir, 0.42)
                }
                return;
            }
        }
        if self.buffer > 0. || combat.held {
            let next = match self.act {
                Free | Rush => Some(0),
                Whirl if free => Some(0),
                Recover(i) if self.time < 0.24 => Some(i + 1),
                // Chain through the longer third swing's recovery only on attack input.
                Slash(i) if self.time + 0.0001 >= SLASH_INTERVAL => Some((i + 1) % 3),
                _ => None,
            };
            if let Some(i) = next {
                if self.air > 0. {
                    if self.cooldown[7] > 0. {
                        return;
                    }
                    self.start(Blades, p, d);
                    self.drift = [0.; 2];
                    self.height = self.height.max(12.);
                    self.rain(combat, p, d);
                } else {
                    self.start(Slash(i), p, d)
                }
                self.vanish = 0.;
                self.buffer = 0.;
            }
        }
    }
}

impl Ward {
    // Receiver keeps its own visual response. No flame status for physical hits.
    fn hit(&mut self, c: &mut Combat, i: usize, damage: f32, strike: Strike) {
        if let Some(n) = c.hits.get_mut(i) {
            *n += 1;
        }
        c.fire.contacts[i].add(damage, strike);
        c.fire.sand_hit[i] = 0.35;
        self.scatter(&mut c.fire, self.targets[i], 33., 14, 125.);
    }
    // Resolve the swept leading edge, not the index of the first opponent in the
    // lobby. A large tick may intersect two heroes at slightly different times.
    fn whirl_contact(&self, from: V, to: V, ground_immune: HitMask) -> Option<(usize, f32)> {
        let span = len(sub(to, from));
        (0..self.targets.len())
            .filter(|&i| self.hero_targets & !ground_immune & (1 << i) != 0)
            .filter_map(|i| {
                let t = self.targets[i];
                let delta = sub(t, from);
                let depth = dot(delta, self.axis);
                let cross = dot(delta, side(self.axis));
                let reach = WHIRL_RADIUS * WHIRL_RADIUS - cross * cross;
                if reach < 0. {
                    return None;
                }
                let half = reach.sqrt();
                let entry = (depth - half).max(0.);
                (depth + half >= 0.
                    && entry <= span
                    && clear(&self.terrain, along(from, self.axis, entry), t, 2.))
                .then_some((i, entry))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
    }

    fn slash(&mut self, c: &mut Combat, p: V, step: u8) {
        let charge = self.slash_charge.unwrap_or(self.momentum);
        let reach = Self::slash_radius(step, charge) + 14.;
        let preferred = self.hero_targets | c.lane_targets;
        let mut hits: crate::HitMask = 0;
        let mut primary = None;
        for (i, &t) in self.targets.iter().enumerate() {
            let bit = 1 << i;
            let delta = sub(t, p);
            let distance = len(delta);
            // A body in the front row can be cleaved through. Cover cannot.
            if self.struck & bit != 0
                || distance > reach
                || dot(delta, self.axis) <= distance * 0.20
                || !clear(&self.terrain, p, t, 2.)
            {
                continue;
            }
            hits |= bit;
            // Rank heroes and soldiers together, then use the nearest other
            // target (e.g. a lone tower). Slot breaks exact distance ties.
            let key = (preferred & bit == 0, distance, i);
            if self.struck == 0 && primary.is_none_or(|old| key < old) {
                primary = Some(key);
            }
        }
        if hits == 0 {
            return;
        }
        // The hit window spans several ticks. Spend Momentum only once and
        // keep this cut's original reach and damage for late cleave hits.
        if self.struck == 0 {
            self.slash_charge = Some(std::mem::take(&mut self.momentum));
        }
        self.struck |= hits;
        let full = [12., 12., 18.][step as usize] * (1. + charge);
        let strike = if step == 2 {
            Strike::blow(self.axis, 1, 100., 1120.)
        } else {
            Strike::blow(self.axis, 1, 22., 0.)
        };
        while hits != 0 {
            let i = hits.trailing_zeros() as usize;
            hits &= hits - 1;
            let amount = if primary.is_some_and(|(_, _, id)| id == i) {
                full
            } else {
                full * CLEAVE
            };
            let damage = amount + self.consume_mark(i);
            self.hit(c, i, damage, strike);
        }
    }

    fn area(&mut self, c: &mut Combat, world: &World, p: V, r: f32) {
        for i in 0..self.targets.len() {
            let t = self.targets[i];
            let delta = sub(t, p);
            // Heroes have already been resolved by the swept Sandwhirl test.
            if self.act == Whirl && self.returning.is_none() && self.hero_targets & (1 << i) != 0 {
                continue;
            }
            if self.struck & (1 << i) == 0
                && len(delta) <= r + 14.
                && clear(
                    if self.act == Whirl {
                        &self.terrain
                    } else {
                        world
                    },
                    p,
                    t,
                    2.,
                )
            {
                self.struck |= 1 << i;
                let amount = match self.act {
                    Rush => 10.,
                    Whirl if self.returning.is_some() => 12.,
                    Whirl => WHIRL_DAMAGE,
                    Cyclone => 16.,
                    _ => unreachable!(),
                };
                let strike = match self.act {
                    Rush => Strike::blow(self.axis, 1, 80., 0.),
                    Whirl if self.returning.is_some() => Strike::touch(self.axis),
                    Whirl => Strike::blow(delta, 2, 112., 1140.),
                    Cyclone => Strike::blow(delta, 1, 0., 640.),
                    _ => unreachable!(),
                };
                self.hit(c, i, amount, strike)
            }
        }
    }
    // Sweeps do not treat the practice fighters as cover. The visible
    // actor stays outside the dummy while the phantoms strike its centre.
    fn flurry_walk(&self, from: V, d: V, distance: f32) -> V {
        let mut at = from;
        for step in 0..(distance / 3.).ceil() as usize {
            let next = along(from, d, ((step + 1) as f32 * 3.).min(distance));
            if self.terrain.depth(next, RADIUS, HEIGHT) > 0.01 {
                break;
            }
            at = next;
        }
        at
    }

    // Only a reachable, visible enemy hero can anchor the five cuts.
    // Aim breaks ties between heroes at the same distance.
    fn flurry_target(&self, origin: V, press: V) -> Option<(usize, V, V)> {
        let mut best = (FLURRY_RANGE, -2.);
        let mut target = None;
        let visible = self.hero_targets & !self.hidden_targets & !self.flurry_locks.missed;
        for (i, q) in self
            .targets
            .iter()
            .copied()
            .enumerate()
            .filter(|(i, _)| visible & (1 << i) != 0)
        {
            let gap = sub(q, origin);
            let d = unit(gap);
            let dist = len(gap);
            let score = dot(d, press);
            if dist > best.0 || (dist == best.0 && score <= best.1) {
                continue;
            }
            if !clear(&self.terrain, origin, q, 1.) {
                continue;
            }
            let at = self.flurry_walk(origin, d, dist);
            if len(sub(q, at)) > FLURRY_RADIUS + 15. || !clear(&self.terrain, at, q, 1.) {
                continue;
            }
            best = (dist, score);
            target = Some((i, at, d));
        }
        target
    }

    fn flurry_goal(&mut self, world: &World, primary: usize, center: V, direction: V) {
        let exit = self.flurry_walk(center, direction, FLURRY_RADIUS + tempo::court(70.));
        let mut body = self.origin;
        for i in 0..(len(sub(center, self.origin)) / 3.).ceil() as usize {
            let s = ((i + 1) as f32 * 3.).min(len(sub(center, self.origin)));
            let q = along(self.origin, direction, s);
            if world.depth(q, RADIUS, HEIGHT) > 0. {
                break;
            }
            body = q;
        }
        self.axis = direction;
        self.flurry_locks.held = 1 << primary;
        self.flurry_center = center;
        self.goal = body;
        self.flurry_exit = if world.depth(exit, RADIUS, HEIGHT) > 0.01 {
            body
        } else {
            exit
        };
    }
    pub(super) fn flurry_view(&self, p: V) -> Option<(f32, V)> {
        if self.act != Flurry {
            return None;
        }
        let t = self.time;
        let smooth = |v: f32| {
            let u = sat(v);
            u * u * (3. - 2. * u)
        };
        let open = smooth((t - 0.25) / 0.42) * (1. - smooth((t - 1.6) / 0.37));
        // Track the centre while the caster is invisible. The ghosts must
        // never drag the camera to opposite ends of successive slashes.
        let focus = if t < FLURRY_LAUNCH {
            p
        } else if t < FLURRY_LEAVE {
            along(
                self.origin,
                sub(self.flurry_center, self.origin),
                smooth((t - FLURRY_LAUNCH) / 0.32),
            )
        } else {
            along(
                self.flurry_center,
                sub(p, self.flurry_center),
                smooth((t - FLURRY_LEAVE) / 0.18),
            )
        };
        Some((open, sub(focus, p)))
    }
    fn flurry(&mut self, c: &mut Combat, p: &mut V, world: &World, t: f32) {
        if crossed(t, FLURRY_LAUNCH) {
            // The target may have left range or vanished during the windup.
            // Never replace a lost hero with a dash to the aimed location.
            let Some((primary, center, direction)) = self.flurry_target(self.origin, self.axis)
            else {
                self.finish();
                return;
            };
            self.flurry_goal(world, primary, center, direction);
            self.spawn(
                FlurryCircle,
                self.flurry_center,
                self.axis,
                FLURRY_LEAVE - FLURRY_LAUNCH + 0.12,
            );
            self.scatter(&mut c.fire, *p, 18., 12, 84.);
        }
        let d = self.axis;
        if t < FLURRY_LAUNCH {
            self.focus_blade(&mut c.fire, *p, t);
        } else if t < 0.68 {
            *p = along(
                self.origin,
                sub(self.goal, self.origin),
                sat((t - FLURRY_LAUNCH) * MOBILITY / 0.18),
            );
            let span = sub(*p, self.origin);
            let midpoint = along(self.origin, span, 0.5);
            self.art.line(
                &mut c.fire,
                point(midpoint, 26.),
                facing(d),
                0.,
                (len(span) / 184.).max(0.10),
                0.84,
            );
            self.scatter(&mut c.fire, *p, 22., 2, 30.);
        } else if t < FLURRY_LEAVE {
            *p = self.goal;
            let n = self.value(kit::R) as usize;
            for step in 0..n {
                let j = if step == n - 1 { 4 } else { step % 4 };
                let ghost = self.cut_time(step);
                if crossed(t, ghost) {
                    self.spawn(
                        Ghost(j),
                        self.flurry_center,
                        d,
                        GHOST_LEAD + if j == 4 { 0.32 } else { 0.19 },
                    );
                }
                if crossed(t, ghost + GHOST_LEAD) {
                    self.struck = 0;
                    // During the cuts we use terrain-only visibility. A dummy
                    // occupying the centre must not occlude the circular hit.
                    let eligible = self.hero_targets & !self.flurry_locks.missed;
                    for i in 0..self.targets.len() {
                        let bit = 1 << i;
                        if eligible & bit == 0 {
                            continue;
                        }
                        let q = self.targets[i];
                        if self.flurry_locks.held & bit == 0
                            && (self.hidden_targets & bit != 0
                                || len(sub(q, self.origin)) > FLURRY_RANGE)
                        {
                            continue;
                        }
                        if len(sub(q, self.flurry_center)) <= FLURRY_RADIUS + 15.
                            && clear(&self.terrain, self.flurry_center, q, 1.)
                        {
                            self.flurry_locks.held |= bit;
                            self.stunned[i] = 0.6;
                            self.hit(
                                c,
                                i,
                                FLURRY_CUT_DAMAGE * if j == 4 { 2. } else { 1. },
                                Strike::blow(d, 1, 0., if j == 4 { 1800. } else { 0. }),
                            );
                        }
                    }
                    if j == 4 {
                        // Release on impact, after the last ghost's windup.
                        if self.boons.has(kit::R) {
                            self.sand_burst = Some((self.flurry_center, FLURRY_RADIUS * 1.35, 24.));
                        }
                        self.flurry_locks.held = 0;
                        c.fire.flash = [self.flurry_center[0], self.flurry_center[1], 40., 1.02];
                        self.scatter(&mut c.fire, self.flurry_center, 24., 31, 207.);
                    }
                }
            }
        } else {
            let u = sat((t - FLURRY_LEAVE) / 0.18);
            let delta = sub(self.flurry_exit, self.flurry_center);
            let q = along(self.flurry_center, delta, u);
            if world.depth(q, RADIUS, HEIGHT) <= 0.01 {
                *p = q
            }
            self.art.line(
                &mut c.fire,
                point(along(self.flurry_center, delta, 0.5 * u), 27.),
                facing(d),
                0.,
                (len(delta) * u / 167.).max(0.06),
                1. - u,
            );
            if crossed(t, 1.88) {
                self.scatter(&mut c.fire, *p, 26., 28, 164.);
                self.spawn(Pulse, *p, d, 0.27);
            }
            if t >= 1.97 {
                self.finish()
            }
        }
    }
    fn step(
        &mut self,
        c: &mut Combat,
        p: &mut V,
        yaw: &mut f32,
        world: &World,
        mv: V,
        keys: &Keys,
    ) -> bool {
        c.fire.tick();
        for stun in &mut self.stunned {
            *stun = (*stun - STEP).max(0.);
        }
        for x in &mut self.cooldown {
            *x = (*x - STEP).max(0.)
        }
        if let Some((_, t)) = &mut self.rewind {
            *t -= STEP;
            if *t <= 0. {
                self.rewind = None;
            }
        }
        if self.boons.has(kit::E) {
            for mark in &mut self.marked[..self.targets.len()] {
                *mark = (*mark - STEP).max(0.);
            }
        }
        self.vanish = (self.vanish - STEP).max(0.);
        self.flash = (self.flash - STEP * 6.).max(0.);
        let d = c
            .target
            .map(|i| sub(self.targets[i], *p))
            .or(c.aim)
            .filter(|&v| len(v) > 0.1)
            .map(unit)
            .unwrap_or_else(|| dir(*yaw));
        self.control(*p, d, mv, c);
        if mv != [0.; 2] && !c.held && self.buffer <= 0. && self.past_hit() {
            self.finish();
        }
        self.buffer = (self.buffer - STEP).max(0.);
        let dt = STEP
            * match self.act {
                Rush | Whirl | Cyclone => MOBILITY,
                Mirage => E_RATE,
                Flurry if self.time < FLURRY_LAUNCH => FLURRY_LAUNCH / FLURRY_WINDUP,
                _ => 1.,
            };
        self.time += dt;
        let t = self.time;
        let mut locked = self.act != Free;
        let axis = self.axis;
        if locked && len(axis) > 0.1 {
            *yaw = facing(axis)
        }
        if self.air > 0. && self.act != Blades {
            locked = true;
            let previous = self.air;
            self.air = (previous - STEP).max(0.);
            let lift = self.air / self.air_span;
            self.height = self.air_start * lift + 4. * lift * (1. - lift) * self.arc;
            if self.act != Cyclone {
                if mv != [0.; 2] {
                    self.drift = along(
                        self.drift,
                        sub(mul(mv, Hero::Kumbaba.move_speed(RUN)), self.drift),
                        STEP * 8.,
                    );
                    if self.act == Free {
                        *yaw = facing(mv)
                    }
                }
                *p = world
                    .move_circle(*p, mul(self.drift, STEP), RADIUS, HEIGHT)
                    .pos;
            }
            if self.air == 0. {
                self.repeat_blades = false;
                if std::mem::take(&mut self.cyclone_landing) {
                    self.sand_burst = Some((*p, 125., 18.));
                }
                self.spawn(Pulse, *p, axis, 0.32);
                self.scatter(&mut c.fire, *p, 4., 16, 88.)
            }
        }
        match self.act {
            Free => {}
            Slash(i) => {
                let n = i as usize;
                let open = [0.19, 0.18, 0.06][n] / 1.25;
                let close = [0.42, 0.44, 0.34][n] / 1.25;
                if t >= open - 0.06 && t <= close {
                    let space = self
                        .targets
                        .iter()
                        .all(|&q| len(sub(*p, q)) > 34. || dot(sub(q, *p), axis) < 0.);
                    if space {
                        travel(world, p, axis, [128., 149., 253.][n] * STEP);
                    }
                }
                if crossed(t, open + 0.036) {
                    let charge = self.slash_charge.unwrap_or(self.momentum);
                    self.spawn(Cut([-0.34, 0.64, -0.83][n], charge), *p, axis, 0.22);
                }
                if (open..=close).contains(&t) {
                    self.slash(c, *p, i)
                }
                if t + 0.0001 >= self.tracks[SWINGS[n]].duration {
                    if i < 2 {
                        self.start(Recover(i), *p, axis)
                    } else {
                        self.finish()
                    }
                }
            }
            Recover(_) => {
                if t >= 0.5 || mv != [0.; 2] {
                    self.finish()
                }
            }
            Guard => {
                *yaw = facing(d);
                travel(world, p, mv, 0.75 * STEP * Hero::Kumbaba.ground_speed(keys));
                self.art.vortex(&mut c.fire, *p, t, 0.97, 13.);
                if t >= 5. || (!keys.hero.guard_held && t > STEP) {
                    self.finish()
                }
            }
            Whirl | Cyclone => {
                let ground = self.act == Whirl;
                let elapsed = if ground { whirl_travel } else { cyclone_travel };
                let ds = elapsed(t) - elapsed(t - dt);
                let remaining = self
                    .returning
                    .map(|q| len(sub(q, *p)))
                    .unwrap_or(f32::INFINITY);
                let from = *p;
                let ok = axis == [0.; 2] || travel(&self.terrain, p, axis, ds.min(remaining));
                let active = ground && (WHIRL_START..WHIRL_END).contains(&t);
                if active && self.returning.is_none() {
                    if let Some((i, entry)) = self.whirl_contact(from, *p, c.fire.ground_immune) {
                        *p = along(from, axis, entry);
                        let delta = sub(self.targets[i], *p);
                        self.hit(c, i, WHIRL_DAMAGE, Strike::blow(delta, 2, 112., 1140.));
                        if self.boons.has(kit::C) {
                            self.rewind = Some((self.origin, 1.));
                        }
                        self.struck |= 1 << i;
                        // Go straight to recovery, retaining the protection of C.
                        self.time = WHIRL_END;
                    }
                }
                if ground {
                    self.sandwhirl(&mut c.fire, *p, t, dt);
                } else {
                    self.lift(&mut c.fire, *p, t);
                }
                if !ground || active {
                    let r = if ground {
                        WHIRL_RADIUS
                    } else {
                        tempo::court(340.)
                    };
                    self.area(c, world, *p, r - 14.);
                }
                if ground && self.time >= WHIRL_END && t - dt < WHIRL_END {
                    *p = world.push_out(*p, RADIUS, HEIGHT);
                }
                if !ok
                    || remaining <= ds + 0.01
                    || t >= if ground {
                        WHIRL_DURATION
                    } else {
                        CYCLONE_DURATION
                    }
                {
                    *p = world.push_out(*p, RADIUS, HEIGHT);
                    if ground {
                        self.scatter(&mut c.fire, *p, 12., 24, 152.);
                    }
                    self.finish()
                }
            }
            Eruption => {
                if crossed(t, SHOT) {
                    self.spawn(Ridge, *p, axis, 1.47);
                    if self.boons.has(kit::Q) {
                        self.echo_effect(1., 0.60);
                    }
                    self.spawn(Pulse, *p, axis, 0.4);
                    self.scatter(&mut c.fire, *p, 6., 23, 111.);
                }
                if t >= self.tracks["eruption"].duration {
                    self.finish()
                }
            }
            Mirage => {
                if t >= self.tracks["mirage"].duration {
                    // The double covers the same path faster. Stealth uses real time.
                    self.spawn(Double, *p, axis, MIRAGE_LIFE / E_RATE);
                    self.spawn(Pulse, *p, axis, 0.52);
                    self.scatter(&mut c.fire, *p, 27., 26, 93.);
                    self.vanish = self.value(kit::E);
                    self.finish()
                }
            }
            Flurry => {
                self.flurry(c, p, world, t);
                *yaw = facing(self.axis)
            }
            Rush => {
                if mv != [0.; 2] {
                    let a = (facing(mv) - *yaw + PI).rem_euclid(TAU) - PI;
                    *yaw += a.clamp(-dt * 9., dt * 9.);
                    self.axis = dir(*yaw);
                }
                let ok = travel(
                    world,
                    p,
                    self.axis,
                    dt.min(2.8 + dt - t).max(0.) * RUSH_RANGE / 2.8,
                );
                self.area(c, world, *p, 24.);
                // Rush afterimages are public, so they must not trace a hidden body.
                if !self.concealed() {
                    self.scatter(&mut c.fire, *p, 7., 1, 38.);
                    if t == dt || (t * 17.).floor() > ((t - dt) * 17.).floor() {
                        self.spawn(Wake, *p, self.axis, 0.21)
                    }
                }
                if t >= 2.8 || !ok {
                    self.finish()
                }
            }
            Blades => {
                if t >= 0.59 {
                    // Resume falling immediately after the sixth release.
                    self.arc = self.height.max(54.);
                    self.air_span = LEAP * (self.arc / 54.).sqrt();
                    self.air_start = 0.;
                    self.air =
                        self.air_span * 0.5 * (1. - (1. - sat(self.height / self.arc)).sqrt());
                    self.finish()
                }
            }
        }
        if self.spar {
            self.reload -= STEP;
            if self.reload <= 0.
                && self.stunned[self.shooter] <= 0.
                && self.flurry_holds() & (1 << self.shooter) == 0
            {
                let from = self.targets[self.shooter];
                self.spawn(Bolt(self.shooter, false), from, unit(sub(*p, from)), 3.);
                self.reload = 1.36;
                self.shooter ^= 1;
            }
        }
        self.effects_tick(c, *p, world);
        locked
    }
}
impl Field {
    pub(super) fn sand_step(&mut self, scene: &mut Scene, k: &Keys) {
        let mv = unit(screen_to_world(k.mv, self.angle));
        let before = self.position;
        if self.ward.step(
            &mut self.combat,
            &mut self.position,
            &mut self.yaw,
            &self.world,
            mv,
            k,
        ) {
            self.pace = 0.;
            self.gait = Gait::Idle;
            self.phase = 0.;
            self.distance += len(sub(self.position, before));
        } else {
            self.locomotion(scene, k)
        }
        if self.roster.tumbling() {
            return;
        }
        self.ward.charge(len(sub(self.position, before)));
        self.ward.sword(
            &mut self.combat.fire,
            self.position,
            self.yaw,
            self.gait,
            self.phase,
            self.roster.dueling(),
        );
    }
}

impl Ward {
    pub fn report(&self, hits: [u32; 2]) -> bool {
        println!(
            "Kumbaba casts {:?}, combo {:?}, reflected {}, target hits {:?}",
            self.casts, self.swings, self.reflects, hits
        );
        self.casts.iter().all(|&n| n > 0)
            && self.swings.iter().all(|&n| n > 0)
            && self.reflects > 0
            && hits.iter().all(|&n| n > 0)
            && self.height == 0.
    }
    pub(super) fn status(&self) -> (&'static str, f32) {
        let label = if self.rewind.is_some() {
            "C  SPIN BACK"
        } else if self.repeat_blades {
            "DOUBLE VOLLEY"
        } else if self.vanish > 0. {
            "MIRAGE"
        } else if let Some(i) = ACTIVE.iter().position(|&a| a == self.act) {
            NAMES[i]
        } else if let Slash(i) = self.act {
            ["SLASH I", "SLASH II", "CLEAVE"][i as usize]
        } else if self.air > 0. {
            "SAND LEAP"
        } else {
            ""
        };
        (label, self.momentum)
    }
    pub(crate) fn inherit_recharge(&mut self, slot: usize, time: f32) {
        self.cooldown[Self::cooldown_index(slot)] = time;
    }
    fn cooldown_index(slot: usize) -> usize {
        [7, 0, 1, 2, 3, 4, 5, 6][slot]
    }
    pub(super) fn recharge(&self, slot: usize) -> (f32, f32) {
        let i = Self::cooldown_index(slot);
        if i == 7 && self.air <= 0. {
            return (0., 0.);
        }
        (self.cooldown[i], self.cooldown_time(i))
    }
}

impl Field {
    pub(super) fn ward_demo(&mut self) -> Keys {
        let n = self.frames;
        let mut k = Keys::default();
        self.combat.target = Some(if matches!(n,252..=357|500..=733|931..=970) {
            0
        } else {
            1
        });
        self.combat.held = matches!(n, 95..=153);
        k.primary = matches!(n, 95 | 755 | 953);
        if (32..95).contains(&n) {
            k.mv = [1., 0.];
            k.sprint = n < 48
        }
        if (197..240).contains(&n) {
            k.mv = [-1., 0.];
        }
        k.skills[0] = n == 254;
        k.hero.spar = matches!(n, 358 | 417);
        k.skills[2] = n == 358;
        k.hero.guard_held = (358..480).contains(&n);
        k.skills[1] = n == 503;
        k.secondary = n == 615;
        // Match the two recorded routes through the yard. Continue holding
        // right through the second jump only in the moving version.
        let (first, second, release) = if self.moving_demo {
            if (529..600).contains(&n) {
                k.sprint = true;
                k.mv = [-1., 0.];
            }
            (806, 822, 827)
        } else {
            if (555..591).contains(&n) {
                k.mv = [-1., 0.33];
            }
            (813, 829, 829)
        };
        k.hero.jump = n == 741 || n == first || n == second;
        if (first..release).contains(&n) {
            k.mv = [1., 0.];
        }
        k.hero.giant = n == 885;
        k.hero.dash = n == 939;
        k
    }
}

#[cfg(test)]
#[path = "kumbaba_tests.rs"]
mod tests;
