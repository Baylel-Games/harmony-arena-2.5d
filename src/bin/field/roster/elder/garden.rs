//! C, Q and R summons are separate. A plant has one stable contact
//! slot for its whole lifetime, even when the earlier of two blooms dies.
use super::*;

mod sapling;
pub(in crate::roster) use sapling::LaneOrder;
pub(super) use sapling::CAST_RANGE;
pub(super) const FOREST_RADIUS: f32 = tempo::area(2100.) * 1.10;
const FOREST_TIME: f32 = 15.;
const FOREST_ROOT: f32 = 1.33;
const SNARE_WINDUP: f32 = 0.26;
// C owns the first two slots, then R's five blooms and giant, then Q's pair.
const SITES: [V; 5] = [
    [0.185, -0.570],
    [0.175, 0.538],
    [-0.478, 0.347],
    [-0.453, -0.329],
    [0.60, 0.],
];
pub(super) const TREANT: usize = 2 + SITES.len();
pub(in crate::roster) const SAPLING: usize = TREANT + 1;
pub(in crate::roster) const SAPLINGS: usize = 2;
pub(in crate::roster) const PETS: usize = SAPLING + SAPLINGS;
// Preserve the duel slot map above. Additional summons live in the run only.
const SAP_END: usize = SAPLING + 4;
const CULTIVATED: [usize; 4] = [0, 1, SAP_END, SAP_END + 1];
const TEMP: usize = SAP_END + 2;
const WILD: usize = TEMP + 2;
pub(in crate::roster) const CAPACITY: usize = WILD + 4;
const VITALITY: [f32; CAPACITY] = [
    46.875, 46.875, 37.5, 37.5, 37.5, 37.5, 37.5, 80., 65., 65., 65., 65., 46.875, 46.875, 46.875,
    46.875, 37.5, 37.5, 37.5, 37.5,
];

#[derive(Default, Clone)]
struct Crossbite {
    previous: Option<(usize, f32)>,
    ready: f32,
}

