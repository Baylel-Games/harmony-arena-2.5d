//! Both Q Treants share the Forest rig, with independent bodies and orders.
use super::*;

pub(super) const LIFETIME: f32 = 12.;
pub(in crate::roster::elder) const CAST_RANGE: f32 = 500.;
const COMMAND_RANGE: f32 = 550.;
const REACH: f32 = 63.;
const WINDUP: f32 = 0.30;
const ATTACK_PERIOD: f32 = 1.20;
const DAMAGE: f32 = 9.;

#[derive(Clone, Copy)]
pub(in crate::roster) struct LaneOrder {
    pub march: V,
    // Post slots in the owner's contact list. Checked again on impact.
    pub supported: crate::HitMask,
}

impl Garden {
    pub(in crate::roster::elder) fn sapling(&mut self, a: &mut Arena, goal: V) -> bool {
        // Keep the original cursor position, but account for movement and
        // walls that appeared between the button press and the release.
        let goal = a.reach(
            a.p,
            towards(a.p, goal),
            dist(a.p, goal).min(CAST_RANGE),
            12.,
        );
        // Plan both sites before retiring the old pair or emitting effects.
        let old: [_; 4] = std::array::from_fn(|j| self.pets[SAPLING + j].take());
        for i in SAPLING..SAPLING + a.value(Q) as usize {
            let Some(site) = self.site(a, goal, i) else {
                self.pets[SAPLING..SAP_END].copy_from_slice(&old);
                return false;
            };
            self.pets[i] = Some(Pet::new(i, site, a.yaw));
        }
        for pet in old.iter().flatten() {
            a.fx.debris("grove-leaf", pt(pet.p, 34.), 6, LEAF, 85.);
        }
        for pet in self.pets[SAPLING..SAP_END].iter().flatten() {
            a.fx.shock(pet.p, 45., SAP, 0.31);
            a.fx.debris("grove-leaf", pt(pet.p, 6.), 12, WHITE, 128.);
        }
        true
    }
}

impl Grove {
    pub(in crate::roster::elder) fn sapling_hint(&self, a: &Arena) -> Option<String> {
        let mut alive = self.garden.pets[SAPLING..SAP_END]
            .iter()
            .flatten()
            .filter(|p| p.hp > 0.);
        let pet = alive.next()?;
        let other = alive.next();
        let count = if other.is_some() {
            2 + alive.count()
        } else {
            1
        };
        let order = if other.is_some_and(|p| p.linked(a) != pet.linked(a)) {
            "SPLIT"
        } else if pet.linked(a) {
            "LINK"
        } else if self.lane.iter().any(Option::is_some) {
            "PUSH"
        } else {
            "GUARD"
        };
        Some(format!(
            "{count} {order}  {:.1}S",
            (LIFETIME - pet.age).max(0.)
        ))
    }
}

impl Pet {
    fn linked(&self, a: &Arena) -> bool {
        dist(a.p, self.p) <= COMMAND_RANGE
    }

    fn legal(&self, a: &Arena, slot: usize, lane: Option<LaneOrder>) -> bool {
        a.foes.get(slot).is_some_and(|t| {
            t.p != duel::ABSENT
                && !t.hidden
                && t.z < 65.
                && (!t.structure || lane.is_some_and(|o| o.supported & (1 << slot) != 0))
        })
    }

    fn focus(&self, a: &Arena, held: Option<usize>, lane: Option<LaneOrder>) -> Option<usize> {
        if self.linked(a) {
            // Use the exact hover/lock if possible. Free aim (including the
            // arena and the bot's delayed cursor) can also point at a body.
            let marked = held.or(a.target).or_else(|| {
                (0..a.foes.len())
                    .filter(|&i| self.legal(a, i, lane))
                    .filter(|&i| dist(a.goal, a.foes[i].p) <= 32.)
                    .min_by(|&i, &j| {
                        dist(a.goal, a.foes[i].p).total_cmp(&dist(a.goal, a.foes[j].p))
                    })
            });
            if let Some(i) = marked.filter(|&i| {
                self.legal(a, i, lane) && a.clear(a.p, a.foes[i].p) && a.clear(self.p, a.foes[i].p)
            }) {
                return Some(i);
            }
        }
        // Uncommanded Treants never aggro neutral camps. Prioritise the
        // colliding wave, then nearby defenders and escorted structures.
        (0..a.foes.len())
            .filter(|&i| {
                let t = a.foes[i];
                let range = if t.structure || t.lane_unit {
                    203.
                } else if a.hero_target(i) {
                    if lane.is_some() {
                        160.
                    } else {
                        310.
                    }
                } else {
                    return false;
                };
                self.legal(a, i, lane) && dist(self.p, t.p) <= range && a.clear(self.p, t.p)
            })
            .min_by(|&i, &j| {
                let rank = |i: usize| {
                    let t = a.foes[i];
                    (
                        u8::from(!t.lane_unit) + u8::from(t.structure),
                        dist(self.p, t.p),
                    )
                };
                let (x, dx) = rank(i);
                let (y, dy) = rank(j);
                x.cmp(&y).then_with(|| dx.total_cmp(&dy))
            })
    }

