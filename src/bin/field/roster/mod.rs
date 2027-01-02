//! Hero selection, the fixed-clock practice simulation and shared targeting.
use super::{fire::Point, meadow::TARGETS, *};
use crate::strike::HitSound;
use susuki::ui::{Ui, UiInput};
mod boons;
pub(super) mod duel;
mod effects;
pub(crate) use boons::Boons;
mod elder;
mod enhancements;
pub(super) const ELDER_PETS: usize = elder::PETS;
use effects::*;
mod abaraku;
mod accents;
mod bekonto;
pub(crate) mod brawler;
mod camera;
mod colossus;
mod cover;
mod demo;
pub(super) use demo::{FLOW_HEROES, FLOW_TAKE};
mod hud;
mod impact;
mod progression;
mod saya;
use progression::Progress;
#[path = "boran.rs"]
mod boran_kit;
mod trapped;
mod master;
mod star_boy;
mod stride;
mod varek;
mod wind;
pub(crate) use boran_kit::Kit as BoranKit;
pub(crate) use boran_kit::audition::StormSink;
pub(crate) use camera::MotionLevel;

fn play_zoom(size: V) -> f32 {
    0.85 * (size[0] / 800.).min(size[1] / 450.).max(0.01)
}
#[cfg(test)]
mod tests;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(super) enum Hero {
    Kumbaba,
    #[default]
    Scorch,
    Abaraku,
    Colossus,
    Bekonto,
    StarBoy,
    Elder,
    Saya,
    Varek,
    Ghoul,
    Boran,
    WindDancer,
}
use Hero::*;
// Silver Storm has a separate volume atlas. Keep shared rig order independent of the wire IDs.
const STOCK_HEROES: [Hero; 11] = [
    Kumbaba, Scorch, Abaraku, Colossus, Bekonto, StarBoy, Elder, Saya, Varek, Ghoul, WindDancer,
];
pub(crate) const HEROES: [Hero; 12] = [
    Kumbaba, Scorch, Abaraku, Colossus, Bekonto, StarBoy, Elder, Saya, Varek, Ghoul, Boran, WindDancer,
];
pub(crate) fn arena_heroes() -> &'static [Hero] {
    &HEROES
}
impl Hero {
    fn stock_index(self) -> usize {
        STOCK_HEROES.iter().position(|&h| h == self).expect("hero uses the shared rig")
    }

    pub fn from_scene(scene: &str) -> Self {
        match scene {
            "boran-bot" | "boran-arena" | "boran-gates" | "boran-grab" | "boran-rampage"
            | "boran-brace" => Boran,
            "kumbaba" | "kumbaba-moving" => Kumbaba,
            "starboy" | "star-boy" | "radiant" | "starcaster" => StarBoy,
            "elder" => Elder,
            "ghoul" | "master-ghoul" | "ghoul-bot" | "ghoul-gates" => Ghoul,
            "saya" | "saya-bot" | "saya-gates" => Saya,
            "varek" | "varek-show" | "varek-bot" | "varek-gates" => Varek,
            "colossus" | "colossus-bot" | "breach" => Colossus,
            "abaraku" => Abaraku,
            "bekonto" | "strafe" => Bekonto,
            "liora" | "liora-bot" | "liora-gates" | "wind-dancer" | "wind-duel" => WindDancer,
            _ => Scorch,
        }
    }
    fn shortcut(self) -> &'static str {
        ["F1", "F2", "F3", "F4", "F5", "F6", "7", "8", "9", "N", "B", "L"][self as usize]
    }
    pub fn name(self) -> &'static str {
        match self {
            Kumbaba => "KUMBABA",
            Scorch => "SCORCH",
            Abaraku => "ABAR'AKU",
            Colossus => "COLOSSUS",
            Bekonto => "BEKONTO",
            StarBoy => "STAR BOY",
            Elder => "ELDER",
            Saya => "SAYA",
            Varek => "VAREK",
            Ghoul => "GHOUL",
            Boran => "SILVER STORM",
            WindDancer => "LIORA",
        }
    }
    pub(super) fn move_speed(self, base: f32) -> f32 {
        match self {
            Colossus => base * 0.9,
            Kumbaba | Saya | Varek => base * 1.05,
            _ => base,
        }
    }
    pub(super) fn ground_speed(self, keys: &Keys) -> f32 {
        // In Susuki hero mode the sprint bit reports the physical Ctrl key.
        self.move_speed(if keys.sprint { WALK } else { RUN })
    }
    fn hp(self) -> f32 {
        match self {
            Kumbaba => 250.,
            Colossus | Boran => 300.,
            Scorch | Bekonto => 220.,
            Elder => 225.,
            Saya => 210.,
            Varek => 240.,
            Ghoul => 235.,
            _ => 200.,
        }
    }
    fn color(self) -> Tint {
        match self {
            Kumbaba => [108, 222, 193],
            Scorch => [255, 123, 54],
            Abaraku => LILAC,
            Colossus => ICE,
            Bekonto => [184, 219, 83],
            StarBoy => [255, 207, 95],
            Elder => [153, 229, 91],
            Saya => [255, 104, 87],
            Varek => [255, 201, 109],
            Ghoul => [90, 233, 239],
            Boran => [178, 139, 255],
            WindDancer => wind::ROSE,
        }
    }
    pub fn new_kit(self) -> bool {
        matches!(
            self,
            Abaraku | Colossus | Bekonto | StarBoy | Elder | Saya | Varek | Ghoul | Boran | WindDancer
        )
    }
}
type Tint = [u8; 3];
const O: V = [0.; 2];
pub(crate) const L: usize = 0;
pub(crate) const B: usize = 1;
pub(crate) const C: usize = 2;
pub(crate) const Q: usize = 3;
pub(crate) const E: usize = 4;
pub(crate) const R: usize = 5;
pub(crate) const SHIFT: usize = 6;
pub(crate) const JUMP: usize = 7;
const G: f32 = 670.;
const HERO_TAKEN: &str = "ALLY HAS THIS HERO";
fn add(a: V, b: V) -> V {
    [a[0] + b[0], a[1] + b[1]]
}
fn sub(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1]]
}
fn mul(a: V, s: f32) -> V {
    [a[0] * s, a[1] * s]
}
fn dot(a: V, b: V) -> f32 {
    a[0] * b[0] + a[1] * b[1]
}
fn len(a: V) -> f32 {
    a[0].hypot(a[1])
}
fn dist(a: V, b: V) -> f32 {
    len(sub(a, b))
}
fn dir(a: V) -> V {
    let l = len(a);
    if l < 0.0001 {
        O
    } else {
        mul(a, 1. / l)
    }
}
fn offset(a: V, d: V, n: f32) -> V {
    add(a, mul(d, n))
}
fn side(a: V) -> V {
    [a[1], -a[0]]
}
fn polar(yaw: f32) -> V {
    [-yaw.sin(), yaw.cos()]
}
fn towards(a: V, b: V) -> V {
    dir(sub(b, a))
}
fn sat(t: f32) -> f32 {
    t.clamp(0., 1.)
}
fn smooth(t: f32) -> f32 {
    let u = sat(t);
    u * u * (3. - 2. * u)
}
fn mix(a: V, b: V, u: f32) -> V {
    offset(a, sub(b, a), u)
}
fn xy(p: Point) -> V {
    [p[0], p[1]]
}
fn pt(p: V, h: f32) -> Point {
    [p[0], p[1], h]
}
fn raise(p: Point, h: f32) -> Point {
    [p[0], p[1], p[2] + h]
}
fn mix3(a: Point, b: Point, u: f32) -> Point {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * u)
}
fn limited(from: V, to: V, max: f32) -> V {
    offset(from, towards(from, to), max.min(dist(from, to)))
}
fn dec(t: &mut f32) {
    *t = (*t - STEP).max(0.);
    if *t < 0.00005 {
        *t = 0.
    }
}
fn cross_at(t: f32, at: f32) -> bool {
    t + 1e-5 >= at && t - STEP + 1e-5 < at
}
fn pulse(t: f32, interval: f32) -> bool {
    ((t + 1e-5) / interval).floor() > ((t - STEP + 1e-5) / interval).floor()
}
fn near_segment(a: V, b: V, p: V) -> f32 {
    let ab = sub(b, a);
    let t = sat(dot(sub(p, a), ab) / dot(ab, ab).max(0.001));
    dist(mix(a, b, t), p)
}
#[derive(Clone, Copy, Default)]
struct Buttons {
    tap: [bool; 8],
    dash_axis: V,
    fire: bool,
    guard: bool,
    space: bool,
    number: u8,
}
impl Buttons {
    fn merge(&mut self, k: &Keys, held: bool, dash_axis: V) {
        // A whole press and release can fit between 120 Hz physics ticks.
        // Capture the direction in world space before the camera can turn.
        if k.hero.dash {
            self.dash_axis = dash_axis;
        }
        for (i, key) in [
            k.primary,
            k.skills[2],
            k.hero.giant,
            k.skills[0],
            k.skills[1],
            k.secondary,
            k.hero.dash,
            k.hero.jump,
        ]
        .into_iter()
        .enumerate()
        {
            self.tap[i] |= key
        }
        self.fire = held || k.hero.attack_held;
        self.guard = k.hero.guard_held;
        self.space = k.hero.space_held;
        if k.hero.number > 0 {
            self.number = k.hero.number;
        }
    }
    fn clear(&mut self) {
        self.tap.fill(false);
        self.dash_axis = O;
        self.number = 0;
    }
}
#[derive(Default, Clone, Copy)]
struct Dummy {
    p: V,
    // Mirage breaks automatic lock-on. A manually aimed area can still hit.
    hidden: bool,
    // Feet and body size on the presentation-independent height axis.
    z: f32,
    lift: Option<impact::Lift>,
    ground_immune: bool,
    scale: f32,
    vel: V,
    stun: f32,
    slow: f32,
    chill: f32,
    flinch: f32,
    flash: f32,
    hit_count: u32,
    burn: crate::fire::Burn,
    damage: f32,
    combo: f32,
    latest: f32,
    latest_sound: HitSound,
    pop: f32,
    net: f32,
    form: Option<Hero>,
    // Q can replace a live Treant without leaving its contact slot empty.
    sapling_id: Option<u32>,
    snare_blocked: bool,
    structure: bool,
    lane_unit: bool,
    pass_through: bool,
    parasite: elder::Parasite,
    seed_hit: bool,
    moving_fast: bool,
    // Forced movement on the last physics tick must not dodge Skyfall.
    forced_motion: bool,
    pull_down: bool,
    hips: V,
    chest: V,
    freeze: f32,
    // These belong to one attacker's view of this particular body. Parry,
    // evasion and slot retirement restore/reset them with the other statuses.
    dives: saya::DiveChain,
    frost: u8,
    frost_swing: u32,
    tag: &'static str,
    tag_left: f32,
    armor: f32,
}
impl Dummy {
    fn clear_frost(&mut self) {
        self.frost = 0;
        self.frost_swing = 0;
    }
    fn body(&self, h: f32) -> Point {
        pt(self.p, self.z + h * self.scale.max(1.))
    }
    fn tag(&mut self, s: &'static str, t: f32) {
        self.tag = s;
        self.tag_left = t
    }
    fn hinder(&mut self, amount: f32, duration: f32) {
        if amount >= self.slow || self.chill <= STEP {
            self.slow = amount;
            self.chill = duration;
        }
    }
    fn held(&self) -> bool {
        self.stun > 0. || self.net > 0. || self.freeze > 0. || self.lift.is_some()
    }
    fn tick(&mut self) {
        self.pull_down = false;
        self.seed_hit = false;
        self.burn.tick();
        self.dives.tick();
        if let Some(lift) = &mut self.lift {
            if lift.advance(&mut self.z) {
                self.lift = None;
            }
        }
        for v in [
            &mut self.stun,
            &mut self.flinch,
            &mut self.flash,
            &mut self.pop,
            &mut self.chill,
            &mut self.net,
            &mut self.freeze,
            &mut self.tag_left,
            &mut self.armor,
            &mut self.combo,
        ] {
            dec(v)
        }
        if self.chill <= 0. {
            self.slow = 0.
        }
    }
}
#[derive(Clone, Copy)]
struct Hostile {
    source: usize,
    p: V,
    d: V,
    remaining: f32,
}
#[derive(Clone, Copy, Default)]
struct Meter {
    title: &'static str,
    value: f32,
}
#[derive(Clone, Copy)]
struct Pose {
    id: &'static str,
    u: f32,
}
#[derive(Clone, Copy, Debug)]
struct Carried {
    hand: Point,
    age: f32,
    yaw: f32,
    windup: f32,
}

