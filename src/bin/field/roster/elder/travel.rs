//! The vine is a ground skillshot. Turn the tip toward the shared cursor
//! point, never toward a client camera or the nearest hidden actor.
use super::*;

const RANGE: f32 = 840.;
const SPEED: f32 = 476.;
const TURN: f32 = 2.85;
const BURROW: f32 = 1050.;
const LINGER: f32 = 1.1;
const SINK: f32 = 0.48;
const RISE: f32 = 0.43;
const PAD_RADIUS: f32 = tempo::court(310.) * 0.8;

#[derive(Clone, Copy, PartialEq)]
enum Stage {
    Guide,
    Linger,
    Sink,
    Travel,
    Emerge,
}
#[derive(Clone)]
struct Vine {
    stage: Stage,
    age: f32,
    start: V,
    tip: V,
    yaw: f32,
    len: f32,
    path: Vec<V>,
    next: usize,
    target: Option<usize>,
    poison: f32,
}
impl Vine {
    fn new(a: &Arena) -> Self {
        Self {
            stage: Stage::Guide,
            age: 0.,
            start: a.p,
            tip: a.p,
            yaw: facing(a.aim),
            len: 0.,
            path: vec![a.p],
            next: 1,
            target: None,
            poison: 0.,
        }
    }
    fn enter(&mut self, stage: Stage) {
        self.stage = stage;
        self.age = 0.;
    }
    fn commit(&mut self, a: &mut Arena, target: Option<usize>) {
        self.target = target;
        // Emerge on the near side of a caught hero. Truncate the actual
        // sampled path so a curved approach never cuts a corner through rock.
        if let Some(i) = target {
            let at = a.foes[i].p;
            while self.path.len() > 1 && dist(*self.path.last().unwrap(), at) < 34. {
                self.path.pop();
            }
            let before = *self.path.last().unwrap();
            self.tip = offset(at, towards(at, before), 34_f32.min(dist(at, before)));
            a.foes[i].tag("ENSNARED", 0.9);
            a.fx.shock(at, 32., THORN, 0.28);
            a.say("ENSNARED");
        } else {
            a.say("BURROW");
        }
        self.path.push(self.tip);
        self.enter(Stage::Sink);
        a.casts.clear();
    }
    fn guide(&mut self, a: &mut Arena) {
        a.set("elder-vine", sat(self.age / 0.55));
        a.face(polar(self.yaw));
        if self.age < 0.30 {
            a.meter("BURROWING VINE", self.age / 0.30);
            a.fx.ring(a.p, 24. * smooth(self.age / 0.3), LEAF, 1.);
            return;
        }
        // The mouse may rest over the tip. Pause there instead of orbiting
        // the cursor or reversing automatically after passing it.
        let goal = sub(a.goal, self.tip);
        if len(goal) > 5. {
            let delta = (facing(goal) - self.yaw + PI).rem_euclid(TAU) - PI;
            self.yaw += delta.clamp(-TURN * STEP, TURN * STEP);
        }
        let d = polar(self.yaw);
        let step = (SPEED * STEP).min(RANGE - self.len);
        let next = offset(self.tip, d, step);
        let from = self.tip;
        if len(goal) > 5. && a.free(next, 10.) {
            self.tip = next;
            self.len += step;
            if dist(*self.path.last().unwrap(), next) > 19. {
                self.path.push(next);
            }
        } else if len(goal) > 5. {
            self.enter(Stage::Linger);
        }
        // A skilled caster may park the tip on an escape path. A hero
        // crossing it during guidance should be caught even at zero speed.
        if self.len > 1. || len(goal) <= 5. {
            let victim = (0..a.foes.len())
                .filter(|&i| {
                    let t = a.foes[i];
                    a.hero_target(i)
                        && !t.hidden
                        && t.z < 56.
                        && near_segment(from, self.tip, t.p) <= 32.
                        && a.clear(from, t.p)
                })
                .min_by(|&i, &j| dist(from, a.foes[i].p).total_cmp(&dist(from, a.foes[j].p)));
            if victim.is_some() {
                self.commit(a, victim);
                return;
            }
        }
        if self.len >= RANGE - 0.01 || self.age >= 0.30 + RANGE / SPEED {
            self.enter(Stage::Linger);
        }
        if a.buttons.tap[E] && self.len > 1. {
            self.commit(a, None);
        }
    }
    fn draw(&self, a: &mut Arena) {
        let active = self.stage == Stage::Guide || self.stage == Stage::Linger;
        let opacity = if self.stage == Stage::Linger {
            sat((LINGER - self.age) * 4.)
        } else {
            1.
        };
        let first = if self.stage == Stage::Travel {
            self.next
        } else {
            1
        };
        let mut from = if first == 1 { self.start } else { a.p };
        for (i, &p) in self
            .path
            .iter()
            .chain(std::iter::once(&self.tip))
            .enumerate()
            .skip(first)
        {
            let length = dist(from, p);
            if length > 0.3 {
                let yaw = facing(sub(p, from));
                a.fx.piece(
                    "grove-tendril",
                    pt(mix(from, p, 0.5), 0.4),
                    length / 49.,
                    yaw,
                    WHITE,
                    opacity,
                );
                let pulse = (a.time * 2.7 - i as f32 * 0.086).rem_euclid(1.);
                if i % 2 == 0 {
                    a.fx.piece(
                        "grove-leaf",
                        pt(p, 2.),
                        0.68,
                        yaw + if i % 4 == 0 { 0.4 } else { 2.8 },
                        WHITE,
                        opacity,
                    );
                }
                if pulse < 0.29 {
                    a.fx.piece(
                        "mote",
                        pt(mix(from, p, pulse / 0.29), 6.),
                        0.71,
                        yaw,
                        SAP,
                        opacity,
                    );
                }
            }
            from = p;
        }
        let tip = self.target.map_or(self.tip, |i| a.foes[i].p);
        let hue = if active { LEAF } else { THORN };
        if active {
            // The outside ring is the exact catch distance, including when
            // steering ends near cover. The core points along the approach.
            a.fx.ring(tip, 32., hue, opacity * 0.83);
            if self.stage == Stage::Guide {
                for j in 0..3 {
                    let p = offset(tip, polar(self.yaw), 37. + j as f32 * 9.);
                    if !a.free(p, 2.) {
                        break;
                    }
                    a.fx.piece(
                        "mote",
                        pt(p, 3.),
                        0.9 - j as f32 * 0.15,
                        self.yaw,
                        SAP,
                        0.93,
                    );
                }
            }
        } else {
            a.fx.ring(tip, 23. + 2. * (a.time * 14.).sin(), hue, opacity);
        }
        a.fx.piece(
            "grove-claw",
            pt(tip, 0.),
            if self.target.is_some() { 1.06 } else { 0.79 },
            self.yaw,
            WHITE,
            opacity,
        );
        if self.target.is_some() {
            a.fx.piece(
                "grove-claw",
                pt(tip, 0.),
                1.12,
                self.yaw + PI,
                WHITE,
                opacity,
            );
        }
    }
    fn step(&mut self, a: &mut Arena, dives: &mut u32) -> bool {
        self.age += STEP;
        if self.stage == Stage::Linger
            && !a.buttons.tap[E]
            && (a.mv != O || a.buttons.tap[L] || self.len <= 1.)
        {
            // A missed cast offers an optional ride. Moving dismisses it
            // at once, without the extra 1.1 second wait.
            a.walk(1., true);
            return false;
        }
        a.vel = O;
        a.mv = O;
        if let Some(i) = self.target {
            if !a.hero_target(i) || a.foes[i].p == duel::ABSENT || a.foes[i].hidden {
                return false;
            }
            self.poison += STEP;
            if self.poison >= 0.50 {
                self.poison -= 0.5;
                a.hit(i, 3., LEAF);
            }
            if !a.dueling {
                a.foes[i].stun = STEP;
            }
        }
        match self.stage {
            Stage::Guide => self.guide(a),
            Stage::Linger => {
                a.set("elder-vine", 1.);
                a.meter("E TO BURROW", 1. - self.age / LINGER);
                if a.buttons.tap[E] && self.len > 1. {
                    self.commit(a, None);
                } else if self.age >= LINGER {
                    return false;
                }
            }
            Stage::Sink => {
                let u = sat(self.age / SINK);
                a.set("elder-sink", u);
                a.alpha = 1. - smooth((u - 0.5) * 2.);
                a.immune = u > 0.48;
                a.fx.ring(a.p, 31. * (1. - u), SAP, 1.);
                if self.age >= SINK {
                    self.enter(Stage::Travel);
                    *dives += 1;
                }
            }
            Stage::Travel => {
                a.alpha = 0.;
                a.immune = true;
                a.crossing = true;
                let mut left = STEP * BURROW;
                while left > 0. && self.next < self.path.len() {
                    let p = self.path[self.next];
                    let gap = dist(a.p, p);
                    let dest = limited(a.p, p, left);
                    let reached = a.walls.move_circle(a.p, sub(dest, a.p), RADIUS, HEIGHT).pos;
                    a.p = reached;
                    if dist(reached, dest) > 0.75 {
                        // A new obstruction can cut the trip short.
                        self.next = self.path.len();
                        self.target = None;
                        break;
                    }
                    if gap > left {
                        break;
                    }
                    self.next += 1;
                    left -= gap;
                }
                a.fx.piece("grove-moss", pt(a.p, -7.), 1.16, self.age * 12., WHITE, 1.);
                if pulse(self.age, 0.04) {
                    a.fx.debris("grove-leaf", a.feet(), 2, WHITE, 60.);
                }
                if self.next == self.path.len() {
                    let caught = self.target.take();
                    a.face(polar(self.yaw));
                    let radius = tempo::court(280.);
                    arrows::spikes(a, a.p, radius, LEAF);
                    for i in 0..a.foes.len() {
                        let t = a.foes[i];
                        if !t.hidden && t.z < 83. && dist(a.p, t.p) <= radius && a.clear(a.p, t.p) {
                            a.hit(i, 20., SAP);
                            if Some(i) == caught {
                                a.foes[i].stun = a.foes[i].stun.max(1.);
                                a.foes[i].tag("STUN", 1.);
                            }
                        }
                    }
                    self.enter(Stage::Emerge);
                }
            }
            Stage::Emerge => {
                a.alpha = smooth(self.age / 0.10);
                a.immune = self.age < 0.10;
                a.set("elder-emerge", sat(self.age / RISE));
                return self.age < RISE;
            }
        }
        if self.stage != Stage::Emerge && (self.len > 0. || self.target.is_some()) {
            self.draw(a);
        }
        true
    }
}

