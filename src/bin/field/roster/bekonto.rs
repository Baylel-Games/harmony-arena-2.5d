//! Bekonto's Repeater, Impaler, Sun Hounds, net, trap network and Sky Volley.
use super::*;
mod web;
use web::Net;
pub(super) const INTERVAL: f32 = 0.31 / 0.70;
pub(super) const RELOAD: f32 = 1.15;
pub(super) const IMPALER_CD: f32 = 5.;
pub(super) const IMPALER_WALL: f32 = 9.36;
const MIN_DRAW_TIME: f32 = 0.12;
const FULL_DRAW_TIME: f32 = 0.8;
pub(super) const SKY_CD: f32 = 40.;
pub(super) const SKY_COUNT: usize = SHOTS.len();
pub(super) const JUMP_SPEED: f32 = 289.;
pub(super) const SKY_CANCEL_AFTER: f32 = 1.5;
const SKY_REPRESS_GAP: f32 = 0.35;
pub(super) const QUIVER_CAPACITY: usize = 11;
pub(super) const VENOM_DURATION: f32 = 3.;
const VENOM_INTERVAL: f32 = 0.5;
pub(super) const HOUND_CD: f32 = 16.;
pub(super) const HOUND_RANGE: f32 = tempo::court(4000.);
pub(super) const HOUND_LIFETIME: f32 = 7.;
pub(super) const HOUND_DAMAGE: f32 = 9.;
pub(super) const HOUND_COUNT: usize = 3;
pub(super) const HOUND_INTERVAL: f32 = 1.;
const HOUND_WINDUP: f32 = 0.20;
const HOUND_BITE: f32 = HOUND_WINDUP * 2.;
pub(super) const HOUND_ALERT_RANGE: f32 = 300.;
const HOUND_POUNCE_RANGE: f32 = 78.;
const HOUND_BITE_RANGE: f32 = 40.;
const HOUND_MAX_LEAD: f32 = 40.;
const HOUND_CRUISE: f32 = tempo::RUN * 1.25;
const HOUND_APPROACH_SCALE: f32 = 1.15;
pub(super) const ROLL_GAP: f32 = 0.75;
pub(super) const ROLL_RANGE: f32 = tempo::court(850.) * 1.30 * 1.10;
pub(super) const ROLL_CHARGES: usize = 3;
pub(super) const ROLL_HASTE: f32 = 1.3;
pub(super) const ROLL_HASTE_TIME: f32 = 1.;
pub(super) const ROLL_DURATION: f32 = 0.62;
pub(super) const ROLL_REFILL: f32 = 6.5;
pub(super) const NET_CD: f32 = 9.;
pub(super) const NET_HOLD: f32 = 1.8;
pub(super) const NET_DAMAGE: f32 = 9.;
pub(super) const NET_RANGE: f32 = tempo::SKILL_REACH;
const NET_RADIUS: f32 = tempo::court(380.);
pub(super) const TRAP_COUNT: usize = 7;
pub(super) const TRAP_CD: f32 = 12.;
pub(super) const TRAP_DAMAGE: f32 = 29.;
pub(super) const TRAP_RANGE: f32 = tempo::court(950.) * 1.30;
// Scale the hexagon, jaws and tripwires together to preserve the gaps.
const TRAP_SCALE: f32 = 1.25;
const TRAP_SPREAD: f32 = tempo::area(632.) * TRAP_SCALE;
const PLATE_RADIUS: f32 = tempo::area(154.) * TRAP_SCALE;
const WIRE: f32 = tempo::area(69.) * TRAP_SCALE;
pub(super) const TRAP_STUN: f32 = 0.91;
// Integrate the four keys of USwordHunterRollProfile. Sampling the
// difference of this integral scales travel speed with range at fixed duration.
fn roll_distance(time: f32) -> f32 {
    let t = sat(time / ROLL_DURATION);
    let load = t.min(0.28);
    let plant = (t - 0.64).max(0.);
    let area = load * (0.35 + 0.5 * 0.95 * load / 0.28) + 1.3 * (t - 0.28).max(0.)
        - 0.5 * 0.75 * plant * plant / 0.36;
    ROLL_RANGE * area / 1.032
}
const SHOTS: [&str; 5] = [
    "hunt-sky1",
    "hunt-sky2",
    "hunt-sky3",
    "hunt-sky4",
    "hunt-sky5",
];
#[derive(Copy, Clone, Default, PartialEq)]
pub(super) enum Tip {
    Poison,
    Frost,
    #[default]
    Blast,
}
impl Tip {
    pub(super) fn color(self) -> Tint {
        match self {
            Self::Poison => GREEN,
            Self::Frost => ICE,
            Self::Blast => AMBER,
        }
    }
    fn name(self) -> &'static str {
        match self {
            Self::Poison => "VENOM",
            Self::Frost => "FROST",
            Self::Blast => "BLAST",
        }
    }
}
#[derive(Copy, Clone)]
pub(super) enum Shot {
    Repeater,
    Impaler(f32),
    Sky,
}

impl Shot {
    fn from_draw(draw: f32, sky: bool) -> Self {
        if sky {
            Self::Sky
        } else if draw >= 0. {
            Self::Impaler(draw)
        } else {
            Self::Repeater
        }
    }

    pub(super) fn range(self) -> f32 {
        match self {
            Self::Repeater => tempo::RANGED_REACH,
            Self::Impaler(_) | Self::Sky => tempo::SKILL_REACH,
        }
    }

    // Apply the adjustment after tip rounding, including delayed venom.
    pub(super) fn impact(self, tip: Tip) -> (f32, f32) {
        let (base, multiplier) = match self {
            Self::Sky => (38., 0.65 * 0.70 * 0.90),
            Self::Impaler(draw) => (42. + 38. * draw, 0.52),
            Self::Repeater => (32., 0.52 * 0.85),
        };
        let scaled = match tip {
            Tip::Poison => (base * 0.8).round(),
            Tip::Frost => (base * 0.85).round(),
            Tip::Blast => base,
        };
        (scaled * multiplier, 3. * multiplier)
    }

    // Release on the first simulation tick after the minimum draw time.
    pub(super) fn minimum_draw() -> f32 {
        sat((MIN_DRAW_TIME / STEP).ceil() * STEP / FULL_DRAW_TIME)
    }
}

#[derive(Clone)]
struct Arrow {
    origin: V,
    range: f32,
    pos: Point,
    start: Point,
    to: Point,
    t: f32,
    duration: f32,
    tip: Tip,
    draw: f32,
    sky: Option<usize>,
    lost: bool,
    bend: V,
}
#[derive(Clone, Default)]
struct Venom {
    damage: f32,
    remaining: f32,
    next: f32,
}

impl Venom {
    fn apply(&mut self, damage: f32) {
        // Refresh a single poison without delaying a pending tick.
        if self.remaining == 0. {
            self.next = VENOM_INTERVAL;
        }
        self.remaining = VENOM_DURATION;
        self.damage = damage;
    }

    fn tick(&mut self) -> Option<f32> {
        if self.remaining == 0. {
            return None;
        }
        dec(&mut self.remaining);
        dec(&mut self.next);
        let damage = if self.next == 0. {
            self.next = VENOM_INTERVAL;
            Some(self.damage)
        } else {
            None
        };
        if self.remaining == 0. {
            *self = Self::default();
        }
        damage
    }
}

#[derive(Clone, Default)]
struct Status {
    bolts: usize,
    frost: usize,
    immune: f32,
    venom: Venom,
    wall: f32,
}
impl Status {
    fn tick(&mut self) -> Option<f32> {
        dec(&mut self.immune);
        dec(&mut self.wall);
        self.venom.tick()
    }
}
#[derive(Clone)]
struct Dog {
    p: V,
    last_seen: V,
    tracked: bool,
    age: f32,
    bite: f32,
    bite_cd: f32,
    slot: usize,
    axis: f32,
    bearing: f32,
    takeoff: V,
    strike: V,
    style: usize,
    pace: f32,
    heading: V,
    next_scan: f32,
    detour: bool,
    stride: f32,
    wake: std::collections::VecDeque<(f32, [Point; 2])>,
}
impl Dog {
    fn draw(&mut self, a: &mut Arena, id: &str, phase: f32, lift: f32) {
        let mut o = a.fx.pose(id, phase, pt(self.p, lift), self.axis, 1.);
        o.opacity = sat((HOUND_LIFETIME - self.age) * 3.);
        self.harness(&mut a.fx, id, phase, lift, o.opacity);
        a.fx.still.push(o);
        a.fx.ring(self.p, 14., GOLD, 0.63);
    }