#[derive(Clone, Copy)]
struct Bite {
    slot: usize,
    aim: Point,
    age: f32,
}
#[derive(Clone, Copy)]
struct Pet {
    p: V,
    hp: f32,
    age: f32,
    cooldown: f32,
    target: Option<Bite>,
    facing: f32,
    flash: f32,
    cycle: f32,
    sprint: f32,
    rest: f32,
    prior: Option<(usize, f32)>,
    grafts: u8,
}
impl Pet {
    fn new(index: usize, p: V, yaw: f32) -> Self {
        Self {
            p,
            hp: VITALITY[index],
            age: 0.,
            cooldown: 0.38,
            target: None,
            facing: yaw,
            flash: 0.,
            cycle: 0.,
            sprint: 0.,
            rest: 0.,
            prior: None,
            grafts: 0,
        }
    }
    fn prey(&self, a: &Arena, held: Option<usize>, reach: f32, height: f32) -> Option<usize> {
        (0..a.foes.len())
            .filter(|&i| {
                let t = a.foes[i];
                !t.hidden
                    && t.p != duel::ABSENT
                    && !t.structure
                    && t.z <= height
                    && dist(self.p, t.p) <= reach
                    && a.clear(self.p, t.p)
            })
            .min_by(|&i, &j| {
                let priority = |k| {
                    if held == Some(k) {
                        0
                    } else if a.hero_target(k) {
                        1
                    } else {
                        2
                    }
                };
                priority(i)
                    .cmp(&priority(j))
                    .then_with(|| dist(self.p, a.foes[i].p).total_cmp(&dist(self.p, a.foes[j].p)))
            })
    }
    fn bloom(
        &mut self,
        a: &mut Arena,
        held: Option<usize>,
        wild: bool,
        growth: f32,
    ) -> (u32, Option<usize>) {
        let mut victim = None;
        let reach = if wild {
            tempo::court(1040.)
        } else {
            tempo::court(1000.)
        };
        let height = if wild {
            tempo::air(1560.)
        } else {
            tempo::air(1500.)
        };
        if self.target.is_none() && self.cooldown <= 0. {
            if let Some(i) = self.prey(a, held, reach, height) {
                self.target = Some(Bite {
                    slot: i,
                    aim: a.foes[i].body(34.),
                    age: 0.,
                });
                self.cooldown = 1.30;
            }
        }
        let root = pt(self.p, 23. * growth);
        let mut head = raise(root, 5. + 2. * (self.age * 5.).sin());
        let mut jaw = "grove-bloom";
        let mut bites = 0;
        if let Some(mut bite) = self.target.take() {
            bite.age += STEP;
            let t = a.foes[bite.slot];
            if bite.age < 0.20 && !t.hidden && t.p != duel::ABSENT {
                bite.aim = t.body(34.);
            }
            let point = xy(bite.aim);
            self.facing = facing(sub(point, self.p));
            let amount = if bite.age < 0.36 {
                smooth((bite.age - 0.21) / 0.15)
            } else {
                1. - smooth((bite.age - 0.36) / 0.25)
            };
            head = mix3(head, raise(bite.aim, -11.), amount);
            if bite.age < 0.36 {
                jaw = "grove-maw";
                a.fx.ring(point, 30., if bite.age < 0.2 { SAP } else { THORN }, 0.86);
                a.fx.streak(raise(root, 12.), bite.aim, 1.3, THORN, 0.53);
            } else {
                jaw = "grove-bud";
            }
            if cross_at(bite.age, 0.36) {
                bites = 1;
                a.fx.flash(bite.aim, 16., THORN);
                // After the warning commits, moving sideways dodges the bite.
                if !t.hidden
                    && dist(t.p, point) <= 30.
                    && (t.body(34.)[2] - bite.aim[2]).abs() < 42.
                    && dist(self.p, t.p) <= reach + 10.
                    && t.z <= height
                    && a.clear(self.p, t.p)
                {
                    a.strike(
                        bite.slot,
                        10.,
                        THORN,
                        Strike::touch(sub(t.p, a.p)).from(self.p),
                    );
                    victim = Some(bite.slot);
                    if self.grafts > 0 {
                        self.grafts -= 1;
                        a.extra_hit(bite.slot, 10., 0.08, THORN);
                    }
                    let t = &mut a.foes[bite.slot];
                    if t.z > 5. {
                        t.pull_down = true;
                    } else {
                        t.hinder(0.30, 1.30);
                    }
                }
            }
            if bite.age < 0.61 {
                self.target = Some(bite);
            }
        }
        a.fx.piece(
            "grove-stem",
            pt(self.p, 0.),
            0.86 * growth,
            self.facing,
            WHITE,
            1.,
        );
        if dist(self.p, xy(head)) > 9. {
            a.fx.streak(root, raise(head, 9.), 7., [82, 155, 48], 1.);
            a.fx.streak(raise(root, 2.), raise(head, 12.), 2., LEAF, 1.);
        }
        let mut flower = a.fx.obj(
            jaw,
            raise(head, -10. * growth),
            growth * 0.77,
            self.facing,
            WHITE,
            1.,
        );
        flower.flash = self.flash * 4.;
        a.fx.still.push(flower);
        (bites, victim)
    }
    fn treant(&mut self, a: &mut Arena, held: Option<usize>, growth: f32) {
        let mut pose = "treant-idle";
        let mut frame = (self.age / 2.5).fract();
        dec(&mut self.rest);
        dec(&mut self.sprint);
        if self.age < 0.67 {
            pose = "treant-rise";
            frame = self.age / 0.67;
        } else if let Some(mut swing) = self.target.take() {
            swing.age += STEP;
            pose = "treant-swing";
            frame = sat(swing.age / 1.117);
            if swing.age < 0.43 {
                a.fx.ring(xy(swing.aim), 40., SAP, 0.8);
            }
            if cross_at(swing.age, 0.43) {
                let t = a.foes[swing.slot];
                let impact = xy(swing.aim);
                a.fx.shock(impact, 44., SAP, 0.23);
                if !t.hidden
                    && t.z < 79.
                    && dist(t.p, impact) < 48.
                    && dist(self.p, t.p) < 112.
                    && a.clear(self.p, t.p)
                {
                    a.strike(
                        swing.slot,
                        18.,
                        SAP,
                        Strike::touch(sub(t.p, a.p)).from(self.p),
                    );
                    a.foes[swing.slot].hinder(0.5, 2.5);
                }
            }
            if swing.age < 0.95 {
                self.target = Some(swing);
            }
        } else {
            let enemy = self.prey(a, held, tempo::court(8000.), 135.);
            let goal = enemy.map_or(a.p, |i| a.foes[i].p);
            let d = dist(self.p, goal);
            let axis = towards(self.p, goal);
            if d > 2. {
                self.facing = facing(axis);
            }
            if let Some(i) = enemy {
                if self.rest <= 0.
                    && self
                        .prior
                        .is_some_and(|(id, prev)| id == i && d > prev + 0.12)
                    && d > 135.
                {
                    self.sprint = 1.25;
                    self.rest = 5.;
                }
                self.prior = Some((i, d));
            } else {
                self.prior = None;
            }
            if let Some(i) =
                enemy.filter(|&i| d < tempo::body(210.) && a.foes[i].z < 73. && self.cooldown <= 0.)
            {
                self.target = Some(Bite {
                    slot: i,
                    aim: a.foes[i].body(36.),
                    age: 0.,
                });
                self.cooldown = 1.5;
            } else if d > if enemy.is_some() {
                73.
            } else {
                tempo::court(500.)
            } {
                let speed = tempo::court(if self.sprint > 0. { 1050. } else { 750. });
                let q = a
                    .walls
                    .move_circle(self.p, mul(axis, speed * STEP), 17., HEIGHT)
                    .pos;
                self.cycle = (self.cycle + dist(self.p, q) / 225.).fract();
                self.p = q;
                pose = "treant-run";
                frame = self.cycle;
            }
        }
        let mut body =
            a.fx.pose(pose, frame, pt(self.p, 0.), self.facing, 1.30 * growth);
        body.flash = self.flash * 4.;
        a.fx.still.push(body);
    }
}

