//! Same actors, movement, casts and hit volumes as training. Each fighter
//! observes the previous position of the other at the start of a 120 Hz
//! step. Commit both strikes afterwards, so trades have no player-one bias.
use super::*;
use crate::net::{lobby::MAX_PLAYERS, Packet, BYTES};
use susuki::{assets::Solid, collide::Collider};

pub(super) const ABSENT: V = [-4096., -4096.];
pub const READY: u16 = 150;
pub const LIMIT: u16 = 75 * 60;
const FINISH: u16 = 136;
const DRAW: u8 = 2;
const TAP_MASK: u16 = 0xff;
const LOCK: u16 = 1 << 12;
const AIM: u16 = 1 << 13;
// A normalised heading uses -32767..=32767. Reserve the unused pair for
// a free ground shot. This command carries a point, never a target id, and
// keeps its meaning when recorded or replayed through the input stream.
const FREE_POINT: [i16; 2] = [i16::MIN; 2];
const VOTE: u16 = 1 << 14;
// The former ninth skill bit is retired. Reject it on the wire.
const RESERVED: u16 = 1 << 15;
// Control commands are edge-triggered and share the tap byte.
// The prediction path strips them on the next tick.
const SWITCH: u16 = VOTE | (1 << 7);
const LEARN: u16 = VOTE | (1 << 6);
const INTERACT: u16 = VOTE | (1 << 5);
// The wider valley exceeds 15 bits on X. Pack a rectangular grid in the same
// 30 bits, keeping quarter-unit precision and a margin for off-map cursors.
const POINT_SCALE: f32 = 4.;
const POINT_LIMIT: [i32; 2] = [22400, 11200];
const POINT_WIDTH: u32 = (2 * POINT_LIMIT[0] + 1) as u32;
const POINT_COUNT: u32 = POINT_WIDTH * (2 * POINT_LIMIT[1] + 1) as u32;
const _: () = assert!(POINT_COUNT <= 1 << 30);

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Command {
    mv: [i8; 2],
    buttons: u16,
    number: u8,
    point: [i16; 2],
    heading: [i16; 2],
}