    // Each harness leaves its own short wake in world coordinates. Pin
    // both ribbons to the sampled neck instead of the simulated root.
    fn harness(&mut self, fx: &mut Effects, id: &str, phase: f32, lift: f32, alpha: f32) {
        let neck = fx.socket(id, phase, pt(self.p, lift), self.axis, 1., 0);
        let chest = fx.socket(id, phase, pt(self.p, lift), self.axis, 1., 1);
        let normal = side(towards(xy(chest), xy(neck)));
        let pins = [-1., 1.].map(|sign| pt(offset(xy(neck), normal, sign * 8.3), neck[2] + 2.));
        let chase = if id == "hound-run" {
            sat(self.pace / (tempo::body(620.) * HOUND_APPROACH_SCALE))
        } else if self.bite > 0. {
            let t = 1. - self.bite / HOUND_BITE;
            smooth((t - 0.075) / 0.24) * (1. - smooth((t - 0.48) / 0.35))
        } else {
            0.
        };
        if chase < 0.025 {
            self.wake.clear()
        }
        while self
            .wake
            .front()
            .is_some_and(|(stamp, _)| self.age - stamp > 0.16)
        {
            self.wake.pop_front();
        }
        for (i, pin) in pins.into_iter().enumerate() {
            fx.orb(
                pin,
                1.9 + chase,
                if i == 0 { GOLD } else { SUN },
                alpha * (0.8 + 0.2 * chase),
            );
            let mut last = pin;
            for (stamp, pair) in self.wake.iter().rev() {
                let u = (self.age - stamp) / 0.16;
                let next = raise(pair[i], u * u * 4.);
                if dist(xy(next), xy(last)) > 30. {
                    break;
                }
                fx.streak(
                    last,
                    next,
                    2.4 - u,
                    if u < 0.35 { GOLD } else { AMBER },
                    alpha * chase * (1. - u * u) * 0.86,
                );
                last = next;
            }
        }
        if chase > 0.025
            && self
                .wake
                .back()
                .is_none_or(|(stamp, _)| self.age - stamp > 0.030)
        {
            self.wake.push_back((self.age, pins));
            fx.glow(neck, AMBER, 0.29 * chase);
        }
    }
    // Prefer the pack member's own side of an obstacle. A ray through
    // the centre alone isn't enough for paws to clear a masonry edge.
    fn approach(&mut self, a: &Arena, place: V, target: V) {
        let direct = towards(self.p, place);
        let remaining = dist(self.p, place);
        let gap = dist(self.p, target);
        if self.age >= self.next_scan {
            self.next_scan = self.age + 0.105;
            let probe = remaining.clamp(15., 77.);
            let free = |d: V| dist(self.p, a.reach(self.p, d, probe, 10.));
            self.detour = free(direct) < probe - 0.02;
            if self.detour {
                let flank = if self.slot == 0 { -1. } else { 1. };
                let mut best = f32::NEG_INFINITY;
                self.heading = O;
                for degrees in [25.0_f32, 52., 84., 116., 149., 178.] {
                    for sign in [flank, -flank] {
                        let test = polar(facing(direct) + sign * degrees.to_radians());
                        let room = free(test);
                        if room < 9. {
                            continue;
                        }
                        let score = room / probe
                            + dot(test, direct) * 0.56
                            + dot(test, polar(self.axis)) * 0.19
                            + if sign == flank { 0.24 } else { 0. };
                        if score > best {
                            best = score;
                            self.heading = test;
                        }
                    }
                    if best > 1.3 {
                        break;
                    }
                }
            }
        }
        if !self.detour {
            self.heading = direct;
        }
        let goal = if self.heading == O {
            towards(self.p, target)
        } else {
            self.heading
        };
        let aim = if !self.detour && gap < 72. {
            mix(goal, towards(self.p, target), 0.65)
        } else {
            goal
        };
        let delta = (facing(aim) - self.axis + PI).rem_euclid(TAU) - PI;
        self.axis += delta.clamp(-11. * STEP, 11. * STEP);
        // Stagger the flank speeds around the pack's mean.
        let cruise = HOUND_CRUISE * (1. + (self.slot as f32 - 1.) * 0.03);
        let near = tempo::body(410.) * HOUND_APPROACH_SCALE;
        let speed = if self.detour {
            cruise
        } else {
            // Braking outside pounce range lets fast runners stay just out of reach.
            near + (cruise - near) * smooth((gap - 55.) / (HOUND_POUNCE_RANGE - 55.))
        };
        let accel = tempo::body(7900.) * HOUND_APPROACH_SCALE * STEP;
        self.pace += (speed - self.pace).clamp(-accel, accel);
        let step = mul(self.heading, (STEP * self.pace).min(remaining));
        let p = a.walls.move_circle(self.p, step, 10., HEIGHT).pos;
        self.stride = (self.stride + dist(p, self.p) / 71.).fract();
        self.p = p;
    }
}
#[derive(Clone)]
struct Trap {
    at: V,
    t: f32,
    slot: usize,
    snap: Option<Snap>,
}
#[derive(Clone)]
struct Snap {
    strike: V,
    t: f32,
}
impl Trap {
    fn armed(&self) -> bool {
        self.snap.is_none() && (0.37..10.).contains(&self.t)
    }
    // Six spokes plus the perimeter, even when a wall removed a plate.
    fn wired(&self, other: &Self) -> bool {
        self.slot != other.slot
            && self.armed()
            && other.armed()
            && (self.slot == 0
                || other.slot == 0
                || matches!(self.slot.abs_diff(other.slot), 1 | 5))
    }
    fn senses(&self, p: V, plates: &[Self], a: &Arena) -> bool {
        if !self.armed() || dist(self.at, p) > TRAP_SPREAD * 0.5 + WIRE || !a.clear(self.at, p) {
            return false;
        }
        if dist(self.at, p) < PLATE_RADIUS {
            return true;
        }
        plates.iter().any(|other| {
            if !self.wired(other) {
                return false;
            }
            let edge = sub(other.at, self.at);
            let u = dot(sub(p, self.at), edge) / dot(edge, edge).max(0.001);
            (0.0..=0.5).contains(&u)
                && near_segment(self.at, other.at, p) < WIRE
                && a.clear(self.at, other.at)
        })
    }
}
#[derive(Clone)]
struct Roll {
    clip: &'static str,
    age: f32,
    d: V,
}
#[derive(Clone, Default)]
struct Sky {
    age: f32,
    last_r: f32,
    spent: usize,
    delay: f32,
    bank: Option<(f32, V, V)>,
    dropping: bool,
}
impl Sky {
    fn can_cancel(&self) -> bool {
        !self.dropping
            && self.age + 1e-5 >= SKY_CANCEL_AFTER
            && self.age - self.last_r + 1e-5 >= SKY_REPRESS_GAP
    }

    fn descend(&mut self, a: &mut Arena) {
        self.dropping = true;
        a.vz = -tempo::area(1250.);
    }
}
#[derive(Clone)]
pub(super) struct Hunter {
    pub(super) tip: Tip,
    pub(super) swap: f32,
    pub(super) ammo: usize,
    pub(super) rolls: usize,
    pub(super) refill: f32,
    haste: f32,
    roll: Option<Roll>,
    draw: Option<f32>,
    release: bool,
    kick: f32,
    queued: bool,
    raised: f32,
    pub(super) reload: f32,
    sky: Option<Sky>,
    bolts: Vec<Arrow>,
    status: [Status; MAX_TARGETS],
    before_hits: Vec<(usize, Status)>,
    pack: Vec<Dog>,
    hound_target: Option<usize>,
    nets: Vec<Net>,
    traps: Vec<Trap>,
    pub(super) normal_jumps: crate::HitMask,
    sprung_traps: u32,
    pub(super) shots: usize,
    pub(super) salvos: usize,
    pub(super) bites: usize,
}
impl Default for Hunter {
    fn default() -> Self {
        Self {
            tip: Tip::Blast,
            swap: 0.,
            ammo: QUIVER_CAPACITY,
            rolls: ROLL_CHARGES,
            refill: 0.,
            haste: 0.,
            roll: None,
            draw: None,
            release: false,
            kick: 0.,
            queued: false,
            raised: 0.,
            reload: 0.,
            sky: None,
            bolts: vec![],
            status: std::array::from_fn(|_| Status::default()),
            before_hits: Vec::new(),
            pack: vec![],
            hound_target: None,
            nets: Vec::new(),
            traps: vec![],
            normal_jumps: 0,
            sprung_traps: 0,
            shots: 0,
            salvos: 0,
            bites: 0,
        }
    }
}
impl Hunter {
    // Recasting Q can reuse a live slot without an absent frame. Sky arrows
    // finish their old arc harmlessly, just as when their target disappears.
    pub(super) fn retire_target(&mut self, slot: usize) {
        self.status[slot] = Status::default();
        if self.hound_target == Some(slot) {
            self.hound_target = None;
        }
        for bolt in &mut self.bolts {
            if bolt.sky == Some(slot) {
                bolt.lost = true;
            }
        }
    }