#[derive(Clone)]
struct Arena {
    boons: Boons,
    relics: enhancements::EffectsState,
    carried: Option<Carried>,
    dueling: bool,
    campaign: bool,
    // Match layout stays constant when a hero summons extra units.
    arena_duel: bool,
    dealt: Contact,
    // Resolve each Treant's swing from its own position, even when both
    // hit alongside Elder on the same substep.
    sapling_hit: [Option<(usize, V, f32)>; elder::SAPLINGS],
    deflections: crate::strike::Deflections,
    response: impact::Response,
    hero: Hero,
    fx: Effects,
    walls: World,
    fault_walls: Option<Arc<World>>,
    masonry: u8,
    pan: V,
    crossing: bool,
    p: V,
    yaw: f32,
    view_angle: f32,
    z: f32,
    vz: f32,
    vel: V,
    mv: V,
    speed: f32,
    time: f32,
    cycle: f32,
    run_weight: f32,
    whip: Option<Box<varek::Chain>>,
    lens: camera::BattleView,
    last_hit: V,
    knock: Option<impact::Knock>,
    aim: V,
    unassisted: bool,
    basic_jump_only: bool,
    goal: V,
    target: Option<usize>,
    buttons: Buttons,
    casts: tempo::InputBuffer<(usize, V)>,
    dash_direction: V,
    foes: Vec<Dummy>,
    collateral: Vec<(usize, f32, Strike)>,
    spar: bool,
    hostile: Vec<Hostile>,
    timer: f32,
    shooter: usize,
    level_bonus: progression::LevelBonus,
    hp: f32,
    shield: f32,
    hurt: f32,
    immune: bool,
    armored: bool,
    channeling: bool,
    tempest_brace: u8,
    reduction: f32,
    ice_wall: colossus::IceWall,
    cd: [f32; 8],
    total: [f32; 8],
    uses: [u32; 8],
    last: &'static str,
    notice: f32,
    pose: Option<Pose>,
    scale: f32,
    alpha: f32,
    tint: Tint,
    meter: Meter,
    charges: [Option<usize>; 8],
    jump_used: bool,
    air_time: f32,
    land: f32,
    odometer: f32,
}
impl Arena {
    fn new(assets: &Assets, world: &World, hero: Hero) -> Result<Self, String> {
        let walls = World::new(
            world
                .colliders
                .iter()
                .filter(|c| !(c.tag == usize::MAX && TARGETS.contains(&c.pos)))
                .copied()
                .collect(),
        );
        let fx = Effects::new(assets)?;
        Ok(Self {
            hero,
            boons: Boons::default(),
            relics: Default::default(),
            dueling: false,
            campaign: false,
            arena_duel: false,
            dealt: Contact::default(),
            sapling_hit: Default::default(),
            deflections: Default::default(),
            response: impact::Response::default(),
            fx,
            walls,
            fault_walls: None,
            masonry: 0,
            lens: Default::default(),
            last_hit: O,
            knock: None,
            pan: O,
            crossing: false,
            p: HOME,
            yaw: 0.24,
            view_angle: 0.,
            z: 0.,
            vz: 0.,
            vel: O,
            mv: O,
            speed: hero.move_speed(RUN),
            time: 0.,
            cycle: 0.,
            run_weight: 0.,
            whip: None,
            aim: [0., 1.],
            unassisted: false,
            basic_jump_only: false,
            goal: HOME,
            target: None,
            buttons: Buttons::default(),
            casts: Default::default(),
            dash_direction: O,
            foes: TARGETS
                .map(|p| Dummy {
                    p,
                    ..Default::default()
                })
                .to_vec(),
            collateral: Vec::new(),
            spar: false,
            hostile: vec![],
            timer: 0.85,
            shooter: 0,
            level_bonus: Default::default(),
            hp: hero.hp(),
            shield: 0.,
            hurt: 0.,
            immune: false,
            armored: false,
            carried: None,
            channeling: false,
            tempest_brace: 0,
            reduction: 1.,
            ice_wall: Default::default(),
            cd: [0.; 8],
            total: [0.; 8],
            uses: [0; 8],
            last: "",
            notice: 0.,
            pose: None,
            scale: 1.,
            alpha: 1.,
            tint: WHITE,
            meter: Meter::default(),
            charges: [None; 8],
            jump_used: false,
            air_time: 0.,
            land: 0.,
            odometer: 0.,
        })
    }
    // Colossus also uses armor against hit reactions, but only Boran
    // resists status effects and grabs during the forward transformation.
    fn resists_control(&self) -> bool {
        self.hero == Boran && self.armored
    }
    fn ready(&self, i: usize) -> bool {
        self.cd[i] <= 0.
    }
    fn want(&self, i: usize) -> bool {
        self.buttons.tap[i] && self.ready(i)
    }
    fn say(&mut self, text: &'static str) {
        self.last = text;
        self.notice = 1.1
    }
    fn reject_cast(&mut self, text: &'static str) {
        self.casts.clear();
        self.say(text)
    }
    fn max_hp(&self) -> f32 {
        self.level_bonus.apply(self.hero.hp())
    }
    // Keep both bars at their existing fraction. A level earned while
    // dead cannot revive the hero, and a spent shield stays spent.
    fn set_level_bonus(&mut self, next: progression::LevelBonus) {
        if self.level_bonus == next {
            return;
        }
        let hp = (self.hp / self.max_hp()).clamp(0., 1.);
        self.shield = self.shield * next.apply(100.) / self.level_bonus.apply(100.);
        self.level_bonus = next;
        self.hp = hp * self.max_hp();
    }
    fn total_shield(&self) -> f32 {
        self.shield
    }
    fn absorb(&mut self, amount: f32) -> f32 {
        let spent = self.shield.min(amount);
        self.shield -= spent;
        if self.hero == Abaraku && self.special(Q) {
            self.relics.void_charge =
                (self.relics.void_charge + spent).min(self.level_bonus.apply(self.value(Q)));
        }
        if spent > 0. && self.hero == Varek && self.special(C) && self.shield <= 0. {
            self.blast(
                self.p,
                154.,
                self.level_bonus.apply(self.value(C)),
                0.,
                self.hero.color(),
            );
        }
        spent
    }
    fn recovery_input(&mut self) {
        // Holds and basic attacks have their own hero-specific clocks.
        // A release must never turn into a delayed shot or a second jump.
        self.dash_direction = O;
        // Buffer another Pirouette before the current one lands.
        let buffer_space = self.z <= 0. || self.hero == WindDancer;
        let mut attack_pressed = false;
        // Elder's initial wall press is a cast. Only subsequent throws use
        // the live hold state, so releasing cannot queue extra spears.
        if let Some(slot) = [SHIFT, C, Q, E, R, B].into_iter().find(|&i| {
            self.buttons.tap[i]
                && self.hero.supports_slot(i)
                && (i != B || matches!(self.hero, Elder | Saya | Varek | Ghoul | Boran))
        }) {
            self.casts.clear();
            if self.cd[slot] <= tempo::BUFFER_TIME {
                // Preserve the original ground point or facing across recovery.
                let vector = if matches!((self.hero, slot), (Varek, E) | (Boran, C)) {
                    self.goal
                } else if matches!((self.hero, slot), (Varek, R) | (Ghoul, E)) {
                    self.aim
                } else {
                    self.buttons.dash_axis
                };
                let input = (slot, vector);
                if self.hero == Varek && slot == SHIFT {
                    // A second press can arrive during the first 17-frame dash.
                    self.casts.press_for(input, 0.30);
                } else {
                    self.casts.press(input);
                }
            }
        } else if self.buttons.tap[JUMP] {
            self.casts.clear();
            if buffer_space {
                self.casts.press_for((JUMP, O), tempo::JUMP_BUFFER);
            }
        } else if self.buttons.tap[L] || (self.buttons.tap[B] && self.hero.supports_slot(B)) {
            attack_pressed = true;
        }
        if let Some((slot, vector)) = self.casts.tick() {
            // A lash tapped during Pursuit has its own queue. It must not
            // discard the player's buffered second dash.
            if attack_pressed && !(self.hero == Varek && slot == SHIFT) {
                self.casts.clear();
                return;
            }
            if slot == JUMP && !buffer_space {
                self.casts.clear();
                return;
            }
            self.buttons.tap[slot] = true;
            if slot == SHIFT {
                self.dash_direction = vector;
            } else if matches!((self.hero, slot), (Varek, E) | (Boran, C)) {
                self.goal = vector;
            } else if matches!((self.hero, slot), (Varek, R) | (Ghoul, E)) && self.want(slot) {
                self.aim = vector;
            }
        }
    }
    fn start(&mut self, i: usize, seconds: f32, text: &'static str) {
        if i != L {
            self.casts.clear();
        }
        self.cd[i] = seconds;
        self.total[i] = seconds;
        self.uses[i] += 1;
        self.say(text)
    }
    fn meter(&mut self, title: &'static str, value: f32) {
        self.meter = Meter {
            title,
            value: sat(value),
        }
    }
    fn face(&mut self, d: V) {
        if len(d) > 0.01 {
            self.yaw = facing(d)
        }
    }
    fn aimed(&mut self) {
        self.face(self.aim)
    }
    fn steer(&self) -> V {
        if self.mv != O {
            self.mv
        } else if self.dash_direction != O && self.want(SHIFT) {
            self.dash_direction
        } else {
            self.aim
        }
    }
    fn feet(&self) -> Point {
        pt(self.p, self.z)
    }
    fn chest(&self) -> Point {
        pt(self.p, self.z + 47. * self.scale)
    }
    fn set(&mut self, id: &'static str, u: f32) {
        self.pose = Some(Pose { id, u });
    }
    fn current(&self) -> Pose {
        if let Some(p) = self.pose {
            return p;
        }
        if let Some(p) = self.stride_transition() {
            return p;
        }
        let moving = self.mv != O;
        let walk = self.speed < 100.;
        let u = if moving {
            self.cycle
        } else {
            (self.time / 2.5).fract()
        };
        let id = match self.hero {
            Ghoul if self.z > 0. => {
                return Pose {
                    id: "gh-jump",
                    u: sat(self.air_time / 0.78),
                }
            }
            WindDancer => {
                if self.z > 0. {
                    return Pose {
                        id: "wind-jete",
                        u: sat(self.air_time / 0.8),
                    };
                } else if !moving {
                    "wind-idle"
                } else if walk {
                    "wind-walk"
                } else {
                    "wind-run"
                }
            }
            Ghoul if self.z > 0. => return Pose { id: "gh-jump", u: sat(self.air_time / 0.78) },
            Ghoul if moving && walk => "gh-walk",
            Ghoul if moving => "gh-run",
            Ghoul => "gh-idle",
            Boran => "boran-idle",
            Varek => {
                if self.z > 0. {
                    return Pose {
                        id: "varek-jump",
                        u: sat(self.air_time / 0.82),
                    };
                } else if !moving && self.land > 0. {
                    return Pose {
                        id: "varek-land",
                        u: 1. - self.land / 0.25,
                    };
                } else if moving && walk {
                    "varek-walk"
                } else if moving {
                    "varek-run"
                } else {
                    "varek-idle"
                }
            }
            Saya => {
                if self.z > 0. {
                    return Pose {
                        id: "saya-jump",
                        u: sat(self.air_time / 0.85),
                    };
                } else if !moving && self.land > 0. {
                    return Pose {
                        id: "saya-land",
                        u: 1. - self.land / 0.25,
                    };
                } else if moving && walk {
                    "saya-walk"
                } else if moving {
                    "saya-run"
                } else {
                    "saya-idle"
                }
            }
            Elder => {
                if self.z > 0. {
                    return Pose {
                        id: "elder-jump",
                        u: sat(self.air_time / 0.86),
                    };
                } else if moving {
                    "elder-run"
                } else {
                    "elder-idle"
                }
            }
            StarBoy => {
                if self.z > 0. {
                    return Pose {
                        id: "star-jump",
                        u: sat(self.air_time / 0.86),
                    };
                } else if moving {
                    "star-run"
                } else {
                    "star-idle"
                }
            }
            Colossus => {
                if self.z > 0. && self.vz < 0. {
                    "ice-fall"
                } else if self.z > 0. {
                    return Pose {
                        id: if self.jump_used {
                            "ice-twice"
                        } else {
                            "ice-jump"
                        },
                        u: sat(self.air_time / 0.76),
                    };
                } else if self.land > 0. && !moving {
                    return Pose {
                        id: "ice-land",
                        u: 1. - self.land / 0.25,
                    };
                } else if !moving {
                    "ice-idle"
                } else if walk {
                    "ice-walk"
                } else {
                    "ice-run"
                }
            }
            Abaraku => {
                if self.z > 0. {
                    if self.vz > 0. {
                        "shadow-jump"
                    } else {
                        "shadow-glide"
                    }
                } else if !moving {
                    "shadow-idle"
                } else if walk {
                    "shadow-walk"
                } else {
                    "shadow-run"
                }
            }
            _ => {
                if self.z > 0. && self.vz < 0. {
                    "hunt-fall"
                } else if self.z > 0. {
                    return Pose {
                        id: "hunt-jump",
                        u: sat(self.air_time / 0.55),
                    };
                } else if self.land > 0. && !moving {
                    return Pose {
                        id: "hunt-land",
                        u: 1. - self.land / 0.25,
                    };
                } else if !moving {
                    "hunt-idle"
                } else if walk {
                    "hunt-walk"
                } else {
                    "hunt-run"
                }
            }
        };
        Pose { id, u }
    }
    fn model(&self) -> Object {
        let pose = self.current();
        let stride = self.aimed_stride(pose);
        let top = stride
            .as_ref()
            .and_then(|s| s.split.as_ref())
            .map_or(pose.id, |s| s.upper);
        let mut o = self.fx.pose(top, pose.u, self.feet(), self.yaw, self.scale);
        if let Some(pair) = stride {
            o.pos = xy(pair.pivot);
            o.alt = pair.pivot[2];
            o.layer_range[0] = pair.waist;
        }
        o.opacity = self.alpha;
        o.flash = self.hurt * 2.7;
        o.tint = self.tint;
        o
    }
    fn socket(&self, slot: usize) -> Point {
        if self.hero == Boran {
            return pt(self.p, self.z + 53. * self.scale);
        }
        let pose = self.current();
        let stride = self.aimed_stride(pose);
        if let Some(s) = &stride {
            if let Some(pair) = s.split.as_ref().filter(|_| matches!(slot, 2 | 3)) {
                let origin = pt(s.legs.pos, s.legs.alt);
                return self.fx.socket(
                    pair.gait,
                    pair.phase,
                    origin,
                    s.legs.turn,
                    self.scale,
                    slot,
                );
            }
        }
        let pivot = stride.map_or_else(|| self.feet(), |s| s.pivot);
        self.fx
            .socket(pose.id, pose.u, pivot, self.yaw, self.scale, slot)
    }
    fn trail(&mut self, tint: Tint, opacity: f32, life: f32) {
        let o = self.model();
        self.fx.ghost(o, tint, opacity, life)
    }
    fn free(&self, p: V, r: f32) -> bool {
        self.walls.depth(p, r, HEIGHT) < 0.01
    }
    fn reach(&self, from: V, d: V, range: f32, r: f32) -> V {
        Self::reach_in(&self.walls, from, d, range, r)
    }
    fn reach_in(walls: &World, from: V, d: V, range: f32, r: f32) -> V {
        let steps = (range / 6.).ceil() as usize;
        let mut last = from;
        for i in 1..=steps {
            let at = offset(from, d, (i as f32 * 6.).min(range));
            if walls.depth(at, r, HEIGHT) >= 0.01 {
                break;
            }
            last = at;
        }
        last
    }
    fn clear(&self, from: V, to: V) -> bool {
        let d = dist(from, to);
        !self.branch_cover(from, to) && dist(self.reach(from, towards(from, to), d, 1.), to) < 1.
    }
    fn move_by(&mut self, delta: V) {
        self.p = self.walls.move_circle(self.p, delta, RADIUS, HEIGHT).pos;
    }
    fn walk(&mut self, rate: f32, turn: bool) {
        if turn && self.mv != O {
            let delta = (facing(self.mv) - self.yaw + PI).rem_euclid(TAU) - PI;
            self.yaw += delta.clamp(-23. * STEP, 23. * STEP)
        }
        let desired = mul(self.mv, self.speed * rate);
        let accel = if self.z > 0. {
            1050.
        } else if dot(desired, self.vel) < 0. {
            // A deliberate reversal should not require two full starts.
            tempo::BRAKE * 1.75
        } else if len(desired) < len(self.vel) {
            tempo::BRAKE
        } else {
            tempo::GROUND_ACCEL
        };
        self.vel = limited(self.vel, desired, STEP * accel);
        self.move_by(mul(self.vel, STEP))
    }
    fn jump(&mut self, v: f32) {
        self.casts.clear();
        self.vz = v;
        self.z = self.z.max(0.1);
        self.air_time = 0.;
        self.land = 0.;
        self.fx.shock(self.p, 26., self.hero.color(), 0.22)
    }
    fn fall(&mut self, gravity: f32) {
        if self.z <= 0. && self.vz <= 0. {
            return;
        }
        self.air_time += STEP;
        self.z += STEP * (self.vz - 0.5 * gravity * STEP);
        self.vz -= STEP * gravity;
        if self.z <= 0. {
            self.land_now()
        }
    }
    fn finish_vault(&mut self) {
        if self.hero == Varek && self.jump_used {
            self.jump_used = false;
            self.cd[JUMP] = self.value(JUMP);
            self.total[JUMP] = self.value(JUMP);
            if self.special(JUMP) {
                self.blast(self.p, 116., 22., 0.4, self.hero.color());
            }
        }
    }
    fn land_now(&mut self) {
        self.finish_vault();
        self.z = 0.;
        self.vz = 0.;
        self.jump_used = false;
        self.air_time = 0.;
        self.land = 0.25;
        self.fx.shock(self.p, 25., self.hero.color(), 0.2)
    }
    fn resolve(&mut self) {
        if self.z < 30. && !self.crossing {
            for i in 0..self.foes.len() {
                let t = self.foes[i];
                // Lane units resolve once per lane tick.
                if t.lane_unit || t.pass_through {
                    continue;
                }
                let d = dist(self.p, t.p);
                let clearance = if self.hero == Colossus {
                    25. + colossus::ARM_OFFSET
                } else {
                    25. + (self.scale - 1.) * 32.
                };
                if d < clearance && t.z < self.z + HEIGHT[1] && self.clear(self.p, t.p) {
                    self.move_by(mul(
                        if d > 0.01 {
                            towards(t.p, self.p)
                        } else {
                            polar(self.yaw)
                        },
                        clearance - d,
                    ))
                }
            }
        }
        self.p = self.walls.push_out(self.p, RADIUS, HEIGHT)
    }
    fn hero_target(&self, i: usize) -> bool {
        self.foes
            .get(i)
            .is_some_and(|t| t.p != duel::ABSENT && (!self.dueling || t.form.is_some()))
    }
    fn first(&self, a: V, d: V, r: f32, width: f32) -> Option<usize> {
        let b = offset(a, d, r);
        (0..self.foes.len())
            .filter(|&i| {
                if self.foes[i].hidden {
                    return false;
                }
                let p = self.foes[i].p;
                // Width assists lateral aim, never the reach of the far end.
                dist(a, p) <= r + 0.001
                    && near_segment(a, b, p) <= width + 15.
                    && dot(sub(p, a), d) >= 0.
                    && self.clear(a, p)
            })
            .min_by(|&i, &j| dist(a, self.foes[i].p).total_cmp(&dist(a, self.foes[j].p)))
    }
    /// Resolve a projectile in travel order. Cover can be raised between
    /// launch and impact, even on a shot aimed at a locked target.
    fn trace_shot(&self, from: Point, to: Point, radius: f32) -> (Point, Option<usize>, bool) {
        self.trace_toward(from, to, radius, None, None)
    }

