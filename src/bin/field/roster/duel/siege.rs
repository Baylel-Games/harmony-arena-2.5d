//! Twin Gates. All gameplay runs on the same 60 Hz input clock as Duel.
//! Units have stable combat slots, including while a projectile is in flight.
//! Both teams plan their move and launch attacks from the same world snapshot.
use super::super::progression::{
    ELDER_XP, GUARD_XP, HERO_XP, MINION_XP, NEARBY_MINION_XP, TOWER_XP,
};
use super::*;
use feed::Actor;

pub(super) mod bot;
mod fountains;
use fountains::*;
mod geography;
use geography::{groves, islands, lane_at, lane_progress, terrain, CORNER, END, HEART, ROWS};
pub(super) use geography::{
    lane_y, shore_distance, BANK, BRIDGE, CAMP_Y, CROSS, FORK, HALF, OLD_GATE, OUTER_CAMP, ROAD,
    SPAWN,
};
mod globes;
mod hud;
mod jungle;
use jungle::{camp_center, camp_side, CampKind, NEUTRAL};
mod lanes;
mod render;

pub(super) const PER_SIDE: usize = 9;
pub(super) const CORE: usize = 6;
const BASTION: usize = CORE + 1;
pub(super) const POST_NAMES: [&str; PER_SIDE] = [
    "N TOWER 1",
    "N TOWER 2",
    "N TOWER 3",
    "S TOWER 1",
    "S TOWER 2",
    "S TOWER 3",
    "CORE",
    "N BASTION",
    "S BASTION",
];
const CAMPS: usize = 8;
const WILD: usize = CAMPS * 2;
const PACK: usize = 4;
const MAX_PACK: usize = PACK + 3;
// Three full marches per lane, plus room for stragglers from earlier fights.
const LINE_UNITS: usize = 2 * (3 * MAX_PACK + 4);
pub(super) const TROOPS: usize = LINE_UNITS + WILD;
// Keep slot zero for the first hero and all map slots independent of team size.
const EXTRA_HERO_SLOT: usize = WELL_SLOT + WELLS;
const _: () = assert!(Battlefield::<MAX_PLAYERS>::SLOTS == MATCH_TARGETS);
pub(super) const WAVE: u32 = 18 * 60;
const FIRST_WAVE: u32 = 48;
// The opening patrol is already between the two outer posts. Its lead
// equals fifteen seconds of walking from base. Later packs leave at the
// normal cadence, so two waves meet around mid every 18 seconds.
const OPENING_LEAD: u32 = 15 * 60;
const BASE_RESPAWN: u32 = 12 * 60;

fn respawn_ticks(match_ticks: u32) -> u32 {
    let minutes = match_ticks / (60 * 60);
    BASE_RESPAWN + minutes * 60
}
const TOWER_HP: [f32; 3] = [550., 605., 660.];
const BASTION_HP: f32 = 490.;
const TURRET_RANGE: f32 = 302.;
const MINION_XP_RADIUS: f32 = 550.;
const CORE_RANGE: f32 = 278.;
const ESCORT: f32 = 355.;
const HEAL_ZONE: f32 = 109.;
const SAFE: u32 = 84;
const MAX_ARCHER_HP: f32 = 46.;
const MAX_SWORD_HP: f32 = 66.;
const MAX_CAPTAIN_HP: f32 = 150.;
const MAX_MEGA_HP: f32 = 230.;
const TROOP_GROWTH_PER_MINUTE: f32 = 0.03;
const ESCORT_GRACE: u8 = 120;
const FADE: u8 = 22;