    pub(super) fn arrowhead(&self) -> Tip {
        self.tip
    }
    pub(super) fn action_detail(&self) -> [u32; 3] {
        [
            self.draw.is_some_and(|t| t > 0.13) as u32,
            (self.reload > 0.) as u32,
            self.sprung_traps,
        ]
    }
    pub(super) fn airborne_volley(&self) -> bool {
        self.sky
            .as_ref()
            .is_some_and(|sky| sky.age >= 0.60 && !sky.dropping)
    }
    pub(super) fn sky_trail(&self) -> Option<(Point, Point)> {
        self.bolts.iter().rev().find(|b| b.sky.is_some()).map(|b| {
            let f = sat(b.t / b.duration);
            let u = sat(f - 0.24);
            let mut p = mix3(b.start, b.to, u);
            let arc = (PI * u).sin();
            p[0] += b.bend[0] * arc;
            p[1] += b.bend[1] * arc;
            p[2] += 58. * arc;
            (p, b.pos)
        })
    }
    fn shoot(&mut self, a: &mut Arena, draw: f32, sky: Option<usize>, sign: f32) {
        let range = Shot::from_draw(draw, sky.is_some()).range();
        // Free shots pass through the aimed point. Do not correct a near
        // miss to the centre of a moving hero. Sky Volley keeps its marks.
        let aim = if a.unassisted && sky.is_none() {
            a.target
                .filter(|&i| dist(a.p, a.foes[i].p) <= range && a.clear(a.p, a.foes[i].p))
        } else {
            sky.or_else(|| a.first(a.p, a.aim, range, 3.))
        };
        let to = aim.map(|i| a.foes[i].body(41.)).unwrap_or_else(|| {
            if a.unassisted {
                pt(a.goal, 41.)
            } else {
                pt(a.reach(a.p, a.aim, range, 2.), 36.)
            }
        });
        let muzzle = a.socket(6);
        // Keep the near point of a shot in front of the hand even when a
        // close practice target stands inside the stylised weapon length.
        let start = if dist(xy(to), a.p) < dist(xy(muzzle), a.p) + 20. || !a.clear(a.p, xy(muzzle))
        {
            a.chest()
        } else {
            muzzle
        };
        // A normal bolt aims through the body at release. Stopping at that
        // point loses a retreating target even if it stays on the same ray.
        // Keep point-blank shots inside the contact radius and Sky Volley
        // on its own arc. Only the volley can follow a target in flight.
        let delta = sub(xy(to), xy(start));
        let through_body = sky.is_none() && aim.is_some() && len(delta) > 18.;
        let to = if through_body || (a.unassisted && aim.is_none()) {
            let axis = if dot(delta, a.aim) > 0. {
                dir(delta)
            } else {
                a.aim
            };
            let drop = start[2] - to[2];
            let slope = if through_body {
                drop / len(delta) // Preserve the angle to airborne targets.
            } else {
                drop.max(0.) / len(delta).max(16.)
            };
            // Intersect the actual muzzle ray with the circle around the
            // archer. This preserves off-centre aim without adding bow length.
            let delta = sub(xy(start), a.p);
            let along = dot(delta, axis);
            let limit = (range * range - dot(delta, delta) + along * along)
                .max(0.)
                .sqrt()
                - along;
            let travel = limit.min(start[2] / slope.max(0.001));
            pt(
                offset(xy(start), axis, travel),
                (start[2] - slope * travel).max(0.),
            )
        } else {
            to
        };
        let speed = if sky.is_some() {
            tempo::court(5900.)
        } else if draw >= 0. {
            tempo::court(9500. + draw * 4000.)
        } else {
            tempo::court(8200.)
        };
        let duration = dist(xy(start), xy(to)).hypot(start[2] - to[2]).max(12.) / speed;
        let bend = mul(side(towards(xy(start), xy(to))), sign * 110.);
        self.bolts.push(Arrow {
            origin: a.p,
            range,
            pos: start,
            start,
            to,
            t: 0.,
            duration,
            tip: self.tip,
            draw,
            sky,
            lost: false,
            bend,
        });
        self.shots += 1;
        a.fx.flash(start, 23. + draw.max(0.) * 19., self.tip.color());
        a.fx.burst(start, 6, self.tip.color(), 82.);
    }
    pub(super) fn reject_arrows(&mut self, slot: usize) {
        // All arrows against one hero resolve together. Restore the state
        // before the first hit, but let existing effects age for this step.
        if let Some((_, before)) = self.before_hits.iter().find(|(i, _)| *i == slot) {
            self.status[slot] = before.clone();
            self.status[slot].tick();
        }
    }