    /// The MOBA volley sends one arrow per marked target. Keep the terrain
    /// and shield checks, but don't stack other soldiers' arrows on a hero
    /// when a whole wave is compressed into the same footprint.
    fn trace_toward(
        &self,
        from: Point,
        to: Point,
        radius: f32,
        mark: Option<usize>,
        // Feet at release and the reach of this particular shot.
        limit: Option<(V, f32)>,
    ) -> (Point, Option<usize>, bool) {
        let steps = (dist(xy(from), xy(to)).hypot(from[2] - to[2]) / 2.)
            .ceil()
            .max(1.) as usize;
        let mut last = from;
        for i in 1..=steps {
            let p = mix3(from, to, i as f32 / steps as f32);
            if !self.free(xy(p), radius) {
                return (last, None, true);
            }
            let candidate = match mark {
                Some(id) => {
                    (near_segment(xy(last), xy(p), self.foes[id].p) <= 15. + radius).then_some(id)
                }
                None => self.contact(xy(last), xy(p), radius),
            };
            if let Some(id) = candidate {
                let body = &self.foes[id];
                if limit.is_none_or(|(origin, reach)| dist(origin, body.p) <= reach + 0.001)
                    && p[2] + radius >= body.z
                    && p[2] <= body.body(66.)[2] + radius
                    && self.clear(xy(last), body.p)
                {
                    return (p, Some(id), false);
                }
            }
            last = p;
        }
        (to, None, false)
    }

