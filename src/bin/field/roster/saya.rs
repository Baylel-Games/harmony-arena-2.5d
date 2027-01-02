//! Saya, the Red Swallow. Body motion, the air chain and the three
//! feather projectiles run on the same 120 Hz clock as all other fighters.
use super::*;
mod wings;
const RED: Tint = [255, 75, 58];
const SILK: Tint = [255, 227, 155];
const AIR: f32 = 0.85;
const LIFT: f32 = G * AIR * 0.5;
pub(super) const FLIP_REACH: f32 = 240.;
pub(super) const DIVE: f32 = 360.;
const SHORT_DIVE: f32 = 220.;
const JAB_REACH: f32 = 128.;
const CROSS_REACH: f32 = 138.;
const JAB_DAMAGE: f32 = 14.;
const CROSS_DAMAGE: f32 = 18.;
const SWEEP_REACH: f32 = 165.;
const KNEE_RADIUS: f32 = 42.;
const GRAB_REACH: f32 = 160.;
const FAN_REACH: f32 = 660.;
const FEATHER_RADIUS: f32 = 9.;
const FOOT: f32 = 42.;
const NORMAL_DIVE: f32 = 16.;
const REPEAT_DIVE: f32 = 11.;
const AIM_TIME: f32 = 0.35;
const KICK: f32 = 320.;
const DIVE_WINDOW: u8 = 144; // 1.2 s, measured in 120 Hz physics steps.

/// One attacker's recent contacts on one hero. Grounding and the separate
/// rebound mask do not reset this window. Parry/evade roll the target back.
#[derive(Clone, Copy, Default)]
pub(super) struct DiveChain {
    hits: u8,
    left: u8,
}
impl DiveChain {
    pub(super) fn tick(&mut self) {
        if self.left > 0 {
            self.left -= 1;
            if self.left == 0 {
                self.hits = 0;
            }
        }
    }

    pub(super) fn signature(self) -> u32 {
        u32::from(self.left) | (u32::from(self.hits) << 8)
    }

    fn reduced(self) -> bool {
        self.hits >= 2
    }

    fn on_landing(self, travel: f32) -> f32 {
        // The timer ticks before the hit on the last physics step too.
        let ticks = ((travel - 1e-5) / STEP).ceil() as u8;
        if self.reduced() && self.left > ticks {
            REPEAT_DIVE
        } else {
            NORMAL_DIVE
        }
    }

    fn hit(&mut self) -> f32 {
        let power = if self.reduced() {
            REPEAT_DIVE
        } else {
            NORMAL_DIVE
        };
        self.hits = (self.hits + 1).min(2);
        self.left = DIVE_WINDOW;
        power
    }
}