    pub(super) fn little_treant(
        &mut self,
        a: &mut Arena,
        held: Option<usize>,
        lane: Option<LaneOrder>,
        growth: f32,
        index: usize,
        partner: Option<V>,
    ) {
        let mut pose = "treant-idle";
        let mut frame = (self.age / 2.2).fract();
        if self.age < 0.46 {
            pose = "treant-rise";
            frame = self.age / 0.46;
        } else if let Some(mut swing) = self.target.take() {
            swing.age += STEP;
            pose = "treant-swing";
            frame = sat(swing.age / 0.78);
            let impact = xy(swing.aim);
            if swing.age < WINDUP {
                a.fx.ring(impact, 26., LEAF, 0.65);
            }
            if cross_at(swing.age, WINDUP) && self.legal(a, swing.slot, lane) {
                let t = a.foes[swing.slot];
                if dist(impact, t.p) < 36.
                    && dist(self.p, t.p) < REACH + 20.
                    && a.clear(self.p, t.p)
                {
                    let strike = Strike::touch(sub(t.p, self.p));
                    if a.dueling && index < SAPLINGS && a.hero_target(swing.slot) {
                        a.sapling_hit[index] = Some((swing.slot, self.p, DAMAGE));
                        a.hit_feedback(swing.slot, DAMAGE, LEAF, strike);
                    } else {
                        a.strike(swing.slot, DAMAGE, LEAF, strike);
                    }
                    a.fx.debris("grove-leaf", pt(t.p, 24.), 3, WHITE, 67.);
                }
            }
            if swing.age < 0.72 {
                self.target = Some(swing);
            }
        } else {
            let target = self.focus(a, held, lane);
            let fallback = lane.map_or(a.p, |o| o.march);
            let goal = target.map_or(fallback, |i| a.foes[i].p);
            let d = dist(self.p, goal);
            let axis = towards(self.p, goal);
            if d > 2. {
                self.facing = facing(axis);
            }
            let stop = if target.is_some() {
                49.
            } else if lane.is_some() {
                2.
            } else {
                92.
            };
            if let Some(i) = target.filter(|_| d <= REACH && self.cooldown <= 0.) {
                self.target = Some(Bite {
                    slot: i,
                    aim: a.foes[i].body(30.),
                    age: 0.,
                });
                self.cooldown = ATTACK_PERIOD;
            } else if d > stop {
                let speed = if target.is_some() { 184. } else { 144. };
                let step = (speed * STEP).min(d - stop);
                // Steer around the sibling while chasing the same body.
                // A soft flank keeps narrow passages traversable.
                let mut heading = axis;
                if let Some(partner) = partner {
                    let delta = sub(self.p, partner);
                    let gap = len(delta);
                    if gap < 45. && (gap < 0.01 || dot(axis, delta) < 0.) {
                        let cross = dot(side(axis), delta);
                        let sign = if cross.abs() > 0.01 {
                            cross.signum()
                        } else if index == 0 {
                            1.
                        } else {
                            -1.
                        };
                        heading = dir(offset(axis, side(axis), sign * (45. - gap) / 18.));
                    }
                }
                let next = a
                    .walls
                    .move_circle(self.p, mul(heading, step), RADIUS, HEIGHT)
                    .pos;
                let travel = dist(self.p, next);
                self.p = next;
                if travel > 0.01 {
                    self.cycle = (self.cycle + travel / 121.).fract();
                    pose = "treant-run";
                    frame = self.cycle;
                }
            }
        }
        let mut body =
            a.fx.pose(pose, frame, pt(self.p, 0.), self.facing, 0.68 * growth);
        body.flash = self.flash * 4.;
        body.tint = [216, 255, 190];
        a.fx.still.push(body);
    }
}
