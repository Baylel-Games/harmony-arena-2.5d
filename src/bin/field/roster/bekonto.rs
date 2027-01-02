//! Bekonto's Repeater, Impaler, Sun Hounds, net, trap network and Sky Volley.
use super::*;
mod web;
use web::Net;
const INTERVAL: f32 = 0.31 / 0.70;
const HOUND_LIFETIME: f32 = 9.25 * 0.67;
const HOUND_RUN_SCALE: f32 = 1.15;
const ROLL_RANGE: f32 = tempo::court(850.);
const NET_RANGE: f32 = tempo::SKILL_REACH;
const NET_RADIUS: f32 = tempo::court(380.);
const TRAP_RANGE: f32 = tempo::court(950.) * 1.30;
// Scale the hexagon, jaws and tripwires together to preserve the gaps.
const TRAP_SCALE: f32 = 1.25;
const TRAP_SPREAD: f32 = tempo::area(632.) * TRAP_SCALE;
const PLATE_RADIUS: f32 = tempo::area(154.) * TRAP_SCALE;
const WIRE: f32 = tempo::area(69.) * TRAP_SCALE;
// Integrate the four keys of USwordHunterRollProfile. Sampling the
// difference of this integral keeps the final step inside the 8.5 m roll.
fn roll_distance(time: f32) -> f32 {
    let t = sat(time / 0.62);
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
    hit: crate::HitMask,
    bonus: f32,
    finisher: bool,
}
#[derive(Clone, Default)]
struct Status {
    bolts: usize,
    hunted: f32,
    frost: usize,
    immune: f32,
    poison: usize,
    venom: f32,
    next: f32,
    wall: f32,
}
#[derive(Clone)]
struct Dog {
    p: V,
    target: usize,
    last_seen: V,
    adaptive: bool,
    lost: bool,
    new_prey: bool,
    age: f32,
    bite: f32,
    next: f32,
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
    // Each harness leaves its own short wake in world coordinates. Pin
    // both ribbons to the sampled neck instead of the simulated root.
    fn harness(&mut self, fx: &mut Effects, id: &str, phase: f32, lift: f32, alpha: f32) {
        let neck = fx.socket(id, phase, pt(self.p, lift), self.axis, 1., 0);
        let chest = fx.socket(id, phase, pt(self.p, lift), self.axis, 1., 1);
        let normal = side(towards(xy(chest), xy(neck)));
        let pins = [-1., 1.].map(|sign| pt(offset(xy(neck), normal, sign * 8.3), neck[2] + 2.));
        let chase = if id == "hound-run" {
            sat(self.pace / (tempo::body(620.) * HOUND_RUN_SCALE))
        } else if self.bite > 0. {
            let t = 0.60 - self.bite;
            smooth((t - 0.045) / 0.145) * (1. - smooth((t - 0.29) / 0.21))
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
        let cruise = tempo::body(815. + self.slot as f32 * 24.) * HOUND_RUN_SCALE;
        let near = tempo::body(410.) * HOUND_RUN_SCALE;
        let speed = if self.detour {
            cruise
        } else {
            near + (cruise - near) * smooth((gap - 55.) / 45.)
        };
        // Keep the time to reach full speed and the braking time unchanged.
        let accel = tempo::body(7900.) * HOUND_RUN_SCALE * STEP;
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
    spent: usize,
    limit: usize,
    delay: f32,
    bank: Option<(f32, V, V)>,
    dropping: bool,
}
#[derive(Clone)]
pub(super) struct Hunter {
    pub(super) tip: Tip,
    pub(super) swap: f32,
    pub(super) ammo: usize,
    pub(super) rolls: usize,
    pub(super) refill: f32,
    haste: f32,
    repeater: usize,
    previous: Option<Tip>,
    switch_cd: f32,
    roll_burst: bool,
    jump_bonus: f32,
    air_draw: bool,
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
    pack: Vec<Dog>,
    nets: Vec<Net>,
    traps: Vec<Trap>,
    trapped: crate::HitMask,
    pub(super) shots: usize,
    pub(super) salvos: usize,
    pub(super) bites: usize,
}
impl Default for Hunter {
    fn default() -> Self {
        Self {
            tip: Tip::Blast,
            swap: 0.,
            ammo: 9,
            rolls: 3,
            refill: 0.,
            haste: 0.,
            repeater: 0,
            previous: None,
            switch_cd: 0.,
            roll_burst: false,
            jump_bonus: 0.,
            air_draw: false,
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
            pack: vec![],
            nets: Vec::new(),
            traps: vec![],
            trapped: 0,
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
        self.trapped &= !(1 << slot);
        self.pack.retain_mut(|dog| {
            if dog.target != slot {
                return true;
            }
            dog.lost = true;
            dog.adaptive
        });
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
            self.trapped.count_ones(),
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
        let range = if sky.is_some() || draw >= 0. {
            tempo::SKILL_REACH
        } else {
            tempo::RANGED_REACH
        };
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
        let to = if a.unassisted && aim.is_none() {
            // Aim through the estimated point at chest height, then keep
            // flying straight to the ground or range limit. The muzzle can
            // be higher than a hero's head. No target is read in flight.
            let delta = sub(xy(to), xy(start));
            let axis = if dot(delta, a.aim) > 0. {
                dir(delta)
            } else {
                a.aim
            };
            let slope = (start[2] - to[2]).max(0.) / len(delta).max(16.);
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
        let to = if a.special(B) && draw >= 1. {
            let axis = towards(xy(start), xy(to));
            let end = a.reach(
                xy(start),
                axis,
                (range - dot(sub(xy(start), a.p), axis)).max(1.),
                3.,
            );
            pt(end, to[2])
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
            hit: 0,
            bonus: std::mem::take(&mut self.jump_bonus),
            finisher: false,
        });
        self.shots += 1;
        a.fx.flash(start, 23. + draw.max(0.) * 19., self.tip.color());
        a.fx.burst(start, 6, self.tip.color(), 82.);
    }
    fn repeater_shot(&mut self, a: &mut Arena) {
        self.repeater += 1;
        self.shoot(a, -1., None, 0.);
        let extra = if self.repeater.is_multiple_of(4) {
            a.value(L) as usize
        } else {
            0
        };
        let count = extra
            + if std::mem::take(&mut self.roll_burst) {
                2
            } else {
                0
            };
        for n in 0..count {
            let sign = if n % 2 == 0 { -1. } else { 1. };
            self.shoot(a, -1., None, sign * (0.14 + n as f32 * 0.04));
        }
    }

    fn flights(&mut self, a: &mut Arena) {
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
            let piercing = b.draw >= 1. && a.special(B);
            let (p, hit, blocked) = if piercing {
                let v = sub(xy(p), xy(last));
                let stop = a.reach(xy(last), dir(v), len(v), 3.);
                (pt(stop, p[2]), None, dist(stop, xy(p)) > 0.01)
            } else {
                a.trace_toward(last, p, 3., mark, Some((b.origin, b.range)))
            };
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
            for i in 0..a.foes.len() {
                if piercing {
                    let foe = &a.foes[i];
                    if b.hit & (1 << i) != 0
                        || !a.enemy(i)
                        || near_segment(xy(last), xy(p), foe.p) > 18.
                        || p[2] + 3. < foe.z
                        || p[2] > foe.body(66.)[2] + 3.
                        || !a.clear(xy(last), foe.p)
                    {
                        continue;
                    }
                    b.hit |= 1 << i;
                } else if hit != Some(i) {
                    continue;
                }
                let st = &mut self.status[i];
                let sky = b.sky.is_some();
                // Apply the Repeater adjustment after tip rounding, including
                // delayed venom. Sky Volley also uses a negative draw value.
                let (base, multiplier) = if sky {
                    (38., 0.65 * 0.70 * 0.90)
                } else if b.draw >= 0. {
                    (42. + 38. * b.draw, 0.52)
                } else {
                    (32., 0.52 * 0.85)
                };
                let scaled = match b.tip {
                    Tip::Poison => (base * 0.8).round(),
                    Tip::Frost => (base * 0.85).round(),
                    Tip::Blast => base,
                };
                let hybrid = self
                    .previous
                    .filter(|&tip| tip != b.tip && self.switch_cd <= 0.);
                let scaled = if hybrid == Some(Tip::Blast) {
                    base
                } else {
                    scaled
                };
                let amount = scaled * multiplier
                    + b.bonus
                    + if b.draw >= 1. { a.value(B) } else { 0. }
                    + if st.hunted > 0. { 6. } else { 0. };
                if a.deflections.intercept(i, amount, xy(p)) {
                    return false;
                }
                let tangent = sub(xy(p), xy(last));
                let strike = if b.draw >= 0. {
                    Strike::blow(tangent, 3, 145., 700. + 1400. * b.draw)
                } else {
                    Strike::touch(tangent)
                };
                if hybrid.is_some() {
                    self.previous = None;
                    self.switch_cd = 3.;
                }
                let frost = (b.tip == Tip::Frost || hybrid == Some(Tip::Frost))
                    && !a.foes[i].structure
                    && st.immune <= 0.;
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
                for tip in [Some(b.tip), hybrid].into_iter().flatten() {
                    match tip {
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
                            if st.poison == 0 {
                                st.next = 0.5
                            }
                            st.poison = 6;
                            st.venom = 3. * multiplier;
                            a.foes[i].tag("POISON", 3.);
                        }
                        Tip::Blast => {
                            a.fx.shock(a.foes[i].p, 49. + 34. * b.draw.max(0.), AMBER, 0.17);
                            a.fx.burst(p, 16, GOLD, 148.);
                        }
                        _ => {}
                    }
                }
                if b.finisher {
                    a.extra_hit(i, 18., 0.5, GOLD);
                }
                a.fx.flash(p, 24. + scale * 9., color);
                if !piercing {
                    return false;
                }
            }
            if u >= 1. || blocked {
                if piercing {
                    a.blast(xy(p), 103., 24., 0., GOLD);
                }
                a.fx.burst(p, 9, color, 65.);
                return false;
            }
            true
        });
        for (i, s) in self.status.iter_mut().take(a.foes.len()).enumerate() {
            if a.foes[i].p == duel::ABSENT {
                if s.bolts != 0 || s.frost != 0 || s.immune > 0. || s.poison != 0 || s.wall > 0. {
                    *s = Status::default();
                }
                self.trapped &= !(1 << i);
                continue;
            }
            dec(&mut s.hunted);
            dec(&mut s.immune);
            dec(&mut s.next);
            dec(&mut s.wall);
            if s.poison > 0 {
                if s.next <= 0. {
                    s.next = 0.5;
                    s.poison -= 1;
                    let tick = Strike::touch(sub(a.foes[i].p, a.p)).sounding(HitSound::PoisonTick);
                    a.strike(i, s.venom, GREEN, tick);
                }
                if pulse(a.time, 0.1) {
                    a.fx.burst(a.foes[i].body(30.), 2, GREEN, 61.)
                }
            }
            let f = a.foes[i];
            if s.wall > 0. && len(f.vel) > 4. && !a.free(f.p, 16.) {
                a.hit(i, 9.36, AMBER);
                s.wall = 0.
            }
        }
    }
    fn hunt(&mut self, a: &mut Arena) {
        let target = a
            .target
            .filter(|&i| dist(a.p, a.foes[i].p) <= tempo::court(4000.))
            .or_else(|| a.first(a.p, a.aim, tempo::court(4000.), 62.));
        let Some(i) = target else {
            a.reject_cast("MARK A TARGET");
            return;
        };
        if !a.clear(a.p, a.foes[i].p) {
            a.casts.clear();
            return;
        }
        let d = towards(a.p, a.foes[i].p);
        a.start(C, 16., "SUN HOUNDS");
        let count = a.value(C) as usize;
        for j in 0..count {
            let p = offset(
                offset(a.p, d, if j == count / 2 { 32. } else { 7. }),
                side(d),
                (j as f32 - (count - 1) as f32 * 0.5) * 33.,
            );
            let p = a.walls.push_out(p, 12., HEIGHT);
            self.pack.push(Dog {
                p,
                age: 0.,
                target: i,
                last_seen: a.foes[i].p,
                adaptive: a.special(C),
                lost: false,
                new_prey: false,
                slot: j,
                bite: 0.,
                next: 0.86 + 0.59 * (j + 1) as f32,
                axis: facing(d),
                bearing: facing(d),
                takeoff: p,
                strike: p,
                style: j % 3,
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
    fn hounds(&mut self, a: &mut Arena) {
        self.pack.retain_mut(|dog| {
            dog.age += STEP;
            if dog.age >= HOUND_LIFETIME {
                return false;
            }
            if dog.adaptive && (dog.lost || a.foes[dog.target].p == duel::ABSENT) {
                if let Some(i) = a.nearest_enemy(dog.p, f32::INFINITY, 0) {
                    dog.target = i;
                    dog.new_prey = true;
                    dog.lost = false;
                    dog.bite = 0.;
                    dog.next = dog.age + 0.2;
                    dog.next_scan = 0.;
                } else {
                    a.fx.piece("hound-idle", pt(dog.p, 0.), 1., dog.axis, GOLD, 0.66);
                    return true;
                }
            }
            if a.foes[dog.target].p == duel::ABSENT {
                a.fx.burst(pt(dog.p, 13.), 7, GOLD, 57.);
                return false;
            }
            let visible = !a.foes[dog.target].hidden;
            if visible {
                dog.last_seen = a.foes[dog.target].p;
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
            while dog.age > dog.next + 0.25 {
                dog.next += 1.77
            }
            if visible
                && gap < 62.
                && dog.age >= dog.next
                && dog.bite == 0.
                && a.clear(dog.p, target)
            {
                // The jump commits to the target's position on takeoff.
                // A sidestep or a wall raised during the leap can stop it.
                dog.takeoff = dog.p;
                dog.strike = offset(target, d, -gap.min(22.));
                dog.axis = facing(d);
                dog.pace = 0.;
                dog.bite = 0.60;
                dog.next += 1.77;
                dog.next_scan = 0.;
            }
            let (id, phase, lift) = if dog.bite > 0. {
                let t = 0.60 - dog.bite + STEP;
                let reach = smooth((t - 0.04) / 0.27) * (1. - 0.76 * smooth((t - 0.34) / 0.26));
                let at = mix(dog.takeoff, dog.strike, reach);
                let last = dog.p;
                dog.p = a.walls.move_circle(last, sub(at, last), 8., HEIGHT).pos;
                let lift = 13. * (PI * t / 0.6).sin().max(0.);
                if visible
                    && cross_at(t, 0.30)
                    && dist(dog.p, target) < 34.
                    && dot(polar(dog.axis), towards(dog.p, target)) > 0.29
                    && a.clear(dog.p, target)
                {
                    a.strike(
                        dog.target,
                        if std::mem::take(&mut dog.new_prey) {
                            17.
                        } else {
                            7.
                        },
                        GOLD,
                        Strike::touch(sub(a.foes[dog.target].p, dog.p))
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
                let bias = [-0.039, 0., 0.043][style];
                (
                    ["hound-bite", "hound-low", "hound-hook"][style],
                    (t + bias * (TAU * t / 0.60).sin()) / 0.60,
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
            let mut o = a.fx.pose(id, phase, pt(dog.p, lift), dog.axis, 1.);
            o.opacity = sat((HOUND_LIFETIME - dog.age) * 3.);
            dog.harness(&mut a.fx, id, phase, lift, o.opacity);
            a.fx.still.push(o);
            a.fx.ring(dog.p, 14., GOLD, 0.63);
            true
        })
    }
    fn throws(&mut self, a: &mut Arena) {
        self.nets.retain_mut(|net| {
            let was = net.holding();
            let active = net.tick(a);
            if !was && a.special(Q) {
                if let Some(i) = net.target() {
                    self.status[i].hunted = 2.;
                    for dog in &mut self.pack {
                        if dog.target != i {
                            dog.bite = 0.;
                            dog.next_scan = 0.;
                        }
                        dog.target = i;
                        dog.lost = false;
                    }
                }
            }
            active
        });
        self.steel(a);
    }
    fn steel(&mut self, a: &mut Arena) {
        const CLOSE: f32 = 0.144;
        for plate in &mut self.traps {
            plate.t += STEP;
        }
        for i in 0..a.foes.len() {
            let strike = a.foes[i].p;
            if a.foes[i].structure || a.foes[i].ground_immune || self.trapped & (1 << i) != 0 {
                continue;
            }
            if let Some(n) = self
                .traps
                .iter()
                .position(|t| t.senses(strike, &self.traps, a))
            {
                let plate = &mut self.traps[n];
                plate.snap = Some(Snap { strike, t: 0. });
                self.trapped |= 1 << i;
                // Resolve contact now. The closing jaws are visual only:
                // a running hero travels farther than the jaws during CLOSE.
                a.strike(
                    i,
                    29.,
                    AMBER,
                    Strike::touch(sub(strike, a.p))
                        .from(plate.at)
                        .sounding(HitSound::Trap),
                );
                if a.special(E) {
                    let start = pt(plate.at, 12.);
                    let to = a.foes[i].body(38.);
                    self.bolts.push(Arrow {
                        origin: plate.at,
                        range: tempo::SKILL_REACH,
                        pos: start,
                        start,
                        to,
                        t: 0.,
                        duration: (dist(plate.at, strike) / 750.).max(0.06),
                        tip: self.tip,
                        draw: -1.,
                        sky: None,
                        lost: false,
                        bend: O,
                        hit: 0,
                        bonus: 0.,
                        finisher: false,
                    });
                }
                let stun = a.value(E);
                let victim = &mut a.foes[i];
                victim.stun = victim.stun.max(stun);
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
                    && dist(a.p, p) <= tempo::SKILL_REACH + 0.001
                    && a.clear(a.p, p)
                {
                    selected.push(i);
                    a.fx.sight(p, 31., GOLD, -a.time * 2.);
                    a.fx.rim(pt(p, 47.), 24., a.time, 1., SUN, 0.77);
                }
            }
            if sky.spent < sky.limit && sky.delay <= 0. && a.buttons.tap[L] && !selected.is_empty()
            {
                a.set(SHOTS[sky.spent % SHOTS.len()], 0.22);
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
                    if a.special(R) && sky.spent + 1 == sky.limit {
                        self.bolts.last_mut().unwrap().finisher = true;
                    }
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
                a.set(SHOTS[(sky.spent - 1) % SHOTS.len()], 1. - sky.delay / 0.32)
            }
            a.meter("SKY VOLLEY", (6.6 - sky.age) / 6.);
            if sky.age >= 6.6 || (sky.spent == sky.limit && sky.delay < 0.067) {
                sky.dropping = true;
                a.vz = -tempo::area(1250.)
            }
        }
        self.sky = Some(sky);
    }
    fn dodge(&mut self, a: &mut Arena) {
        let r = self.roll.as_mut().unwrap();
        r.age += STEP;
        let u = sat(r.age / 0.62);
        let speed = roll_distance(r.age) - roll_distance(r.age - STEP);
        a.move_by(mul(r.d, speed));
        a.set(r.clip, u);
        a.immune = (0.09..0.36).contains(&r.age);
        if pulse(r.age, 0.049) {
            a.trail(GOLD, 0.43, 0.155);
            a.fx.burst(a.feet(), 4, GOLD, 67.)
        }
        if r.age >= 0.62 {
            self.roll = None;
            self.roll_burst = a.special(SHIFT);
            self.haste = 2.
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
        dec(&mut self.switch_cd);
        // Landing ends High Aim, but the next bolt keeps its rank bonus.
        if a.z <= 0. {
            self.air_draw = false;
        }
        self.flights(a);
        self.hounds(a);
        self.throws(a);
        for t in [&mut self.swap, &mut self.haste, &mut self.kick] {
            dec(t)
        }
        if self.rolls < a.value(SHIFT) as usize {
            dec(&mut self.refill);
            if self.refill <= 0. {
                self.rolls += 1;
                self.refill = 5.
            }
            if self.rolls == 0 && a.cd[SHIFT] <= self.refill {
                a.cd[SHIFT] = self.refill;
                a.total[SHIFT] = 5.
            }
        }
        a.charges[SHIFT] = Some(self.rolls);
        if a.tumbling() {
            return;
        }
        if self.swap <= 0. && a.buttons.number > 0 && a.buttons.number <= 3 {
            let tip = [Tip::Poison, Tip::Frost, Tip::Blast][a.buttons.number as usize - 1];
            if self.tip != tip {
                if a.special(L) {
                    self.previous = Some(self.tip);
                }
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
                if self.rolls == a.value(SHIFT) as usize {
                    self.refill = 5.
                }
                self.rolls -= 1;
                self.draw = None;
                a.vel = O;
                a.aimed();
                self.roll = Some(Roll { clip, d, age: 0. });
                a.start(SHIFT, 0.75, "DODGE ROLL");
                a.charges[SHIFT] = Some(self.rolls);
            } else if a.want(R) {
                a.start(R, 45., "SKY VOLLEY");
                self.sky = Some(Sky {
                    limit: a.value(R) as usize,
                    ..Sky::default()
                });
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
            if a.jump_used {
                self.jump_bonus = a.value(JUMP);
                self.air_draw = a.special(JUMP);
            }
            a.jump(289.);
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
        a.walk(if self.haste > 0. { 1.3 } else { 1. }, !aiming);
        a.fall(G);
        if aiming {
            a.aimed()
        }
        if self.draw.is_some() {
            let t = self.draw.unwrap() + STEP;
            self.draw = Some(t);
            self.release |= !a.buttons.guard;
            let u = if self.air_draw && a.z > 0. {
                1.
            } else {
                sat(t / 0.8)
            };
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
            if self.release && t >= 0.12 {
                self.draw = None;
                self.kick = 0.26;
                a.start(B, 5., "IMPALER");
                self.air_draw = false;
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
            a.start(Q, a.value(Q), "HUNTER NET")
        } else if a.want(E) {
            let center = limited(a.p, a.goal, TRAP_RANGE);
            if a.free(center, 5.) && a.clear(a.p, center) {
                self.traps.clear();
                self.trapped = 0;
                for i in 0..7 {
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
                a.start(E, 12., "STEEL TRAPS")
            }
        }
        if self.kick > 0. {
            a.set("hunt-fire", sat(1. - self.kick / 0.29));
        } else if self.ammo == 0 {
            self.reload += STEP;
            a.set("hunt-reload", self.reload / 1.15);
            a.meter("RELOAD", self.reload / 1.15);
            if self.reload >= 1.15 {
                self.ammo = 9;
                self.reload = 0.
            }
        } else if trigger && self.raised < 0.11 {
            a.set("hunt-raise", self.raised / 0.11);
        } else if trigger && a.ready(L) {
            self.queued = false;
            a.set("hunt-fire", 0.14);
            self.repeater_shot(a);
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
            return format!("VOLLEY  {} / {}", s.limit - s.spent, s.limit);
        }
        let cooldown = if self.swap > 0. {
            format!("  {:0.1}", self.swap)
        } else {
            String::new()
        };
        format!("{} / 9   {}{}", self.ammo, self.tip.name(), cooldown)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{art, start};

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
    fn all_three_hounds_run_fifteen_percent_faster_on_an_open_path() {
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
        for (dog, speed) in hunter.pack.iter().zip([374.9, 385.94, 396.98]) {
            assert!((dog.pace - speed).abs() < 0.001);
        }
    }

    #[test]
    fn the_pack_expires_after_six_point_two_seconds_without_extra_bites() {
        let (mut scene, mut field) = start();
        field.select(&mut scene, art(), Bekonto, true);
        let a = &mut field.roster.a;
        let hunter = &mut field.roster.hunter;
        a.target = Some(1);
        hunter.hunt(a);
        assert_eq!(a.cd[C], 16.);
        for _ in 0..743 {
            a.fx.tick();
            hunter.hounds(a);
        }
        assert_eq!(hunter.pack.len(), 3);
        let bites = hunter.bites;
        assert!(bites >= 3);
        assert_eq!(a.foes[1].damage, 7. * bites as f32);
        hunter.hounds(a);
        assert!(hunter.pack.is_empty());
        for _ in 0..360 {
            hunter.hounds(a);
        }
        assert_eq!(hunter.bites, bites);
    }
}