    fn flights(&mut self, a: &mut Arena) {
        self.before_hits.clear();
        self.bolts.retain_mut(|b| {
            let last = b.pos;
            b.t += STEP;
            let u = sat(b.t / b.duration);
            // Each volley arrow belongs to its own target, even in a duel
            // with summons. Extra (possibly retired) slots never change PvP.
            let mark = b.sky.filter(|_| a.dueling);
            if let Some(i) = b.sky {
                // In 1v1 Arena a hero already marked before Mirage keeps
                // the incoming arrow. Hidden units and deserted slots lose it.
                let duel_hero = a.arena_duel && a.hero_target(i);
                b.lost |= a.dueling && !duel_hero && a.foes[i].hidden;
                if !b.lost {
                    let target = a.foes[i].body(37.);
                    b.to = pt(limited(b.origin, xy(target), b.range), target[2]);
                }
            }
            let mut p = mix3(b.start, b.to, u);
            let bend = mul(b.bend, (PI * u).sin());
            p[0] += bend[0];
            p[1] += bend[1];
            if b.sky.is_some() {
                p[2] += 58. * (PI * u).sin()
            }
            let (p, hit, blocked) = a.trace_toward(last, p, 3., mark, Some((b.origin, b.range)));
            let hit = hit.filter(|_| !b.lost);
            let d = sub(xy(p), xy(last));
            b.pos = p;
            let color = b.tip.color();
            // The bolt grows as it clears the weapon. Its collision stays on the tip.
            let growth = smooth(dist(xy(b.start), xy(p)) / tempo::court(300.));
            let scale = (0.62 + 0.38 * growth)
                * if b.sky.is_some() {
                    1.28
                } else if b.draw >= 0. {
                    1.06 + 0.42 * b.draw
                } else {
                    0.88
                };
            let mut o =
                a.fx.obj("bolt", raise(p, -6. * scale), scale, facing(d), color, 1.);
            o.pitch = -(p[2] - last[2]).atan2(len(d));
            o.tilt_at = 4.;
            o.roll = 0.0001;
            a.fx.still.push(o);
            let tail = mix3(last, p, -((b.t / STEP - 1.).clamp(0., 4.)));
            a.fx.streak(tail, p, 6.8 * scale, color, 0.84);
            a.fx.streak(raise(tail, 2.), raise(p, 2.), 2.2 * scale, WHITE, 0.78);
            a.fx.glow(p, color, 0.65);
            if b.sky.is_some() || b.draw >= 0. {
                a.fx.star(p, 12. * scale, color, 0.86);
                a.fx.burst(last, 2, color, 77.);
            }
            if let Some(i) = hit {
                let st = &mut self.status[i];
                let (amount, venom) = Shot::from_draw(b.draw, b.sky.is_some()).impact(b.tip);
                if a.deflections.intercept(i, amount, xy(p)) {
                    return false;
                }
                if a.dueling && a.hero_target(i) {
                    self.before_hits.push((i, st.clone()));
                }
                let tangent = sub(xy(p), xy(last));
                let strike = if b.draw >= 0. {
                    Strike::blow(tangent, 3, 145., 700. + 1400. * b.draw)
                } else {
                    Strike::touch(tangent)
                };
                let frost = b.tip == Tip::Frost && !a.foes[i].structure && st.immune <= 0.;
                if frost {
                    st.frost = if a.foes[i].chill > 0. {
                        st.frost + 1
                    } else {
                        1
                    };
                }
                let freezes = frost && st.frost >= 4;
                let sound = match b.tip {
                    Tip::Frost if freezes => HitSound::Freeze,
                    Tip::Frost => HitSound::IceArrow,
                    Tip::Poison => HitSound::PoisonArrow,
                    Tip::Blast => HitSound::BlastArrow,
                };
                a.strike(i, amount, color, strike.sounding(sound).from(xy(last)));
                st.bolts += 1;
                if !a.foes[i].structure && st.bolts.is_multiple_of(2) {
                    a.foes[i].flinch = 0.19;
                    a.foes[i].tag("FLINCH", 0.43)
                }
                if b.draw >= 0. && !a.foes[i].structure {
                    a.push(i, towards(xy(b.start), xy(p)), 70. + 140. * b.draw);
                    st.wall = 0.76;
                }
                match b.tip {
                    Tip::Frost if frost => {
                        let f = &mut a.foes[i];
                        if freezes {
                            st.immune = 5.;
                            f.freeze = 1.;
                            f.chill = 0.;
                            f.slow = 0.;
                            st.frost = 0;
                            f.tag("FROZEN", 1.);
                            a.fx.debris("shard", pt(f.p, 13.), 15, WHITE, 101.);
                        } else {
                            f.tag("FROST", 1.8);
                            f.chill = 1.8;
                            f.slow = 0.15 * st.frost as f32;
                            a.fx.shock(f.p, 35., ICE, 0.32)
                        }
                    }
                    Tip::Poison if !a.foes[i].structure => {
                        st.venom.apply(venom);
                        a.foes[i].tag("POISON", VENOM_DURATION);
                    }
                    Tip::Blast => {
                        a.fx.shock(a.foes[i].p, 49. + 34. * b.draw.max(0.), AMBER, 0.17);
                        a.fx.burst(p, 16, GOLD, 148.);
                    }
                    _ => {}
                }
                a.fx.flash(p, 24. + scale * 9., color);
                return false;
            }
            if u >= 1. || blocked {
                a.fx.burst(p, 9, color, 65.);
                return false;
            }
            true
        });
        for (i, s) in self.status.iter_mut().take(a.foes.len()).enumerate() {
            if a.foes[i].p == duel::ABSENT {
                if s.bolts != 0
                    || s.frost != 0
                    || s.immune > 0.
                    || s.venom.remaining > 0.
                    || s.wall > 0.
                {
                    *s = Status::default();
                }
                continue;
            }
            if s.venom.remaining > 0. && pulse(a.time, 0.1) {
                a.fx.burst(a.foes[i].body(30.), 2, GREEN, 61.)
            }
            if let Some(damage) = s.tick() {
                let tick = Strike::touch(sub(a.foes[i].p, a.p)).sounding(HitSound::PoisonTick);
                a.strike(i, damage, GREEN, tick);
            }
            let f = a.foes[i];
            if s.wall > 0. && len(f.vel) > 4. && !a.free(f.p, 16.) {
                a.hit(i, IMPALER_WALL, AMBER);
                s.wall = 0.
            }
        }
    }
    fn hunt(&mut self, a: &mut Arena) {
        let target = a
            .target
            .filter(|&i| dist(a.p, a.foes[i].p) <= HOUND_RANGE)
            .or_else(|| a.first(a.p, a.aim, HOUND_RANGE, 62.));
        let Some(i) = target else {
            a.reject_cast("MARK A TARGET");
            return;
        };
        if !a.clear(a.p, a.foes[i].p) {
            a.casts.clear();
            return;
        }
        let d = towards(a.p, a.foes[i].p);
        a.start(C, HOUND_CD, "SUN HOUNDS");
        self.hound_target = Some(i);
        for j in 0..HOUND_COUNT {
            let p = offset(
                offset(a.p, d, if j == 1 { 32. } else { 7. }),
                side(d),
                (j as f32 - 1.) * 33.,
            );
            let p = a.walls.push_out(p, 12., HEIGHT);
            self.pack.push(Dog {
                p,
                age: 0.,
                last_seen: a.foes[i].p,
                tracked: true,
                slot: j,
                bite: 0.,
                bite_cd: 0.86 + 0.59 * (j + 1) as f32,
                axis: facing(d),
                bearing: facing(d),
                takeoff: p,
                strike: p,
                style: j,
                pace: 0.,
                heading: d,
                next_scan: 0.,
                detour: false,
                stride: j as f32 * 0.27,
                wake: std::collections::VecDeque::with_capacity(6),
            });
            a.fx.shock(p, 23., GOLD, 0.2);
            a.fx.burst(pt(p, 5.), 9, GOLD, 59.)
        }
    }

    fn quarry(&self, a: &Arena) -> Option<usize> {
        let current = self
            .hound_target
            .filter(|&i| a.foes.get(i).is_some_and(|foe| foe.p != duel::ABSENT));
        // A living hero keeps the entire pack, even while concealed or out of range.
        if current.is_some_and(|i| a.hero_target(i)) {
            return current;
        }
        // Any hound can spot a hero. Only look for another non-hero after a death.
        // Equal distances keep the earlier arena slot for deterministic replays.
        let nearest = |heroes: bool| {
            let mut slot = None;
            let mut best = f32::INFINITY;
            for (i, foe) in a.foes.iter().enumerate() {
                if foe.hidden || foe.p == duel::ABSENT || a.hero_target(i) != heroes {
                    continue;
                }
                for dog in &self.pack {
                    let gap = dist(dog.p, foe.p);
                    if gap <= HOUND_ALERT_RANGE && gap < best && a.clear(dog.p, foe.p) {
                        slot = Some(i);
                        best = gap;
                    }
                }
            }
            slot
        };
        nearest(true).or(current).or_else(|| nearest(false))
    }