#[derive(Clone, Copy, Default)]
struct Snare {
    delay: f32,
    reset: f32,
    tree: V,
}
#[derive(Clone)]
struct Forest {
    p: V,
    age: f32,
    snares: Vec<Snare>,
    trees: Vec<(V, f32)>,
}
impl Forest {
    fn inside(center: V, t: &Dummy) -> bool {
        !t.structure && !t.hidden && dist(t.p, center) <= FOREST_RADIUS
    }
    fn new(a: &Arena, p: V) -> Self {
        let trees = (0..12)
            .filter_map(|i| {
                let yaw = i as f32 * TAU / 12. + a.yaw;
                let q = offset(p, polar(yaw), FOREST_RADIUS);
                // Trees are warning landmarks, never invisible terrain.
                a.free(q, 10.).then_some((q, yaw))
            })
            .collect();
        Self {
            p,
            age: 0.,
            snares: vec![],
            trees,
        }
    }
    // At a wall, projecting straight out from the cast can put several
    // flowers on the same spot. Search the nearby arc, then a smaller ring.
    // Keep the search order deterministic for replay and rollback.
    fn bloom_site(&self, a: &Arena, site: V, pets: &[Option<Pet>; CAPACITY]) -> Option<V> {
        let start = facing(site);
        let range = FOREST_RADIUS * len(site);
        // A branch can grow over the center between individual blooms.
        // Move only the search origin, never the forest or its effects.
        let origin = a.walls.push_out(self.p, 12., HEIGHT);
        let clear = a.free(origin, 12.);
        let mut fallback = None;
        let mut best_gap = 24.;
        for scale in [1., 0.66, 0.40] {
            for step in 0..24 {
                let delta = ((step + 1) / 2) as f32 * PI / 12.;
                let axis = polar(start + if step % 2 == 0 { delta } else { -delta });
                let p = if clear {
                    a.reach(origin, axis, range * scale, 12.)
                } else {
                    offset(self.p, axis, range * scale)
                };
                if dist(self.p, p) > FOREST_RADIUS || !a.free(p, 12.) {
                    continue;
                }
                let gap = pets
                    .iter()
                    .flatten()
                    .map(|t| dist(t.p, p))
                    .fold(dist(self.p, p), f32::min);
                if gap >= 58. && dist(self.p, p) >= range * scale * 0.8 {
                    return Some(p);
                }
                if gap >= best_gap {
                    fallback = Some(p);
                    best_gap = gap;
                }
            }
        }
        fallback
    }
    fn step(&mut self, a: &mut Arena) {
        self.age += STEP;
        let fade = smooth((FOREST_TIME - self.age) / 0.46);
        a.fx.ring(self.p, FOREST_RADIUS, [139, 216, 94], 0.51 * fade);
        for i in 0..24 {
            let yaw = i as f32 * TAU / 24. + self.age * 0.07;
            let at = offset(
                self.p,
                polar(yaw),
                FOREST_RADIUS - 6. - 4. * (3. * yaw + self.age).sin(),
            );
            let y = 4. + 8. * (1. + (yaw * 6. - self.age * 2.).sin());
            a.fx.piece("mote", pt(at, y), 0.97, yaw, SAP, fade * 0.78);
        }
        for (i, &(p, yaw)) in self.trees.iter().enumerate() {
            let age = self.age - i as f32 * 0.035;
            let scale = smooth(age / 0.52) * fade;
            let alpha = 0.93;
            a.fx.piece(
                "grove-tree",
                pt(p, 0.),
                scale * (0.68 + 0.08 * (i % 4) as f32),
                yaw + 0.11 * (self.age + i as f32).sin(),
                WHITE,
                alpha,
            );
            if age > 0. && pulse(age, 0.87) {
                a.fx.debris("grove-leaf", pt(p, 75.), 1, WHITE, 88.);
            }
            let spot = offset(self.p, polar(yaw + PI / 12.), FOREST_RADIUS - 9.);
            a.fx.piece(
                "grove-leaf",
                pt(spot, 2.),
                scale * 0.97,
                yaw + PI / 12.,
                WHITE,
                0.9,
            );
        }
        self.snares.resize(a.foes.len(), Snare::default());
        for (i, s) in self.snares.iter_mut().enumerate() {
            dec(&mut s.reset);
            let t = a.foes[i];
            let inside = Self::inside(self.p, &t);
            if inside {
                a.foes[i].hinder(0.20, STEP * 2.);
            }
            if !inside || !a.hero_target(i) || t.z < 12. || t.held() {
                s.delay = 0.;
                continue;
            }
            if s.delay > 0. {
                if !a.clear(s.tree, t.p) {
                    s.delay = 0.;
                    continue;
                }
                let at = t.body(31.);
                a.fx.streak(pt(s.tree, 85.), at, 3., THORN, 0.77);
                a.fx.ring(t.p, 24., THORN, 0.92);
                dec(&mut s.delay);
                if s.delay <= 0. {
                    a.strike(i, 10., THORN, Strike::touch(sub(t.p, a.p)).from(s.tree));
                    a.foes[i].pull_down = true;
                    a.foes[i].stun = t.stun.max(0.75);
                    a.foes[i].tag("GROUNDED", 0.75);
                    a.fx.shock(t.p, 37., LEAF, 0.22);
                }
            } else if s.reset <= 0. && self.age >= 0.72 && self.age + SNARE_WINDUP < FOREST_TIME {
                if let Some(&(tree, _)) = self
                    .trees
                    .iter()
                    .filter(|(p, _)| a.clear(*p, t.p))
                    .min_by(|(x, _), (y, _)| dist(*x, t.p).total_cmp(&dist(*y, t.p)))
                {
                    s.tree = tree;
                    s.delay = SNARE_WINDUP;
                    s.reset = 2.;
                }
            }
        }
    }
}