#[derive(Default, Clone)]
pub(super) struct Travel {
    vine: Option<Vine>,
    leaf: Option<(V, f32, f32)>,
    lifted: bool,
    dive: Option<(V, V, f32, f32)>,
    rush: Option<(V, f32, f32)>,
}
impl Travel {
    pub(super) fn busy(&self) -> bool {
        self.vine.is_some() || self.dive.is_some() || self.rush.is_some()
    }
    pub(super) fn interrupt(&mut self) {
        self.vine = None;
        self.dive = None;
        self.rush = None;
        self.lifted = false;
    }
    pub(super) fn hint(&self) -> Option<&'static str> {
        if let Some(v) = &self.vine {
            return Some(match v.stage {
                Stage::Guide => "AIM   E TO DIVE",
                Stage::Linger => "E DIVE  WASD END",
                _ => "BURROW",
            });
        }
        self.lifted.then_some("LMB  SPIRAL THORN")
    }
    pub(super) fn root(&mut self, a: &mut Arena) {
        self.vine = Some(Vine::new(a));
        a.start(E, 6., "BURROWING VINE");
    }
    pub(super) fn pad(&mut self, a: &mut Arena, p: V) {
        self.leaf = Some((p, 0., 0.35));
        a.fx.shock(p, PAD_RADIUS, LEAF, 0.22);
    }
    pub(super) fn double(&mut self, a: &mut Arena) {
        if a.mv == O {
            a.jump(315.);
            a.jump_used = true;
            a.uses[JUMP] += 1;
            a.say("BRANCH SPRING");
            let branch = a.fx.obj(
                "grove-branch",
                pt(a.p, 0.),
                (a.z / 84.).clamp(0.35, 1.3),
                a.yaw,
                WHITE,
                1.,
            );
            a.fx.fade(branch, 0.08, [0., 0., 12.], 330., 0.2, 0.38);
        } else if a.ready(JUMP) {
            a.start(JUMP, 5.5, "ROOT RUSH");
            a.jump_used = true;
            self.rush = Some((a.mv, a.z, 0.));
        }
    }
    pub(super) fn passive(&mut self, a: &mut Arena, spring_blocked: bool) {
        if a.z <= 0. {
            self.lifted = false;
        }
        if let Some((p, age, lock)) = &mut self.leaf {
            *age += STEP;
            dec(lock);
            let u = smooth(*age / 0.35) * smooth((8. - *age) / 0.28);
            let stretch = 1. + 0.035 * (*age * 5.).sin() - 0.17 * smooth((*lock - 0.35) * 4.);
            a.fx.piece(
                "grove-spring",
                pt(*p, 0.),
                u * stretch * PAD_RADIUS / 48.,
                -0.12 * age.sin(),
                WHITE,
                1.,
            );
            a.fx.ring(
                *p,
                PAD_RADIUS * u,
                LEAF,
                if *lock > 0. { 0.33 } else { 0.87 },
            );
            if *lock <= 0.
                && !spring_blocked
                && a.z < 13.
                && a.vz <= 0.
                && dist(a.p, *p) <= PAD_RADIUS
                && !a.tumbling()
                && self.vine.is_none()
                && self.dive.is_none()
                && self.rush.is_none()
            {
                *lock = 0.6;
                a.jump(448.);
                a.say("LEAF SPRING");
                self.lifted = true;
                a.fx.debris("grove-leaf", a.feet(), 9, WHITE, 128.);
            }
            if *age >= 8. {
                self.leaf = None;
            }
        }
    }
    pub(super) fn dive_input(&mut self, a: &mut Arena) -> bool {
        if self.lifted && (a.buttons.tap[L] || a.buttons.fire) && a.z > 10. {
            let at = a.reach(a.p, a.aim, dist(a.p, a.goal).min(390.), RADIUS);
            self.dive = Some((a.p, at, a.z, 0.));
            self.lifted = false;
            a.vel = O;
            a.vz = 0.;
            a.say("SPIRAL THORN");
            return true;
        }
        false
    }
    pub(super) fn step(&mut self, a: &mut Arena, dives: &mut u32) -> bool {
        if let Some(v) = &mut self.vine {
            if !v.step(a, dives) {
                self.vine = None;
                a.casts.clear();
            }
            return true;
        }
        if let Some((from, to, z, t)) = &mut self.dive {
            *t += STEP;
            let u = sat((*t - 0.26) / 0.33);
            let radius = tempo::area(456.);
            a.p = mix(*from, *to, smooth(u));
            a.z = (*z + 26. * smooth(*t / 0.26)) * (1. - u * u);
            a.yaw += STEP * 17.;
            a.set("elder-curl", (*t * 2.7).fract());
            a.fx.sight(*to, radius, THORN, a.time);
            a.fx.piece("grove-thorn", pt(a.p, a.z - 12.), 0.86, a.yaw, WHITE, 0.87);
            if u >= 1. {
                a.land_now();
                for i in 0..a.foes.len() {
                    let t = a.foes[i];
                    if !t.hidden && t.z < 64. && dist(a.p, t.p) <= radius && a.clear(a.p, t.p) {
                        a.hit(i, 25., THORN);
                    }
                }
                arrows::spikes(a, a.p, radius, SAP);
                self.dive = None;
                *dives += 1;
            }
            return true;
        }
        if let Some((axis, z, t)) = &mut self.rush {
            *t += STEP;
            let u = sat(*t / 0.62);
            a.face(*axis);
            a.set("elder-vine", u);
            a.crossing = true;
            let prev = a.p;
            let v = tempo::air(1800.) / 0.62;
            a.move_by(mul(*axis, STEP * v));
            a.z = *z + u * 3. + 4. * u * (1. - u) * 25.;
            a.vz = 0.;
            a.fx.piece("grove-tendril", pt(a.p, a.z - 8.), 1.16, a.yaw, WHITE, 1.);
            if pulse(*t, 0.05) {
                let root = a.fx.obj(
                    "grove-branch",
                    pt(prev, 0.),
                    (a.z / 84.).clamp(0.31, 1.45),
                    a.yaw,
                    WHITE,
                    1.,
                );
                a.fx.fade(root, 0.12, [0., 0., 22.], 470., 0., 0.28);
                a.fx.debris("grove-leaf", a.feet(), 1, WHITE, 54.);
            }
            if u >= 1. || dist(prev, a.p) < 0.2 {
                a.vel = mul(*axis, tempo::air(760.));
                a.vz = -82.;
                self.rush = None;
            }
            return true;
        }
        false
    }
}
impl Grove {
    pub(super) fn digest_travel(&self, add: &mut impl FnMut(u32)) {
        if let Some(v) = &self.travel.vine {
            add(1 + v.stage as u32);
            add(v.next as u32);
            add(v.path.len() as u32);
            for p in &v.path {
                for &x in p {
                    add((x * 16.).round() as i32 as u32);
                }
            }
            for x in [v.age, v.tip[0], v.tip[1], v.yaw, v.len, v.poison] {
                add((x * 120.).round() as i32 as u32);
            }
        } else {
            add(0);
        }
        if let Some((p, age, lock)) = self.travel.leaf {
            for x in [p[0], p[1], age, lock] {
                add((x * 120.).round() as i32 as u32);
            }
        }
        if let Some((from, to, z, t)) = self.travel.dive {
            for x in [from[0], from[1], to[0], to[1], z, t] {
                add((x * 120.).round() as i32 as u32);
            }
        }
        if let Some((axis, z, t)) = self.travel.rush {
            for x in [axis[0], axis[1], z, t] {
                add((x * 120.).round() as i32 as u32);
            }
        }
        add(self.travel.lifted as u32);
    }
    pub(in crate::roster) fn held_target(&self) -> Option<usize> {
        self.travel.vine.as_ref().and_then(|v| v.target)
    }
    pub(in crate::roster) fn recast(&self, i: usize) -> bool {
        (i == B && self.branches() > 0)
            || (i == E
                && self
                    .travel
                    .vine
                    .as_ref()
                    .is_some_and(|v| v.len > 1. && matches!(v.stage, Stage::Guide | Stage::Linger)))
    }
    pub(in crate::roster) fn missed(&mut self) {
        self.travel.vine = None;
    }
}