impl Command {
    // Movement / aim travel in world coordinates. No aspect ratio, camera
    // transform, local pointer, out-of-range floats or untrusted HP on wire.
    pub fn from_keys(k: &Keys, angle: f32, aim: Option<V>, point: Option<V>, lock: bool) -> Self {
        let mv = dir(screen_to_world(k.mv, angle)).map(|d| (d * 127.).round() as i8);
        if (1..=HEROES.len() as u8).contains(&k.hero.choose) {
            return Self {
                buttons: SWITCH | k.hero.choose as u16,
                mv,
                ..Default::default()
            };
        }
        let mut buttons = 0;
        for (i, key) in [
            k.primary,
            k.skills[2],
            k.hero.giant,
            k.skills[0],
            k.skills[1],
            k.secondary,
            k.hero.dash,
            k.hero.jump,
            k.hero.attack_held,
            k.hero.guard_held,
            k.hero.space_held,
            k.sprint,
        ]
        .into_iter()
        .enumerate()
        {
            buttons |= (key as u16) << i;
        }
        if lock {
            buttons |= LOCK
        }
        if aim.is_some() || point.is_some() {
            buttons |= AIM
        }
        if k.hero.interact {
            // Drinking uses the tap byte. Preserve aim and held buttons so
            // even a failed attempt cannot release a charged shot or jump.
            buttons = (buttons & !TAP_MASK) | INTERACT;
        }
        let relative = sub(point.unwrap_or(HOME), HOME);
        let point = std::array::from_fn(|i| {
            let limit = POINT_LIMIT[i] as f32;
            (relative[i] * POINT_SCALE).round().clamp(-limit, limit) as i16
        });
        let heading = dir(aim.unwrap_or(O)).map(|d| (d * 32767.).round() as i16);
        Self {
            mv,
            buttons,
            number: k.hero.number.min(3),
            point,
            heading,
        }
    }
    // During the results screen a vote replaces the action byte with a
    // one-based roster index. Zero keeps the current hero. A vote cannot
    // act as a combat input, even when it arrives on a phase boundary.
    fn vote(hero: Hero) -> Self {
        Self {
            buttons: VOTE | (hero as u16 + 1),
            ..Default::default()
        }
    }
    fn learn(slot: usize) -> Self {
        debug_assert!((B..=JUMP).contains(&slot));
        Self {
            buttons: LEARN | slot as u16,
            ..Default::default()
        }
    }
    fn learn_slot(self) -> Option<usize> {
        let slot = (self.buttons & !LEARN) as usize;
        (self.buttons & LEARN == LEARN && (B..=JUMP).contains(&slot)).then_some(slot)
    }
    fn switch_to(self) -> Option<Hero> {
        (self.buttons & SWITCH == SWITCH)
            .then_some((self.buttons & !SWITCH) as usize)
            .and_then(|n| n.checked_sub(1))
            .and_then(|i| HEROES.get(i).copied())
    }
    pub fn hold(self) -> Self {
        Self {
            buttons: self.buttons & !(TAP_MASK | VOTE),
            number: 0,
            ..self
        }
    }
    pub fn merge(&mut self, new: Self) {
        // Multiple render updates can precede one simulation step. Never
        // OR a mouse click or a second F-key into a pending roster index.
        if new.buttons & VOTE != 0 {
            *self = new;
            return;
        }
        if self.buttons & VOTE != 0 {
            self.mv = new.mv;
            return;
        }
        let edges = self.buttons & TAP_MASK;
        let last = self.number;
        *self = new;
        self.buttons |= edges;
        if self.number == 0 {
            self.number = last
        }
    }
    fn interacts(self) -> bool {
        self.buttons & (VOTE | TAP_MASK) == INTERACT
    }
    fn keys(self) -> Keys {
        let interact = self.interacts();
        if self.buttons & VOTE != 0 && !interact {
            return Keys {
                mv: dir(self.mv.map(|v| v as f32)),
                ..Default::default()
            };
        }
        let buttons = if interact {
            self.buttons & !INTERACT
        } else {
            self.buttons
        };
        let held = |n: u16| buttons & (1u16 << n) != 0;
        Keys {
            mv: dir(self.mv.map(|v| v as f32)),
            primary: held(0),
            secondary: held(5),
            skills: [held(3), held(4), held(1)],
            sprint: held(11),
            hero: app::HeroKeys {
                interact,
                giant: held(2),
                dash: held(6),
                jump: held(7),
                attack_held: held(8),
                guard_held: held(9),
                space_held: held(10),
                number: self.number,
                ..Default::default()
            },
        }
    }
    fn free_point(keys: &Keys, point: V) -> Self {
        let mut cmd = Self::from_keys(keys, 0., None, Some(point), false);
        cmd.heading = FREE_POINT;
        cmd
    }
    fn unassisted(self) -> bool {
        self.buttons & (LOCK | AIM) == AIM && self.heading == FREE_POINT
    }
    fn aim_from(self, from: V) -> Option<V> {
        let heading = if self.unassisted() {
            towards(from, add(HOME, self.point.map(|d| d as f32 / POINT_SCALE)))
        } else {
            dir(self.heading.map(|v| v as f32))
        };
        (self.buttons & AIM != 0 && heading != O).then_some(heading)
    }
    fn apply(self, f: &mut Field, lock: Option<usize>, muted: bool) {
        let c = &mut f.combat;
        c.target = lock;
        f.roster.a.unassisted = self.unassisted();
        c.aim = self.aim_from(f.position);
        c.skills.ground = (self.buttons & AIM != 0)
            .then(|| add(HOME, self.point.map(|d| d as f32 / POINT_SCALE)));
        c.held = !muted && self.buttons & (1 << 8) != 0;
    }
    pub fn encode(self, frame: u32, verified: u32, digest: u32) -> Packet {
        let mut bytes = [0; BYTES];
        bytes[..4].copy_from_slice(&frame.to_le_bytes());
        bytes[4..8].copy_from_slice(&verified.to_le_bytes());
        bytes[8..12].copy_from_slice(&digest.to_le_bytes());
        bytes[12..14].copy_from_slice(&self.buttons.to_le_bytes());
        bytes[14] = self.mv[0] as u8;
        bytes[15] = self.mv[1] as u8;
        // The high two bits carry the hunter's ammo choice.
        let x = (i32::from(self.point[0]) + POINT_LIMIT[0]) as u32;
        let y = (i32::from(self.point[1]) + POINT_LIMIT[1]) as u32;
        let packed = (x + POINT_WIDTH * y) | (u32::from(self.number) << 30);
        bytes[16..20].copy_from_slice(&packed.to_le_bytes());
        bytes[20..22].copy_from_slice(&self.heading[0].to_le_bytes());
        bytes[22..24].copy_from_slice(&self.heading[1].to_le_bytes());
        bytes
    }
    pub fn decode(data: Packet, frame: u32) -> Result<(Self, u32, u32), &'static str> {
        let read = |i: usize| u32::from_le_bytes(data[i..i + 4].try_into().unwrap());
        if read(0) != frame || read(4) > frame {
            return Err("FRAME ORDER ERROR");
        }
        let mut c = Self {
            buttons: u16::from_le_bytes([data[12], data[13]]),
            mv: [data[14] as i8, data[15] as i8],
            ..Default::default()
        };
        if c.buttons & VOTE != 0
            && (c.buttons & !VOTE) > HEROES.len() as u16
            && c.switch_to().is_none()
            && c.learn_slot().is_none()
            && !c.interacts()
        {
            return Err("BAD REMATCH CHOICE");
        }
        if c.buttons & RESERVED != 0 || c.mv.contains(&i8::MIN) {
            return Err("BAD CONTROL");
        }
        let packed = read(16);
        let index = packed & ((1 << 30) - 1);
        if index >= POINT_COUNT {
            return Err("BAD AIM");
        }
        c.number = (packed >> 30) as u8;
        c.point = [
            ((index % POINT_WIDTH) as i32 - POINT_LIMIT[0]) as i16,
            ((index / POINT_WIDTH) as i32 - POINT_LIMIT[1]) as i16,
        ];
        c.heading = [
            i16::from_le_bytes([data[20], data[21]]),
            i16::from_le_bytes([data[22], data[23]]),
        ];
        Ok((c, read(4), read(8)))
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    Ready(u16),
    Live(u16),
    Finish(u16, u8),
    Won(u8),
}