#[derive(Default, Clone)]
pub(super) struct Garden {
    pets: [Option<Pet>; CAPACITY],
    crossbites: Vec<Crossbite>,
    forest: Option<Forest>,
}
impl Garden {
    // At ground level the cursor often points directly under a hero.
    // Spread casts onto the closest clear patch, within the spell's
    // original reach. Two simultaneous blooms should read as two units.
    fn site(&self, a: &Arena, goal: V, index: usize) -> Option<V> {
        let (gap, radius, max, start) = match index {
            // Both Q bodies favour Elder's side on an occupied cast. If
            // the first gets the exact point, its partner stands beside it.
            TREANT => (78., 18., tempo::court(3200.), 0.),
            SAPLING..SAP_END => {
                let angle = if index == SAPLING {
                    PI - PI / 6.
                } else if self.pets[SAPLING].is_some_and(|p| p.p == goal) {
                    PI / 2.
                } else {
                    PI + PI / 6.
                };
                (54., RADIUS, CAST_RANGE, angle)
            }
            _ => {
                let sign = if self.pets[0].is_some() { 1. } else { -1. };
                (50., 12., tempo::court(2700.), sign * PI / 6.)
            }
        };
        let free = |p| {
            dist(p, a.p) >= gap
                && dist(p, a.p) <= max + 0.1
                && a.free(p, radius)
                && a.clear(goal, p)
                && (!(SAPLING..SAP_END).contains(&index) || a.clear(a.p, p))
                && !a.foes.iter().any(|t| !t.hidden && dist(t.p, p) < gap)
                && !self.pets.iter().flatten().any(|t| dist(t.p, p) < gap)
        };
        if free(goal) {
            return Some(goal);
        }
        for r in [gap + 1., gap * 1.52, gap * 2.] {
            for j in 0..12 {
                let yaw = a.yaw
                    + start
                    + ((j + 1) / 2) as f32 * PI / 6. * if j % 2 == 0 { 1. } else { -1. };
                let p = offset(goal, polar(yaw), r);
                if free(p) {
                    return Some(p);
                }
            }
        }
        // A crowded choke can leave no fully separated patch. Keep both
        // Q bodies within range and out of cover even in that case.
        if (SAPLING..SAP_END).contains(&index) {
            for (origin, r) in [
                (goal, gap),
                (goal, gap * 1.5),
                (goal, gap * 2.),
                (goal, gap * 3.),
                (a.p, gap),
                (a.p, 34.),
            ] {
                for j in 0..12 {
                    let p = offset(origin, polar(a.yaw + start + j as f32 * PI / 6.), r);
                    if a.free(p, radius)
                        && dist(p, a.p) <= max + 0.1
                        && a.clear(a.p, p)
                        && a.clear(goal, p)
                        && self.pets[SAPLING..SAP_END]
                            .iter()
                            .flatten()
                            .all(|t| dist(t.p, p) >= 34.)
                    {
                        return Some(p);
                    }
                }
            }
        }
        None
    }
    fn oldest(&self, slots: &[usize]) -> usize {
        slots
            .iter()
            .copied()
            .find(|&i| self.pets[i].is_none())
            .unwrap_or_else(|| {
                slots
                    .iter()
                    .copied()
                    .reduce(|i, j| {
                        if self.pets[j].unwrap().age > self.pets[i].unwrap().age {
                            j
                        } else {
                            i
                        }
                    })
                    .unwrap()
            })
    }
    pub(super) fn sprout(&mut self, a: &mut Arena, p: V) {
        let i = self.oldest(&[TEMP, TEMP + 1]);
        self.pets[i] = Some(Pet::new(i, p, a.yaw));
        a.fx.shock(p, 43., LEAF, 0.27);
    }
    pub(super) fn graft(&mut self, a: &mut Arena, from: V) -> bool {
        for (i, p) in self.pets.iter_mut().enumerate() {
            if (TREANT..SAP_END).contains(&i) {
                continue;
            }
            if let Some(pet) = p.as_mut().filter(|p| near_segment(from, a.p, p.p) < 37.) {
                pet.grafts = 3;
                a.fx.shock(pet.p, 53., SAP, 0.27);
                a.say("GRAFTED");
                return true;
            }
        }
        false
    }
    pub(super) fn plant(&mut self, a: &mut Arena, p: V) {
        let i = self.oldest(&CULTIVATED[..a.value(C) as usize]);
        let p = self.site(a, p, i).unwrap_or(p);
        self.pets[i] = Some(Pet::new(i, p, a.yaw));
        a.fx.shock(p, 36., LEAF, 0.22);
        a.fx.debris("grove-leaf", pt(p, 2.), 7, WHITE, 105.);
    }
    pub(super) fn summon(&mut self, a: &mut Arena, p: V) {
        // Sample the cast circle once at release, before moving the Treant to free ground.
        for i in 0..a.foes.len() {
            if !a.hero_target(i) {
                continue;
            }
            let t = &mut a.foes[i];
            if !t.snare_blocked && Forest::inside(p, t) {
                t.net = t.net.max(FOREST_ROOT);
                t.tag("ROOTED", FOREST_ROOT);
            }
        }
        self.forest = Some(Forest::new(a, p));
        self.pets[2..=TREANT].fill(None);
        self.pets[WILD..].fill(None);
        let site = self.site(a, p, TREANT).unwrap_or(p);
        self.pets[TREANT] = Some(Pet::new(TREANT, site, a.yaw));
        a.fx.shock(p, FOREST_RADIUS, SAP, 0.52);
        a.fx.debris("grove-leaf", pt(p, 18.), 20, WHITE, 250.);
    }
    pub(super) fn step(
        &mut self,
        a: &mut Arena,
        held: Option<usize>,
        lane: [Option<LaneOrder>; SAPLINGS],
    ) -> u32 {
        if let Some(f) = &mut self.forest {
            f.step(a);
            let count = a.value(R) as usize;
            for j in 0..count {
                let site = if count == 5 {
                    SITES[j]
                } else {
                    mul(polar(TAU * j as f32 / count as f32), 0.60)
                };
                if cross_at(f.age, 0.38 + j as f32 * 0.1) {
                    let Some(p) = f.bloom_site(a, site, &self.pets) else {
                        continue;
                    };
                    let index = if j < 5 { 2 + j } else { WILD + j - 5 };
                    self.pets[index] = Some(Pet::new(index, p, facing(sub(f.p, p))));
                    a.fx.shock(p, 32., LEAF, 0.26);
                }
            }
            if f.age >= FOREST_TIME {
                self.pets[2..=TREANT].fill(None);
                self.pets[WILD..].fill(None);
                self.forest = None;
            }
        }
        // Use the same snapshot for steering on both sides of the pair.
        if a.special(C) {
            self.crossbites
                .resize_with(a.foes.len(), Crossbite::default);
        }
        let pair: [Option<V>; 4] =
            std::array::from_fn(|j| self.pets[SAPLING + j].filter(|p| p.hp > 0.).map(|p| p.p));
        let mut bites = 0;
        for (i, p) in self.pets.iter_mut().enumerate() {
            let Some(pet) = p else { continue };
            pet.age += STEP;
            let remaining = match i {
                0 | 1 | SAP_END..TEMP => 10. - pet.age,
                TEMP..WILD => 4. - pet.age,
                SAPLING..SAP_END => sapling::LIFETIME - pet.age,
                _ => FOREST_TIME - self.forest.as_ref().map_or(0., |f| f.age),
            };
            if pet.hp <= 0. || remaining <= 0. {
                a.fx.debris("grove-leaf", pt(pet.p, 20.), 7, WHITE, 100.);
                *p = None;
                continue;
            }
            dec(&mut pet.cooldown);
            dec(&mut pet.flash);
            let growth = smooth(pet.age / 0.29) * smooth(remaining / 0.31);
            if (SAPLING..SAP_END).contains(&i) {
                let j = i - SAPLING;
                pet.little_treant(
                    a,
                    held,
                    lane.get(j).copied().flatten(),
                    growth,
                    j,
                    pair[j ^ 1],
                );
                if a.special(Q) {
                    let head = pt(pet.p, 59. * growth);
                    a.fx.piece("grove-bloom", head, 0.58 * growth, pet.facing, WHITE, 1.);
                    if pet.age >= 1. && pulse(pet.age, 1.) {
                        if let Some(id) = a.nearest_enemy(pet.p, tempo::court(1000.), 0) {
                            a.arc_to(pet.p, id, 6., THORN);
                        }
                    }
                }
            } else if i == TREANT {
                pet.treant(a, held, growth);
                if a.special(R) && pet.age >= 3. && pulse(pet.age, 3.) {
                    arrows::spikes(a, pet.p, FOREST_RADIUS, LEAF);
                    for slot in 0..a.foes.len() {
                        if !a.enemy(slot)
                            || !Forest::inside(pet.p, &a.foes[slot])
                            || !a.clear(pet.p, a.foes[slot].p)
                        {
                            continue;
                        }
                        a.arc_to(pet.p, slot, 10., LEAF);
                        let foe = &mut a.foes[slot];
                        if !foe.snare_blocked {
                            foe.net = foe.net.max(0.5);
                            foe.tag("ROOTED", 0.5);
                        }
                    }
                }
            } else {
                let wild = (2..TREANT).contains(&i) || i >= WILD;
                let (count, hit) = pet.bloom(a, held, wild, growth);
                bites += count;
                if let Some(id) = hit.filter(|_| a.special(C)) {
                    let c = &mut self.crossbites[id];
                    if a.time >= c.ready
                        && c.previous
                            .is_some_and(|(other, t)| other != i && a.time - t <= 1.0001)
                    {
                        a.arc_to(pet.p, id, 16., THORN);
                        let foe = &mut a.foes[id];
                        if !foe.snare_blocked {
                            foe.net = foe.net.max(1.);
                            foe.tag("ROOTED", 1.);
                        }
                        c.ready = a.time + 3.;
                        c.previous = None;
                    } else {
                        c.previous = Some((i, a.time));
                    }
                }
            }
        }
        bites
    }
}
impl Grove {
    pub(in crate::roster) fn retire_target(&mut self, slot: usize) {
        if let Some(c) = self.garden.crossbites.get_mut(slot) {
            *c = Crossbite::default();
        }
    }
    pub(super) fn digest_garden(&self, add: &mut impl FnMut(u32)) {
        for p in &self.garden.pets[..PETS] {
            let Some(p) = p else {
                add(0);
                continue;
            };
            for x in [p.p[0], p.p[1], p.hp, p.age, p.cooldown, p.sprint, p.rest] {
                add((x * 120.).round() as i32 as u32);
            }
            if let Some((index, distance)) = p.prior {
                add(1 + index as u32);
                add((distance * 16.).round() as u32);
            } else {
                add(0);
            }
            if let Some(t) = p.target {
                add(1 + t.slot as u32);
                for x in [t.aim[0], t.aim[1], t.age] {
                    add((x * 120.).round() as i32 as u32);
                }
            } else {
                add(0);
            }
        }
        if let Some(f) = &self.garden.forest {
            for x in [f.p[0], f.p[1], f.age] {
                add((x * 120.).round() as i32 as u32);
            }
            for s in &f.snares {
                add((s.delay * 120.).round() as u32);
                add((s.reset * 120.).round() as u32);
            }
        }
    }
    pub(in crate::roster) fn pet(&self, index: usize) -> Option<(V, f32, f32)> {
        let p = self.garden.pets[index]?;
        (p.hp > 0.).then_some((
            p.p,
            p.hp / VITALITY[index],
            match index {
                TREANT => 1.38,
                SAPLING.. => 0.73,
                _ => 0.78,
            },
        ))
    }
    pub(in crate::roster) fn hurt_pet(&mut self, index: usize, damage: f32) {
        if let Some(p) = &mut self.garden.pets[index] {
            p.hp = (p.hp - damage).max(0.);
            p.flash = 0.16;
        }
    }
    pub(in crate::roster) fn pets_alive(&self) -> bool {
        self.garden.pets.iter().any(Option::is_some)
    }
}
