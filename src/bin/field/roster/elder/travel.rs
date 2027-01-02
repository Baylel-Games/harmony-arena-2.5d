//! The vine is a ground skillshot. Turn the tip toward the shared cursor
//! point, never toward a client camera or the nearest hidden actor.
use super::*;

const RANGE: f32 = tempo::SKILL_REACH;
const SPEED: f32 = 476.;
// Parking the tip should still give the original time to catch a crossing.
const GUIDE_TIME: f32 = 840. / SPEED;
const TURN: f32 = 2.85;
const BURROW: f32 = 1050.;
const LINGER: f32 = 1.1;
const SINK: f32 = 0.48;
const RISE: f32 = 0.43;
const LAUNCH_SPEED: f32 = 448.;
const DIVE_RANGE: f32 = 390.;
const DIVE_RADIUS: f32 = tempo::area(456.);
const RUSH_SPEED: f32 = tempo::air(1800.) / 0.62;
const RUSH_DURATION: f32 = tempo::air(1800.) * 1.15 / RUSH_SPEED;

#[cfg(test)]
mod rush_tests;

#[derive(Clone, Copy, PartialEq)]
enum Stage {
    Guide,
    Linger,
    Caught,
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
    hold_left: u16,
    recast_left: u16,
    recast_ticks: u16,
    traveled: Vec<V>,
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
            hold_left: 0,
            recast_left: 0,
            recast_ticks: (a.value(E) / STEP).round() as u16,
            traveled: vec![],
            poison: 0.,
        }
    }
    fn enter(&mut self, stage: Stage) {
        self.stage = stage;
        self.age = 0.;
    }
    fn catch(&mut self, a: &mut Arena, i: usize) {
        // Emerge on the near side of a caught hero. Truncate the actual
        // sampled path so a curved approach never cuts a corner through rock.
        let at = a.foes[i].p;
        while self.path.len() > 1 && dist(*self.path.last().unwrap(), at) < 34. {
            self.path.pop();
        }
        let before = *self.path.last().unwrap();
        self.tip = offset(at, towards(at, before), 34_f32.min(dist(at, before)));
        self.path.push(self.tip);
        // The old automatic ride determined the length of the hold. Do
        // not add the decision window to that control or its poison.
        let length: f32 = self.path.windows(2).map(|p| dist(p[0], p[1])).sum();
        self.hold_left =
            (SINK / STEP).ceil() as u16 + ((length / (BURROW * STEP)).ceil() as u16).max(1);
        self.recast_left = self.recast_ticks;
        self.target = Some(i);
        self.enter(Stage::Caught);
        a.foes[i].tag("ENSNARED", f32::from(self.hold_left) * STEP);
        a.fx.shock(at, 32., THORN, 0.28);
        a.say("ENSNARED");
        a.casts.clear();
    }
    fn held(&self) -> Option<usize> {
        self.target.filter(|_| self.hold_left > 0)
    }
    fn commit(&mut self, a: &mut Arena) {
        let waited = if self.stage == Stage::Caught {
            // Rejoin the nearest part of the vine instead of snapping back
            // to the cast origin if Elder has walked toward the mark.
            self.next = self
                .path
                .iter()
                .enumerate()
                .min_by(|(_, p), (_, q)| dist(a.p, **p).total_cmp(&dist(a.p, **q)))
                .map_or(0, |(index, _)| index);
            f32::from(self.recast_ticks - self.recast_left) * STEP
        } else {
            self.path.push(self.tip);
            0.
        };
        a.say("BURROW");
        self.enter(Stage::Sink);
        self.age = waited.min(SINK);
        self.recast_left = 0;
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
                        && dist(self.start, t.p) <= RANGE + 0.001
                        && near_segment(from, self.tip, t.p) <= 32.
                        && a.clear(from, t.p)
                })
                .min_by(|&i, &j| dist(from, a.foes[i].p).total_cmp(&dist(from, a.foes[j].p)));
            if let Some(i) = victim {
                self.catch(a, i);
                return;
            }
        }
        if self.len >= RANGE - 0.01 || self.age >= 0.30 + GUIDE_TIME {
            self.enter(Stage::Linger);
        }
        if a.buttons.tap[E] && self.len > 1. {
            self.commit(a);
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
        let tip = self.held().map_or(self.tip, |i| a.foes[i].p);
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
    // Run independently of other casts. The mark stays at the hit point
    // after the hold ends and never tracks a fleeing hero.
    fn update_catch(&mut self, a: &mut Arena, can_dive: bool) -> bool {
        // A defeated or vanished opponent leaves the planted route behind.
        if self
            .target
            .is_some_and(|i| !a.hero_target(i) || a.foes[i].hidden)
        {
            self.hold_left = 0;
            self.target = None;
        }
        if let Some(i) = self.held() {
            self.hold_left -= 1;
            self.poison += STEP;
            if self.poison >= 0.50 {
                self.poison -= 0.5;
                a.hit(i, 3., LEAF);
            }
            if !a.dueling {
                a.foes[i].stun = STEP;
            }
        }
        if self.stage == Stage::Caught {
            if a.buttons.tap[E] && can_dive && a.z <= 0. && !a.tumbling() {
                self.commit(a);
            } else {
                self.recast_left -= 1;
                if self.recast_left == 0 {
                    return false;
                }
                a.meter(
                    "E TO BURROW",
                    f32::from(self.recast_left) / f32::from(self.recast_ticks),
                );
                self.draw(a);
            }
        }
        true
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
        match self.stage {
            Stage::Guide => self.guide(a),
            Stage::Caught => unreachable!("pending hit handled alongside normal movement"),
            Stage::Linger => {
                a.set("elder-vine", 1.);
                a.meter("E TO BURROW", 1. - self.age / LINGER);
                if a.buttons.tap[E] && self.len > 1. {
                    self.commit(a);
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
                    if a.special(E) {
                        self.traveled.push(a.p);
                    }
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
                if a.special(E) && self.traveled.last().is_some_and(|&p| dist(p, a.p) >= 25.) {
                    self.traveled.push(a.p);
                }
                if self.next == self.path.len() {
                    if a.special(E) {
                        self.traveled.push(a.p);
                        a.leave_path(std::mem::take(&mut self.traveled), 19., 20., 3., false);
                    }
                    let caught = self.target.take();
                    self.hold_left = 0;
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
    lifted: bool,
    dive: Option<(V, V, f32, f32)>,
    rush: Option<(V, f32, f32)>,
}
impl Travel {
    pub(super) fn marked(&self) -> bool {
        self.vine.as_ref().is_some_and(|v| v.stage == Stage::Caught)
    }
    pub(super) fn rushing(&self) -> bool {
        self.rush.is_some()
    }
    pub(super) fn busy(&self) -> bool {
        self.vine.as_ref().is_some_and(|v| v.stage != Stage::Caught)
            || self.dive.is_some()
            || self.rush.is_some()
    }
    pub(super) fn interrupt(&mut self) {
        self.vine = None;
        self.dive = None;
        self.rush = None;
        self.lifted = false;
    }
    pub(super) fn hint(&self) -> Option<&'static str> {
        if self.dive.is_some() {
            return Some("SPIRAL THORN");
        }
        if self.rush.is_some() {
            return Some("ROOT RUSH");
        }
        if self.lifted {
            return Some("LMB  SPIRAL THORN");
        }
        if let Some(v) = &self.vine {
            return Some(match v.stage {
                Stage::Guide => "AIM   E TO DIVE",
                Stage::Linger => "E DIVE  WASD END",
                Stage::Caught => "E  BURROW TO MARK",
                _ => "BURROW",
            });
        }
        None
    }
    pub(super) fn root(&mut self, a: &mut Arena) {
        self.vine = Some(Vine::new(a));
        a.start(E, 6., "BURROWING VINE");
    }
    pub(super) fn thornbound(&mut self, a: &mut Arena) {
        a.start(SHIFT, 10., "THORNBOUND");
        a.jump(LAUNCH_SPEED);
        self.lifted = true;
        if a.mv != O {
            a.face(a.mv);
            a.vel = mul(a.mv, a.speed * 0.72);
        }
        // The leaf blooms beneath Elder once. It has no persistent trigger.
        let leaf =
            a.fx.obj("grove-spring", pt(a.p, 0.), 0.82, a.yaw, WHITE, 1.);
        a.fx.fade(leaf, 1.24, [0., 0., 0.], 0., 0., 0.55);
        a.fx.shock(a.p, 58., LEAF, 0.27);
        a.fx.debris("grove-leaf", a.feet(), 12, WHITE, 138.);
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
            a.start(JUMP, a.value(JUMP), "ROOT RUSH");
            a.jump_used = true;
            self.rush = Some((a.mv, a.z, 0.));
        }
    }
    pub(super) fn passive(&mut self, a: &mut Arena, spring_blocked: bool) {
        // Accept the press on this tick even during a spell's recovery.
        // Grove::step lets that spell finish before advancing the dive.
        let can_dive = self.dive.is_none() && self.rush.is_none();
        if let Some(v) = &mut self.vine {
            if !v.update_catch(a, can_dive) {
                self.vine = None;
            }
        }
        if a.z <= 0. {
            self.lifted = false;
        }
        if spring_blocked {
            // A root, freeze or stun also stops an already committed dive.
            self.lifted = false;
            self.dive = None;
        }
    }
    pub(super) fn air_pose(&mut self, a: &mut Arena) {
        if self.lifted && self.rush.is_none() {
            if a.z <= 0. {
                self.lifted = false;
            } else {
                a.set("elder-jump", sat(a.air_time / (2. * LAUNCH_SPEED / G)));
            }
        }
    }
    pub(super) fn dive_input(&mut self, a: &mut Arena) -> bool {
        // Holding basic attack on takeoff must not commit an escape to a dive.
        if self.lifted && a.buttons.tap[L] && a.z > 0. {
            let at = a.reach(a.p, a.aim, dist(a.p, a.goal).min(DIVE_RANGE), RADIUS);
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
        if let Some(v) = self.vine.as_mut().filter(|v| v.stage != Stage::Caught) {
            if !v.step(a, dives) {
                self.vine = None;
                a.casts.clear();
            }
            return true;
        }
        if let Some((from, to, z, t)) = &mut self.dive {
            *t += STEP;
            let u = sat((*t - 0.26) / 0.33);
            let radius = DIVE_RADIUS;
            // A wall can appear after the ground marker has been placed.
            let goal = mix(*from, *to, smooth(u));
            a.move_by(sub(goal, a.p));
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
                        a.hit(i, a.value(SHIFT), THORN);
                        if !t.structure {
                            a.foes[i].hinder(0.30, 1.5);
                        }
                    }
                }
                arrows::spikes(a, a.p, radius, SAP);
                if a.special(SHIFT) {
                    a.scatter_darts(a.p, a.aim, 6, TAU, 9.);
                }
                self.dive = None;
                *dives += 1;
            }
            return true;
        }
        if let Some((axis, z, t)) = &mut self.rush {
            // End on the exact range even when the last step is fractional.
            let dt = STEP.min(RUSH_DURATION - *t);
            *t += dt;
            let u = sat(*t / RUSH_DURATION);
            a.face(*axis);
            a.set("elder-vine", u);
            a.crossing = true;
            let prev = a.p;
            a.move_by(mul(*axis, dt * RUSH_SPEED));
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
            add(v.target.map_or(0, |i| 1 + i as u32));
            add(u32::from(v.hold_left));
            add(u32::from(v.recast_left));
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
    pub(in crate::roster) fn can_spiral(&self) -> bool {
        self.travel.lifted && !self.travel.busy()
    }
    pub(in crate::roster) fn held_target(&self) -> Option<usize> {
        self.travel.vine.as_ref().and_then(Vine::held)
    }
    pub(in crate::roster) fn recast(&self, i: usize) -> bool {
        (i == B && self.branches() > 0)
            || (i == E
                && self.travel.vine.as_ref().is_some_and(|v| {
                    v.stage == Stage::Caught
                        || (v.len > 1. && matches!(v.stage, Stage::Guide | Stage::Linger))
                }))
    }
    pub(in crate::roster) fn missed(&mut self) {
        self.travel.vine = None;
    }
}