    fn contact(&self, from: V, to: V, width: f32) -> Option<usize> {
        (0..self.foes.len())
            .filter(|&i| near_segment(from, to, self.foes[i].p) <= 15. + width)
            .min_by(|&i, &j| dist(from, self.foes[i].p).total_cmp(&dist(from, self.foes[j].p)))
    }
    fn hit(&mut self, i: usize, damage: f32, c: Tint) {
        self.strike(i, damage, c, Strike::touch(sub(self.foes[i].p, self.p)));
    }
    fn strike(&mut self, i: usize, damage: f32, c: Tint, strike: Strike) {
        // A second hit can come from the far side of the same branch
        // (e.g. a summon and its owner). Keep independent paths until the
        // duel has tested both against the tick's original target position.
        let separate = self.dealt.damage > 0.
            && self
                .walls
                .colliders
                .last()
                .is_some_and(|c| c.tag == elder::BARK);
        if self.dueling && i == 0 && !separate {
            self.dealt.add(damage, strike);
        } else if self.dueling && (i == 0 || self.foes.len() > 2) && self.foes[i].p != duel::ABSENT
        {
            self.collateral.push((i, damage, strike));
        }
        self.hit_feedback(i, damage, c, strike);
    }
    fn hit_feedback(&mut self, i: usize, damage: f32, c: Tint, strike: Strike) {
        let damage = self.level_bonus.apply(damage);
        let target = &mut self.foes[i];
        // In a duel the defender resolves the hit after evasion, guard
        // and shield absorption. Only practice targets are simulated here.
        if strike.knock_up && !self.dueling && !target.structure && target.lift.is_none() {
            target.vel = O;
            target.lift = Some(impact::Lift::new(target.z));
            target.tag("AIRBORNE", impact::Lift::TIME);
        }
        target.flash = 0.19;
        target.hit_count += 1;
        if target.combo <= 0. {
            target.damage = 0.
        }
        target.combo = 4.;
        target.damage += damage;
        target.latest = damage;
        target.latest_sound = strike.sound;
        target.pop = 0.56;
        self.lens.impact(damage, dist(self.p, target.p) < 100.);
        let p = target.body(38.);
        self.fx.burst(p, 6, c, 97.);
        self.fx.glow(p, c, 0.71)
    }
    fn push_post(&mut self, i: usize, d: V, range: f32) {
        // Practice targets record hits in place. Y enables live displacements.
        if self.spar {
            self.foes[i].vel = mul(d, range * 6.2);
        }
    }
    fn push(&mut self, i: usize, d: V, range: f32) {
        self.push_post(i, d, range);
        self.foes[i].flinch = 0.23;
    }
    fn splash(&mut self, p: V, r: f32, damage: f32, launch: f32, c: Tint, ground_only: bool) {
        for i in 0..self.foes.len() {
            if ground_only && self.foes[i].ground_immune {
                continue;
            }
            let q = self.foes[i].p;
            if dist(p, q) < r + 15. && self.clear(p, q) {
                let d = towards(p, q);
                if launch > 0. {
                    self.strike(i, damage, c, Strike::blow(d, 2, 120., launch).from(p));
                    self.push(i, d, launch * 0.1);
                } else {
                    self.strike(i, damage, c, Strike::touch(d).from(p));
                }
            }
        }
    }
    fn prepare(&mut self, k: &Keys, angle: f32, combat: &combat::Combat) {
        self.time += STEP;
        self.view_angle = angle;
        self.pose = None;
        self.alpha = 1.;
        self.scale = 1.;
        self.tint = WHITE;
        self.immune = false;
        self.armored = false;
        self.channeling = false;
        self.crossing = false;
        self.reduction = 1.;
        self.meter = Meter::default();
        self.mv = dir(screen_to_world(k.mv, angle));
        self.speed = self.hero.ground_speed(k);
        self.target = combat.target;
        let lock = self.target.map(|i| self.foes[i].p);
        let d = lock
            .map(|p| sub(p, self.p))
            .or(combat.aim)
            .unwrap_or(polar(self.yaw));
        self.aim = if len(d) > 0.1 {
            dir(d)
        } else {
            polar(self.yaw)
        };
        let ground = if self.hero == Boran && self.z > 0. && self.buttons.tap[JUMP] {
            combat.skills.ground.or(lock)
        } else {
            lock.or(combat.skills.ground)
        };
        self.goal = ground
            .unwrap_or_else(|| offset(self.p, self.aim, 180.));
        for cd in &mut self.cd {
            dec(cd)
        }
        for t in [&mut self.notice, &mut self.hurt, &mut self.land] {
            dec(t)
        }
        self.fx.tick();
        // Active burns survive a live hero switch.
        for i in 0..self.foes.len() {
            let t = &mut self.foes[i];
            t.tick();
            if self.spar && self.hero.new_kit() && !t.held() {
                let d = mul(t.vel, STEP);
                t.p = self.walls.move_circle(t.p, d, 15., HEIGHT).pos;
                t.vel = mul(t.vel, 1. - 6.2 * STEP);
            }
            if t.p == duel::ABSENT {
                continue;
            }
            if t.burn.pulsed() {
                self.strike(
                    i,
                    // Grave Swarm shares the pulse clock, but its decay is independent of Scorch.
                    if self.hero == Ghoul { master::DECAY_DAMAGE } else { crate::fire::BURN_DAMAGE },
                    self.hero.color(),
                    Strike::touch(O).sounding(HitSound::BurnTick),
                );
            }
        }
    }
    fn incoming(&mut self, grove: &elder::Grove, swallow: &mut saya::Swallow, mut guard: Option<&mut wind::Sphere>) {
        if !self.spar || self.hero == Kumbaba {
            return;
        }
        self.timer -= STEP;
        if self.timer <= 0. {
            let source = self.shooter;
            let t = self.foes[source];
            self.shooter ^= 1;
            self.timer = 1.28 + t.slow * 0.85;
            if !t.held() && t.flinch <= 0. {
                self.hostile.push(Hostile {
                    source,
                    p: t.p,
                    d: towards(t.p, self.p),
                    remaining: 780.,
                });
            }
        }
        let mut n = 0;
        while n < self.hostile.len() {
            let bolt = &mut self.hostile[n];
            bolt.p = offset(bolt.p, bolt.d, 198. * STEP);
            bolt.remaining -= 198. * STEP;
            let p = bolt.p;
            let d = bolt.d;
            let gap = dist(p, self.p);
            let along = dot(sub(p, self.p), d);
            if (0. ..198. * STEP).contains(&along) && gap > 16. && gap < 48. && self.z < 50. {
                self.lens.close_call(false);
            }
            let at = pt(p, 39.);
            let mut end = bolt.remaining < 0. || self.walls.depth(p, 2., HEIGHT) > 0.;
            if !end && gap <= wind::INTERCEPT && self.z < 50. {
                if let Some(sphere) = guard.as_deref_mut().filter(|s| s.active()) {
                    let source = self.hostile.swap_remove(n).source;
                    sphere.send_back(self, source, at, 12.);
                    continue;
                }
            }
            let touching = gap < if self.total_shield() > 0. { 44. } else { 16. } && self.z < 50.;
            if grove.obstacles().any(|b| b.distance(p) < 2.)
                || (touching && grove.covers(p, self.p))
            {
                self.fx.burst(at, 8, [166, 242, 87], 85.);
                end = true;
            } else if let Some(slot) = self.ice_wall.at(p) {
                self.ice_wall.hit(slot, 12.);
                self.fx.burst(at, 16, ICE, 93.);
                end = true;
            } else if touching {
                if self.hero == Saya && swallow.parry(self, offset(self.p, d, -150.)) {
                    self.fx.burst(at, 11, SUN, 140.);
                } else if !self.immune {
                    let amount = 12. * self.reduction;
                    let absorb = self.absorb(amount);
                    self.hp -= amount - absorb;
                    self.lens.hurt(absorb > 0.);
                    self.hurt = if absorb == 0. { 0.18 } else { 0.03 };
                    self.react(amount - absorb, Strike::blow(d, 1, 25., 860.), d);
                    self.fx
                        .burst(at, 12, if absorb > 0. { LILAC } else { PINK }, 84.);
                } else {
                    self.lens.close_call(true);
                }
                end = true;
            }
            if end {
                self.hostile.swap_remove(n);
            } else {
                self.fx
                    .piece("dart", raise(at, -4.), 0.64, facing(d), PINK, 1.);
                self.fx.orb(at, 4., WHITE, 1.);
                n += 1
            }
        }
    }
}