#[derive(Default, Clone, Copy)]
struct ImpactLabel {
    at: u32,
    hp: f32,
    absorbed: f32,
    hint: &'static str,
    sound: HitSound,
    source: Option<usize>,
}
impl ImpactLabel {
    fn strike(&mut self, frame: u32, health: f32, shield: f32, sound: HitSound) {
        // Sum a volley that hits across neighbouring fixed steps.
        if self.at + 9 < frame || !self.hint.is_empty() {
            *self = Default::default();
        }
        // The HUD sums volleys. Audio belongs to the individual strike.
        // A periodic tick on the second substep cannot hide a direct hit.
        if self.at != frame || !sound.periodic() {
            self.sound = sound.with_damage(health);
        }
        self.at = frame;
        self.hp += health;
        self.absorbed += shield;
    }
    fn block(&mut self, frame: u32, hint: &'static str) {
        *self = Self {
            at: frame,
            hint,
            ..Default::default()
        };
    }
}
// Duels and group matches share one
// deterministic simulation, including respawns, hero switching and replay.
pub type Duel = Contest<2>;
pub type Boards = Stages<2>;
pub struct Stages<const N: usize> {
    pub boards: [Scene; N],
}
#[derive(Clone)]
pub struct Contest<const N: usize> {
    pub players: [Box<Field>; N],
    initial: Arc<[Box<Field>; N]>,
    pub phase: Phase,
    pub score: [u8; N],
    // Arena round wins can come from timeouts. Keep actual eliminations
    // across rounds, in the same rollback checkpoint as the fighters.
    arena_kd: [(u32, u32); N],
    pub votes: [bool; N],
    next_heroes: [Hero; N],
    switches: [switch::PlayerSwitch; N],
    labels: [ImpactLabel; N],
    feed: feed::KillFeed,
    pub frame: u32,
    pub round: u16,
    siege: Option<Box<siege::Battlefield<N>>>,
}
impl<const N: usize> Contest<N> {
    pub fn new(assets: &Assets, heroes: [Hero; N]) -> Result<(Self, Stages<N>), String> {
        assert!(matches!(N, 2..=4 | 6));
        let args = app::parse_with(DIRS, std::iter::empty(), HELP)?;
        let build = |i: usize| -> Result<_, String> {
            let (mut scene, mut f) = setup(assets, &args)?;
            f.world = World::new(f.roster.a.walls.colliders.clone());
            f.select(&mut scene, assets, heroes[i], false);
            f.roster.a.dueling = true;
            f.roster.a.arena_duel = N == 2;
            f.rng = Rng(32971 + i as u64);
            let start = arena_spawn::<N>(i);
            f.roster.a.p = start;
            f.position = start;
            f.yaw = facing(towards(start, HOME));
            f.roster.a.yaw = f.yaw;
            // FFA target slots are XOR offsets, independent of deaths. A
            // trio still uses offsets 1, 2 and 3, with one absent per caster.
            let slots = if N == 2 { 2 } else { 3 };
            f.ward.targets.resize(slots, ABSENT);
            f.combat.fire.targets.resize(slots, ABSENT);
            f.roster.a.foes.resize(slots, Dummy::default());
            for (slot, foe) in f.roster.a.foes.iter_mut().enumerate() {
                let id = i ^ (slot + 1);
                foe.p = if id < N { arena_spawn::<N>(id) } else { ABSENT };
                foe.hidden = id >= N;
            }
            f.angle = 0.;
            f.tilt = TILT;
            f.scripted = false;
            f.demo = "duel".to_owned();
            f.display_keys = true;
            f.combat.target = f.roster.a.foes.iter().position(|foe| !foe.hidden);
            Ok((Box::new(f), scene))
        };
        let built: Vec<_> = (0..N).map(build).collect::<Result<_, _>>()?;
        let (players, stages): (Vec<_>, Vec<_>) = built.into_iter().unzip();
        let players: [_; N] = players.try_into().ok().unwrap();
        let boards = stages.try_into().ok().unwrap();
        let initial = Arc::new(players.clone());
        Ok((
            Self {
                players,
                initial,
                phase: Phase::Ready(READY),
                score: [0; N],
                arena_kd: [(0, 0); N],
                votes: [false; N],
                next_heroes: heroes,
                switches: std::array::from_fn(|_| Default::default()),
                frame: 0,
                round: 1,
                siege: None,
                labels: [ImpactLabel::default(); N],
                feed: Default::default(),
            },
            Stages { boards },
        ))
    }
    fn player_kd(&self, seat: usize) -> (u32, u32) {
        match &self.siege {
            Some(map) => (map.takedowns[seat], u32::from(map.deaths[seat])),
            None => self.arena_kd[seat],
        }
    }

