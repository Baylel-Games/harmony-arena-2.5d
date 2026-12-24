//! Same actors, movement, casts and hit volumes as training. Each fighter
//! observes the previous position of the other at the start of a 120 Hz
//! step. Commit both strikes afterwards, so trades have no player-one bias.
use super::*;
use crate::net::{Packet, BYTES};
use susuki::{assets::Solid, collide::Collider};

const ABSENT: V = [-4096., -4096.];
pub const READY: u16 = 150;
pub const LIMIT: u16 = 75 * 60;
const FINISH: u16 = 136;
const DRAW: u8 = 2;
const TAP_MASK: u16 = 0xff;
const LOCK: u16 = 1 << 12;
const AIM: u16 = 1 << 13;
const VOTE: u16 = 1 << 14;
const HARMONY: u16 = 1 << 15;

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
        if k.hero.harmony {
            buttons |= HARMONY
        }
        let mv = dir(screen_to_world(k.mv, angle)).map(|d| (d * 127.).round() as i8);
        let point = sub(point.unwrap_or(HOME), HOME)
            .map(|d| (d * 8.).round().clamp(-16000., 16000.) as i16);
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
    pub fn hold(self) -> Self {
        Self {
            buttons: self.buttons & !(TAP_MASK | VOTE | HARMONY),
            number: 0,
            ..self
        }
    }
    pub fn merge(&mut self, new: Self) {
        let edges = self.buttons & (TAP_MASK | VOTE | HARMONY);
        let last = self.number;
        *self = new;
        self.buttons |= edges;
        if self.number == 0 {
            self.number = last
        }
    }
    fn keys(self) -> Keys {
        if self.buttons & VOTE != 0 {
            return Keys::default();
        }
        let held = |n: u16| self.buttons & (1u16 << n) != 0;
        Keys {
            mv: dir(self.mv.map(|v| v as f32)),
            primary: held(0),
            secondary: held(5),
            skills: [held(3), held(4), held(1)],
            sprint: held(11),
            hero: app::HeroKeys {
                giant: held(2),
                harmony: held(15),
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
    fn apply(self, f: &mut Field, other: &Field, muted: bool) {
        let c = &mut f.combat;
        c.target = (self.buttons & LOCK != 0 && !other.ward.concealed() && !other.ward.phasing())
            .then_some(0);
        let heading = dir(self.heading.map(|v| v as f32));
        c.aim = (self.buttons & AIM != 0 && heading != O).then_some(heading);
        c.skills.ground =
            (self.buttons & AIM != 0).then(|| add(HOME, self.point.map(|d| d as f32 / 8.)));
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
        // Ground coordinates use 15 bits each. Use their remaining bits for
        // the hunter's ammo choice and keep both direction components intact.
        for i in 0..2 {
            let at = 16 + i * 4;
            let pos = (self.point[i] + 16000) as u16 | (((self.number >> i) & 1) as u16) << 15;
            bytes[at..at + 2].copy_from_slice(&pos.to_le_bytes());
            bytes[at + 2..at + 4].copy_from_slice(&self.heading[i].to_le_bytes());
        }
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
        if c.buttons & VOTE != 0 && (c.buttons & !VOTE) > HEROES.len() as u16 {
            return Err("BAD REMATCH CHOICE");
        }
        if c.mv.contains(&i8::MIN) {
            return Err("BAD CONTROL");
        }
        for i in 0..2 {
            let at = 16 + i * 4;
            let pos = u16::from_le_bytes([data[at], data[at + 1]]);
            c.point[i] = (pos & 32767) as i16 - 16000;
            if c.point[i] > 16000 {
                return Err("BAD AIM");
            }
            c.number |= ((pos >> 15) as u8) << i;
            c.heading[i] = i16::from_le_bytes([data[at + 2], data[at + 3]]);
        }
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
}
impl ImpactLabel {
    fn strike(&mut self, frame: u32, health: f32, shield: f32) {
        // Sum a volley that hits across neighbouring fixed steps.
        if self.at + 9 < frame || !self.hint.is_empty() {
            *self = Default::default();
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
pub struct Boards {
    pub boards: [Scene; 2],
}
#[derive(Clone)]
pub struct Duel {
    pub players: [Box<Field>; 2],
    initial: Arc<[Box<Field>; 2]>,
    pub phase: Phase,
    pub score: [u8; 2],
    pub votes: [bool; 2],
    next_heroes: [Hero; 2],
    labels: [ImpactLabel; 2],
    pub frame: u32,
    pub round: u16,
}
impl Duel {
    pub fn new(assets: &Assets, heroes: [Hero; 2]) -> Result<(Self, Boards), String> {
        let args = app::parse_with(DIRS, std::iter::empty(), HELP)?;
        let build = |i: usize| -> Result<_, String> {
            let (mut scene, mut f) = setup(assets, &args)?;
            f.world = World::new(f.roster.a.walls.colliders.clone());
            f.select(&mut scene, assets, heroes[i], false);
            f.roster.a.dueling = true;
            f.rng = Rng(32971 + i as u64);
            f.roster.a.p = add(HOME, [if i == 0 { -171. } else { 171. }, 0.]);
            f.position = f.roster.a.p;
            f.yaw = facing([if i == 0 { 1. } else { -1. }, 0.]);
            f.roster.a.yaw = f.yaw;
            f.roster.a.foes[1].p = ABSENT;
            f.roster.a.foes[0].p = add(HOME, sub(HOME, f.position));
            f.angle = 0.;
            f.tilt = TILT;
            f.scripted = false;
            f.demo = "duel".to_owned();
            f.display_keys = true;
            f.combat.target = Some(0);
            Ok((Box::new(f), scene))
        };
        let (one, a) = build(0)?;
        let (two, b) = build(1)?;
        let players = [one, two];
        let initial = Arc::new(players.clone());
        Ok((
            Self {
                players,
                initial,
                phase: Phase::Ready(READY),
                score: [0; 2],
                votes: [false; 2],
                next_heroes: heroes,
                frame: 0,
                round: 1,
                labels: Default::default(),
            },
            Boards { boards: [a, b] },
        ))
    }
    pub fn stage(&mut self, positions: [V; 2]) {
        for i in 0..2 {
            let f = &mut self.players[i];
            f.position = positions[i];
            f.roster.a.p = f.position;
            f.yaw = facing(towards(positions[i], positions[1 - i]));
            f.roster.a.yaw = f.yaw;
            f.roster.a.foes[0].p = positions[1 - i];
        }
    }
    fn reset_round(&mut self) {
        self.players = (*self.initial).clone();
        self.round += 1;
        self.labels = Default::default();
        self.phase = Phase::Ready(READY);
        self.votes = [false; 2];
        if self.round.is_multiple_of(2) {
            self.stage([add(HOME, [171., 0.]), add(HOME, [-171., 0.])])
        }
    }
    fn bind(f: &mut Field, target: V, altitude: f32, scale: f32) {
        let marks = [target, ABSENT];
        f.roster.a.foes[0].p = target;
        f.roster.a.foes[0].z = altitude;
        f.roster.a.foes[0].scale = scale;
        f.combat.fire.aim_height[0] = altitude + scale * 42.;
        f.roster.a.foes[1].p = ABSENT;
        f.combat.fire.targets = marks;
        f.ward.targets = marks;
        if !f.roster.hero().new_kit() {
            // The legacy melee and projectile code queries the collision
            // world directly. Only the opponent is solid, never old dummies.
            let mut colliders = f.roster.a.walls.colliders.clone();
            colliders.push(Collider::new(
                Solid::Round(15.),
                target,
                0.,
                1.,
                [altitude, altitude + scale * 68.],
                usize::MAX,
            ));
            f.world = World::new(colliders);
        }
    }
    pub fn step(&mut self, boards: &mut Boards, assets: &Assets, cmd: [Command; 2]) {
        self.frame += 1;
        if let Phase::Won(_) = self.phase {
            for (i, c) in cmd.iter().enumerate() {
                if !self.votes[i] && c.buttons & VOTE != 0 {
                    let n = (c.buttons & TAP_MASK) as usize;
                    if let Some(h) = n.checked_sub(1).and_then(|j| HEROES.get(j)) {
                        self.next_heroes[i] = *h;
                    }
                    self.votes[i] = true;
                }
            }
            if self.votes == [true, true] {
                if self.initial.each_ref().map(|p| p.roster.hero()) != self.next_heroes {
                    // Keep the frame counter, input queues and connection.
                    // Copy-on-write protects the confirmed round from a
                    // predicted character switch.
                    for (i, p) in Arc::make_mut(&mut self.initial).iter_mut().enumerate() {
                        if p.roster.hero() != self.next_heroes[i] {
                            p.select(&mut boards.boards[i], assets, self.next_heroes[i], false);
                            p.roster.a.dueling = true;
                            p.roster.a.foes[1].p = ABSENT;
                            p.roster.a.foes[0].p = add(HOME, sub(HOME, p.position));
                            p.combat.target = Some(0);
                        }
                    }
                }
                self.score = [0; 2];
                self.round = 0;
                self.reset_round()
            }
            return;
        }
        let live = matches!(self.phase, Phase::Live(_));
        let input = if live { cmd } else { [Command::default(); 2] };
        for i in 0..2 {
            let [one, two] = &mut self.players;
            let (f, other) = if i == 0 { (one, two) } else { (two, one) };
            f.angle = 0.;
            f.tilt = TILT;
            let cc = other.roster.a.foes[0];
            let stunned = cc.stun > 0. || cc.freeze > 0. || f.roster.tumbling();
            let mut keys = if stunned {
                Keys::default()
            } else {
                input[i].keys()
            };
            if cc.net > 0. {
                keys.mv = O;
                keys.hero.dash = false;
                keys.hero.jump = false
            }
            input[i].apply(f, other, stunned);
            f.begin_action(&mut boards.boards[i], assets, &keys);
        }
        for _ in 0..2 {
            self.substep(boards, live);
        }
        self.phase = match self.phase {
            Phase::Ready(1) => Phase::Live(LIMIT),
            Phase::Ready(n) => Phase::Ready(n - 1),
            Phase::Live(n) => {
                let hp = self
                    .players
                    .each_ref()
                    .map(|p| p.roster.a.hp / p.roster.hero().hp());
                if hp[0] <= 0. || hp[1] <= 0. || n <= 1 {
                    let winner = if (hp[0] - hp[1]).abs() < 0.0001 {
                        DRAW
                    } else if hp[0] > hp[1] {
                        0
                    } else {
                        1
                    };
                    if winner != DRAW {
                        self.score[winner as usize] += 1;
                    }
                    Phase::Finish(FINISH, winner)
                } else {
                    Phase::Live(n - 1)
                }
            }
            Phase::Finish(1, winner) => {
                if winner != DRAW && self.score[winner as usize] >= 2 {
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
    fn substep(&mut self, boards: &mut Boards, live: bool) {
        let old = self
            .players
            .each_ref()
            .map(|p| (p.position, p.roster.height(), p.roster.a.scale.max(1.)));
        let hidden = self
            .players
            .each_ref()
            .map(|p| p.ward.concealed() || p.ward.phasing());
        let status = self.players.each_ref().map(|f| f.roster.a.foes[0]);
        for i in 0..2 {
            let f = &mut self.players[i];
            Self::bind(f, old[1 - i].0, old[1 - i].1, old[1 - i].2);
            f.ward.hidden_rival = hidden[1 - i];
            f.roster.a.foes[0].hidden = hidden[1 - i];
            f.roster.a.foes[1].hidden = true;
            if hidden[1 - i] {
                f.combat.target = None
            }
            let keys = f.input;
            f.tick(&mut boards.boards[i], &keys);
        }
        // Capture impacts before either player can be knocked out. A guard
        // redirects a ranged hit, while the glacier absorbs attacks crossing it.
        let mut contacts = [Contact::default(); 2];
        let mut pull = [O; 2];
        for i in 0..2 {
            let j = 1 - i;
            let [one, two] = &mut self.players;
            let (f, defender) = if i == 0 { (one, two) } else { (two, one) };
            let a = &mut f.roster.a;
            let b = &mut defender.roster.a;
            let contact = std::mem::take(&mut a.dealt);
            let incoming = contact.damage;
            let moved = sub(a.foes[0].p, old[j].0);
            let immune = b.immune || defender.ward.phasing() || b.knock.is_some();
            let wall = incoming > 0.
                && b.block.is_some_and(|(p, r)| {
                    near_segment(a.p, b.p, p) < r && dot(sub(p, b.p), sub(a.p, b.p)) > 0.
                });
            let guard = incoming > 0.
                && defender.ward.guarding()
                && dot(towards(b.p, a.p), polar(b.yaw)) > 0.05;
            if immune || wall || guard || !live {
                // Debuffs on the attacker's target are the victim's state.
                // Discard new effects on a deflection, but keep old timers.
                a.foes[0] = status[i];
                a.foes[0].tick();
                if live && !immune && wall {
                    b.block_hit += incoming;
                    self.labels[j].block(self.frame, "ICE BLOCK");
                }
                if live && !immune && guard && !wall {
                    self.labels[j].block(self.frame, "PARRY");
                    b.lens.hurt(true);
                    b.fx.burst(b.chest(), 8, SUN, 100.);
                    if dist(a.p, b.p) > 80. {
                        contacts[i].add(incoming * 0.65, Strike::touch(sub(a.p, b.p)));
                    }
                }
                if live && immune && incoming > 0. && b.knock.is_none() {
                    self.labels[j].block(self.frame, "EVADE");
                    b.lens.close_call(true);
                }
                continue;
            }
            contacts[j].add(incoming, contact.strike);
            pull[j] = moved;
        }
        let next_status = self.players.each_ref().map(|f| f.roster.a.foes[0]);
        let now = self.players.each_ref().map(|p| p.position);
        let mut absorbed = [false; 2];
        for i in 0..2 {
            let f = &mut self.players[i];
            let a = &mut f.roster.a;
            if a.knock.is_some() {
                continue;
            }
            let slow = next_status[1 - i];
            let movement = sub(f.position, old[i].0);
            if len(movement) < 8. && a.z < 1. && !a.immune && !a.crossing && !a.tumbling() {
                let rate = if slow.held() {
                    0.
                } else {
                    1. - slow.slow.clamp(0., 0.8)
                };
                f.position = offset(old[i].0, movement, rate);
            }
            if pull[i] != O && !a.tumbling() {
                f.position = a.walls.move_circle(f.position, pull[i], RADIUS, HEIGHT).pos;
            }
            a.p = f.position;
            let hit = contacts[i];
            if hit.damage > 0. && !a.immune {
                let amount = hit.damage * a.reduction;
                let absorb = amount.min(a.shield);
                self.labels[i].strike(self.frame, (amount - absorb).min(a.hp), absorb);
                a.shield -= absorb;
                a.hp = (a.hp - (amount - absorb)).max(0.);
                a.lens.hurt(absorb > 0.);
                let flying = a.tumbling();
                if absorb >= amount {
                    absorbed[i] = true;
                    a.hurt = 0.03;
                } else {
                    a.react(amount - absorb, hit.strike, sub(a.p, now[1 - i]));
                }
                let chest = a.chest();
                a.fx.burst(chest, 9, if absorb > 0. { LILAC } else { PINK }, 104.);
                if !flying && a.tumbling() && a.hp > 0. {
                    f.interrupt_launch();
                }
                f.roster.check_impact(old[i].0, old[i].1);
            }
        }
        for i in 0..2 {
            let a = &self.players[1 - i].roster.a;
            let (p, z, scale) = (a.p, a.z, a.scale);
            let hero = a.hero;
            let down = a.tumbling() || a.knock.is_some();
            let snare_blocked = down || a.armored;
            // Pose offsets are presentation only. This snapshot is taken
            // after both actors advance and before the next simulated knot.
            let (hips, chest) = if next_status[i].net > 0. && hero.new_kit() && !down {
                let hips = limited(O, sub(xy(a.socket(5)), p), 7. * scale);
                let head = limited(O, sub(xy(a.socket(4)), p), 12. * scale);
                (hips, mix(hips, head, 0.65))
            } else {
                (O, O)
            };
            let ward = &self.players[1 - i].ward;
            let vanished = ward.concealed() || ward.phasing();
            let target = &mut self.players[i].roster.a.foes[0];
            target.p = p;
            target.z = z;
            target.scale = scale;
            target.hidden = vanished;
            target.form = Some(hero);
            target.hips = hips;
            target.chest = chest;
            target.snare_blocked = snare_blocked;
            // A deflected or completely absorbed net, and a knockdown,
            // cannot leave an invisible root behind.
            if down || (absorbed[1 - i] && status[i].net <= 0.) {
                target.net = 0.;
            }
        }
    }
    // A compact divergence detector for confirmed simulation frames.
    // Quantisation ignores tiny visual differences between CPUs.
    pub fn signature(&self) -> u32 {
        let mut h = self.frame;
        let mut add = |v: u32| h = h.rotate_left(7).wrapping_add(v).wrapping_mul(16777619);
        for f in &self.players {
            let a = &f.roster.a;
            add(a.hero as u32);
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
            add(f.combat.hits[0]);
            add(a.foes[0].hidden as u32);
            for n in sfx::counts(f) {
                add(n)
            }
        }
        add(self.score[0] as u32 * 4 + self.score[1] as u32);
        add(self.round as u32);
        add(self.votes[0] as u32 * 2 + self.votes[1] as u32);
        add(self.next_heroes[0] as u32 * 8 + self.next_heroes[1] as u32);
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
mod interface;
mod reel;
mod session;
mod sfx;
mod snare;
mod sync;
pub(crate) use session::Game;
#[cfg(test)]
mod tests;