#[derive(Clone)]
pub(super) struct Roster {
    a: Arena,
    boran: Box<BoranKit>,
    ice: colossus::Ice,
    light: star_boy::Light,
    voids: abaraku::Shadow,
    hunter: bekonto::Hunter,
    grove: elder::Grove,
    swallow: saya::Swallow,
    varek: varek::Hunter,
    master: master::Master,
    wind: wind::Dancer,
    pub picking: bool,
    pub hover: Option<V>,
    cursor: Hero,
    queued: Option<Hero>,
    pub(super) wait_click: bool,
}
impl Roster {
    pub fn new(assets: &Assets, world: &World, hero: Hero) -> Result<Self, String> {
        Ok(Self {
            a: Arena::new(assets, world, hero)?,
            // A live swap clones this template without reloading assets.
            boran: Box::new(BoranKit::new(assets)?),
            ice: Default::default(),
            light: Default::default(),
            voids: Default::default(),
            hunter: Default::default(),
            grove: Default::default(),
            swallow: Default::default(),
            varek: Default::default(),
            master: Default::default(),
            wind: Default::default(),
            picking: false,
            cursor: hero,
            hover: None,
            queued: None,
            wait_click: false,
        })
    }
    pub(crate) fn dueling(&self) -> bool {
        self.a.dueling
    }
    pub fn hero(&self) -> Hero {
        self.a.hero
    }
    pub fn height(&self) -> f32 {
        self.a.z
    }
    pub fn follow_motion(&mut self) {
        self.a.lens.step(self.a.hero, self.a.p, self.a.z);
    }
    pub fn glow(&self) -> ([f32; 4], Tint) {
        (self.a.fx.hot, self.a.fx.hue)
    }
    pub fn camera_lift(&self) -> f32 {
        self.a.z * 0.49 + (self.a.scale - 1.) * 45.
    }
    pub fn look_offset(&self) -> V {
        self.a.pan
    }
    pub fn terrain(&self) -> &World {
        &self.a.walls
    }
    pub fn tracking_shot(&self) -> bool {
        (self.hero() == StarBoy && self.light.tracks_aim())
            || (self.hero() == Bekonto && self.a.buttons.guard)
    }
    pub fn positions(&self) -> [V; 2] {
        std::array::from_fn(|i| self.a.foes[i].p)
    }
    /// Move hover and brackets to the projected chest just as the duel
    /// camera does. Keep the actual floor point for physics and aim.
    pub(super) fn target_marks(&self, angle: f32, tilt: f32) -> [V; 2] {
        let mut marks = self.positions();
        for (mark, foe) in marks.iter_mut().zip(&self.a.foes) {
            if foe.z > 0. {
                let offset = screen_to_world([0., -foe.z / tilt.to_radians().tan()], angle);
                *mark = add(*mark, offset);
            }
        }
        marks
    }
    pub fn draw(&self, o: &mut Object, tilt: f32) {
        if self.hero() == Boran {
            *o = self.boran.model(&self.a);
            o.alt *= tilt.to_radians().cos();
            return;
        }
        *o = self.a.model();
        o.alt *= tilt.to_radians().cos();
    }
    fn choose(&mut self, k: &Keys) -> Option<Hero> {
        if k.hero.selector {
            self.picking = !self.picking;
            self.cursor = self.hero();
        }
        let idx = if self.picking && k.hero.number != 0 {
            k.hero.number
        } else {
            k.hero.choose
        };
        let heroes = arena_heroes();
        if let Some(h) = heroes.get(idx.wrapping_sub(1) as usize) {
            return Some(*h);
        }
        if k.hero.change {
            return Some(heroes[(self.hero() as usize + 1) % heroes.len()]);
        }
        if k.hero.reset {
            return Some(self.hero());
        }
        self.queued.take()
    }
    fn step(&mut self, combat: &mut combat::Combat, k: &Keys, angle: f32) {
        let a = &mut self.a;
        combat.fire.tick();
        let before = a.p;
        if a.hero == Boran && self.boran.carried().is_some() {
            combat.target = None;
        }
        a.prepare(k, angle, combat);
        if !a.tumbling() {
            if a.hero == Ghoul {
                if a.buttons.tap[C] {
                    self.master.aim_hunt(a);
                }
                if a.buttons.tap[Q] {
                    self.master.aim_leap(a, combat.skills.ground);
                }
                if a.buttons.tap[E] && a.target.is_none() {
                    if let Some(p) = combat.skills.ground.filter(|&p| dist(p, a.p) > 0.1) {
                        a.aim = towards(a.p, p);
                    }
                }
            }
            a.recovery_input();
        }
        match a.hero {
            WindDancer => self.wind.step(a, combat.skills.ground),
            StarBoy => {
                self.light.step(a);
                if !a.dueling {
                    if let Some(slot) = self.light.held_target() {
                        a.foes[slot].stun = STEP;
                    }
                }
            }
            Abaraku => self.voids.step(a),
            Bekonto => self.hunter.step(a),
            Elder => self.grove.step(a),
            Saya => self.swallow.step(a),
            Varek => self.varek.step(a),
            Ghoul => self.master.step(a),
            Boran => self.boran.step(a),
            Colossus => {
                self.ice.step(a);
                a.armored = self.ice.armored();
                a.channeling = self.ice.channeling();
            }
            _ => unreachable!(),
        }
        if a.hero == Boran && self.boran.carried().is_some() {
            // The hand crosses the torso as Boran winds up. His captive
            // must not push his planted feet out from under him.
            a.crossing = true;
        }
        if !a.tumbling() {
            a.resolve();
        }
        let middle = if a.dueling {
            a.foes[0].p
        } else {
            mix(a.foes[0].p, a.foes[1].p, 0.5)
        };
        let focus = if a.hero == StarBoy && self.light.tracks_aim() {
            a.target.map(|i| a.foes[i].p).unwrap_or(middle)
        } else {
            middle
        };
        let wanted = limited(O, mul(sub(focus, a.p), 0.38 * smooth(a.z / 99.)), 136.);
        a.pan = mix(a.pan, wanted, STEP * 10.);
        let travelled = dist(a.p, before);
        let stride = match a.hero {
            Elder => 156.,
            Ghoul if a.speed < 100. => 66.,
            Ghoul => 108.,
            // The stance foot travels 44 units over 4/15 of the imported
            // running cycle. Ctrl uses a separate, shorter planted step.
            Saya | Varek if a.speed < 100. => 56.,
            Saya | Varek => 164.,
            _ if a.speed < 100. => 55.,
            _ => 98.,
        };
        a.cycle = (a.cycle + a.stride_advance(travelled, stride)).rem_euclid(1.);
        a.blend_stride();
        if a.hero == Varek {
            a.advance_whip(self.varek.cast.as_ref(), self.varek.water.as_ref());
        }
        a.odometer += travelled;
        if a.z > 10. && a.alpha > 0.1 && !a.tumbling() && !self.wind.jete.active() {
            a.fx.ring(a.p, 13. + a.scale * 5., a.hero.color(), 0.77);
            for k in 1..(a.z / 14.) as i32 {
                a.fx.piece(
                    "mote",
                    pt(a.p, k as f32 * 14.),
                    0.75,
                    0.,
                    a.hero.color(),
                    0.79,
                );
            }
        }
        for f in &a.foes {
            if f.hidden || f.structure {
                continue;
            }
            if let Some(lift) = f.lift {
                lift.display(&mut a.fx, f.p, f.z);
            }
            if f.freeze > 0. {
                a.fx.piece("icicle", pt(f.p, 0.), 0.79, a.time, WHITE, 0.76)
            }
            if f.stun > 0. {
                let p = pt(f.p, 73.);
                for i in 0..3 {
                    a.fx.star(
                        pt(
                            offset(f.p, polar(a.time * 6. + i as f32 * TAU / 3.), 13.),
                            p[2],
                        ),
                        5.,
                        SUN,
                        1.,
                    )
                }
            }
        }
        a.incoming(&self.grove, &mut self.swallow, (a.hero == WindDancer).then_some(&mut self.wind.guard));
        a.buttons.clear();
        combat.hits = std::array::from_fn(|i| a.foes[i].hit_count);
    }
    fn animate_dummies(&self, scene: &mut Scene, hero: usize, tilt: f32) {
        for (i, f) in self.a.foes.iter().take(2).enumerate() {
            let o = &mut scene.objects[hero + 1 + POOL + i];
            o.pos = f.p;
            o.alt = f.z * tilt.to_radians().cos();
            o.scale = 1.;
            if self.a.hero.new_kit() {
                o.flash = f.flash * 3.65;
                o.pitch = if self.a.hero == Boran && f.flinch > 0. && f.tag == "FLINCH" {
                    let age = 0.30 - f.flinch;
                    -0.62 * (age * 31.).sin() * (-age * 8.).exp()
                } else {
                    (f.flash * 33.).sin() * f.flash
                };
                o.turn = facing(towards(f.p, self.a.p));
                o.tint = if f.freeze > 0. || f.chill > 0. {
                    [148, 210, 255]
                } else if f.stun > 0. {
                    LILAC
                } else {
                    WHITE
                };
            }
        }
    }
}

