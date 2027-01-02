//! Varek's clips are authored at 60 Hz. Keep contacts on that clock while
//! gameplay advances in half-frame steps, independently of the render rate.
use super::*;
mod bell;
pub(super) use bell::Chime;
mod fx;
mod grip;
mod model;
pub(super) use model::Chain;
pub(super) mod show;
mod vault;
mod water;
mod whipnado;
pub(super) use water::TOSS_REACH as WATER_REACH;
use water::*;

const DF: f32 = STEP * 60.;
pub(super) const WHIP_REACH: f32 = 188. * 1.35 * 1.15 * 1.15;
pub(super) const BELL_REACH: f32 = 480.;
pub(super) const BELL_RADIUS: f32 = 78.;
pub(super) const BELL_CD: f32 = 35.;
pub(super) const BELL_HIT: f32 = 30.;
pub(super) const BELL_RECOVER: f32 = 40.;
pub(super) const BELL_LOCK: f32 = 66.;
pub(super) const BELL_STRIKE: f32 = BELL_LOCK + 21.;
pub(super) const WHIPNADO_RADIUS: f32 = 240.;
pub(super) const WHIPNADO_PERIOD: f32 = 30.;
const WHIPNADO_FRAMES: f32 = 180.;
const WHIPNADO_DAMAGE: f32 = 11.;
pub(super) const PURSUIT_REACH: f32 = 262.5;
pub(super) const VAULT_RECOVER: f32 = 11.;
pub(super) const VAULT_CD: f32 = 4.;
pub(super) const STAKE_REACH: f32 = 396.;
const STAKE_PUSH: f32 = 50.;
const STAKE_STUN: f32 = 0.8;
pub(super) const STAKE_SHIELD: f32 = 45.;
const STAKE_GAP: f32 = 62.;
const STAKE_WIDTH: f32 = 75.;
const SEAL_RADIUS: f32 = 105.;
const SEAL_CORE: f32 = 48.;

fn stake_phase(f: f32) -> f32 {
    smooth(sat((f - 10.) / 12.))
}

// Sample the same ballistic descent for the blade and its trailing effects.
fn dive_height(c: &Cast, f: f32) -> f32 {
    if c.flight.dive_height <= 0. {
        return c.flight.feet[2];
    }
    let duration = (22. - 10. + DF) / 60.;
    let t = ((f - 10. + DF) / 60.).clamp(0., duration);
    (duration - t) * (c.flight.dive_height / duration + 0.5 * G * t)
}

fn stake_push_phase(f: f32) -> f32 {
    let t = sat((f - 22.) / 8.);
    t * (2. - t)
}

