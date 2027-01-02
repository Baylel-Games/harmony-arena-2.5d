//! Elder. All timers and targeting decisions run on the 120 Hz simulation.
//! Socket tracks supply the cast poses, never a renderer or a local camera.
use super::*;

mod arrows;
mod garden;
#[cfg(test)]
mod tests;
mod travel;

pub(super) use arrows::{Parasite, BARK};
pub(super) use garden::{LaneOrder, PETS, SAPLING, SAPLINGS};
const LEAF: Tint = [166, 242, 87];
const SAP: Tint = [251, 222, 99];
const THORN: Tint = [255, 95, 119];
const BRANCH_RATE: f32 = 1.20;
pub(super) const SHOT_DAMAGE: [f32; 4] = [10., 10., 16., 12.];
pub(super) const PARASITE_DAMAGE: f32 = 15.;
pub(super) const BRANCH_CD: f32 = 12.;
pub(super) const BRANCH_LIFETIME: f32 = 8.5;
pub(super) const BLOOM_CHARGES: usize = 2;
pub(super) const BITE_RANGE: f32 = tempo::court(1000.);
pub(super) const BLOOM_RANGE: f32 = tempo::court(2700.);
pub(super) const BLOOM_REFILL: f32 = 10.;
pub(super) const BITE_DAMAGE: f32 = 10.;
pub(super) const SAPLING_CD: f32 = 10.;
pub(super) const FOREST_CD: f32 = 35.;
pub(super) const FOREST_RANGE: f32 = tempo::court(3200.);
pub(super) const TREANT_DAMAGE: f32 = 18.;
pub(super) use garden::{
    CAST_RANGE as SAPLING_RANGE, COMMAND_RANGE, FOREST_BLOOMS, FOREST_RADIUS, FOREST_ROOT,
    SAPLING_DAMAGE, SAPLING_LIFETIME, VITALITY,
};
pub(super) use travel::{
    DIVE_DAMAGE, DIVE_RANGE, DIVE_SLOW, DIVE_SLOW_TIME, EMERGE_DAMAGE, POISON_DAMAGE,
    POISON_INTERVAL, RANGE as VINE_RANGE, RECAST as VINE_RECAST, RUSH_CD, RUSH_DURATION, RUSH_RANGE, THORNBOUND_CD, VINE_CD,
};

pub(super) fn throw_cooldown(index: usize) -> f32 {
    Throw(index).timing().2
}

pub(super) fn shot_range(spear: bool) -> f32 {
    if spear { tempo::SKILL_REACH } else { tempo::RANGED_REACH }
}

#[derive(Clone, Copy)]
enum Action {
    Throw(usize),
    Wall,
    Spear(V),
    Sapling(V),
    Bloom(V),
    Forest(V),
}
use Action::*;
impl Action {
    fn timing(self) -> (&'static str, f32, f32) {
        // Release frame and recovery in seconds, from the original montages.
        match self {
            Throw(0) => ("elder-cast1", 0.36923 / 1.25, 0.48),
            Throw(1) => ("elder-cast2", 0.26154 / 1.25, 0.395),
            Throw(_) => ("elder-cast3", 0.43077 / 1.25, 0.79),
            Wall => ("elder-wall", 0.42, 1.05),
            Spear(_) => (
                "elder-cast1",
                0.40 / BRANCH_RATE,
                (70. * STEP) / BRANCH_RATE,
            ),
            Sapling(_) => ("elder-cast2", 0.23, 0.49),
            Bloom(_) => ("elder-cast2", 0.20, 0.43),
            Forest(_) => ("elder-forest", 0.50, 0.98),
        }
    }
}

#[derive(Clone, Default)]
pub(super) struct Grove {
    cast: Option<(Action, f32)>,
    next: usize,
    combo: f32,
    buffered: f32,
    // At 120 Hz a branch now takes 58 1/3 ticks. Keep the fractional
    // overshoot between consecutive throws while the button stays down.
    branch_carry: f32,
    wall: Option<arrows::Wall>,
    shots: Vec<arrows::Seed>,
    pub(super) spent: usize,
    pub(super) refill: f32,
    garden: garden::Garden,
    // Recomputed from the shared start-of-substep snapshot, never player input.
    pub(super) lane: [Option<LaneOrder>; SAPLINGS],
    pub(super) spring_blocked: bool,
    // Both Treants are renewed by a single cast, with distinct contact slots.
    pub(super) sapling_id: u32,
    travel: travel::Travel,
    pub(super) bites: u32,
    pub(super) dives: u32,
    pub(super) spears: u32,
}