impl Field {
    fn recharge(&self, slot: usize) -> (f32, f32) {
        match self.roster.hero() {
            Kumbaba => self.ward.recharge(slot),
            Scorch => self.combat.skills.recharge(slot),
            _ => (self.roster.a.cd[slot], self.roster.a.total[slot]),
        }
    }

    pub(super) fn select(&mut self, scene: &mut Scene, assets: &Assets, hero: Hero, reset: bool) {
        self.remove_cover();
        if reset {
            self.position = HOME;
            self.yaw = 0.24;
        }
        self.position = self.world.push_out(self.position, RADIUS, HEIGHT);
        self.gait = Gait::Idle;
        self.phase = 0.;
        self.pace = 0.;
        scene.objects.truncate(self.hero + 1 + POOL);
        for particle in &mut scene.objects[self.hero + 1..] {
            particle.opacity = 0.
        }
        self.flecks.fill(Fleck::default());
        self.combat = combat::Combat::new(scene, assets).expect("preloaded field");
        self.ward = kumbaba::Ward::new(assets, &self.world).expect("preloaded Kumbaba");
        self.roster = Roster::new(assets, &self.world, hero).expect("preloaded roster");
        self.roster.a.p = self.position;
        self.roster.a.yaw = self.yaw;
        self.accumulator = 0.;
    }
    pub(super) fn route(&mut self, scene: &mut Scene, assets: &Assets, keys: &mut Keys) -> bool {
        if !self.ward.flurry_active() {
            if let Some(hero) = self.roster.choose(keys) {
                let click = self.roster.picking;
                self.select(scene, assets, hero, keys.hero.reset);
                self.roster.wait_click = click && keys.hero.attack_held;
                if click {
                    keys.primary = false;
                }
            }
        }
        if self.roster.picking {
            return true;
        }
        if self.roster.wait_click {
            self.roster.wait_click = keys.hero.attack_held;
            keys.primary = false;
            keys.hero.attack_held = false;
            self.combat.held = false;
        }
        // Suppress a menu click without freezing the newly selected hero.
        // Mouse and J both reach the simulation before the next UI redraw.
        if keys.hero.attack_held || self.input.hero.attack_held {
            self.combat.held = keys.hero.attack_held;
        }
        if keys.hero.camera_preset && self.free_center.is_none() {
            self.camera_motion = self.camera_motion.next();
            self.roster.a.lens.notice = 1.6;
        }
        if keys.hero.practice_cover {
            self.toggle_cover()
        }
        if keys.hero.spar {
            let a = &mut self.roster.a;
            a.spar = !a.spar;
            if !a.spar {
                a.hostile.clear();
                self.roster.wind.guard.clear_returns();
                for (i, t) in a.foes.iter_mut().enumerate() {
                    t.p = TARGETS[i];
                    t.vel = O
                }
            }
        }
        if self.roster.tumbling() || self.roster.knocked_out() {
            self.combat.held = false;
            *keys = Keys::default();
        }
        if self.roster.hero().new_kit() {
            // Snapshot Rampage before target assist and recovery can change the aim.
            let axis = if !keys.hero.dash {
                O
            } else if self.roster.hero() == Boran {
                self.combat
                    .aim
                    .map(dir)
                    .or_else(|| self.combat.skills.ground.map(|p| towards(self.position, p)))
                    .filter(|&v| v != O)
                    .unwrap_or_else(|| polar(self.yaw))
            } else {
                dir(screen_to_world(keys.mv, self.angle))
            };
            self.roster.a.buttons.merge(keys, self.combat.held, axis);
        }
        false
    }
    pub(super) fn extra_step(&mut self, k: &Keys) {
        self.roster.a.p = self.position;
        self.roster.a.yaw = self.yaw;
        self.roster.step(&mut self.combat, k, self.angle);
        self.position = self.roster.a.p;
        self.yaw = self.roster.a.yaw;
        self.distance = self.roster.a.odometer;
        self.gait = if k.mv == O {
            Gait::Idle
        } else if k.sprint {
            Gait::Walk
        } else {
            Gait::Run
        };
        self.seen[self.gait as usize] = true;
    }
    pub(super) fn legacy_step(&mut self, k: &Keys) {
        let a = &mut self.roster.a;
        a.p = self.position;
        a.yaw = self.yaw;
        if !a.tumbling() {
            a.z = if a.hero == Kumbaba {
                self.ward.height
            } else {
                self.combat.skills.height
            };
        }
        a.prepare(k, self.angle, &self.combat);
        for (i, c) in self
            .combat
            .fire
            .contacts
            .iter_mut()
            .take(a.foes.len())
            .enumerate()
        {
            let contact = std::mem::take(c);
            if contact.damage > 0. {
                if contact.ignites && !a.foes[i].structure {
                    a.foes[i].burn.refresh();
                }
                // Scorch and Kumbaba have already merged shots in Fire::contacts.
                if a.campaign {
                    let extra = contact
                        .direct_hits
                        .saturating_sub(u16::from(!contact.strike.sound.periodic()));
                    if extra > 0 {
                        a.relics.extra_hits.push((i, extra));
                    }
                }
                a.strike(i, contact.damage, a.hero.color(), contact.strike);
            }
        }
        for e in self.combat.skills.effects_queue.drain(..) {
            a.fire_upgrade(e);
        }
        if a.hero == Kumbaba {
            a.immune = self.ward.whirling();
            if let Some(at) = self.ward.lift_center.take() {
                a.fx.shock(at, 142., GOLD, 0.3);
                for i in 0..a.foes.len() {
                    let p = a.foes[i].p;
                    if a.enemy(i) && dist(p, at) <= 147. && a.clear(at, p) {
                        let delta = (dist(p, at) - 24.).max(0.);
                        a.foes[i].p = a.reach(p, towards(p, at), delta, 14.);
                        a.foes[i].flinch = 0.22;
                    }
                }
            }
            if let Some((at, radius, damage)) = self.ward.sand_burst.take() {
                a.blast(at, radius, damage, 0., GOLD);
            }
            let hit = std::mem::take(&mut self.ward.received);
            if hit > 0. && !a.immune {
                a.hp -= hit;
                a.hurt = 0.18;
                a.lens.hurt(false);
                let d = self.ward.last_hit;
                a.react(hit, Strike::blow(d, 1, 25., 860.), d);
            }
            for (i, t) in self.ward.stunned.iter().take(a.foes.len()).enumerate() {
                // A stun applied before switching to Kumbaba still ticks in prepare().
                a.foes[i].stun = a.foes[i].stun.max(*t);
            }
        }
        if let Some((at, d)) = self.combat.fire.cover_hit.take() {
            a.breach(at, d, 2., 42.)
        }
        a.incoming(&self.roster.grove, &mut self.roster.swallow, None);
    }
    // The bare court has no static scenery. Project the freshly generated
    // stack instances around the same rounded centre that Susuki renders.
    // Physics, target selection and attack ranges always stay in world units.
    pub(super) fn frame_court(&mut self, scene: &mut Scene) {
        self.court_zoom = 1.;
        self.framing_shift = O;
        let a = &self.roster.a;
        if self.hero != 0 {
            return;
        }
        let zoom = if self.free_center.is_some() {
            play_zoom([self.picture_width, self.picture_height])
        } else {
            // Scripted captures keep their original cinematic framing.
            let rise = self.tilt.to_radians().cos();
            let spare = if self.display_keys {
                if self.picture_height < 295. {
                    81.
                } else {
                    104.
                }
            } else {
                31.
            };
            let room = (self.picture_height - spare).max(145.);
            let span = (a.z + 105. * a.scale) * rise + 14.;
            let framing = (room / span).clamp(0.35, 1.035);
            let base = framing.min(a.lens.zoom(self.camera_motion));
            self.framing_shift = self.edge_pan();
            let (zoom, shift) = self.aerial_frame(base);
            let (zoom, shift) = self.attack_frame(zoom, shift);
            self.framing_shift = add(self.framing_shift, shift);
            zoom
        };
        if (zoom - 1.).abs() < 0.0002 {
            return;
        }
        self.court_zoom = zoom;
        let center = app::whole(self.focus());
        let project = |p: V| mix(center, p, zoom);
        // All visible stack instances were written from simulation state above.
        for o in &mut scene.objects {
            if o.opacity <= 0. {
                continue;
            }
            o.pos = project(o.pos);
            o.scale *= zoom;
            o.alt *= zoom;
        }
        scene.lights.last_mut().unwrap().pos = project(self.position);
    }
    pub(super) fn draw_targets(&self, scene: &mut Scene) {
        self.roster.animate_dummies(scene, self.hero, self.tilt);
        self.draw_carried_dummy(scene);
        self.reveal_fighters(scene, self.angle);
        if self.cover_mask() != 0 {
            let (s, c) = self.angle.sin_cos();
            let tangent = self.tilt.to_radians().tan();
            let panel = self.roster.a.fx.def_for("masonry");
            for o in &mut scene.objects[self.hero + 1 + POOL + 2..] {
                if o.def != panel || o.opacity <= 0. {
                    continue;
                }
                let dp = sub(o.pos, self.position);
                let lateral = dot(dp, [c, -s]).abs();
                let depth = dot(dp, [s, c]);
                let mask = smooth((45. - lateral) / 27.)
                    * smooth((depth + 6.) / 18.)
                    * smooth((80. - self.roster.height() - depth * tangent) / 35.);
                o.opacity = 1. - 0.78 * mask;
            }
        }
    }
}