fn pursuit_phase(f: f32) -> f32 {
    smooth(sat((f - 6.) / 11.))
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Move {
    Lash1,
    Lash2,
    Lash3,
    Judgment,
    Toss,
    Cut,
    Stake,
    Flip,
    Whipnado,
    Pursuit,
    Vault,
    Bell,
}
use Move::*;

// One take for both the short roster pass and the longer practice demo.
// The return jump brings the dummy into range of the second, uncut toss.
pub(super) fn demo(k: &mut Keys, frame: u32) {
    k.skills[1] = matches!(frame, 5 | 504);
    k.primary = frame == 33;
    k.skills[0] = frame == 103;
    k.hero.attack_held = matches!(frame, 176..=265 | 825..=930);
    k.hero.giant = frame == 312;
    k.hero.jump = matches!(frame, 408 | 749 | 764);
    k.skills[2] = frame == 560;
    k.hero.dash = frame == 795;
    k.secondary = frame == 941;
    k.mv = match frame {
        285..=306 | 760..=810 => [1., -0.14444],
        408..=434 => [-1., 0.14444],
        840..=869 => [0., 1.],
        870..=899 => [0., -1.],
        _ => O,
    };
}

#[derive(Clone, Copy)]
pub(super) struct Cast {
    pub(super) kind: Move,
    pub(super) f: f32,
    pub(super) start: V,
    pub(super) axis: V,
    pub(super) goal: V,
    pub(super) hit: bool,
    pub(super) target: Option<usize>,
    // Re-enter the next lash from a settled stance after a walk or pause.
    // This changes only the lead-in, never the reach, hit tick or cooldown.
    regrip: bool,
    // Sampled by both the airborne weapon and its previous-frame trails.
    flight: vault::Flight,
}

#[derive(Clone, Copy)]
pub(super) struct Water {
    pub(super) f: f32,
    pub(super) start: V,
    pub(super) axis: V,
    pub(super) cut: bool,
    life: f32,
    pub(super) centres: [V; 3],
    // Before release follow the jumping hand. Then freeze launch height.
    altitude: f32,
    tagged: crate::HitMask,
}

#[derive(Clone, Default)]
pub(super) struct Hunter {
    pub(super) cast: Option<Cast>,
    pub(super) water: Option<Water>,
    rain: Option<Water>,
    marked: u128,
    mark_time: f32,
    knot: f32,
    reverse: Option<(V, f32)>,
    pub(super) bell: Option<Chime>,
    pub(super) impacts: Vec<(Move, Point)>,
    pub(super) mobility_blocked: bool,
    pub(super) refills: [f32; 2],
    paused: Option<Cast>,
    next: u8,
    chain: f32,
    buffered: f32,
}

impl Hunter {
    pub(super) fn digest(&self, mut add: impl FnMut(u32)) {
        add(self.next as u32);
        add(self.mobility_blocked as u32);
        let mut scalar = |x: f32| add((x * 1024.).round() as i32 as u32);
        scalar(self.chain);
        scalar(self.buffered);
        for r in self.refills {
            scalar(r);
        }
        for cast in [self.cast, self.paused] {
            if let Some(c) = cast {
                scalar(c.kind as u8 as f32 + 1.);
                scalar(c.f);
                scalar(c.hit as u8 as f32);
                scalar(c.regrip as u8 as f32);
                scalar(c.target.map_or(-1., |i| i as f32));
                for x in c.start.into_iter().chain(c.axis).chain(c.goal) {
                    scalar(x);
                }
            } else {
                scalar(0.);
            }
        }
        if let Some(b) = &self.bell {
            scalar(b.f);
            for x in b.start.into_iter().chain(b.axis) {
                scalar(x);
            }
            scalar(b.marks.len() as f32);
            for m in &b.marks {
                scalar(m.target.map_or(-1., |i| i as f32));
                scalar(m.p[0]);
                scalar(m.p[1]);
            }
        } else {
            scalar(0.);
        }
        if let Some(w) = self.water {
            scalar(w.f);
            scalar(w.cut as u8 as f32);
            for x in w
                .start
                .into_iter()
                .chain(w.axis)
                .chain(w.centres.into_iter().flatten())
            {
                scalar(x);
            }
            for bit in [0, 32, 64, 96] {
                add((w.tagged >> bit) as u32);
            }
        } else {
            scalar(0.);
        }
    }

    pub(super) fn air_ready(&self) -> bool {
        self.cast
            .is_none_or(|c| c.kind == Vault && c.f >= VAULT_RECOVER)
    }

    pub(super) fn info(&self, a: &Arena) -> String {
        if self.followup(a, L) {
            return "LMB   SHATTER".into();
        }
        if self.cast.is_some_and(|c| c.kind == Cut) {
            return "HOLY FLAME".into();
        }
        if let Some(c) = self.cast.filter(|c| c.kind == Whipnado) {
            let left = ((WHIPNADO_FRAMES - c.f) / 6.).ceil() / 10.;
            return format!("WHIPNADO  {left:.1}S");
        }
        if self.next == 2 {
            return "LMB   CLEAVE".into();
        }
        format!("WHIP   {} / 3", self.next + 1)
    }
    pub(super) fn followup(&self, a: &Arena, slot: usize) -> bool {
        slot == L
            && !a.tumbling()
            && self
                .cast
                .is_some_and(|c| c.kind == Toss && (22. ..40.).contains(&c.f))
    }

    pub(super) fn interrupt(&mut self) {
        self.cast = None;
        self.paused = None;
        self.buffered = 0.;
        self.next = 0;
        self.chain = 0.;
        // A released flask keeps flying even if Varek is knocked down.
        // A cut interrupted before the first break leaves all three intact.
        if let Some(w) = &mut self.water {
            if w.f < 22. {
                self.water = None;
            } else if w.f < 40. {
                w.cut = false;
            }
        }
    }
    pub(super) fn controlled(&mut self, a: &mut Arena, status: Dummy, rooted: bool) {
        if status.stun > 0.
            || status.freeze > 0.
            || (rooted
                && self
                    .cast
                    .is_some_and(|c| matches!(c.kind, Stake | Flip | Pursuit | Vault)))
        {
            self.interrupt();
            a.immune = false;
            a.casts.clear();
            a.buttons = Buttons::default();
            a.vel = O;
            a.vz = a.vz.min(0.);
        }
    }
    // Heroes can still defend after both sides have stepped. A confirmed
    // contact becomes Flip on the next half-frame, so this fires only once.
    pub(super) fn pending_stake(&self) -> Option<usize> {
        self.cast.filter(|c| c.kind == Stake && c.hit)?.target
    }
    pub(super) fn confirm_stake(a: &mut Arena, slot: usize) {
        let t = &mut a.foes[slot];
        if t.structure {
            return;
        }
        t.stun = t.stun.max(STAKE_STUN);
        t.tag("STUNNED", t.stun);
        let capacity = a.level_bonus.apply(a.value(C));
        if a.special(C) && a.shield > 0. {
            a.blast(a.p, 154., capacity, 0., GOLD);
        }
        a.shield = a.shield.max(capacity);
        let chest = a.chest();
        a.fx.flash(chest, 22., GOLD);
        a.fx.burst(chest, 7, GOLD, 83.);
    }
    pub(super) fn reject_stake(&mut self, slot: usize) {
        // A duel confirms the contact only after both players have stepped.
        if let Some(c) = &mut self.cast {
            if c.kind == Stake && c.target == Some(slot) {
                c.hit = false;
                c.target = None;
            }
        }
    }

    pub(super) fn retire_target(&mut self, slot: usize) {
        // A killing stake still earns the flip. Only detach the blade
        // before this slot becomes vacant or a new summon reuses it.
        if let Some(c) = &mut self.cast {
            if c.target == Some(slot) {
                c.target = None;
            }
        }
        if let Some(w) = &mut self.water {
            w.tagged &= !(1 << slot);
        }
        self.marked &= !(1 << slot);
        if let Some(b) = &mut self.bell {
            b.retire(slot);
        }
    }

    pub(super) fn step(&mut self, a: &mut Arena) {
        self.impacts.clear();
        // Advance an already released bell before this tick can ring a new
        // one. Its clock remains independent of later movement and stuns.
        self.advance_bell(a);
        dec(&mut self.knot);
        dec(&mut self.mark_time);
        if self.mark_time <= 0. {
            self.marked = 0;
        }
        if let Some((axis, t)) = self.reverse.take() {
            if t > STEP {
                self.reverse = Some((axis, t - STEP));
            } else {
                let mut last = pt(offset(a.p, side(axis), WHIP_REACH), 35.);
                for n in 1..=16 {
                    let angle = facing(axis) + PI * (0.5 - n as f32 / 16.);
                    let p = pt(offset(a.p, polar(angle), WHIP_REACH), 35.);
                    a.fx.streak(last, p, 3., GOLD, 0.84);
                    last = p;
                }
                for i in 0..a.foes.len() {
                    let foe = a.foes[i].p;
                    if a.enemy(i)
                        && dist(foe, a.p) <= WHIP_REACH
                        && dot(sub(foe, a.p), axis) >= 0.
                        && a.clear(a.p, foe)
                        && a.foes[i].z <= a.z + 70.
                    {
                        self.hit(a, i, Lash3, a.p, a.value(L), HitSound::Heavy);
                    }
                }
            }
        }
        for r in &mut self.refills {
            // The queued deadline can span nine seconds. Tick it in whole
            // substeps to keep a long sequence of spends exactly on tempo.
            *r = ((*r / STEP).round() - 1.).max(0.) * STEP;
        }
        if let Some(c) = self.cast.filter(|c| c.kind == Pursuit) {
            if c.f >= 17. && self.paused.is_some() {
                self.cast = self.paused.take();
            }
        } else {
            dec(&mut self.buffered);
            dec(&mut self.chain);
        }
        if self.chain == 0. {
            self.next = 0;
        }
        if !a.tumbling() {
            self.decide(a);
            if let Some(c) = self.cast.take() {
                self.advance(a, c);
            } else {
                a.walk(1., true);
                a.fall(G);
            }
        }
        a.charges[SHIFT] = Some(self.charges());
        self.advance_water(a);
        self.pose(a);
        self.effects(a);
    }

    fn decide(&mut self, a: &mut Arena) {
        if a.buttons.tap[L] || (a.campaign && a.buttons.tap[E] && self.followup(a, L)) {
            if self.followup(a, L) {
                // Holding L before or during the throw is never a recast.
                self.cast.as_mut().unwrap().kind = Cut;
                self.water.as_mut().unwrap().cut = true;
                a.start(L, 0.38, "HOLY FLAME");
                return;
            }
            self.buffered = 0.185;
        }
        let dash = a.want(SHIFT) && !self.mobility_blocked && self.charges() > 0;
        if let Some(c) = self.cast {
            let recover = match c.kind {
                Lash1 => dash || c.f >= 26.,
                Lash2 => dash || c.f >= 51.,
                Lash3 => dash || c.f >= 100.,
                Judgment => c.f >= 49.,
                Toss => c.f >= 47.,
                Cut => c.f >= 69.,
                Flip => c.f >= 69.,
                Stake => false,
                Whipnado => {
                    if a.buttons.tap[B] && !dash {
                        self.cast = None;
                        self.buffered = 0.;
                        a.casts.clear();
                        return;
                    }
                    dash
                }
                Pursuit => c.f >= 17.,
                Vault => c.f >= VAULT_RECOVER,
                Bell => c.f >= BELL_RECOVER,
            };
            if !recover {
                return;
            }
        }
        if dash {
            self.begin_pursuit(a);
            return;
        }
        if a.z > 0.
            && a.want(JUMP)
            && !a.jump_used
            && !a.basic_jump_only
            && !self.mobility_blocked
        {
            self.begin_vault(a);
            return;
        }
        let mut c = Cast {
            kind: Lash1,
            f: 0.,
            start: a.p,
            axis: a.aim,
            goal: a.goal,
            hit: false,
            target: None,
            regrip: false,
            flight: Default::default(),
        };
        if a.want(C) && !self.mobility_blocked {
            c.kind = Stake;
            c.goal = Self::stake_goal(a, c.axis);
            a.start(C, 6., "SILVER STAKE");
        } else if a.want(Q) {
            c.kind = Judgment;
            c.goal = limited(a.p, a.goal, 420.);
            if !a.clear(a.p, c.goal) {
                a.reject_cast("BLOCKED");
                return;
            }
            a.start(Q, 6.5, "DIVINE JUDGMENT");
        } else if a.want(E) {
            c.kind = Toss;
            let water = Water::new(a);
            c.axis = water.axis;
            c.goal = water.centres[1];
            self.water = Some(water);
            a.start(E, 8., "HOLY WATER");
        } else if a.want(R) {
            c.kind = Bell;
            c.goal = offset(c.start, c.axis, BELL_REACH);
            a.start(R, BELL_CD, "DOOM BELL");
        } else if a.want(B) {
            c.kind = Whipnado;
            a.start(B, 8., "WHIPNADO");
        } else if a.z <= 0. && a.buttons.tap[JUMP] && !self.mobility_blocked {
            self.cast = None;
            self.next = 0;
            self.buffered = 0.;
            a.uses[JUMP] += 1;
            a.jump(275.);
            a.say("JUMP");
            return;
        } else if (a.buttons.fire || self.buffered > 0.) && a.ready(L) {
            if self.knot > 0. {
                self.next = 2;
                self.knot = 0.;
            }
            let (kind, start, end, label) = match self.next {
                1 => (Lash2, 32., 58., "REVERSE LASH"),
                2 => (Lash3, 58., 126., "CLEAVE"),
                _ => (Lash1, 0., 32., "LASH"),
            };
            c.kind = kind;
            c.f = start;
            c.regrip = self.next != 0
                && self
                    .cast
                    .is_none_or(|old| old.kind == Pursuit || old.f > start + 8.);
            c.goal = offset(c.start, c.axis, WHIP_REACH);
            a.start(L, (end - start) / 60., label);
        } else {
            // A lash can move through its recovery, even when the attack
            // button is released between swings. Other casts may walk out.
            if a.mv != O
                && !self
                    .cast
                    .is_some_and(|c| matches!(c.kind, Lash1 | Lash2 | Lash3))
            {
                self.cast = None;
            }
            return;
        }
        self.buffered = 0.;
        self.next = 0;
        self.chain = 0.;
        a.vel = O;
        self.cast = Some(c);
    }

    fn advance(&mut self, a: &mut Arena, mut c: Cast) {
        if c.kind == Stake && c.hit {
            c.kind = Flip;
        }
        c.f += DF;
        if matches!(c.kind, Lash1 | Lash2 | Lash3) {
            // Match Scorch's attack footwork. Strafing and retreating move
            // the origin without turning the strike away from the reticle.
            c.flight.feet = a.feet();
            a.vel = mul(a.mv, 0.45 * a.speed);
            a.move_by(mul(a.vel, STEP));
            // Follow only the current aim while winding up, never search
            // nearby bodies for a target. Commit the last eight frames.
            if (c.kind == Lash1 && c.f <= 17.) || (c.kind == Lash2 && c.f <= 42.) {
                let yaw = facing(c.axis);
                let turn = (facing(a.aim) - yaw + PI).rem_euclid(TAU) - PI;
                c.axis = polar(yaw + turn.clamp(-23. * STEP, 23. * STEP));
            }
            // Stretch the visual chain only along its own axis. Freeze its
            // length on contact even if the body moves or dies that tick.
            if !c.hit && c.f <= Self::lash_contact(c.kind) {
                let d = Self::first(a, c.axis, WHIP_REACH, 38.).map_or(WHIP_REACH, |i| {
                    dist(a.p, a.foes[i].p).clamp(80., WHIP_REACH)
                });
                c.goal = offset(a.p, c.axis, d);
            } else if c.start != a.p {
                c.goal = add(c.goal, sub(a.p, c.start));
            }
            c.start = a.p;
        }
        a.face(c.axis);
        let end = match c.kind {
            Lash1 | Lash2 | Lash3 => {
                let (end, power, next) = match c.kind {
                    // The input gates are 32 and 58. These cancellable tails
                    // let the chain fall back naturally if LMB was released.
                    Lash1 => (32. + 22., 14., 1),
                    Lash2 => (58. + 26., 16., 2),
                    _ => (126., a.value(L), 0),
                };
                let contact = Self::lash_contact(c.kind);
                // The two single-target lashes have a short live stroke.
                // Start on the first substep of the contact frame. End
                // before the weapon winds back around the hunter.
                let finish = match c.kind {
                    Lash1 => 28.5,
                    Lash2 => 52.5,
                    _ => contact,
                };
                let active = if c.kind == Lash3 {
                    c.f == contact
                } else {
                    (contact - DF..=finish).contains(&c.f)
                };
                if active && !c.hit {
                    self.lash(a, &mut c, power);
                }
                if c.f == contact {
                    self.next = next;
                    self.chain = 1.;
                }
                end
            }
            Judgment => {
                if c.f == 29. {
                    self.judgment(a, &mut c);
                }
                96.
            }
            Toss | Cut => 120.,
            Whipnado => {
                a.reduction *= 0.75;
                a.vel = mul(a.mv, a.speed);
                a.move_by(mul(a.vel, STEP));
                // One hit halfway through each revolution, including the first.
                let turns = a.value(B);
                let passed = |frame: f32| ((frame * turns / WHIPNADO_FRAMES) + 0.5).floor();
                let spin = passed(c.f);
                if spin > passed(c.f - DF) {
                    for i in 0..a.foes.len() {
                        let t = a.foes[i];
                        if t.z <= a.z + 60.
                            && dist(a.p, t.p) <= WHIPNADO_RADIUS + 0.001
                            && a.clear(a.p, t.p)
                        {
                            if a.special(B) && spin == 1. {
                                let delta = sub(a.p, t.p);
                                a.strike(
                                    i,
                                    WHIPNADO_DAMAGE,
                                    GOLD,
                                    Strike::draw_in(delta, (len(delta) - 36.).max(0.)).from(a.p),
                                );
                                self.impacts.push((Whipnado, t.body(34.)));
                            } else {
                                self.hit(a, i, Whipnado, a.p, WHIPNADO_DAMAGE, HitSound::Normal);
                            }
                            if a.special(B) && spin == turns {
                                a.extra_hit(i, WHIPNADO_DAMAGE, 0.065, GOLD);
                            }
                        }
                    }
                }
                WHIPNADO_FRAMES
            }
            Pursuit => self.advance_pursuit(a, &mut c),
            Vault => self.advance_vault(a, &mut c),
            Bell => {
                if c.f == BELL_HIT {
                    self.ring(a, &mut c);
                }
                60.
            }
            Stake => {
                if c.f == 10. {
                    // Refresh distance at takeoff, keeping the original aim.
                    c.start = a.p;
                    c.goal = Self::stake_goal(a, c.axis);
                    if a.z > 0. {
                        // Dive to ground level by the stake contact, then use
                        // the normal hit, miss and backflip rules.
                        c.flight.dive_height = a.z;
                        let duration = (22. - 10. + DF) / 60.;
                        a.vz = 0.5 * G * duration - a.z / duration;
                    }
                }
                if c.f > 10. && c.f <= 22. {
                    // Only the forward leap is protected. The wind-up and flip are open.
                    a.immune = true;
                    let step = dist(c.start, c.goal) * (stake_phase(c.f) - stake_phase(c.f - DF));
                    // A body can enter the path after takeoff. Stop short
                    // without pursuing a sideways dodge or passing through.
                    let travel = Self::stake_travel(a, c.start, c.axis, step);
                    a.move_by(mul(c.axis, travel));
                }
                if c.f == 22. {
                    if a.z > 0. {
                        a.land_now();
                    }
                    c.goal = a.p;
                    self.stake(a, &mut c);
                }
                50.
            }
            Flip => {
                if c.f <= 30. {
                    Self::push_stake(a, &c);
                }
                if c.f > 30. && c.f <= 68. {
                    let u = (c.f - 30.) / 38.;
                    a.move_by(mul(c.axis, -160. * DF / 38.));
                    a.z = 4. * 74. * u * (1. - u);
                    if c.f == 68. {
                        a.land_now();
                    }
                }
                88.
            }
        };
        if !matches!(c.kind, Flip) {
            a.fall(G);
        }
        c.flight.feet = a.feet();
        if c.f < end {
            self.cast = Some(c);
        }
    }

    fn lash_contact(kind: Move) -> f32 {
        match kind {
            Lash1 => 25.,
            Lash2 => 50.,
            Lash3 => 80.,
            _ => 0.,
        }
    }

    fn first(a: &Arena, axis: V, reach: f32, radius: f32) -> Option<usize> {
        (0..a.foes.len())
            .filter(|&i| {
                let t = a.foes[i];
                let delta = sub(t.p, a.p);
                !t.hidden
                    && t.z <= a.z + 60.
                    && len(delta) <= reach + 0.001
                    && dot(delta, axis) >= 0.
                    && dot(delta, side(axis)).abs() <= radius
                    && a.clear(a.p, t.p)
            })
            .min_by(|&i, &j| dist(a.p, a.foes[i].p).total_cmp(&dist(a.p, a.foes[j].p)))
    }
    fn hit(&mut self, a: &mut Arena, i: usize, kind: Move, from: V, amount: f32, sound: HitSound) {
        let t = a.foes[i];
        let strike = Strike::touch(towards(from, t.p)).from(from).sounding(sound);
        self.impacts.push((kind, t.body(34.)));
        if matches!(kind, Lash1 | Lash2 | Lash3 | Whipnado) && self.marked & (1 << i) != 0 {
            self.marked &= !(1 << i);
            a.blast(t.p, 100., 25., 0., GOLD);
        }
        a.strike(i, amount, Varek.color(), strike);
    }
    fn lash(&mut self, a: &mut Arena, c: &mut Cast, damage: f32) {
        if c.kind != Lash3 {
            // Retain the original centre-line tolerance on the snap. A
            // bent link can also hit outside it, even with a distant tip.
            let chain = model::strike_path(c);
            let mut first = None;
            let mut nearest = f32::INFINITY;
            for (i, t) in a.foes.iter().enumerate() {
                let delta = sub(t.p, a.p);
                let range = len(delta);
                if t.hidden
                    || t.z > a.z + 60.
                    || range > WHIP_REACH + 0.001
                    || range >= nearest
                    || dot(delta, c.axis) < 0.
                {
                    continue;
                }
                let snap =
                    c.f == Self::lash_contact(c.kind) && dot(delta, side(c.axis)).abs() <= 38.;
                let touch = model::link_contact(&chain, t);
                if (snap || touch.is_some()) && a.clear(a.p, t.p) {
                    nearest = range;
                    first = Some((i, touch));
                }
            }
            if let Some((i, touch)) = first {
                self.hit(a, i, c.kind, a.p, damage, HitSound::Normal);
                if let Some(p) = touch {
                    // Put the contact spark on the steel that actually
                    // landed the blow, including the low first swing.
                    self.impacts.last_mut().unwrap().1 = p;
                }
                c.hit = true;
            }
            return;
        }
        if a.special(L) {
            self.reverse = Some((c.axis, 0.16));
        }
        for i in 0..a.foes.len() {
            let t = a.foes[i];
            if t.z <= a.z + 70.
                && dist(a.p, t.p) <= WHIP_REACH + 0.001
                && dot(sub(t.p, a.p), c.axis) >= 0.
                && a.clear(a.p, t.p)
            {
                self.hit(a, i, c.kind, a.p, damage, HitSound::Heavy);
                c.hit = true;
            }
        }
    }
    fn judgment(&mut self, a: &mut Arena, c: &mut Cast) {
        if !a.clear(c.start, c.goal) {
            return;
        }
        for i in 0..a.foes.len() {
            let p = a.foes[i].p;
            let d = dist(p, c.goal);
            if d <= SEAL_RADIUS && a.clear(c.goal, p) {
                let damage = if d <= SEAL_CORE {
                    if a.special(Q) {
                        a.grouped_blast(p, 85., 18., 1., a.uses[Q], 1);
                    }
                    a.value(Q)
                } else {
                    26.
                };
                self.hit(a, i, Judgment, c.goal, damage, HitSound::Heavy);
                c.hit = true;
            }
        }
    }
    fn stake_travel(a: &Arena, origin: V, axis: V, limit: f32) -> f32 {
        let reach = (limit + STAKE_GAP).hypot(STAKE_WIDTH).min(STAKE_REACH);
        // A body near the outside corner can be within a step's width but
        // still outside the initial radius. Don't brake for an invalid hit.
        Self::first(a, axis, reach, STAKE_WIDTH)
            .filter(|&i| dist(origin, a.foes[i].p) <= STAKE_REACH + 0.001)
            .map_or(limit, |i| {
                (dot(sub(a.foes[i].p, a.p), axis) - STAKE_GAP).clamp(0., limit)
            })
    }
    fn stake_goal(a: &Arena, axis: V) -> V {
        let travel = Self::stake_travel(a, a.p, axis, STAKE_REACH - STAKE_GAP);
        a.reach(a.p, axis, travel, RADIUS)
    }
    fn stake(&mut self, a: &mut Arena, c: &mut Cast) {
        if let Some(i) = Self::first(a, c.axis, STAKE_GAP.hypot(STAKE_WIDTH), STAKE_WIDTH) {
            if dist(c.start, a.foes[i].p) <= STAKE_REACH + 0.001 {
                self.hit(a, i, Stake, a.p, 34., HitSound::Glass);
                if !a.dueling || !a.hero_target(i) {
                    Self::confirm_stake(a, i);
                }
                c.flight.from = pt(a.foes[i].p, a.foes[i].z);
                c.hit = true;
                c.target = Some(i);
            }
        }
    }
    fn push_stake(a: &mut Arena, c: &Cast) {
        // Wait for the contact resolver to confirm the stake and stun.
        // Each substep spends only its own share, even against new cover.
        let Some(i) = c.target else { return };
        let t = a.foes[i];
        if t.stun <= 0. || t.snare_blocked || t.structure || (!a.dueling && !a.spar) {
            return;
        }
        let step = stake_push_phase(c.f) - stake_push_phase(c.f - DF);
        let delta = mul(c.axis, STAKE_PUSH * step);
        let radius = if a.dueling { RADIUS } else { 15. };
        a.foes[i].p = a.walls.move_circle(t.p, delta, radius, HEIGHT).pos;
    }
}