    fn hounds(&mut self, a: &mut Arena) {
        if self.pack.is_empty() {
            return;
        }
        let quarry = self.quarry(a);
        let redirected = quarry != self.hound_target;
        self.hound_target = quarry;
        self.pack.retain_mut(|dog| {
            dog.age += STEP;
            if dog.age + STEP * 0.5 >= HOUND_LIFETIME {
                return false;
            }
            dec(&mut dog.bite_cd);
            let Some(i) = quarry else {
                dog.pace = 0.;
                dog.bite = 0.;
                dog.tracked = false;
                dog.draw(a, "hound-idle", (dog.age / 3.2).fract(), 0.);
                return true;
            };
            if redirected {
                // A committed bite and its velocity prediction belong to the old
                // target. The original attack timer and lifetime keep running.
                dog.bite = 0.;
                dog.tracked = false;
                dog.bearing = facing(towards(dog.p, a.foes[i].p));
                dog.next_scan = 0.;
            }
            let visible = !a.foes[i].hidden;
            let travel = if visible && dog.tracked {
                sub(a.foes[i].p, dog.last_seen)
            } else {
                O
            };
            dog.tracked = visible;
            if visible {
                dog.last_seen = a.foes[i].p;
            }
            let target = dog.last_seen;
            let d = towards(dog.p, target);
            let sign = dog.slot as f32 - 1.;
            // A stable bearing keeps a pack around the sides of a target.
            // Recomputing it from the dog's yaw caused the flanks to orbit.
            let place = a.walls.push_out(
                offset(target, polar(dog.bearing + sign * 1.22), -49.),
                10.,
                HEIGHT,
            );
            let gap = dist(dog.p, target);
            let in_reach = visible && !a.foes[i].above(tempo::MELEE_HEIGHT);
            // A ready hound can pounce immediately after catching up.
            if in_reach
                && gap < HOUND_POUNCE_RANGE
                && dog.bite_cd == 0.
                && dog.bite == 0.
                && a.clear(dog.p, target)
            {
                // Lead a fleeing target only along the attack axis. The landing
                // point stays fixed so a sidestep or a new wall can foil the bite.
                let lead = (dot(travel, d) * HOUND_WINDUP / STEP).clamp(0., HOUND_MAX_LEAD);
                dog.takeoff = dog.p;
                dog.strike = offset(target, d, lead - gap.min(22.));
                dog.axis = facing(d);
                dog.pace = 0.;
                dog.bite = HOUND_BITE;
                dog.bite_cd = HOUND_INTERVAL;
                dog.next_scan = 0.;
            }
            let (id, phase, lift) = if dog.bite > 0. {
                let t = HOUND_BITE - dog.bite + STEP;
                let phase = t / HOUND_BITE;
                let reach = smooth((phase - 0.06) / 0.44) * (1. - 0.76 * smooth((phase - 0.56) / 0.44));
                let at = mix(dog.takeoff, dog.strike, reach);
                let last = dog.p;
                dog.p = a.walls.move_circle(last, sub(at, last), 8., HEIGHT).pos;
                let lift = 13. * (PI * phase).sin().max(0.);
                if in_reach
                    && cross_at(t, HOUND_WINDUP)
                    && dist(dog.p, target) < HOUND_BITE_RANGE
                    && dot(polar(dog.axis), towards(dog.p, target)) > 0.29
                    && a.clear(dog.p, target)
                {
                    a.strike(
                        i,
                        HOUND_DAMAGE,
                        GOLD,
                        Strike::touch(sub(a.foes[i].p, dog.p))
                            .from(dog.p)
                            .sounding(HitSound::Hound),
                    );
                    self.bites += 1;
                    a.fx.piece("sweep", pt(target, 19.), 0.66, dog.axis, AMBER, 0.9);
                    a.fx.burst(pt(target, 22.), 11, AMBER, 91.);
                }
                let style = dog.style;
                dec(&mut dog.bite);
                if dog.bite <= 0. {
                    dog.style = (style + 1) % 3;
                }
                let bias = [-0.065, 0., 0.072][style];
                (
                    ["hound-bite", "hound-low", "hound-hook"][style],
                    phase + bias * (TAU * phase).sin(),
                    lift,
                )
            } else if gap > 55. || dist(place, dog.p) > 4. {
                dog.approach(a, place, target);
                if pulse(dog.age, 0.058) {
                    a.fx.burst(pt(dog.p, 3.), 2, AMBER, 41.)
                }
                ("hound-run", dog.stride, 0.)
            } else {
                dog.pace = 0.;
                let delta = (facing(d) - dog.axis + PI).rem_euclid(TAU) - PI;
                dog.axis += delta.clamp(-9.3 * STEP, 9.3 * STEP);
                ("hound-idle", (dog.age / 3.2).fract(), 0.)
            };
            dog.draw(a, id, phase, lift);
            true
        });
        if self.pack.is_empty() {
            self.hound_target = None;
        }
    }
    fn throws(&mut self, a: &mut Arena) {
        self.nets.retain_mut(|net| net.tick(a));
        self.steel(a);
    }
    fn steel(&mut self, a: &mut Arena) {
        const CLOSE: f32 = 0.144;
        for plate in &mut self.traps {
            plate.t += STEP;
        }
        for i in 0..a.foes.len() {
            let foe = &a.foes[i];
            // Silver Storm's first jump trips wires even at its apex.
            // Vault and Primal Leap clear them until touchdown.
            let clears_wire = if foe.form == Some(Boran) {
                self.normal_jumps & (1 << i) == 0 && foe.above(0.)
            } else {
                foe.above(tempo::FLOOR_HEIGHT)
            };
            if foe.structure || foe.ground_immune || clears_wire {
                continue;
            }
            let strike = foe.p;
            if let Some(n) = self
                .traps
                .iter()
                .position(|t| t.senses(strike, &self.traps, a))
            {
                let plate = &mut self.traps[n];
                plate.snap = Some(Snap { strike, t: 0. });
                // Only this plate and its wires are spent. Other plates
                // can still catch this hero, even in the same cast.
                self.sprung_traps += 1;
                // Resolve contact now. The closing jaws are visual only:
                // a running hero travels farther than the jaws during CLOSE.
                a.strike(
                    i,
                    TRAP_DAMAGE,
                    AMBER,
                    Strike::touch(sub(strike, a.p))
                        .from(plate.at)
                        .sounding(HitSound::Trap),
                );
                let victim = &mut a.foes[i];
                victim.stun = victim.stun.max(TRAP_STUN);
                victim.tag("STUNNED", victim.stun);
                a.fx.burst(pt(plate.at, 3.), 8, GOLD, 48.);
            }
        }
        // Break both ends of a live wire immediately, then reel the
        // sprung jaw towards the point of contact.
        for (i, t) in self.traps.iter().enumerate() {
            for other in &self.traps[..i] {
                if t.wired(other) && a.clear(t.at, other.at) {
                    a.fx.streak(pt(t.at, 2.), pt(other.at, 2.), 1.82, GOLD, 0.78);
                }
            }
        }
        self.traps.retain_mut(|plate| {
            if let Some(snap) = &mut plate.snap {
                snap.t += STEP;
                let u = sat(snap.t / CLOSE);
                let at = mix(plate.at, snap.strike, smooth(snap.t / 0.115));
                let lift = 5. * (u * PI).sin();
                let mut jaw = a.fx.obj(
                    "trap",
                    pt(at, lift),
                    (1.02 + 0.23 * (u * PI).sin()) * TRAP_SCALE,
                    0.,
                    WHITE,
                    sat((CLOSE + 1. - snap.t) * 7.),
                );
                jaw.pitch = smooth((snap.t - 0.065) / (CLOSE - 0.065)) * 0.8;
                jaw.tilt_at = 3.;
                a.fx.still.push(jaw);
                if cross_at(snap.t, CLOSE) {
                    a.fx.burst(pt(at, 6.), 13, AMBER, 135.);
                    a.fx.flash(pt(at, 6.), 21., GOLD);
                }
                return snap.t < CLOSE + 1.;
            }
            a.fx.piece(
                "trap",
                pt(plate.at, 0.),
                1.02 * TRAP_SCALE * smooth(plate.t / 0.37),
                0.,
                WHITE,
                1.,
            );
            a.fx.ring(
                plate.at,
                PLATE_RADIUS,
                if plate.armed() { AMBER } else { GOLD },
                0.76,
            );
            plate.t < 10.
        });
    }