pub(super) fn sign(team: usize) -> f32 {
    if team == 0 {
        -1.
    } else {
        1.
    }
}
pub(super) fn at(x: f32, y: f32) -> V {
    add(HOME, [x, y])
}
pub(super) fn base(team: usize) -> V {
    at(sign(team) * SPAWN, 0.)
}
fn post_id(team: usize, lane: usize, tier: usize) -> usize {
    team * PER_SIDE + lane * 3 + tier
}
fn core_id(team: usize) -> usize {
    team * PER_SIDE + CORE
}
fn bastion_id(team: usize, lane: usize) -> usize {
    team * PER_SIDE + BASTION + lane
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(super) enum Target {
    Hero(usize),
    Unit(usize),
    Wild(usize),
    Post(usize),
    Fountain(usize),
    // Only lane AI and its missiles use this. Players hit summons through
    // the separate, fixed contact slots in duel::contacts.
    Sapling {
        owner: usize,
        cast: u32,
        index: usize,
    },
}
impl Target {
    pub(super) fn slot(self) -> usize {
        match self {
            Self::Hero(i) if i >= 2 => EXTRA_HERO_SLOT + i / 2 - 1,
            Self::Hero(_) => 0,
            Self::Post(id) => 1 + id % PER_SIDE,
            Self::Unit(id) => 1 + PER_SIDE + id % TROOPS,
            Self::Wild(id) => 1 + PER_SIDE + TROOPS + id,
            Self::Fountain(id) => WELL_SLOT + id % WELLS,
            Self::Sapling { .. } => unreachable!("lane AI target has no map selection slot"),
        }
    }
    fn from_slot(team: usize, slot: usize) -> Self {
        if slot == 0 {
            Self::Hero(team)
        } else if slot >= EXTRA_HERO_SLOT {
            Self::Hero(team + 2 * (1 + slot - EXTRA_HERO_SLOT))
        } else if slot <= PER_SIDE {
            Self::Post(team * PER_SIDE + slot - 1)
        } else if slot >= WELL_SLOT {
            Self::Fountain(team * WELLS + slot - WELL_SLOT)
        } else if slot > PER_SIDE + TROOPS {
            Self::Wild(slot - 1 - PER_SIDE - TROOPS)
        } else {
            Self::Unit(team * TROOPS + slot - 1 - PER_SIDE)
        }
    }
    fn tag(self) -> u32 {
        match self {
            Self::Hero(i) => 1 + i as u32,
            Self::Unit(i) => 11 + i as u32,
            Self::Wild(i) => 0x100 + i as u32,
            Self::Post(i) => 0x200 + i as u32,
            Self::Fountain(i) => 0x300 + i as u32,
            Self::Sapling { owner, cast, index } => {
                // Reserve distinct bits for every owner and every summon in
                // a cast, including the third player on either side.
                const OWNER_BITS: u32 = MAX_PLAYERS.next_power_of_two().ilog2();
                const INDEX_BITS: u32 = elder::SAPLINGS.next_power_of_two().ilog2();
                0x8000_0000
                    | (cast << (OWNER_BITS + INDEX_BITS))
                    | ((index as u32) << OWNER_BITS)
                    | owner as u32
            }
        }
    }
}
#[derive(Copy, Clone)]
pub(super) struct Post {
    pub p: V,
    pub team: usize,
    pub index: usize,
    pub hp: f32,
    pub max: f32,
    pub flash: u8,
    pub hit_at: Option<u32>,
    pub shot: u8,
    pub cooldown: u16,
    pub focus: Option<Target>,
    pub aggro: u16,
    aggressor: Option<usize>,
}
impl Post {
    fn new(id: usize) -> Self {
        let team = id / PER_SIDE;
        let index = id % PER_SIDE;
        let (p, max) = if index == CORE {
            (at(sign(team) * HEART, 0.), 656.)
        } else if index >= BASTION {
            (
                at(sign(team) * (HEART - 150.), sign(index - BASTION) * 236.),
                BASTION_HP,
            )
        } else {
            (
                lane_at(index / 3, sign(team) * ROWS[index % 3], 58.),
                TOWER_HP[index % 3],
            )
        };
        Self {
            team,
            index,
            p,
            hp: max,
            max,
            flash: 0,
            hit_at: None,
            shot: 0,
            cooldown: 0,
            focus: None,
            aggro: 0,
            aggressor: None,
        }
    }
    pub fn under_attack(self, now: u32) -> bool {
        self.alive() && self.hit_at.is_some_and(|t| now.saturating_sub(t) < 144)
    }
    // The seams around the base break at the quarter marks on the HP bar.
    // Quantise only for presentation. Hit points and attacks stay continuous.
    pub fn damage_stage(self) -> u8 {
        if self.hp <= self.max * 0.25 {
            3
        } else if self.hp <= self.max * 0.50 {
            2
        } else if self.hp <= self.max * 0.75 {
            1
        } else {
            0
        }
    }
    pub fn percent(self) -> u32 {
        if self.hp <= 0. {
            0
        } else if self.hp >= self.max {
            100
        } else {
            // Reserve 0% for destroyed structures and 100% for pristine ones.
            (100. * self.hp / self.max).round().clamp(1., 99.) as u32
        }
    }
    pub fn core(self) -> bool {
        self.index == CORE
    }
    fn lane(self) -> Option<usize> {
        match self.index {
            CORE => None,
            BASTION.. => Some(self.index - BASTION),
            n => Some(n / 3),
        }
    }
    fn shot_damage(self, target: Target) -> f32 {
        match (self.core(), target) {
            (true, Target::Hero(_)) => 27.,
            (true, _) => 25.,
            (false, Target::Hero(_)) => 28.75,
            (false, _) => 31.25,
        }
    }
    fn footprint(self) -> f32 {
        if self.core() {
            51.
        } else {
            34.
        }
    }
    pub fn reach(self) -> f32 {
        if self.core() {
            CORE_RANGE
        } else {
            TURRET_RANGE
        }
    }
    pub fn alive(self) -> bool {
        self.hp > 0.
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum UnitKind {
    #[default]
    Warrior,
    Archer,
    Captain,
    Mega,
    Warden,
    Sprout,
    Catapult,
}

impl UnitKind {
    fn name(self) -> &'static str {
        match self {
            Self::Warrior => "SWORD",
            Self::Archer => "ARCHER",
            Self::Captain => "CAPTAIN",
            Self::Mega => "MEGA",
            Self::Warden => "WARDEN",
            Self::Sprout => "SPROUT",
            Self::Catapult => "CATAPULT",
        }
    }
    fn ranged(self) -> bool {
        matches!(self, Self::Archer | Self::Sprout | Self::Catapult)
    }
    fn heavy(self) -> bool {
        matches!(self, Self::Captain | Self::Mega)
    }
    fn swing_ticks(self) -> u8 {
        if self.ranged() {
            21
        } else {
            17
        }
    }
    fn attack_event(self) -> EventKind {
        match self {
            Self::Catapult => EventKind::Boulder,
            Self::Archer | Self::Sprout => EventKind::Arrow,
            _ => EventKind::Sword,
        }
    }
}

#[derive(Copy, Clone, Default)]
pub(super) struct Unit {
    pub team: usize,
    pub lane: usize,
    pub kind: UnitKind,
    growth: f32,
    // Captured jungle allies retain the seat of their recruiter.
    pub owner: Option<usize>,
    pub globe: bool,
    pub hp: f32,
    pub p: V,
    yaw: f32,
    dist: f32,
    station: u8,
    file: usize,
    cooldown: u16,
    swing: u8,
    flash: u8,
    fallen: u8,
    held: u8,
    slow: f32,
    push: V,
}
impl Unit {
    pub fn alive(self) -> bool {
        self.hp > 0.
    }
    // Resolve every source of troop motion against the same snapshot as
    // targeting. A team's own branches are absent from its collision map.
    fn moved<const N: usize>(&self, players: &[Box<Field>; N], delta: V) -> V {
        let advance = |side: usize, radius| {
            players[side]
                .roster
                .a
                .walls
                .move_circle(self.p, delta, radius, HEIGHT)
                .pos
        };
        if self.team != NEUTRAL {
            return advance(self.team, 11.);
        }
        // A neutral has no friendly side. Shared terrain gives the same
        // slide on both maps. At a branch, accept only a slide clear on
        // the other map too, without giving either team priority.
        let [west, east] = [0, 1].map(|side| advance(side, 16.));
        if west == east {
            return west;
        }
        match (
            players[1].roster.a.free(west, 16.),
            players[0].roster.a.free(east, 16.),
        ) {
            (true, false) => west,
            (false, true) => east,
            _ => self.p,
        }
    }
    fn hurt(&mut self, amount: f32) -> f32 {
        let damage = amount.min(self.hp);
        self.hp -= damage;
        self.flash = 7;
        if !self.alive() {
            self.fallen = FADE;
            self.swing = 0;
        }
        damage
    }
    pub(super) fn max(self) -> f32 {
        let neutral = self.team == NEUTRAL;
        let base = match self.kind {
            UnitKind::Warrior => MAX_SWORD_HP,
            UnitKind::Archer => MAX_ARCHER_HP,
            UnitKind::Captain => MAX_CAPTAIN_HP,
            UnitKind::Mega => MAX_MEGA_HP,
            UnitKind::Warden if neutral => 125.,
            UnitKind::Sprout if neutral => 76.,
            UnitKind::Catapult if neutral => 100.,
            UnitKind::Warden => 220.,
            UnitKind::Sprout => 110.,
            UnitKind::Catapult => 135.,
        };
        base * (1. + self.growth)
    }
    // Sample the match clock once per second, including on birth. A wounded
    // unit keeps its health fraction and a dead one cannot be revived by growth.
    fn scale_to(&mut self, time: u32) {
        let bonus = (time / 60) as f32 * TROOP_GROWTH_PER_MINUTE / 60.;
        if self.growth != bonus {
            let fraction = self.hp / self.max();
            self.growth = bonus;
            self.hp = fraction * self.max();
        }
    }
}
#[derive(Copy, Clone, PartialEq, Eq)]
pub(super) enum EventKind {
    Wave,
    Capture(usize),
    Globe,
    Drink,
    Dry,
    Alarm,
    Targeted,
    Sword,
    Arrow,
    Boulder,
    Tower,
    Impact(Hero, HitSound),
    Fracture { core: bool },
    Breach,
    Stone,
    Guard,
    Parry,
    Destroy,
    Shatter,
    Fall,
    Revive,
}
#[derive(Copy, Clone)]
pub(super) struct Event {
    pub frame: u32,
    pub p: V,
    pub kind: EventKind,
    pub team: usize,
    pub amount: f32,
}
#[derive(Clone, Copy)]
struct Missile {
    source: Actor,
    start: Point,
    to: V,
    target: Target,
    team: usize,
    age: u16,
    travel: u16,
    force: f32,
    kind: EventKind,
}

#[cfg(test)]
pub(super) type Siege = Battlefield<2>;

/// Combat slots follow the two teams. Labels keep the original lobby ids,
/// including after the host switches partners.
#[derive(Clone, Copy)]
pub(super) struct TeamView<'a, const N: usize> {
    pub players: [&'a Field; N],
    pub local: usize,
    pub ids: [usize; N],
}

#[derive(Clone)]
pub(super) struct Battlefield<const N: usize> {
    pub time: u32,
    pub wave: u32,
    pub posts: [Post; 2 * PER_SIDE],
    fountains: [Fountain; 2 * WELLS],
    fountain_cd: [u16; N],
    fountain_hot: [u16; N],
    pub units: [Unit; 2 * TROOPS],
    wild: [Unit; WILD],
    camp_timer: [u16; CAMPS],
    alert: [u16; CAMPS],
    focus: [Option<usize>; CAMPS],
    claims: [u32; N],
    globes: Vec<globes::Globe>,
    regen: [u16; N],
    pub progress: [Progress; N],
    pub takedowns: [u32; N],
    // Hero deaths caused by a team's towers or unowned lane minions.
    pub lane_takedowns: [u32; 2],
    pub tower_kills: [u32; N],
    pub deaths: [u16; N],
    pub respawn: [u32; N],
    respawn_total: [u32; N],
    pub safe: [u32; N],
    pub last_damage: [u32; N],
    pub selected: [Option<Target>; N],
    pub events: Vec<Event>,
    // Resolve both combat substeps and travelling shots before publishing the tick.
    pub(super) eliminations: Vec<(Actor, Actor)>,
    shots: Vec<Missile>,
    pub notice: Option<(u32, usize, usize)>,
    pub kills: [u32; N],
    pub last_wave: u32,
    pub backdoor: [u16; N],
    pub pushing: [bool; 2 * PER_SIDE],
    escort: [u8; 2 * PER_SIDE],
    sightings: [bot::Sight; N],
}
impl<const N: usize> Default for Battlefield<N> {
    fn default() -> Self {
        Self {
            time: 0,
            wave: 0,
            posts: std::array::from_fn(Post::new),
            fountains: std::array::from_fn(Fountain::new),
            fountain_cd: [0; N],
            fountain_hot: [0; N],
            units: [Unit::default(); 2 * TROOPS],
            wild: std::array::from_fn(Unit::neutral),
            camp_timer: [0; CAMPS],
            alert: [0; CAMPS],
            focus: [None; CAMPS],
            claims: [0; N],
            globes: Vec::new(),
            regen: [0; N],
            progress: [Progress::default(); N],
            takedowns: [0; N],
            lane_takedowns: [0; 2],
            tower_kills: [0; N],
            deaths: [0; N],
            respawn: [0; N],
            respawn_total: [BASE_RESPAWN; N],
            safe: [0; N],
            last_damage: [0; N],
            selected: [None; N],
            events: Vec::new(),
            eliminations: Vec::new(),
            shots: Vec::new(),
            notice: None,
            kills: [0; N],
            last_wave: 0,
            backdoor: [0; N],
            pushing: [false; 2 * PER_SIDE],
            escort: [0; 2 * PER_SIDE],
            sightings: [bot::Sight::default(); N],
        }
    }
}

impl<const N: usize> Battlefield<N> {
    pub(super) fn credit_hero(&mut self, i: usize) {
        self.takedowns[i] += 1;
        self.progress[i].gain(self.time, HERO_XP);
    }
    fn credit_tower(&mut self, i: usize) {
        self.tower_kills[i] += 1;
        self.progress[i].gain(self.time, TOWER_XP);
    }
    fn xp_positions(&self, players: &[Box<Field>; N]) -> [Option<V>; N] {
        std::array::from_fn(|i| {
            let f = &players[i];
            (!self.down(i) && f.roster.a.hp > 0.).then_some(f.position)
        })
    }

    fn unit_fell(&mut self, id: usize, owner: Option<usize>, positions: &[Option<V>; N]) {
        let u = &self.units[id];
        // Last hits (including recruited guards) pay the full amount only once.
        // Everyone else on the opposing team earns XP independently by distance.
        for i in ((u.team ^ 1)..N).step_by(2) {
            if owner == Some(i) {
                self.kills[i] += 1;
                self.progress[i].gain(self.time, MINION_XP);
            } else if positions[i].is_some_and(|p| dist(p, u.p) <= MINION_XP_RADIUS) {
                self.progress[i].gain(self.time, NEARBY_MINION_XP);
            }
        }
        self.drop_globe(id);
    }

    pub fn next_wave(&self) -> u32 {
        let lead = if self.wave > 0 { OPENING_LEAD } else { 0 };
        (FIRST_WAVE + self.wave * WAVE - lead).saturating_sub(self.time)
    }
    pub fn down(&self, i: usize) -> bool {
        self.respawn[i] > 0
    }
    pub fn vulnerable(&self, i: usize) -> bool {
        let post = self.posts[i];
        if post.core() {
            (0..2).any(|lane| !self.posts[post_id(post.team, lane, 2)].alive())
        } else if post.index >= BASTION {
            // Both base towers can be targeted as soon as either lane opens.
            // They defend the crystal with fire, without adding a fourth lock.
            self.vulnerable(core_id(post.team))
        } else {
            post.index.is_multiple_of(3) || !self.posts[i - 1].alive()
        }
    }
    fn lane_objective(&self, defender: usize, lane: usize) -> usize {
        (0..ROWS.len())
            .map(|tier| post_id(defender, lane, tier))
            .chain(std::iter::once(bastion_id(defender, lane)))
            .find(|&id| self.posts[id].alive())
            .unwrap_or(core_id(defender))
    }
    fn wave_size(&self, team: usize, lane: usize) -> usize {
        PACK + (0..ROWS.len())
            .filter(|&tier| !self.posts[post_id(1 - team, lane, tier)].alive())
            .count()
    }
    fn first_breach(&self, team: usize, index: usize) -> bool {
        index < CORE && index % 3 == 2 && self.posts[post_id(team, 1 - index / 3, 2)].alive()
    }
    pub fn winner(&self) -> Option<u8> {
        let a = !self.posts[core_id(0)].alive();
        let b = !self.posts[core_id(1)].alive();
        match (a, b) {
            (false, false) => None,
            (true, true) => Some(DRAW),
            (true, false) => Some(1),
            (false, true) => Some(0),
        }
    }
    fn event(&mut self, p: V, kind: EventKind, team: usize, amount: f32) {
        self.events.push(Event {
            frame: self.time,
            p,
            kind,
            team,
            amount,
        });
    }
    pub(super) fn body(&self, t: Target) -> Option<V> {
        match t {
            Target::Post(id) => self.posts[id].alive().then_some(self.posts[id].p),
            Target::Fountain(id) => self.fountains[id].alive().then_some(self.fountains[id].p),
            Target::Unit(id) => self.units[id].alive().then_some(self.units[id].p),
            Target::Hero(_) | Target::Sapling { .. } => None,
            Target::Wild(i) => self.wild[i].body(),
        }
    }

    pub(super) const SLOTS: usize = PER_SIDE + TROOPS + WILD + WELLS + N / 2;
    pub(super) fn spawn_point(i: usize) -> V {
        let spread = if N == 6 { 64. } else { 48. };
        let y = if N == 2 || i >= 4 {
            0.
        } else if i < 2 {
            -spread
        } else {
            spread
        };
        add(base(i & 1), [0., y])
    }
    pub fn place(f: &mut Field, i: usize) {
        f.demo = "siege".to_owned();
        f.position = Self::spawn_point(i);
        f.yaw = facing([-sign(i & 1), 0.]);
        f.world = terrain();
        f.ward.sync_terrain(&f.world);
        f.ward.targets.resize(Self::SLOTS, ABSENT);
        f.combat.fire.targets.resize(Self::SLOTS, ABSENT);
        f.combat.target = None;
        let a = &mut f.roster.a;
        a.dueling = true;
        a.arena_duel = false;
        a.p = f.position;
        a.yaw = f.yaw;
        a.walls = terrain();
        a.fault_walls = Some(geography::fault_walls());
        a.foes.resize(Self::SLOTS, Dummy::default());
        for foe in &mut a.foes {
            *foe = Dummy {
                p: ABSENT,
                hidden: true,
                ..Default::default()
            };
        }
    }

    pub(super) fn occupant(
        &self,
        player: usize,
        slot: usize,
        bodies: &[Body; N],
    ) -> (Option<Body>, bool) {
        let target = Target::from_slot(1 - (player & 1), slot);
        match target {
            Target::Hero(id) => (bodies.get(id).copied().filter(|b| b.alive), false),
            _ => (
                self.body(target).map(|p| Body {
                    p,
                    z: 0.,
                    scale: 1.,
                    hidden: false,
                    alive: true,
                    hero: None,
                    pass_through: false,
                }),
                matches!(target, Target::Post(_) | Target::Fountain(_)),
            ),
        }
    }

    /// A point is submitted on the wire, never a peer-supplied actor index.
    /// The small magnet around a footprint is independent of viewport scale.
    pub(super) fn target(&self, player: usize, f: &Field, bodies: &[Body; N]) -> Option<Target> {
        let c = &f.combat;
        let enemy = 1 - (player & 1);
        if let Some(slot) = c.target {
            return Some(Target::from_slot(enemy, slot));
        }
        let aim = c.aim.unwrap_or_else(|| polar(f.yaw));
        let mut best = f32::INFINITY;
        let mut selected = None;
        for slot in 0..Self::SLOTS {
            let target = Target::from_slot(enemy, slot);
            // The bot may explicitly select a building or a minion. Do not
            // turn an aimed shot into a lock on a nearby hero or bystander.
            if f.roster.a.unassisted && matches!(target, Target::Hero(_)) {
                continue;
            }
            let p = match target {
                Target::Hero(j) if bodies[j].alive && !bodies[j].hidden => bodies[j].p,
                _ => match self.body(target) {
                    Some(p) => p,
                    None => continue,
                },
            };
            let delta = sub(p, f.position);
            let span = len(delta);
            let radius = match target {
                Target::Hero(_) => 32.,
                Target::Unit(_) | Target::Sapling { .. } => 33.,
                Target::Wild(_) => 43.,
                Target::Fountain(_) => 42.,
                Target::Post(i) if self.posts[i].core() => 79.,
                Target::Post(_) => 59.,
            };
            let score = if let Some(at) = c.skills.ground {
                let miss = dist(at, p);
                if miss > radius || (f.roster.a.unassisted && miss > 0.18) {
                    continue;
                }
                miss / radius + span * 0.00006
            } else {
                let along = dot(delta, aim);
                if along < span * 0.49 || span > 480. {
                    continue;
                }
                span * 0.002 + 1. - along / span.max(1.)
            };
            if score < best && f.roster.a.clear(f.position, p) {
                best = score;
                selected = Some(target);
            }
        }
        selected
    }

    pub fn afterglow(&mut self) {
        self.time += 1;
        self.events.retain(|e| self.time - e.frame < 60);
    }

    pub fn begin(
        &mut self,
        players: &mut [Box<Field>; N],
        initial: &[Box<Field>; N],
        labels: &mut [ImpactLabel; N],
    ) {
        self.afterglow();
        if self.time.is_multiple_of(60) {
            for u in self
                .units
                .iter_mut()
                .chain(&mut self.wild)
                .filter(|u| u.alive())
            {
                u.scale_to(self.time);
            }
        }
        // One XP every half-second of live play, including time spent dead.
        if self.time.is_multiple_of(30) {
            for p in &mut self.progress {
                p.gain(self.time, 1);
            }
        }
        for (f, progress) in players.iter_mut().zip(self.progress) {
            f.roster.a.set_level_bonus(progress.bonus());
        }
        self.tick_fountains(players);
        for (i, player) in players.iter().enumerate() {
            let visible = !self.down(i)
                && self.safe[i] == 0
                && !player.ward.concealed()
                && !player.ward.phasing()
                && player.roster.a.hp > 0.;
            self.sightings[i].observe(self.time, visible.then_some(player.position));
        }
        for i in 0..N {
            self.backdoor[i] = self.backdoor[i].saturating_sub(1);
            self.safe[i] = self.safe[i].saturating_sub(1);
            if self.down(i) {
                // A death clears projectiles, control effects and pending input.
                // Long cooldowns run in real match time, including on the HUD.
                let last = &mut players[i];
                for cd in last
                    .roster
                    .a
                    .cd
                    .iter_mut()
                    .chain(&mut last.combat.skills.cooldown)
                    .chain(&mut last.ward.cooldown)
                {
                    *cd = (*cd - 1. / 60.).max(0.);
                }
                self.respawn[i] -= 1;
                if !self.down(i) {
                    let mut next = initial[i].clone();
                    next.roster.a.set_level_bonus(self.progress[i].bonus());
                    next.roster.a.cd = last.roster.a.cd;
                    next.roster.a.total = last.roster.a.total;
                    if next.roster.hero() == Boran {
                        next.roster.boran.inherit_recharge(&next.roster.a.cd);
                    }
                    next.ward.cooldown = last.ward.cooldown;
                    next.combat.skills.cooldown = last.combat.skills.cooldown;
                    players[i] = next;
                    self.safe[i] = SAFE;
                    labels[i] = Default::default();
                    self.event(Self::spawn_point(i), EventKind::Revive, i, 0.);
                }
            } else {
                let a = &mut players[i].roster.a;
                if a.hp <= 0. {
                    continue;
                }
                let regen = if dist(a.p, base(i & 1)) <= HEAL_ZONE {
                    a.max_hp() * 0.60
                } else if self.time > self.last_damage[i] + 264 {
                    a.max_hp() * 0.023
                } else {
                    0.
                };
                a.hp = (a.hp + regen / 60.).min(a.max_hp());
            }
        }
        if self.next_wave() == 0 {
            // Vary the carrier between matches using only replayable state.
            // Every peer sees the same choices even after a rollback.
            let seed = players.iter().fold(0u32, |acc, f| {
                let [x, y] = sub(f.position, HOME).map(|p| p.round() as i16 as u16 as u32);
                acc.rotate_left(9) ^ (x | (y << 16)) ^ ((f.roster.hero() as u32) << 6)
            });
            self.spawn(seed);
        }
        for (i, p) in self.posts.iter().enumerate() {
            // A cast begun while escorting the wave can finish just after
            // the last guard falls. The same grace applies to either team.
            let supported = p.alive()
                && self
                    .units
                    .iter()
                    .any(|u| u.alive() && u.team != p.team && dist(p.p, u.p) < ESCORT);
            self.escort[i] = if supported {
                ESCORT_GRACE
            } else {
                self.escort[i].saturating_sub(1)
            };
            self.pushing[i] = self.escort[i] > 0;
        }
    }

    // Consume every real contact. AoE, hitscan, homing, melee and traps
    // use their native volumes and one-hit masks, including at the core.
    pub fn after_strikes(&mut self, players: &mut [Box<Field>; N]) {
        for unit in self.units.iter_mut().chain(&mut self.wild) {
            unit.slow = 0.;
        }
        // All simultaneous hero hits use the same positions before collision resolution.
        let positions = self.xp_positions(players);
        let mut displacement = [O; 2 * TROOPS];
        for (i, f) in players.iter_mut().enumerate() {
            let hero = f.roster.hero();
            let enemy = 1 - (i & 1);
            let bonus = f.roster.a.level_bonus;
            for (slot, damage, strike) in f.roster.a.collateral.drain(..) {
                let damage = bonus.apply(damage);
                let target = Target::from_slot(enemy, slot);
                match target {
                    Target::Unit(id) => {
                        let u = &mut self.units[id];
                        if !u.alive() {
                            continue;
                        }
                        // Close blows break a formation. Projectiles can
                        // poke safely but cannot delete a whole wave from
                        // the maximum cast distance.
                        let near = smooth(sat((236. - dist(f.position, u.p)) / 126.));
                        let factor = match hero {
                            Kumbaba => 1.16 + near * 0.29,
                            Colossus => 1.04 + near * 0.36,
                            StarBoy => 0.97 + near * 0.15,
                            Abaraku | Bekonto => 0.81 + near * 0.23,
                            Saya | Varek | Ghoul | Boran => 0.88 + near * 0.44,
                            Scorch | Elder | WindDancer => 0.88 + near * 0.19,
                        };
                        let power = u.hurt(damage * factor);
                        let p = u.p;
                        if strike.pull {
                            u.draw_in(strike);
                        } else if strike.heavy {
                            u.push = mul(dir(strike.along), 124.);
                            u.held = u.held.max(14);
                        }
                        if !u.alive() {
                            self.unit_fell(id, Some(i), &positions);
                        }
                        self.event(
                            p,
                            EventKind::Impact(hero, strike.sound.with_damage(damage)),
                            i,
                            power,
                        );
                    }
                    Target::Wild(id) => self.strike_wild(id, i, hero, damage, strike),
                    Target::Fountain(id) => self.damage_fountain(id, i, hero, damage, strike.sound),
                    Target::Post(id) => {
                        // Locked posts still show the ordinary guard cue.
                        // They cannot confirm a stake or trigger its flip.
                        if hero == Varek && !self.vulnerable(id) {
                            f.roster.varek.reject_stake(slot);
                        }
                        self.damage_from(id, damage, Actor::Hero(i, hero), strike.sound)
                    }
                    _ => {}
                }
            }
            // Displacement and disabling spells affect troops. Towers keep
            // their physical location regardless of pull or blast direction.
            for j in 0..TROOPS {
                let index = enemy * TROOPS + j;
                let u = &mut self.units[index];
                if !u.alive() {
                    continue;
                }
                let f2 = f.roster.a.foes[1 + PER_SIDE + j];
                if f2.held() {
                    u.held = u.held.max(2);
                }
                u.slow = u.slow.max(f2.slow);
                let delta = sub(f2.p, u.p);
                if len(delta) < 20. && len(delta) > len(displacement[index]) {
                    displacement[index] = delta;
                }
            }
            for (id, u) in self.wild.iter_mut().enumerate() {
                if !u.alive() {
                    continue;
                }
                let foe = f.roster.a.foes[Target::Wild(id).slot()];
                if foe.held() {
                    u.held = u.held.max(2);
                }
                u.slow = u.slow.max(foe.slow);
            }
            // Solid footprints on both teams, with no collision shell that
            // could swallow casts aimed at the crystal or at a tower.
            if !self.down(i) && f.roster.a.z < 37. && !f.roster.a.crossing {
                for p in &self.posts {
                    if !p.alive() {
                        continue;
                    }
                    let radius = p.footprint();
                    let d = dist(f.position, p.p);
                    if d < radius {
                        let axis = if d > 0.01 {
                            towards(p.p, f.position)
                        } else {
                            [sign(i & 1), 0.]
                        };
                        f.position = offset(p.p, axis, radius);
                    }
                }
            }
            f.roster.a.p = f.position;
        }
        for (u, d) in self.units.iter_mut().zip(displacement) {
            if u.alive() && d != O {
                u.p = u.moved(players, d);
            }
        }
    }

    #[cfg(test)]
    fn damage_post(&mut self, id: usize, damage: f32, attacker: Option<(Hero, HitSound)>) {
        let team = 1 - self.posts[id].team;
        let (source, sound) = attacker
            .map_or((Actor::Minion(team), HitSound::Normal), |(hero, sound)| {
                (Actor::Hero(team, hero), sound)
            });
        self.damage_from(id, damage, source, sound);
    }
    fn damage_from(&mut self, id: usize, damage: f32, source: Actor, sound: HitSound) {
        let p = self.posts[id];
        let side = source.owner().unwrap_or(1 - p.team);
        let attacker = match source {
            Actor::Hero(_, hero) => Some((hero, sound)),
            _ => None,
        };
        if !p.alive() {
            return;
        }
        if !self.vulnerable(id) {
            // A piercing skill can touch a locked building far beyond
            // the actual target. Avoid a misleading global prompt while
            // the player is already aiming at an exposed tower or unit.
            let aimed_here = self.selected[side].is_none_or(|t| t == Target::Post(id));
            if attacker.is_some() && aimed_here && self.backdoor[side] == 0 {
                self.event(p.p, EventKind::Guard, side, 0.);
                self.backdoor[side] = 66;
            }
            return;
        }
        if attacker.is_some() && damage > 0. {
            self.backdoor[side] = 0;
        }
        // Lanes can be finished without a wave. Escorting a wave is
        // much faster and keeps a ranged hero from sniping across the map.
        let rate = match attacker {
            None => 1.,
            Some((Kumbaba, _)) if self.pushing[id] => 1.75,
            Some((Saya | Varek | Ghoul | Boran, _)) if self.pushing[id] => 1.40,
            Some((Colossus, _)) if self.pushing[id] => 2.22,
            Some(_) if self.pushing[id] => 1.,
            Some((Kumbaba | Colossus | Saya | Varek | Ghoul | Boran, _)) => {
                if p.core() {
                    1.15
                } else {
                    0.86
                }
            }
            Some(_) => {
                if p.core() {
                    0.72
                } else {
                    0.34
                }
            }
        };
        let hp = (damage * rate).min(p.hp);
        self.posts[id].hp -= hp;
        self.posts[id].flash = 8;
        if hp > 0. {
            self.posts[id].hit_at = Some(self.time);
            let remaining = self.posts[id];
            if remaining.alive() && remaining.damage_stage() > p.damage_stage() {
                // A critical hit can cross multiple thresholds in one blow.
                self.event(p.p, EventKind::Fracture { core: p.core() }, p.team, hp);
            }
            if p.core()
                && self.posts[id].alive()
                && p.hit_at.is_none_or(|t| self.time.saturating_sub(t) > 240)
            {
                self.event(p.p, EventKind::Alarm, p.team, 0.);
            }
        }
        if !self.posts[id].alive() {
            self.eliminations.push((source, Actor::Post(id)));
            if !p.core() {
                if let Some(owner) = source.owner() {
                    self.credit_tower(owner);
                }
            }
            let kind = if p.core() {
                EventKind::Shatter
            } else {
                EventKind::Destroy
            };
            self.event(p.p, kind, p.team, hp);
            self.notice = Some((self.time, p.team, p.index));
            if self.first_breach(p.team, p.index) {
                self.event(self.posts[core_id(p.team)].p, EventKind::Breach, p.team, 0.);
            }
        } else if let Some((hero, sound)) = attacker {
            self.event(
                p.p,
                EventKind::Impact(hero, sound.with_damage(damage)),
                side,
                hp,
            );
        } else {
            self.event(p.p, EventKind::Stone, side, hp);
        }
    }

    #[cfg(test)]
    pub fn hero_hit(&mut self, victim: usize, p: V, aggressor: V) {
        self.attacked(victim, p, victim ^ 1, aggressor);
    }
    pub(super) fn attacked(&mut self, victim: usize, p: V, source: usize, aggressor: V) {
        self.last_damage[victim] = self.time;
        for post in self
            .posts
            .iter_mut()
            .filter(|v| v.alive() && v.team == (victim & 1))
        {
            if dist(post.p, p) < post.reach() + 75. && dist(post.p, aggressor) < post.reach() {
                post.aggro = 118;
                post.aggressor = Some(source);
            }
        }
    }
    pub fn finish(&mut self, players: &mut [Box<Field>; N]) {
        self.advance(players);
        self.collect_globes(players);
        for (i, f) in players.iter_mut().enumerate() {
            // Publish kill XP after the full tick, so a multi-target spell
            // cannot deal different damage based on the order of its hits.
            f.roster.a.set_level_bonus(self.progress[i].bonus());
            if !self.down(i) && f.roster.a.hp <= 0. {
                // A downed caster stops ticking. End Flurry now so the
                // switch lock cannot outlive the cast during respawn.
                if f.ward.flurry_active() {
                    f.ward.interrupt();
                }
                self.deaths[i] = self.deaths[i].saturating_add(1);
                // Snapshot both the countdown and its bar at the moment of death.
                // Crossing a minute while down never extends an existing timer.
                self.respawn_total[i] = respawn_ticks(self.time);
                self.respawn[i] = self.respawn_total[i];
                self.fountain_hot[i] = 0;
                self.selected[i] = None;
                self.event(f.position, EventKind::Fall, i, 0.);
            }
        }
    }

    pub fn digest(&self, add: &mut impl FnMut(u32)) {
        let q = |a: f32| (a * 16.).round() as i32 as u32;
        add(self.time);
        add(self.wave);
        for kills in self.lane_takedowns {
            add(kills);
        }
        for i in 0..N {
            add(self.respawn[i]);
            add(self.respawn_total[i]);
            add(self.deaths[i] as u32);
            add(self.safe[i]);
            add(self.last_damage[i]);
            add(self.kills[i]);
            add(self.takedowns[i]);
            add(self.tower_kills[i]);
            add(self.progress[i].xp);
            add(self.progress[i].learned as u32);
            add(self.regen[i] as u32);
            add(self.fountain_cd[i] as u32);
            add(self.fountain_hot[i] as u32);
            add(self.claims[i]);
        }
        for well in &self.fountains {
            add(q(well.hp));
        }
        for i in 0..CAMPS {
            add(self.camp_timer[i] as u32);
            add(self.alert[i] as u32);
            add(self.focus[i].map_or(0, |j| j as u32 + 1));
        }
        add(self.globes.len() as u32);
        for globe in &self.globes {
            add(globe.born);
            add(globe.team as u32);
            add(q(globe.p[0]));
            add(q(globe.p[1]));
        }
        for (i, p) in self.posts.iter().enumerate() {
            add(self.escort[i] as u32);
            add(q(p.hp));
            add(p.cooldown as u32);
            add(p.aggro as u32);
            if N > 2 {
                add(p.aggressor.map_or(0, |i| i as u32 + 1));
            }
            add(p.focus.map_or(0, Target::tag));
        }
        for u in self.units.iter().chain(&self.wild) {
            add(q(u.hp));
            add(u.fallen as u32);
            if !u.alive() {
                continue;
            }
            add(u.kind as u32);
            add(u.growth.to_bits());
            add(u.team as u32);
            add(u.lane as u32);
            add(u.file as u32);
            add(u.owner.map_or(0, |i| i as u32 + 1));
            add(u.globe as u32);
            add(q(u.p[0]));
            add(q(u.p[1]));
            add(u.station as u32);
            add(u.cooldown as u32);
            add(u.held as u32);
            add(q(u.slow));
            add(q(u.push[0]));
            add(q(u.push[1]));
        }
        for b in &self.shots {
            add(b.target.tag());
            add(b.travel as u32);
            add(b.age as u32);
            add(q(b.force));
            add(b.team as u32);
            add(b.source.owner().map_or(0, |i| i as u32 + 1));
        }
    }
}

#[cfg(test)]
mod tests;