    fn team_kd(&self, side: usize) -> (u32, u32) {
        let Some(map) = &self.siege else {
            // In a free-for-all each seat is its own side.
            return self.player_kd(side);
        };
        (map.team_kills(side), map.team_deaths(side))
    }

    fn set_siege(&mut self) {
        self.siege = Some(Box::default());
        for (i, p) in Arc::make_mut(&mut self.initial).iter_mut().enumerate() {
            siege::Battlefield::<N>::place(p, i);
        }
        self.players = (*self.initial).clone();
    }

    pub fn stage(&mut self, positions: [V; N]) {
        for (i, f) in self.players.iter_mut().enumerate() {
            f.position = positions[i];
            f.roster.a.p = f.position;
            let look = if N == 3 {
                mul(positions.iter().copied().fold(O, add), 1. / 3.)
            } else {
                positions[i ^ 1]
            };
            f.yaw = facing(towards(positions[i], look));
            f.roster.a.yaw = f.yaw;
            for (j, &p) in positions.iter().enumerate() {
                if let Some(slot) = enemy_slot(i, j, self.siege.is_some()) {
                    f.roster.a.foes[slot].p = p;
                }
            }
        }
    }
    fn reset_round(&mut self) {
        self.players = (*self.initial).clone();
        self.round += 1;
        self.switches = std::array::from_fn(|_| Default::default());
        self.labels = [ImpactLabel::default(); N];
        self.feed = Default::default();
        self.phase = Phase::Ready(READY);
        self.votes = [false; N];
        if self.siege.is_some() {
            self.set_siege();
        } else {
            let rotate = self.round.saturating_sub(1) as usize % N;
            self.stage(std::array::from_fn(|i| arena_spawn::<N>((i + rotate) % N)));
        }
    }
    pub fn step(&mut self, boards: &mut Stages<N>, assets: &Assets, cmd: [Command; N]) {
        self.frame += 1;
        let choices = &HEROES;
        if let Phase::Won(_) = self.phase {
            for (i, c) in cmd.iter().enumerate() {
                if !self.votes[i] && c.buttons & (SWITCH | LEARN | INTERACT) == VOTE {
                    let n = (c.buttons & TAP_MASK) as usize;
                    if let Some(&hero) = n.checked_sub(1).and_then(|j| choices.get(j)) {
                        // Race for the same pick? In seat order, keep the
                        // later voter's previous hero without losing the vote.
                        if !self.teammate_has(i, hero) {
                            self.next_heroes[i] = hero;
                        }
                    }
                    self.votes[i] = true;
                }
            }
            if self.votes.iter().all(|v| *v) {
                for i in 0..N {
                    self.choose_starter(i, self.next_heroes[i]);
                }
                self.score = [0; N];
                self.arena_kd = [(0, 0); N];
                // Siege has one round per match. A fresh epoch also rewinds
                // the presentation cursors after a rematch over the same link.
                if self.siege.is_none() {
                    self.round = 0;
                }
                self.reset_round()
            }
            return;
        }
        if let Phase::Finish(t, w) = self.phase {
            if let Some(map) = self.siege.as_mut() {
                // The core bursts even though the last authoritative combat
                // frame is final. No posthumous minion attacks or cooldowns.
                map.afterglow();
                self.phase = if t <= 1 {
                    Phase::Won(w)
                } else {
                    Phase::Finish(t - 1, w)
                };
                return;
            }
        }
        let live = matches!(self.phase, Phase::Live(_));
        // Sample before processing switches so simultaneous inputs are
        // independent of seat order. A captured player cannot swap kits.
        let captured: [bool; N] = std::array::from_fn(|i| self.captured(i));
        if live || matches!(self.phase, Phase::Ready(_)) {
            for (i, c) in cmd.iter().enumerate() {
                if let (Some(map), Some(slot)) = (&mut self.siege, c.learn_slot()) {
                    if !captured[i] {
                        map.progress[i].learn_for(self.players[i].roster.hero(), slot);
                    }
                }
                if let Some(hero) = c
                    .switch_to()
                    .filter(|h| !captured[i] && choices.contains(h))
                {
                    self.switch_hero(i, hero);
                }
            }
        }
        let input: [Command; N] = std::array::from_fn(|i| {
            if live && !captured[i] {
                cmd[i]
            } else {
                Command::default()
            }
        });
        if let Some(map) = self.siege.as_mut().filter(|_| live) {
            map.begin(&mut self.players, &self.initial, &mut self.labels);
        }
        let bodies = self.snapshot();
        let statuses: [Dummy; N] = std::array::from_fn(|i| self.control(i));
        for (i, f) in self.players.iter_mut().enumerate() {
            f.angle = 0.;
            f.tilt = TILT;
            let cc = statuses[i];
            // Clearing inputs on a stun must not look like a Space release.
            if cc.held() && f.roster.a.channeling {
                f.interrupt_launch();
            }
            let stunned = f.roster.a.hp <= 0.
                || cc.stun > 0.
                || cc.freeze > 0.
                || f.roster.tumbling()
                || self.siege.as_ref().is_some_and(|s| s.down(i));
            let mut keys = if stunned {
                Keys::default()
            } else {
                input[i].keys()
            };
            if cc.net > 0. {
                keys.mv = O;
                keys.hero.dash = false;
                keys.hero.jump = false;
                if f.roster.hero() == Ghoul {
                    keys.skills[0] = false;
                    f.roster.master.cancel_leap();
                }
                if f.roster.hero() == Boran {
                    keys.hero.giant = false;
                }
                if f.roster.hero() == Colossus {
                    keys.secondary = false;
                }
            }
            let lock = input[i].lock(i, f.position, &bodies, self.siege.is_some());
            input[i].apply(f, lock, stunned);
            if let Some(map) = self.siege.as_mut() {
                if keys.hero.interact && !cc.held() {
                    map.drink(i, f);
                }
                // Filter here, before any hero buffers, on every peer. A client
                // cannot activate an unlearned ability by sending raw keys.
                map.progress[i].restrict(&mut keys, &mut f.roster.a);
                // Movement and camera controls can leave spawn safely.
                // Any deliberate attack immediately drops respawn protection.
                if map.safe[i] > 0
                    && (keys.primary
                        || keys.secondary
                        || keys.skills.iter().any(|&pressed| pressed)
                        || keys.hero.giant
                        || keys.hero.attack_held
                        || keys.hero.guard_held
                        || (keys.hero.dash && f.roster.hero() == Boran))
                {
                    map.safe[i] = 0;
                }
                map.selected[i] = if stunned {
                    None
                } else {
                    map.target(i, f, &bodies)
                };
                f.combat.target = map.selected[i].map(|t| t.slot());
            }
            f.begin_action(&mut boards.boards[i], assets, &keys);
        }
        for _ in 0..2 {
            self.substep(boards, live);
        }
        if let Some(map) = self.siege.as_mut() {
            self.phase = match self.phase {
                Phase::Live(_) => {
                    map.finish(&mut self.players);
                    for (killer, victim) in map.eliminations.drain(..) {
                        self.feed.record(self.frame, killer, victim);
                    }
                    if let Some(w) = map.winner() {
                        Phase::Finish(FINISH, w)
                    } else {
                        Phase::Live(LIMIT)
                    }
                }
                Phase::Ready(1) => Phase::Live(LIMIT),
                Phase::Ready(t) => Phase::Ready(t - 1),
                Phase::Finish(..) | Phase::Won(_) => unreachable!(),
            };
            return;
        }
        self.phase = match self.phase {
            Phase::Ready(1) => Phase::Live(LIMIT),
            Phase::Ready(n) => Phase::Ready(n - 1),
            Phase::Live(n) => {
                let hp = self
                    .players
                    .each_ref()
                    .map(|p| p.roster.a.hp / p.roster.hero().hp());
                if hp.iter().filter(|&&v| v > 0.).count() <= 1 || n <= 1 {
                    let top = hp.iter().copied().fold(0., f32::max);
                    let mut leaders = hp
                        .iter()
                        .enumerate()
                        .filter(|(_, hp)| (top - **hp).abs() < 0.0001);
                    let first = leaders.next().map_or(N, |(i, _)| i);
                    // The draw marker is outside the active roster, so the
                    // third player can win an FFA even though DRAW is 2 in a duel.
                    let winner = if leaders.next().is_some() {
                        N as u8
                    } else {
                        first as u8
                    };
                    if (winner as usize) < N {
                        self.score[winner as usize] += 1;
                    }
                    Phase::Finish(FINISH, winner)
                } else {
                    Phase::Live(n - 1)
                }
            }
            Phase::Finish(1, winner) => {
                if (winner as usize) < N && self.score[winner as usize] >= 2 {
                    Phase::Won(winner)
                } else {
                    self.reset_round();
                    self.phase
                }
            }
            Phase::Finish(n, winner) => Phase::Finish(n - 1, winner),
            Phase::Won(_) => unreachable!(),
        };
    }
    // A compact divergence detector for confirmed simulation frames.
    // Quantisation ignores tiny visual differences between CPUs.
    pub fn signature(&self) -> u32 {
        let mut h = self.frame;
        let mut add = |v: u32| h = h.rotate_left(7).wrapping_add(v).wrapping_mul(16777619);
        for (f, swaps) in self.players.iter().zip(&self.switches) {
            swaps.digest(&mut add);
            let a = &f.roster.a;
            add(a.hero as u32);
            let holds = f.combo_holds();
            for shift in [0, 32, 64, 96] {
                add((holds >> shift) as u32);
            }
            for v in [
                a.p[0],
                a.p[1],
                a.z,
                a.hp,
                a.shield,
                a.foes[0].stun,
                a.foes[0].net,
                a.foes[0].freeze,
                a.foes[0].slow,
                a.yaw,
                a.vz,
                a.scale,
                a.vel[0],
                a.vel[1],
            ]
            .into_iter()
            .chain(a.cd.iter().copied())
            {
                add((v * 16.).round() as i32 as u32)
            }
            a.response.digest(&mut add);
            if a.hero == WindDancer {
                add(a.tempest_brace as u32);
                add(f.roster.wind.footwork.recharge as u32);
            }
            if a.hero == Colossus {
                f.roster.ice.digest(a, &mut add);
            }
            if a.hero == Saya {
                add(a.crossing as u32);
                f.roster.swallow.digest(&mut add);
            }
            if a.hero == Varek {
                add(a.jump_used as u32);
                f.roster.varek.digest(&mut add);
            } else if a.hero == Ghoul {
                f.roster.master.digest(&mut add);
            }
            if a.hero == Elder {
                f.roster.grove.digest(&mut add);
                for t in &a.foes {
                    t.parasite.digest(&mut add);
                }
            }
            // The attacker can switch heroes within the repeat window.
            for (slot, foe) in a.foes.iter().enumerate() {
                let burn = foe.burn.signature();
                if burn != 0 {
                    add((slot as u32) << 16 | burn);
                }
                let dives = foe.dives.signature();
                if dives != 0 {
                    add((slot as u32) << 16 | dives);
                }
            }
            add(f.combat.hits[0]);
            add(a.foes[0].hidden as u32);
            if a.hero == Scorch {
                if let Some((_, phase, grounded)) = f.combat.ground_step() {
                    add((phase * 1024.).round() as u32);
                    add(grounded as u32);
                }
            }
            for &cd in f.ward.cooldown.iter().chain(&f.combat.skills.cooldown) {
                add((cd * 16.).round() as u32);
            }
            for n in f.action_counts() {
                add(n)
            }
        }
        if let Some(map) = &self.siege {
            map.digest(&mut add);
        } else {
            for (kills, deaths) in self.arena_kd {
                add(kills);
                add(deaths);
            }
        }
        if N == 2 {
            add(self.score[0] as u32 * 4 + self.score[1] as u32);
            add(self.round as u32);
            add(self.votes[0] as u32 * 2 + self.votes[1] as u32);
            add(self.next_heroes[0] as u32 * HEROES.len() as u32 + self.next_heroes[1] as u32);
        } else {
            add(self.round as u32);
            for (i, f) in self.players.iter().enumerate() {
                add(self.score[i] as u32);
                add(self.votes[i] as u32);
                add(self.next_heroes[i] as u32);
                for j in 0..N {
                    if let Some(slot) = enemy_slot(i, j, self.siege.is_some()) {
                        let t = f.roster.a.foes[slot];
                        for v in [t.stun, t.net, t.freeze, t.slow, t.chill] {
                            add((v * 16.).round() as u32)
                        }
                        add(t.hit_count);
                    }
                }
            }
        }
        add(match self.phase {
            Phase::Ready(t) => t as u32,
            Phase::Live(t) => 0x10000 + t as u32,
            Phase::Finish(t, w) => 0x20000 + t as u32 + 256 * w as u32,
            Phase::Won(w) => 0x30000 + w as u32,
        });
        h
    }
}

mod camera;
mod contacts;
mod feed;
use contacts::{arena_spawn, enemy_slot, Body};
mod interface;
mod reel;
mod session;
mod settings;
mod sfx;
mod siege;
mod snare;
mod switch;
mod sync;
pub(crate) use session::Game;
#[cfg(test)]
mod air_wave_tests;
#[cfg(test)]
mod four_tests;
#[cfg(test)]
mod grab_tests;
#[cfg(test)]
mod primal_grab_tests;
#[cfg(test)]
mod rampage_tests;
#[cfg(test)]
mod brace_tests;
#[cfg(test)]
mod grove_tests;
#[cfg(test)]
mod kit_tests;
#[cfg(test)]
mod master_tests;
#[cfg(test)]
mod reach_tests;
#[cfg(test)]
mod saya_tests;
#[cfg(test)]
mod jete_tests;
#[cfg(test)]
mod sphere_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod winter_tests;

#[cfg(test)]
mod queue_tests;
#[cfg(test)]
mod score_tests;