    fn aerial(&mut self, a: &mut Arena) {
        let mut sky = self.sky.take().unwrap();
        // Use the time at the press, before advancing the simulation.
        // Early taps never queue a landing. A stream of taps stays locked out.
        if a.buttons.tap[R] {
            if sky.can_cancel() {
                sky.descend(a);
            }
            sky.last_r = sky.age;
        }
        sky.age += STEP;
        dec(&mut sky.delay);
        if sky.dropping {
            a.set("hunt-drop", sat((250. - a.z) / 250.));
            a.fall(G * 1.35);
            if a.z <= 0. {
                a.fx.burst(a.feet(), 31, GOLD, 139.);
                a.fx.shock(a.p, 89., GOLD, 0.35);
                return;
            }
        } else if sky.age < 0.6 {
            let u = sky.age / 0.60;
            a.set("hunt-rise", u);
            a.z = 250. * smooth(u);
            a.fx.ring(a.p, 62. * u, SUN, 1. - u);
            if pulse(sky.age, 0.042) {
                a.trail(GOLD, 0.47, 0.23)
            }
        } else {
            a.aimed();
            a.set("hunt-hover", (sky.age / 1.33).fract());
            let mut selected = vec![];
            for i in 0..a.foes.len() {
                let p = a.foes[i].p;
                // Sky Volley marks living enemies automatically. A structure
                // only receives its own arrow if the player points at it.
                if !a.foes[i].hidden
                    && (!a.foes[i].structure || a.target == Some(i))
                    && dist(a.p, p) <= Shot::Sky.range() + 0.001
                    && a.clear(a.p, p)
                {
                    selected.push(i);
                    a.fx.sight(p, 31., GOLD, -a.time * 2.);
                    a.fx.rim(pt(p, 47.), 24., a.time, 1., SUN, 0.77);
                }
            }
            if sky.spent < SKY_COUNT && sky.delay <= 0. && a.buttons.tap[L] && !selected.is_empty() {
                a.set(SHOTS[sky.spent], 0.22);
                for i in selected {
                    self.shoot(
                        a,
                        -1.,
                        Some(i),
                        if (sky.spent + i).is_multiple_of(2) {
                            1.
                        } else {
                            -1.
                        },
                    );
                }
                sky.spent += 1;
                sky.delay = 0.32;
                self.salvos += 1;
                if sky.spent == 3 {
                    // Lock both components on the third release. Changing
                    // aim during shots four and five cannot steer the bank.
                    let across = side(a.aim);
                    let sign = if dot(across, a.mv) < -0.35 { -1. } else { 1. };
                    let delta = offset(
                        mul(a.aim, tempo::court(400.)),
                        across,
                        sign * tempo::court(480.),
                    );
                    let end = a.reach(a.p, dir(delta), len(delta), RADIUS);
                    sky.bank = Some((0., a.p, end));
                }
            }
            if let Some((t, start, end)) = sky.bank {
                let u = smooth((t / 0.56 - 0.13) / 0.87);
                a.z = 250. - 85. * smooth((t / 0.56 - 0.06) / 0.81);
                a.p = mix(start, end, u);
                if t < 0.56 {
                    a.set("hunt-dive", u);
                    a.trail(GOLD, 0.23, 0.087)
                }
                sky.bank = Some((t + STEP, start, end));
            }
            if sky.delay > 0. && sky.spent > 0 {
                a.set(SHOTS[sky.spent - 1], 1. - sky.delay / 0.32)
            }
            let hint = if sky.can_cancel() { "R TO LAND" } else { "SKY VOLLEY" };
            a.meter(hint, (6.6 - sky.age) / 6.);
            if sky.age >= 6.6 || (sky.spent == SKY_COUNT && sky.delay < 0.067) {
                sky.descend(a);
            }
        }
        self.sky = Some(sky);
    }
    fn dodge(&mut self, a: &mut Arena) {
        let r = self.roll.as_mut().unwrap();
        r.age += STEP;
        let u = sat(r.age / ROLL_DURATION);
        let speed = roll_distance(r.age) - roll_distance(r.age - STEP);
        a.move_by(mul(r.d, speed));
        a.set(r.clip, u);
        a.immune = (0.09..0.36).contains(&r.age);
        if pulse(r.age, 0.049) {
            a.trail(GOLD, 0.43, 0.155);
            a.fx.burst(a.feet(), 4, GOLD, 67.)
        }
        if r.age >= ROLL_DURATION {
            self.roll = None;
            self.haste = ROLL_HASTE_TIME;
        }
    }
    pub(super) fn interrupt(&mut self) {
        self.roll = None;
        self.sky = None;
        self.draw = None;
        self.release = false;
        self.queued = false;
        self.raised = 0.;
        self.kick = 0.;
    }
    pub(super) fn step(&mut self, a: &mut Arena) {
        self.act(a);
        for net in &self.nets {
            net.leads(a);
        }
    }