fn dive_time(distance: f32) -> f32 {
    // Keep the original close-range rhythm. The added reach costs up to 35 ms.
    0.12 + 0.105 * distance.min(SHORT_DIVE) / SHORT_DIVE + 0.00025 * (distance - SHORT_DIVE).max(0.)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Landing {
    Empty,
    Bounce,
    Ground,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Move {
    Jab,
    Cross,
    Fan,
    Sweep,
    Rise,
    Dive,
    Dash,
    Guard,
    Counter,
    Hold,
    Glide,
    Grab,
    Release,
    Miss,
    MissDive,
}
use Move::*;

#[derive(Clone, Copy)]
struct Cast {
    kind: Move,
    elapsed: f32,
    start: V,
    axis: V,
    end: V,
    height: f32,
    stepping: bool,
    target: Option<usize>,
}
impl Cast {
    fn new(a: &Arena, kind: Move, axis: V) -> Self {
        Self {
            kind,
            axis,
            elapsed: 0.,
            start: a.p,
            end: a.p,
            height: a.z,
            stepping: a.mv != O && a.speed >= 100.,
            target: None,
        }
    }
}

#[derive(Clone, Copy)]
struct Feather {
    at: Point,
    axis: V,
    left: f32,
    slope: f32,
    spent: bool,
}
#[derive(Clone, Default)]
pub(super) struct Swallow {
    cast: Option<Cast>,
    shots: [Option<Feather>; 7],
    returning: Vec<(Point, crate::HitMask, f32)>,
    marks: crate::HitMask,
    mark_until: f32,
    extra_flip: bool,
    flip_used: bool,
    critical: f32,
    slash: Option<(V, V, f32)>,
    wingbeat: bool,
    refresh_hover: bool,
    tagged: crate::HitMask,
    steps: crate::HitMask,
    chain: f32,
    buffered: f32,
    // Preserve the pressed world point while an airborne cast delays LMB.
    // The optional target is a visible hero, never an identity on the wire.
    air_press: Option<(V, Option<usize>)>,
    pub(super) refills: [f32; 2],
    pub(super) rebounds: u32,
    pub(super) parries: u32,
    pub(super) releases: u32,
}
impl Swallow {
    pub(super) fn digest(&self, mut add: impl FnMut(u32)) {
        for mask in [self.steps, self.tagged] {
            for bit in [0, 32, 64, 96] {
                add((mask >> bit) as u32);
            }
        }
        let mut scalar = |x: f32| add((x * 1024.).round() as i32 as u32);
        for x in [self.chain, self.buffered, self.refills[0], self.refills[1]] {
            scalar(x);
        }
        if let Some((point, target)) = self.air_press {
            scalar(point[0]);
            scalar(point[1]);
            scalar(target.map_or(-1., |i| i as f32));
        }
        if let Some(c) = self.cast {
            scalar(c.kind as u8 as f32 + 1.);
            scalar(c.elapsed);
            scalar(c.height);
            scalar(c.target.map_or(-1., |i| i as f32));
            for x in c.start.into_iter().chain(c.axis).chain(c.end) {
                scalar(x);
            }
        } else {
            scalar(0.);
        }
        for f in &self.shots {
            if let Some(f) = f {
                scalar(f.left);
                scalar(f.slope);
                for x in f.at.into_iter().chain(f.axis) {
                    scalar(x);
                }
            } else {
                scalar(0.);
            }
        }
    }
    fn charges(&self) -> usize {
        self.refills.iter().filter(|&&t| t <= 0.).count()
    }
    pub(super) fn info(&self, a: &Arena) -> String {
        if self.held_target().is_some() {
            return "AIM   KICK".into();
        }
        if a.z > 0. && !a.tumbling() {
            if self.followup(a, L) {
                let p = self.landing(a);
                if let Some(i) = Self::dive_target(a, p, true) {
                    let text = if self.can_bounce(i) { "BOUNCE" } else { "LAND" };
                    let chain = a.foes[i].dives;
                    let travel = dive_time(dist(a.p, p));
                    let mut power = chain.on_landing(travel);
                    if self.steps == 0 {
                        power += a.value(L) - NORMAL_DIVE;
                    }
                    if self.critical > travel {
                        power *= 2.;
                    }
                    if self.marks & (1 << i) != 0 && self.mark_until > a.time + travel {
                        power += 16.;
                    }
                    return format!("LMB {text}   {power:.0} DMG");
                }
            }
            return format!(
                "LMB DIVE    {} / {}",
                self.remaining(),
                2 + u32::from(self.wingbeat)
            );
        }
        if self.chain > 0. {
            return "LMB   SECOND KICK".into();
        }
        format!("SCISSORS    {} / 2", self.charges())
    }
    pub(super) fn can_flip(&self, a: &Arena) -> bool {
        self.extra_flip && a.z > 0. && !a.tumbling()
    }
    pub(super) fn followup(&self, a: &Arena, i: usize) -> bool {
        i == L
            && a.z > 0.
            && !a.tumbling()
            && self.cast.is_none_or(|c| {
                matches!(c.kind, Hold | Glide | Rise) || (c.kind == Fan && c.height > 0.)
            })
    }
    pub(super) fn held_target(&self) -> Option<usize> {
        self.cast.filter(|c| c.kind == Grab).and_then(|c| c.target)
    }
    pub(super) fn interrupt(&mut self) {
        self.cast = None;
        self.buffered = 0.;
        self.air_press = None;
        self.steps = 0;
        self.chain = 0.;
    }
    pub(super) fn controlled(&mut self, a: &mut Arena, status: Dummy) {
        if !status.held() {
            return;
        }
        let mobile = self
            .cast
            .is_some_and(|c| matches!(c.kind, Dash | Dive | Rise | Counter | Hold | Glide));
        if mobile || status.stun > 0. || status.freeze > 0. {
            self.interrupt();
            a.vel = O;
            a.vz = a.vz.min(0.);
            a.casts.clear();
        }
        // Losing control in flight cannot grant two fresh rebounds.
        if a.z > 0. {
            self.steps = 3;
        }
    }
    pub(super) fn missed_grab(&mut self, a: &mut Arena) {
        if self.held_target().is_some() {
            self.cast = None;
            a.say("GRAB BLOCKED");
        }
    }
    pub(super) fn parry(&mut self, a: &mut Arena, from: V) -> bool {
        if !self.cast.is_some_and(|c| c.kind == Guard) || a.tumbling() {
            return false;
        }
        let axis = if from == a.p {
            a.aim
        } else {
            towards(a.p, from)
        };
        self.cast = Some(Cast::new(a, Counter, axis));
        self.parries += 1;
        a.upgrade_shield(E, 3.);
        if a.special(E) {
            self.refills = [0.; 2];
            a.cd[SHIFT] = 0.;
            a.charges[SHIFT] = Some(2);
            self.critical = 4.;
        }
        a.face(axis);
        a.jump(153.);
        a.vel = O;
        a.lens.close_call(true);
        a.fx.flash(a.chest(), 27., SUN);
        a.fx.burst(a.chest(), 12, SILK, 165.);
        a.say("PARRY");
        true
    }
    fn target(a: &Arena, radius: f32, hero: bool) -> Option<usize> {
        let eligible = |&i: &usize| {
            let f = a.foes[i];
            !f.hidden
                && f.p != duel::ABSENT
                && dist(a.p, f.p) <= radius
                && a.clear(a.p, f.p)
                && f.z <= a.z + 84.
                && if hero {
                    a.hero_target(i)
                } else {
                    dot(towards(a.p, f.p), a.aim) >= 0.18 || dist(a.p, f.p) < 25.
                }
        };
        a.target.filter(eligible).or_else(|| {
            (0..a.foes.len())
                .filter(eligible)
                .min_by(|&i, &j| dist(a.p, a.foes[i].p).total_cmp(&dist(a.p, a.foes[j].p)))
        })
    }
    fn landing(&self, a: &Arena) -> V {
        let goal = self.air_press.map_or(a.goal, |(at, target)| {
            target
                .filter(|&i| a.hero_target(i) && !a.foes[i].hidden)
                .map_or(at, |i| a.foes[i].p)
        });
        let d = towards(a.p, goal);
        a.reach(a.p, d, dist(a.p, goal).min(DIVE), RADIUS)
    }
    fn begin(&mut self, a: &mut Arena, kind: Move, slot: usize, cd: f32, name: &'static str) {
        let axis = if kind == Dash { a.steer() } else { a.aim };
        a.start(slot, cd, name);
        a.face(axis);
        self.cast = Some(Cast::new(a, kind, axis));
        if slot == L {
            self.buffered = 0.;
            self.air_press = None;
        }
    }
    fn decide(&mut self, a: &mut Arena) {
        let air = a.z > 0.;
        let lmb = self.buffered > 0.;
        if let Some(c) = self.cast {
            // Held fire chains grounded kicks, but never spends an air dive.
            let cancel = match c.kind {
                Hold | Glide => lmb || a.want(SHIFT) || a.want(B) || a.want(C) || a.want(R),
                Jab | Cross => {
                    c.elapsed >= 0.21
                        && (a.want(SHIFT)
                            || a.want(E)
                            || a.want(Q)
                            || a.want(C)
                            || a.want(R)
                            || a.want(B)
                            || a.buttons.tap[JUMP])
                }
                Rise => {
                    c.elapsed >= 0.16
                        && (lmb
                            || a.want(SHIFT)
                            || a.want(R)
                            || (self.extra_flip && a.buttons.tap[Q]))
                }
                Fan => c.elapsed >= 0.11 && (lmb || a.want(SHIFT)),
                _ => false,
            };
            if !cancel {
                return;
            }
        }
        if a.want(E) {
            self.begin(a, Guard, E, 11., "LAST SECOND");
            a.vel = O;
        } else if a.want(R) {
            let Some(i) = Self::target(a, GRAB_REACH, true) else {
                a.reject_cast("NEED A HERO   160");
                return;
            };
            self.begin(a, Grab, R, 28., "AIM KICK");
            let c = self.cast.as_mut().unwrap();
            c.target = Some(i);
            c.axis = towards(a.p, a.foes[i].p);
            a.vel = O;
        } else if a.want(SHIFT) && self.charges() > 0 {
            let n = self.refills.iter().position(|&t| t <= 0.).unwrap();
            self.refills[n] = a.value(SHIFT);
            let gap = if self.charges() > 0 {
                0.25
            } else {
                self.refills[0].min(self.refills[1]).max(0.25)
            };
            self.begin(a, Dash, SHIFT, gap, "SCISSORS");
            a.total[SHIFT] = a.value(SHIFT);
            a.vel = O;
        } else if a.want(C) {
            self.begin(a, Sweep, C, 8., "LOW SWEEP");
            a.vel = O;
        } else if (a.want(Q) && !air) || (air && self.extra_flip && a.buttons.tap[Q]) {
            self.flip_used = air;
            self.extra_flip = false;
            self.begin(a, Rise, Q, 6., "BACKFLIP");
            // Commit the flip at takeoff. Subsequent aim is for the dive.
            let distance = dist(a.p, a.goal).clamp(130., FLIP_REACH);
            self.cast.as_mut().unwrap().end = offset(a.p, a.aim, distance);
            a.jump(LIFT);
            a.vel = O;
            self.steps = 0;
            self.chain = 0.;
        } else if a.want(B) {
            self.refresh_hover =
                a.special(JUMP) && !self.wingbeat && self.cast.is_some_and(|c| c.kind == Glide);
            self.begin(a, Fan, B, 5., "FEATHER FAN");
        } else if a.buttons.tap[JUMP] && !air {
            self.cast = None;
            self.steps = 0;
            self.chain = 0.;
            a.uses[JUMP] += 1;
            a.jump(LIFT);
            a.say("JUMP");
        } else if air && a.want(JUMP) && !a.jump_used && !a.basic_jump_only {
            self.begin(a, Hold, JUMP, 6., "SPREAD WINGS");
            a.jump_used = true;
            a.vel = O;
            a.vz = 0.;
        } else if air && lmb {
            let end = self.landing(a);
            if self.air_press.is_some() && dist(a.p, end) > 0.1 {
                a.aim = towards(a.p, end);
            }
            self.begin(a, Dive, L, 0., "TALON DIVE");
            self.cast.as_mut().unwrap().end = end;
            a.vel = O;
            a.vz = 0.;
            self.chain = 0.;
        } else if !air && (a.buttons.fire || lmb) && a.ready(L) {
            if self.chain > 0. {
                self.begin(a, Cross, L, 0.54, "HEEL KICK");
                self.chain = 0.;
            } else {
                self.begin(a, Jab, L, 0.42, "TALON");
                self.chain = 1.32;
            }
        } else if a.want(Q) && air {
            a.reject_cast("NEED GROUND");
        }
    }
    pub(super) fn step(&mut self, a: &mut Arena) {
        dec(&mut self.critical);
        if a.time >= self.mark_until {
            self.marks = 0;
        }
        if let Some((from, to, until)) = self.slash {
            if until < a.time {
                self.slash = None;
            } else if pulse(a.time, 0.05) {
                a.fx.streak(pt(from, 8.), pt(to, 8.), 3., RED, 0.7);
            }
        }
        if a.z <= 0. {
            self.extra_flip = false;
            self.flip_used = false;
            self.wingbeat = false;
        }
        dec(&mut self.buffered);
        if self.buffered <= 0. || a.z <= 0. {
            self.air_press = None;
        }
        dec(&mut self.chain);
        for t in &mut self.refills {
            dec(t);
        }
        a.charges[SHIFT] = Some(self.charges());
        if !a.tumbling() {
            if a.z <= 0. {
                self.steps = 0;
            }
            if a.buttons.tap[L] {
                self.buffered = 0.185;
                // Assisted mouse input means "go where I clicked". Free-point
                // commands supply a continuous aim, as with the other heroes.
                self.air_press = (a.z > 0. && !a.unassisted && self.cast.is_some()).then_some((
                    a.goal,
                    a.target.filter(|&i| a.hero_target(i) && !a.foes[i].hidden),
                ));
            }
            self.decide(a);
            if let Some(c) = self.cast.take() {
                self.advance(a, c);
            } else {
                a.walk(1., true);
                a.fall(G);
            }
            if self.followup(a, L) {
                let p = self.landing(a);
                // This is a read of visible feet at this instant. No movement
                // prediction, automatic pursuit or reveal through a mirage.
                let hint = match Self::dive_target(a, p, true) {
                    Some(i) if self.can_bounce(i) => Landing::Bounce,
                    Some(_) => Landing::Ground,
                    None => Landing::Empty,
                };
                wings::landing(a, p, self.remaining(), hint);
                if self.cast.is_none() {
                    a.meter("DIVE", 1. - a.air_time / AIR);
                }
            }
        }
        a.charges[SHIFT] = Some(self.charges());
        self.advance_fan(a);
    }

    fn advance(&mut self, a: &mut Arena, mut c: Cast) {
        c.elapsed += STEP;
        let t = c.elapsed;
        let duration = match c.kind {
            Jab => 0.32,
            Cross => 0.41,
            Fan => 0.24,
            Sweep => 0.42,
            Rise => 0.27,
            Dive => dive_time(dist(c.start, c.end)),
            Dash => 0.18,
            Guard | Grab => AIM_TIME,
            Counter => 0.32,
            Hold => a.value(JUMP),
            Glide => 0.4,
            Release => 0.22,
            Miss => 0.25,
            MissDive => 0.32,
        };
        let u = sat(t / duration);
        let last = t + 1e-5 >= duration;
        let old = a.p;
        a.face(c.axis);
        match c.kind {
            Jab | Cross => {
                let second = c.kind == Cross;
                a.walk(0.82, false);
                let kick = match (c.stepping, second) {
                    (false, false) => "saya-jab",
                    (false, true) => "saya-cross",
                    (true, false) => "saya-stepjab",
                    (true, true) => "saya-stepcross",
                };
                a.set(kick, u);
                if (0.25..0.58).contains(&u) {
                    wings::heel(a, if second { 2 } else { 3 }, u - STEP / duration);
                }
                if cross_at(t, if second { 0.17 } else { 0.12 }) {
                    let reach = if second { CROSS_REACH } else { JAB_REACH };
                    wings::arc(a, c.axis, reach, 30., second);
                    if let Some(i) = Self::target(a, reach, false) {
                        let d = towards(a.p, a.foes[i].p);
                        a.strike(
                            i,
                            if second { CROSS_DAMAGE } else { JAB_DAMAGE },
                            SILK,
                            Strike::blow(d, 1, if second { 38. } else { 16. }, 0.),
                        );
                    }
                }
            }
            Fan => {
                a.set(
                    if c.height > 0. {
                        "saya-airthrow"
                    } else {
                        "saya-throw"
                    },
                    u,
                );
                if cross_at(t, 0.075) {
                    self.launch_fan(a, c.axis);
                    if std::mem::take(&mut self.refresh_hover) {
                        self.wingbeat = true;
                        a.vz = 0.;
                        self.cast = Some(Cast::new(a, Hold, a.aim));
                        return;
                    }
                }
                if c.height > 0. {
                    a.vel = O;
                    let back = |x: f32| smooth((x - 0.075) / 0.165);
                    a.move_by(mul(c.axis, -75. * (back(t) - back(t - STEP))));
                } else {
                    a.walk(0.85, false);
                }
            }
            Sweep => {
                a.set("saya-sweep", u);
                if (0.38..0.78).contains(&u) {
                    wings::heel(a, 2, u - STEP / duration);
                }
                if c.height > 0. {
                    a.z = c.height * (1. - smooth(t / 0.18));
                    if cross_at(t, 0.18) {
                        a.land_now();
                    }
                }
                if t <= 0.25 {
                    a.fx.ring(a.p, SWEEP_REACH, RED, 0.38 + u * 0.52);
                }
                if cross_at(t, 0.25) {
                    a.fx.shock(a.p, SWEEP_REACH, RED, 0.24);
                    wings::arc(a, c.axis, SWEEP_REACH, 9., true);
                    for i in 0..a.foes.len() {
                        let f = a.foes[i];
                        if f.p != duel::ABSENT
                            && f.z <= 1.
                            && !f.structure
                            && dist(a.p, f.p) <= SWEEP_REACH
                            && a.clear(a.p, f.p)
                        {
                            a.hit(i, a.value(C), RED);
                            if a.special(C) {
                                self.marks |= 1 << i;
                                self.mark_until = a.time + 2.;
                            }
                            a.foes[i].hinder(0.30, 1.);
                            a.foes[i].tag("SWEEP", 0.55);
                        }
                    }
                }
            }
            Rise => {
                a.set("saya-flip", u);
                if (0.2..0.55).contains(&u) {
                    wings::heel(a, 2, u - STEP / duration);
                }
                let reach = |x: f32| 1. - (1. - sat(x / 0.16)).powi(2);
                a.move_by(mul(sub(c.end, c.start), reach(t) - reach(t - STEP)));
                a.crossing = true;
                if c.target.is_none() && t <= 0.17 {
                    let pick = (0..a.foes.len())
                        .filter(|&i| {
                            let f = a.foes[i];
                            f.p != duel::ABSENT
                                && !f.structure
                                && f.z < 95.
                                && near_segment(old, a.p, f.p) <= KNEE_RADIUS
                                && dot(sub(f.p, c.start), c.axis) >= -8.
                                && a.clear(old, f.p)
                        })
                        .min_by(|&i, &j| dist(old, a.foes[i].p).total_cmp(&dist(old, a.foes[j].p)));
                    if let Some(i) = pick {
                        c.target = Some(i);
                        if a.special(Q) && !self.flip_used {
                            self.extra_flip = true;
                            a.say("Q  DOUBLE FLIP");
                        }
                        a.strike(i, a.value(Q), SILK, Strike::blow(c.axis, 1, 0., 0.));
                        a.fx.flash(a.foes[i].body(34.), 18., SILK);
                    }
                }
                wings::wake(a, old, t);
            }
            Dive => {
                a.crossing = true;
                a.set("saya-dive", u);
                a.move_by(sub(mix(c.start, c.end, smooth(u)), a.p));
                a.z = c.height * (1. - u * u) + 16. * (PI * u).sin();
                a.fx.ring(c.end, FOOT, RED, 0.78);
                a.fx.ring(c.end, FOOT * (1. - u) * 0.76 + 3., SILK, 0.85);
                wings::wake(a, old, t);
                if last {
                    self.land_dive(a);
                    return;
                }
            }
            Dash | Counter => {
                let counter = c.kind == Counter;
                let distance = if counter { 150. } else { 170. };
                let advance = |x: f32| 1. - (1. - sat(x / duration)).powi(2);
                a.move_by(mul(c.axis, distance * (advance(t) - advance(t - STEP))));
                a.crossing = true;
                if a.special(SHIFT) && !counter && last {
                    if let Some((from, to, _)) = self.slash.take() {
                        let first = sub(to, from);
                        let second = sub(a.p, c.start);
                        let perp = side(second);
                        let den = dot(first, perp);
                        if den.abs() > 0.01 {
                            let u = dot(sub(c.start, from), perp) / den;
                            let cross = offset(from, first, u);
                            if (0.0..=1.).contains(&u) && near_segment(c.start, a.p, cross) < 1. {
                                a.blast(cross, 95., 30., 0., RED);
                            }
                        }
                    } else {
                        self.slash = Some((c.start, a.p, a.time + 2.));
                    }
                }
                a.set(if counter { "saya-counter" } else { "saya-dash" }, u);
                if counter && (0.32..0.68).contains(&u) {
                    wings::heel(a, 2, u - STEP / duration);
                }
                wings::wake(a, old, t);
            }
            Guard => {
                a.set("saya-guard", u);
                a.meter("PARRY", 1. - u);
                wings::guard(a, t);
                // Contacts resolve after the movement pass. Keep the final
                // substep open so a strike exactly at 0.35s is still caught.
                if t > AIM_TIME + 0.00001 {
                    a.say("TOO EARLY");
                    self.cast = Some(Cast::new(a, Miss, c.axis));
                    return;
                }
            }
            Hold => {
                a.set("saya-glide", u);
                a.meter("HOVER", 1. - u);
                a.face(a.aim);
                a.fx.rim(a.chest(), 36., t * 7., 0.27, SILK, 0.51);
                if last {
                    self.cast = Some(Cast::new(a, Glide, a.steer()));
                    return;
                }
            }
            Glide => {
                a.set("saya-drift", u);
                a.move_by(mul(c.axis, 135. * (u - sat((t - STEP) / duration))));
                a.z = c.height * (1. - u * u);
                wings::wake(a, old, t);
                if last {
                    a.land_now();
                }
            }
            Grab => {
                let i = c.target.unwrap();
                if !a.hero_target(i)
                    || !a.clear(a.p, a.foes[i].p)
                    || dist(a.p, a.foes[i].p) > GRAB_REACH + 30.
                {
                    a.say("GRAB LOST");
                    return;
                }
                let p = a.foes[i].p;
                let aim = sub(a.goal, p);
                if len(aim) > 10. {
                    c.axis = dir(aim);
                }
                a.face(c.axis);
                a.set("saya-wheel", u * 0.57);
                if u > 0.76 {
                    wings::heel(a, 2, (u - STEP / duration) * 0.57);
                }
                a.meter("AIM KICK", 1. - u);
                a.crossing = true;
                wings::windup(a, p, c.axis);
                if last {
                    self.kick(a, i, c.axis);
                    self.cast = Some(Cast::new(a, Release, c.axis));
                    return;
                }
            }
            Release => {
                a.set("saya-wheel", 0.57 + u * 0.43);
                if u < 0.42 {
                    wings::heel(a, 2, 0.57 + (u - STEP / duration) * 0.43);
                }
            }
            Miss | MissDive => {
                a.set(
                    if c.kind == MissDive {
                        "saya-miss"
                    } else {
                        "saya-recover"
                    },
                    u,
                );
                a.meter("RECOVER", 1. - u);
            }
        }
        if !matches!(c.kind, Dive | Hold | Glide | Sweep) {
            a.fall(G);
        }
        if !last || c.kind == Guard {
            self.cast = Some(c);
        }
    }
    fn dive_target(a: &Arena, at: V, preview: bool) -> Option<usize> {
        (0..a.foes.len())
            .filter(|&i| {
                let f = a.foes[i];
                !f.structure
                    && f.p != duel::ABSENT
                    && (!preview || !f.hidden)
                    && f.z <= 66.
                    && dist(at, f.p) <= FOOT
                    && a.clear(at, f.p)
            })
            .min_by(|&i, &j| dist(at, a.foes[i].p).total_cmp(&dist(at, a.foes[j].p)))
    }
    fn remaining(&self) -> u32 {
        (2 + u32::from(self.wingbeat)).saturating_sub(self.steps.count_ones())
    }
    fn can_bounce(&self, i: usize) -> bool {
        (self.steps & (1 << i) == 0 && self.remaining() > 0) || self.marks & (1 << i) != 0
    }
    fn land_dive(&mut self, a: &mut Arena) {
        a.fx.shock(a.p, FOOT, RED, 0.22);
        if let Some(i) = Self::dive_target(a, a.p, false) {
            let damage = if a.hero_target(i) {
                a.foes[i].dives.hit()
            } else {
                NORMAL_DIVE
            };
            let mut damage = damage;
            if self.steps == 0 {
                damage += a.value(L) - NORMAL_DIVE;
            }
            if self.critical > 0. {
                damage *= 2.;
                self.critical = 0.;
            }
            if self.marks & (1 << i) != 0 {
                damage += 16.;
            }
            a.hit(i, damage, RED);
            if self.can_bounce(i) {
                self.marks &= !(1 << i);
                self.steps |= 1 << i;
                self.rebounds += 1;
                a.jump(LIFT);
                a.say(match (self.wingbeat, self.steps.count_ones()) {
                    (true, 1) => "BOUNCE  1/3",
                    (true, 2) => "BOUNCE  2/3",
                    (false, 1) => "BOUNCE  1/2",
                    _ => "FINAL DIVE",
                });
                a.fx.burst(a.feet(), 12, SILK, 129.);
                return;
            }
            if a.special(L) {
                for n in 0..self.steps.count_ones().min(2) {
                    a.extra_hit(i, 10., 0.055 * (n + 1) as f32, SILK);
                }
            }
            a.land_now();
            a.say("LANDED");
        } else {
            a.land_now();
            a.cd[L] = 0.32;
            a.total[L] = 0.32;
            a.say("MISSED");
            self.cast = Some(Cast::new(a, MissDive, a.aim));
        }
        self.steps = 0;
    }
    fn kick(&mut self, a: &mut Arena, i: usize, d: V) {
        let start = a.foes[i].p;
        self.releases += 1;
        a.say("BICYCLE KICK");
        a.fx.flash(pt(start, 36.), 31., SUN);
        a.fx.shock(start, 52., RED, 0.24);
        a.strike(
            i,
            a.value(R),
            RED,
            Strike::blow(d, 3, 0., KICK / tempo::court(1.)).once(crate::strike::Group::Bicycle),
        );
        if a.dueling {
            return;
        }
        // Fixed dummies show the projected route. In a live match the
        // physical flight, not this prediction, decides the bonus.
        let stop = a.reach(start, d, KICK, RADIUS);
        let other = (0..a.foes.len()).find(|&j| {
            j != i
                && a.hero_target(j)
                && dot(sub(a.foes[j].p, start), d) > 0.
                && near_segment(start, stop, a.foes[j].p) < 35.
        });
        let at = other.map_or(stop, |j| a.foes[j].p);
        a.fx.streak(pt(start, 32.), pt(at, 32.), 4., SILK, 0.94);
        if a.spar {
            a.foes[i].p = at;
            a.foes[i].vel = O;
        }
        if other.is_some() || dist(start, stop) < KICK - 1. {
            a.hit(i, 24., SILK);
            if let Some(j) = other {
                a.hit(j, 40., RED);
            }
        }
    }
    fn launch_fan(&mut self, a: &mut Arena, axis: V) {
        let start = a.chest();
        let height = a.target.map_or(34., |i| a.foes[i].body(35.)[2]);
        let slope = (height - start[2]) / dist(a.p, a.goal).clamp(38., FAN_REACH);
        self.tagged = 0;
        let n = a.value(B) as usize;
        self.shots = std::array::from_fn(|j| {
            if j >= n {
                return None;
            }
            let s = 0.254 * (j as f32 / (n - 1) as f32 - 0.5);
            Some(Feather {
                at: start,
                axis: dir(offset(axis, side(axis), s)),
                left: FAN_REACH,
                slope,
                spent: false,
            })
        });
    }
    fn advance_fan(&mut self, a: &mut Arena) {
        self.returning.retain_mut(|(p, mask, life)| {
            *life -= STEP;
            let to = a.chest();
            let gap = dist(xy(*p), a.p);
            let q = mix3(*p, to, (1230. * STEP / gap.max(1.)).min(1.));
            if !a.clear(xy(*p), xy(q)) {
                return false;
            }
            for i in 0..a.foes.len() {
                if a.enemy(i)
                    && *mask & (1 << i) == 0
                    && near_segment(xy(*p), xy(q), a.foes[i].p) <= 24.
                {
                    *mask |= 1 << i;
                    a.hit(i, 5., SILK);
                }
            }
            a.fx.piece(
                "saya-feather",
                q,
                1.,
                facing(towards(xy(*p), a.p)),
                WHITE,
                1.,
            );
            a.fx.streak(*p, q, 2.1, SILK, 0.88);
            *p = q;
            gap > 1230. * STEP && *life > 0.
        });
        for slot in &mut self.shots {
            let Some(mut f) = slot.take() else { continue };
            let delta = f.left.min(1230. * STEP);
            let p = pt(
                offset(xy(f.at), f.axis, delta),
                (f.at[2] + delta * f.slope).max(15.),
            );
            let (at, hit, wall) = if f.spent {
                let end = a.reach(xy(f.at), f.axis, delta, FEATHER_RADIUS);
                (pt(end, p[2]), None, dist(end, xy(p)) > 0.01)
            } else {
                a.trace_shot(f.at, p, FEATHER_RADIUS)
            };
            if let Some(i) = hit {
                let bit = 1 << i;
                let damage = if self.tagged & bit == 0 { 14. } else { 5. };
                self.tagged |= bit;
                a.strike(
                    i,
                    damage,
                    SILK,
                    Strike::blow(f.axis, 1, 0., 0.).once(crate::strike::Group::Feathers),
                );
                if !a.special(B) {
                    continue;
                }
                // Outbound damage still stops at the first hit. A returning
                // feather travels to its full reach before reversing.
                f.spent = true;
            }
            if wall || f.left <= delta {
                if a.special(B) {
                    self.returning.push((at, 0, 1.3));
                }
                if wall {
                    a.fx.burst(at, 6, RED, 96.);
                }
            } else {
                f.left -= delta;
                f.at = at;
                a.fx.piece(
                    "saya-feather",
                    raise(at, -3.),
                    1.,
                    facing(f.axis),
                    WHITE,
                    1.,
                );
                a.fx.streak(pt(offset(xy(at), f.axis, -26.), at[2]), at, 2.1, RED, 0.84);
                *slot = Some(f);
            }
        }
    }
}
pub(super) fn demo(k: &mut Keys, n: u32) {
    let t = n % 640;
    k.hero.dash = matches!(t, 7 | 371);
    k.skills[0] = t == 29;
    k.primary = matches!(t, 53 | 79 | 108 | 142 | 208 | 241 | 286);
    k.skills[2] = t == 184;
    k.hero.giant = t == 245;
    k.secondary = t == 319;
    k.hero.jump = matches!(t, 418 | 441);
    k.skills[1] = t == 523;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saya_dive_preview_matches_the_actual_tick_of_recovery() {
        for range in [60., 170., 220., 341., 360.] {
            let time = dive_time(range);
            for left in 1..=34 {
                let mut chain = DiveChain { hits: 2, left };
                let predicted = chain.on_landing(time);
                let mut elapsed = 0.;
                while elapsed + 1e-5 < time {
                    elapsed += STEP;
                    chain.tick();
                }
                assert_eq!(chain.hit(), predicted, "range {range} with {left} ticks");
            }
        }
    }

    #[test]
    fn saya_repeat_window_is_per_target_and_expires_at_144_ticks() {
        let mut a = DiveChain::default();
        let mut b = DiveChain::default();
        assert_eq!(a.hit(), 16.);
        assert_eq!(a.hit(), 16.);
        assert_eq!(b.hit(), 16.);
        for _ in 0..143 {
            a.tick();
            b.tick();
        }
        let mut just_before = a;
        assert_eq!(just_before.hit(), 11.);
        assert_eq!(b.hit(), 16.);
        a.tick();
        assert_eq!(a.signature(), 0);
        assert_eq!(a.hit(), 16.);
        // Neither the other target nor the expired chain consumes this reset.
        assert_eq!(a.hit(), 16.);
        assert_eq!(a.hit(), 11.);
        assert_eq!(b.hit(), 11.);
    }
}