impl Grove {
    pub(super) fn digest(&self, mut add: impl FnMut(u32)) {
        add(self.next as u32);
        add(self.spent as u32);
        add((self.refill * 120.).round() as u32);
        add(self.shots.len() as u32);
        add(self.spears);
        add(self.dives);
        add(self.bites);
        add(self.sapling_id);
        add((self.combo * 120.).round() as u32);
        add((self.buffered * 120.).round() as u32);
        add((self.branch_carry * 360.).round() as u32);
        if let Some((cast, age)) = self.cast {
            // A cast can face the same direction but target a different
            // patch of ground. Detect that difference before it sprouts.
            let (kind, p) = match cast {
                Throw(i) => (1 + i as u32, O),
                Wall => (4, O),
                Bloom(at) => (5, at),
                Forest(at) => (6, at),
                Spear(at) => (8, at),
                Sapling(at) => (9, at),
            };
            add(kind);
            for v in p {
                add((v * 16.).round() as i32 as u32);
            }
            add((age * 120.).round() as u32);
        } else {
            add(0);
        }
        self.digest_wall(&mut add);
        self.digest_travel(&mut add);
        self.digest_garden(&mut add);
    }
    pub(super) fn interrupt(&mut self) {
        self.cast = None;
        self.travel.interrupt();
        self.buffered = 0.;
        self.branch_carry = 0.;
        self.combo = 0.;
        self.next = 0;
    }
    pub(super) fn info(&self, a: &Arena) -> String {
        if let Some(text) = self.travel.hint() {
            return text.into();
        }
        if self.branches() > 0 {
            return format!("RMB  {} BRANCHES", self.branches());
        }
        if let Some(text) = self.sapling_hint(a) {
            return text;
        }
        if self.spent > 0 {
            return format!("BLOOM   {:.1}S", self.refill);
        }
        if self.next == 2 && self.combo > 0. {
            return "LMB  THORNFRUIT".into();
        }
        if a.z > 0. && !a.basic_jump_only {
            return "WASD + SPACE".into();
        }
        "LMB  BRIAR VOLLEY".into()
    }
    fn begin(&mut self, a: &mut Arena, action: Action, slot: usize, cd: f32, name: &'static str) {
        self.cast = Some((action, 0.));
        a.start(slot, cd, name);
        a.aimed();
    }
    fn decide(&mut self, a: &mut Arena) {
        let ground = a.z <= 0.;
        let carry = std::mem::take(&mut self.branch_carry);
        if a.want(E) && ground {
            self.travel.root(a);
        } else if a.want(R) && ground {
            let at = a.reach(a.p, a.aim, dist(a.p, a.goal).min(FOREST_RANGE), 12.);
            self.begin(a, Forest(at), R, FOREST_CD, "ANCIENT FOREST");
        } else if a.want(C) && self.spent < BLOOM_CHARGES {
            let at = a.reach(a.p, a.aim, dist(a.p, a.goal).min(BLOOM_RANGE), 12.);
            self.begin(a, Bloom(at), C, 0., "CARNIVOROUS BLOOM");
        } else if a.want(B) && ground {
            self.begin(a, Wall, B, BRANCH_CD, "BRANCH WALL");
        } else if a.want(SHIFT) && ground && !self.spring_blocked {
            self.buffered = 0.;
            self.travel.thornbound(a);
        } else if a.want(Q) {
            let at = a.reach(a.p, a.aim, dist(a.p, a.goal).min(garden::CAST_RANGE), 12.);
            self.begin(a, Sapling(at), Q, SAPLING_CD, "LITTLE TREANTS");
        } else if (a.buttons.guard || a.buttons.tap[B]) && self.branches() > 0 {
            // A tap after raising the wall throws one branch. Continuing to
            // hold can spend the rest but never plants another wall.
            if let Some(at) = self.arm_branch(a) {
                self.cast = Some((Spear(at), carry));
                a.casts.clear();
                a.say("BRANCH SPEAR");
            }
        } else if a.buttons.tap[JUMP] && ground {
            a.uses[JUMP] += 1;
            a.say("JUMP");
            a.jump(294.);
        } else if a.buttons.tap[JUMP] && !a.basic_jump_only && !a.jump_used {
            self.travel.double(a);
        } else if !self.can_spiral() && (a.buttons.fire || self.buffered > 0.) && a.ready(L) {
            let step = self.next;
            let act = Throw(step);
            self.begin(
                a,
                act,
                L,
                act.timing().2,
                ["RIVER STONE", "ROOTBALL", "THORNFRUIT"][step],
            );
            self.buffered = 0.;
        } else if !ground && [E, R, B, SHIFT].into_iter().any(|slot| a.want(slot)) {
            a.reject_cast("NEED GROUND");
        }
    }
    fn casting(&mut self, a: &mut Arena, act: Action, mut age: f32) {
        let (pose, release, end) = act.timing();
        age += STEP;
        if age <= release + STEP {
            match act {
                Bloom(at) | Forest(at) | Sapling(at) => a.face(towards(a.p, at)),
                _ => a.aimed(),
            }
        }
        let rate = match act {
            Wall | Forest(_) => 0.,
            Throw(_) | Spear(_) => 0.58,
            _ => 0.73,
        };
        a.walk(rate, false);
        a.fall(G);
        let u = match act {
            Throw(0..=1) | Bloom(_) | Sapling(_) => age / (1.117 / 1.25),
            Throw(_) => age / (2.383 * 0.65 / 1.25),
            Spear(_) => (age * (0.36923 / release)) / 1.117,
            _ => age / end,
        };
        a.set(pose, sat(u));
        if age < release {
            match act {
                Throw(i) => self.raise_seed(a, i, age / release),
                Forest(p) => {
                    a.fx.sight(p, garden::FOREST_RADIUS, SAP, a.time);
                    a.meter("ANCIENT FOREST", age / release);
                }
                Bloom(p) | Sapling(p) => a.fx.sight(p, 26., LEAF, a.time),
                Wall => self.plan_wall(a),
                Spear(at) => self.lift_branch(a, at, age / release),
            }
        }
        if cross_at(age, release) {
            match act {
                Throw(i) => {
                    self.launch(a, i);
                    self.next = (i + 1) % 3;
                    self.combo = 1.43;
                }
                Wall => self.plant_wall(a),
                Spear(_) => {
                    self.launch(a, 3);
                    self.spears += 1;
                }
                Sapling(p) => {
                    if self.garden.sapling(a, p) {
                        self.sapling_id = self.sapling_id.wrapping_add(1);
                    } else {
                        a.cd[Q] = 0.;
                        a.say("NEED OPEN GROUND");
                    }
                }
                Bloom(p) => {
                    self.garden.plant(a, p);
                    if self.spent == 0 {
                        self.refill = BLOOM_REFILL;
                    }
                    self.spent += 1;
                    if self.spent == BLOOM_CHARGES {
                        a.cd[C] = self.refill;
                        a.total[C] = BLOOM_REFILL;
                    }
                }
                Forest(p) => self.garden.summon(a, p),
            }
        }
        self.cast = (age + 0.00001 < end).then_some((act, age));
        if self.cast.is_none() && matches!(act, Spear(_)) && a.buttons.guard {
            self.branch_carry = (age - end).max(0.);
        }
    }
    pub(super) fn step(&mut self, a: &mut Arena) {
        // Keep R reserved through the windup and the forest's last tick.
        // If the cast is interrupted, the normal countdown resumes.
        if matches!(self.cast, Some((Forest(_), _))) || self.garden.forest_active() {
            a.cd[R] = FOREST_CD;
        }
        dec(&mut self.combo);
        if self.combo <= 0. {
            self.next = 0;
        }
        dec(&mut self.buffered);
        if self.spent > 0 {
            dec(&mut self.refill);
            if self.refill <= 0. {
                self.spent = 0;
            }
        }
        self.arrows(a);
        self.bites += self.garden.step(a, self.held_target(), self.lane);
        // A held basic attack starts another throw as soon as the vine hits.
        // A deliberate follow-up must still take precedence over that throw.
        if ((a.buttons.tap[E] && self.travel.marked()) || (a.want(SHIFT) && !self.spring_blocked))
            && a.z <= 0.
            && matches!(self.cast, Some((Throw(_), _)))
        {
            self.cast = None;
            self.buffered = 0.;
        }
        self.travel.passive(a, self.spring_blocked);
        if !a.tumbling() {
            if a.buttons.tap[L] && !self.can_spiral() {
                self.buffered = 0.25;
            }
            if self.cast.is_none() && !self.travel.busy() && !self.travel.dive_input(a) {
                self.decide(a);
            }
            if let Some((act, age)) = self.cast.take() {
                self.casting(a, act, age);
            } else if !self.travel.step(a, &mut self.dives) {
                a.walk(1., true);
                a.fall(G);
                self.travel.air_pose(a);
            }
        }
        a.charges[C] = Some(BLOOM_CHARGES - self.spent);
        a.charges[B] = (self.branches() > 0).then(|| self.branches());
    }
}