    fn act(&mut self, a: &mut Arena) {
        self.flights(a);
        self.hounds(a);
        self.throws(a);
        for t in [&mut self.swap, &mut self.haste, &mut self.kick] {
            dec(t)
        }
        if self.rolls < ROLL_CHARGES {
            dec(&mut self.refill);
            if self.refill <= 0. {
                self.rolls += 1;
                self.refill = ROLL_REFILL;
            }
            if self.rolls == 0 && a.cd[SHIFT] <= self.refill {
                a.cd[SHIFT] = self.refill;
                a.total[SHIFT] = ROLL_REFILL;
            }
        }
        a.charges[SHIFT] = Some(self.rolls);
        if a.tumbling() {
            return;
        }
        if self.swap <= 0. && a.buttons.number > 0 && a.buttons.number <= 3 {
            let tip = [Tip::Poison, Tip::Frost, Tip::Blast][a.buttons.number as usize - 1];
            if self.tip != tip {
                self.tip = tip;
                self.swap = 1.5;
                a.say(tip.name())
            }
        }
        if self.roll.is_none() && self.sky.is_none() {
            if a.want(SHIFT) && self.rolls > 0 && a.z <= 0. {
                let d = a.steer();
                let forward = dot(d, a.aim);
                let clip = if forward > 0.56 {
                    "hunt-roll"
                } else if forward < -0.56 {
                    "hunt-back"
                } else if dot(d, side(a.aim)) > 0. {
                    "hunt-right"
                } else {
                    "hunt-left"
                };
                if self.rolls == ROLL_CHARGES {
                    self.refill = ROLL_REFILL;
                }
                self.rolls -= 1;
                self.draw = None;
                a.vel = O;
                a.aimed();
                self.roll = Some(Roll { clip, d, age: 0. });
                a.start(SHIFT, ROLL_GAP, "DODGE ROLL");
                a.charges[SHIFT] = Some(self.rolls);
            } else if a.want(R) {
                a.start(R, SKY_CD, "SKY VOLLEY");
                self.sky = Some(Sky::default());
                self.draw = None;
                a.vz = 0.;
                a.vel = O;
                a.fx.burst(a.feet(), 29, GOLD, 160.);
            }
        }
        if self.roll.is_some()
            || self.sky.is_some()
            || self.ammo == 0
            || self.draw.is_some()
            || a.want(B)
        {
            self.queued = false;
            self.raised = 0.;
        }
        if self.roll.is_some() {
            self.dodge(a);
            return;
        }
        if self.sky.is_some() {
            self.aerial(a);
            return;
        }
        if a.buttons.tap[JUMP] && (a.z <= 0. || !a.jump_used) {
            a.jump_used = a.z > 0.;
            a.jump(JUMP_SPEED);
            a.uses[JUMP] += 1;
        }
        if self.draw.is_none() && a.want(B) {
            self.draw = Some(0.);
            self.release = false;
        }
        // Only a new tap can buffer a bolt. Releasing a held trigger, rolling,
        // starting a different attack or running dry must not fire a stray shot.
        if self.ammo > 0
            && self.draw.is_none()
            && a.buttons.tap[L]
            && a.cd[L] <= 0.09
            && self.kick <= 0.
        {
            self.queued = true;
        }
        let trigger = a.buttons.fire || self.queued;
        if trigger {
            self.raised = (self.raised + STEP).min(0.11);
        } else if a.cd[L] <= INTERVAL - 0.09 {
            self.raised = 0.;
        }
        let aiming =
            self.draw.is_some() || self.kick > 0. || trigger || a.want(C) || a.want(Q) || a.want(E);
        a.walk(if self.haste > 0. { ROLL_HASTE } else { 1. }, !aiming);
        a.fall(G);
        if aiming {
            a.aimed()
        }
        if self.draw.is_some() {
            let t = self.draw.unwrap() + STEP;
            self.draw = Some(t);
            self.release |= !a.buttons.guard;
            let u = sat(t / FULL_DRAW_TIME);
            if t < 0.11 {
                a.set("hunt-raise", t / 0.11)
            } else {
                a.set("hunt-aim", (t * 0.3).fract())
            }
            let p = a.socket(6);
            let c = self.tip.color();
            a.meter("IMPALER", u);
            a.fx.star(p, 8. + 13. * u, c, 0.99);
            a.fx.rim(p, 21. - 11. * u, a.yaw, PI * 0.5, c, 0.95);
            if self.release && t >= MIN_DRAW_TIME {
                self.draw = None;
                self.kick = 0.26;
                a.start(B, IMPALER_CD, "IMPALER");
                self.shoot(a, u, None, 0.)
            }
            return;
        }
        if a.want(E) || a.want(Q) {
            self.queued = false;
        }
        if a.want(C) {
            self.hunt(a)
        }
        if a.want(Q) {
            a.set("hunt-fire", 0.21);
            let at = a.reach(
                a.p,
                towards(a.p, a.goal),
                dist(a.goal, a.p).min(NET_RANGE),
                2.,
            );
            // A late floor catch can overlap the next cast. Replacing a
            // still-open trap must not erase a captive's visible strands.
            self.nets.retain(Net::holding);
            let muzzle = a.socket(6);
            let start = if a.clear(a.p, xy(muzzle)) {
                muzzle
            } else {
                a.chest()
            };
            self.nets.push(Net::new(a.p, start, at, a.aim));
            self.kick = 0.23;
            a.start(Q, NET_CD, "HUNTER NET")
        } else if a.want(E) {
            let center = limited(a.p, a.goal, TRAP_RANGE);
            if a.free(center, 5.) && a.clear(a.p, center) {
                self.traps.clear();
                self.sprung_traps = 0;
                for i in 0..TRAP_COUNT {
                    let at = if i == 0 {
                        center
                    } else {
                        offset(
                            center,
                            polar(a.yaw + PI / 6. + PI * (i - 1) as f32 / 3.),
                            TRAP_SPREAD,
                        )
                    };
                    if a.free(at, 5.) && a.clear(center, at) {
                        self.traps.push(Trap {
                            at,
                            t: 0.,
                            slot: i,
                            snap: None,
                        })
                    }
                }
                self.kick = 0.24;
                a.start(E, TRAP_CD, "STEEL TRAPS")
            }
        }
        if self.kick > 0. {
            a.set("hunt-fire", sat(1. - self.kick / 0.29));
        } else if self.ammo == 0 {
            self.reload += STEP;
            a.set("hunt-reload", self.reload / RELOAD);
            a.meter("RELOAD", self.reload / RELOAD);
            if self.reload >= RELOAD {
                self.ammo = QUIVER_CAPACITY;
                self.reload = 0.
            }
        } else if trigger && self.raised < 0.11 {
            a.set("hunt-raise", self.raised / 0.11);
        } else if trigger && a.ready(L) {
            self.queued = false;
            a.set("hunt-fire", 0.14);
            self.shoot(a, -1., None, 0.);
            self.ammo -= 1;
            self.kick = 0.28;
            a.start(L, INTERVAL, "REPEATER")
        } else if trigger {
            a.set("hunt-aim", (a.time * 0.3).fract())
        } else if a.land > 0. && self.salvos > 0 && a.mv == O {
            a.set("hunt-kneel", 1. - a.land / 0.25)
        }
        if self.haste > 0. && a.mv != O && pulse(a.time, 0.1) {
            a.fx.burst(a.feet(), 3, GOLD, 48.)
        }
    }
    pub(super) fn info(&self) -> String {
        if let Some(s) = &self.sky {
            return format!("VOLLEY  {} / {SKY_COUNT}", SKY_COUNT - s.spent);
        }
        let cooldown = if self.swap > 0. {
            format!("  {:0.1}", self.swap)
        } else {
            String::new()
        };
        format!(
            "{} / {QUIVER_CAPACITY}   {}{}",
            self.ammo,
            self.tip.name(),
            cooldown
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{art, start};

    #[test]
    fn roll_haste_lasts_one_second_from_the_end_of_the_roll() {
        let (mut scene, mut field) = start();
        field.select(&mut scene, art(), Bekonto, true);
        let a = &mut field.roster.a;
        let hunter = &mut field.roster.hunter;
        a.walls = World::new(vec![]);
        a.mv = [1., 0.];
        a.buttons.tap[SHIFT] = true;
        for tick in 0..195 {
            a.fx.tick();
            hunter.step(a);
            a.buttons.tap[SHIFT] = false;
            match tick {
                73 => assert_eq!(hunter.haste, 0.),
                74 => assert_eq!(hunter.haste, 1.),
                75 => assert_eq!(a.total[SHIFT], 0.75),
                193 => {
                    assert!(hunter.haste > 0.);
                    assert!((len(a.vel) - a.speed * 1.3).abs() < 0.01);
                }
                194 => assert_eq!(hunter.haste, 0.),
                _ => {}
            }
        }
        assert_eq!(hunter.rolls, 2);
        for _ in 195..780 {
            a.fx.tick();
            hunter.step(a);
        }
        assert_eq!(hunter.rolls, 2);
        hunter.step(a);
        assert_eq!(hunter.rolls, 3);
    }

    #[test]
    fn steel_traps_clamp_the_center_and_scale_each_part_of_the_hexagon() {
        let (mut scene, mut field) = start();
        for (aim, range) in [(255., 255.), (450., 277.875)] {
            field.select(&mut scene, art(), Bekonto, true);
            let a = &mut field.roster.a;
            let hunter = &mut field.roster.hunter;
            a.aim = [1., 0.];
            a.goal = offset(a.p, a.aim, aim);
            a.buttons.tap[E] = true;
            hunter.step(a);
            let traps = &mut hunter.traps;
            assert_eq!(traps.len(), 7);
            let center = traps[0].at;
            assert!(dist(center, offset(a.p, a.aim, range)) < 0.001);
            for trap in traps.iter_mut() {
                if trap.slot != 0 {
                    assert!((dist(center, trap.at) - 126.4).abs() < 0.001);
                }
                trap.t = 0.4;
            }

            // Probe outward so another plate or a spoke cannot mask a miss.
            let outer = traps[1].at;
            let midpoint = mix(outer, traps[2].at, 0.5);
            let catches = |p| traps.iter().any(|trap| trap.senses(p, traps, a));
            for (p, width) in [(outer, 30.8), (midpoint, 13.8)] {
                let outward = towards(center, p);
                assert!(catches(offset(p, outward, width - 0.1)));
                assert!(!catches(offset(p, outward, width + 0.1)));
            }
        }
    }

    #[test]
    fn repeater_impaler_and_sky_volley_scale_their_own_impacts_and_venom() {
        let (mut scene, mut field) = start();
        for (tip, draw, sky, impact, tick) in [
            (Tip::Blast, -1., None, 14.144, 0.),
            (Tip::Frost, -1., None, 11.934, 0.),
            (Tip::Poison, -1., None, 11.492, 1.326),
            (Tip::Poison, 1., None, 33.28, 1.56),
            (Tip::Blast, -1., Some(1), 15.561, 0.),
            (Tip::Frost, -1., Some(1), 13.104, 0.),
            (Tip::Poison, -1., Some(1), 12.285, 1.2285),
        ] {
            field.select(&mut scene, art(), Bekonto, true);
            let a = &mut field.roster.a;
            let hunter = &mut field.roster.hunter;
            a.aim = towards(a.p, a.foes[1].p);
            hunter.tip = tip;
            hunter.shoot(a, draw, sky, 0.);
            for frame in 1..=435 {
                a.fx.tick();
                hunter.flights(a);
                if frame == 40 {
                    assert_eq!(a.foes[1].hit_count, 1);
                    assert!((a.foes[1].damage - impact).abs() < 0.001);
                }
            }
            assert!((a.foes[1].damage - (impact + 6. * tick)).abs() < 0.001);
        }
    }

    #[test]
    fn venom_arrows_refresh_without_stacking_or_skipping_ticks() {
        let (mut scene, mut field) = start();
        field.select(&mut scene, art(), Bekonto, true);
        let a = &mut field.roster.a;
        let hunter = &mut field.roster.hunter;
        a.aim = towards(a.p, a.foes[1].p);
        hunter.tip = Tip::Poison;
        let mut ticks = Vec::new();
        for frame in 0..700 {
            if matches!(frame, 0 | 80 | 160 | 260) {
                hunter.shoot(a, -1., None, 0.);
            }
            a.fx.tick();
            let before = a.foes[1].hit_count;
            hunter.flights(a);
            if a.foes[1].hit_count > before && a.foes[1].latest_sound == HitSound::PoisonTick {
                ticks.push((frame, a.foes[1].latest));
            }
        }
        // The fourth arrow refreshes the duration between ticks four and five.
        assert_eq!(a.foes[1].hit_count, 14);
        assert_eq!(ticks.len(), 10);
        for (i, &(frame, damage)) in ticks.iter().enumerate() {
            assert_eq!(frame, ticks[0].0 + 60 * i);
            assert!((damage - 1.326).abs() < 0.001);
        }
        assert_eq!(a.foes[0].damage, 0.);
    }

    #[test]
    fn venom_uses_the_latest_arrow_for_three_seconds_after_refresh() {
        let mut venom = Venom::default();
        venom.apply(1.326);
        for _ in 0..55 {
            assert_eq!(venom.tick(), None);
        }
        venom.apply(1.56);
        for frame in 1..=360 {
            let damage = venom.tick();
            if frame % 60 == 5 {
                assert_eq!(damage, Some(1.56));
            } else {
                assert_eq!(damage, None);
            }
            assert_eq!(venom.remaining > 0., frame < 360);
        }
        venom.apply(1.326);
        assert_eq!(venom.damage, 1.326);
        assert_eq!(venom.next, 0.5);
    }

    #[test]
    fn hounds_leave_a_minion_for_the_first_visible_hero_and_keep_the_lock() {
        let (mut scene, mut field) = start();
        field.select(&mut scene, art(), Bekonto, true);
        let a = &mut field.roster.a;
        let hunter = &mut field.roster.hunter;
        a.walls = World::new(vec![]);
        a.dueling = true;
        a.target = Some(1);
        a.foes[1].p = add(a.p, [200., 0.]);
        a.foes[1].form = None;
        a.foes[1].lane_unit = true;
        a.foes[0].form = Some(Scorch);
        hunter.hunt(a);
        // Only one flanker sees the hero at the detection boundary.
        a.foes[0].p = add(hunter.pack[0].p, [0., 301.]);
        assert_eq!(hunter.quarry(a), Some(1));
        a.foes[0].p = add(hunter.pack[0].p, [0., 300.]);
        a.foes[0].hidden = true;
        assert_eq!(hunter.quarry(a), Some(1));
        a.foes[0].hidden = false;
        hunter.hounds(a);
        assert_eq!(hunter.hound_target, Some(0));
        assert!(hunter.pack.iter().all(|dog| dog.last_seen == a.foes[0].p));

        let mut rival = a.foes[0];
        rival.p = add(hunter.pack[1].p, [20., 0.]);
        a.foes.push(rival);
        a.foes[0].p = add(a.p, [600., 0.]);
        a.foes[0].hidden = true;
        hunter.hounds(a);
        assert_eq!(hunter.hound_target, Some(0));
        assert!(hunter.pack.iter().all(|dog| dog.last_seen != a.foes[0].p));
        a.foes[0].p = duel::ABSENT;
        hunter.hounds(a);
        assert_eq!(hunter.hound_target, Some(2));
        a.foes[2].p = duel::ABSENT;
        hunter.hounds(a);
        assert_eq!(hunter.hound_target, Some(1));
    }

    #[test]
    fn hounds_wait_after_a_death_and_reacquire_without_extending_their_life() {
        let (mut scene, mut field) = start();
        field.select(&mut scene, art(), Bekonto, true);
        let a = &mut field.roster.a;
        let hunter = &mut field.roster.hunter;
        a.walls = World::new(vec![]);
        a.target = Some(1);
        hunter.hunt(a);
        a.foes[1].p = duel::ABSENT;
        a.foes[0].p = duel::ABSENT;
        for _ in 0..360 {
            a.fx.tick();
            hunter.hounds(a);
        }
        assert_eq!(hunter.pack.len(), 3);
        assert_eq!(hunter.hound_target, None);
        assert_eq!(hunter.bites, 0);
        a.foes[0].p = add(a.p, [125., 0.]);
        for _ in 360..839 {
            a.fx.tick();
            hunter.hounds(a);
        }
        assert_eq!(hunter.hound_target, Some(0));
        assert!(hunter.bites > 0);
        hunter.hounds(a);
        assert!(hunter.pack.is_empty());
        assert_eq!(hunter.hound_target, None);
    }

    #[test]
    fn a_replaced_summon_does_not_inherit_the_old_bite_or_reset_its_timer() {
        let (mut scene, mut field) = start();
        field.select(&mut scene, art(), Bekonto, true);
        let a = &mut field.roster.a;
        let hunter = &mut field.roster.hunter;
        a.walls = World::new(vec![]);
        a.dueling = true;
        a.target = Some(1);
        a.foes[0].p = duel::ABSENT;
        a.foes[1].form = None;
        a.foes[1].p = add(a.p, [86., 0.]);
        hunter.hunt(a);
        hunter.pack[1].bite_cd = 0.;
        hunter.hounds(a);
        assert!(hunter.pack[1].bite > 0.);
        hunter.retire_target(1);
        for _ in 0..30 {
            a.fx.tick();
            hunter.hounds(a);
        }
        assert_eq!(hunter.hound_target, Some(1));
        assert_eq!(hunter.pack.len(), 3);
        assert_eq!(hunter.bites, 0);
        assert!((hunter.pack[1].bite_cd - 0.75).abs() < 0.001);
    }

    #[test]
    fn hounds_average_a_quarter_above_hero_run_speed_on_an_open_path() {
        let (mut scene, mut field) = start();
        field.select(&mut scene, art(), Bekonto, true);
        let a = &mut field.roster.a;
        let hunter = &mut field.roster.hunter;
        a.target = Some(1);
        a.foes[1].p = add(a.p, [420., 0.]);
        hunter.hunt(a);
        for _ in 0..24 {
            a.fx.tick();
            hunter.hounds(a);
        }
        assert_eq!(hunter.pack.len(), 3);
        let mean = hunter.pack.iter().map(|dog| dog.pace).sum::<f32>() / 3.;
        assert!((mean - tempo::RUN * 1.25).abs() < 0.001);
        for (dog, speed) in hunter.pack.iter().zip([291., 300., 309.]) {
            assert!((dog.pace - speed).abs() < 0.001);
        }
    }

    #[test]
    fn hounds_expire_after_seven_seconds_without_extra_bites() {
        let (mut scene, mut field) = start();
        field.select(&mut scene, art(), Bekonto, true);
        let a = &mut field.roster.a;
        let hunter = &mut field.roster.hunter;
        a.target = Some(1);
        hunter.hunt(a);
        assert_eq!(a.cd[C], 16.);
        for _ in 0..839 {
            a.fx.tick();
            hunter.hounds(a);
        }
        assert_eq!(hunter.pack.len(), 3);
        let bites = hunter.bites;
        assert_eq!(bites, 16);
        assert_eq!(a.foes[1].damage, 9. * bites as f32);
        hunter.hounds(a);
        assert!(hunter.pack.is_empty());
        for _ in 0..360 {
            hunter.hounds(a);
        }
        assert_eq!(hunter.bites, bites);
    }

    #[test]
    fn hound_hits_after_a_fifth_of_a_second_and_repeats_every_second() {
        let (mut scene, mut field) = start();
        field.select(&mut scene, art(), Bekonto, true);
        let a = &mut field.roster.a;
        let hunter = &mut field.roster.hunter;
        a.walls = World::new(vec![]);
        a.target = Some(1);
        a.foes[1].p = add(a.p, [300., 0.]);
        hunter.hunt(a);
        hunter.pack.truncate(1);
        let dog = &mut hunter.pack[0];
        dog.bite_cd = 0.;
        dog.p = add(a.foes[1].p, [-77., 0.]);
        for frame in 1..=144 {
            a.fx.tick();
            hunter.hounds(a);
            assert_eq!(hunter.bites, usize::from(frame >= 24) + usize::from(frame == 144));
        }
        assert_eq!(a.foes[1].damage, 18.);
    }

    #[test]
    fn hounds_catch_runners_at_slow_normal_and_fast_hero_speeds() {
        for speed in [216., 240., 252.] {
            let (mut scene, mut field) = start();
            field.select(&mut scene, art(), Bekonto, true);
            let a = &mut field.roster.a;
            let hunter = &mut field.roster.hunter;
            a.walls = World::new(vec![]);
            a.target = Some(1);
            let start = add(a.p, [300., 0.]);
            a.foes[1].p = start;
            hunter.hunt(a);
            for frame in 1..=840 {
                a.foes[1].p = add(start, [frame as f32 * STEP * speed, 0.]);
                a.fx.tick();
                hunter.hounds(a);
            }
            println!("runner at {speed}, {} bites, {} damage", hunter.bites, a.foes[1].damage);
            assert!((3..=16).contains(&hunter.bites), "runner at {speed}, {} bites", hunter.bites);
            assert_eq!(a.foes[1].damage, 9. * hunter.bites as f32);
        }
    }

    #[test]
    fn a_ready_hound_waits_for_sight_and_does_not_predict_across_invisibility() {
        let (mut scene, mut field) = start();
        field.select(&mut scene, art(), Bekonto, true);
        let a = &mut field.roster.a;
        let hunter = &mut field.roster.hunter;
        a.walls = World::new(vec![]);
        a.target = Some(1);
        hunter.hunt(a);
        hunter.pack.truncate(1);
        a.foes[1].hidden = true;
        for _ in 0..240 {
            a.fx.tick();
            hunter.hounds(a);
        }
        assert_eq!(hunter.bites, 0);
        a.foes[1].hidden = false;
        let p = hunter.pack[0].p;
        a.foes[1].p = add(p, [65., 0.]);
        hunter.hounds(a);
        assert!(dist(hunter.pack[0].strike, add(p, [43., 0.])) < 0.001);
    }
}
