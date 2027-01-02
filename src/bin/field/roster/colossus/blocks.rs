//! Ice Block. The three pieces share a cast but never HP or flight state.
use super::*;

const HALF_WIDTH: f32 = 43.;
const HP: f32 = 70.;
const LIFE: f32 = 6.;
const SPEED: f32 = tempo::court(3650.);
// The tallest ice tip is 87 units high at 0.97 scale, plus up to 15 of lift.
const FLYING_TOP: f32 = 100.;

#[derive(Clone, Copy)]
struct Block {
    at: V,
    d: V,
    age: f32,
    hp: f32,
    launched: bool,
    travel: f32,
}
impl Block {
    fn standing(&self) -> bool {
        !self.launched && self.hp > 0. && self.age < LIFE
    }
    // Punch the near face of either wing without having to leave cover.
    fn reachable(&self, p: V) -> bool {
        let v = sub(p, self.at);
        let edge = (dot(v, side(self.d)).abs() - HALF_WIDTH).max(0.);
        let depth = dot(v, self.d);
        depth * depth + edge * edge < 77. * 77.
    }
    fn fly(&mut self, a: &mut Arena) -> bool {
        let last = self.at;
        self.at = offset(self.at, self.d, SPEED * STEP);
        self.travel += SPEED * STEP;
        // A body above the ice must not consume the block before a ground target.
        if let Some(i) = a.contact(last, self.at, 34., |foe| !foe.above(FLYING_TOP)) {
            if a.deflections.intercept(i, BLOCK_DAMAGE, self.at) {
                return false;
            }
            a.strike(
                i,
                BLOCK_DAMAGE,
                SNOW,
                Strike::blow(self.d, 3, 260., 1700.).from(last),
            );
            a.push(i, self.d, 135.);
            return false;
        }
        if self.travel > BLOCK_TRAVEL || !a.free(self.at, 21.) {
            return false;
        }
        if pulse(self.age, 0.033) {
            a.fx.debris("shard", pt(self.at, 19.), 3, ICE, 83.)
        }
        for sign in [-1., 1.] {
            let edge = offset(self.at, side(self.d), sign * 36.);
            a.fx.streak(
                pt(edge, 25.),
                pt(offset(edge, self.d, -87.), 11.),
                4.,
                ICE,
                0.77,
            );
        }
        true
    }
    fn keep_clear(&self, a: &mut Arena) {
        if a.z < 65. {
            let v = sub(a.p, self.at);
            let lateral = dot(v, side(self.d));
            let depth = dot(v, self.d);
            if lateral.abs() < 48. && depth.abs() < 30. {
                a.move_by(mul(
                    self.d,
                    (30. - depth.abs()) * if depth > 0. { 1. } else { -1. },
                ));
            }
        }
    }
    fn show(&self, a: &mut Arena, selected: bool) {
        let base = if self.launched {
            9. + 6. * (self.age * 18.).sin()
        } else {
            -74. * (1. - smooth(self.age / 0.25))
        };
        a.fx.piece("block", pt(self.at, base), 0.97, facing(self.d), WHITE, 1.);
        if !self.launched {
            let s = side(self.d);
            let start = pt(offset(self.at, s, -32.), 92.);
            let end = pt(offset(self.at, s, 32.), 92.);
            a.fx.streak(start, mix3(start, end, self.hp / HP), 1.8, ICE, 0.94);
            if selected {
                a.fx.sight(self.at, 54., SNOW, a.time);
                a.fx.glow(pt(self.at, 92.), ICE, 0.64)
            }
        }
    }
}

#[derive(Clone, Default)]
pub(in crate::roster) struct IceWall([Option<Block>; WALL_PIECES.len()]);

impl IceWall {
    pub(in crate::roster) fn standing(&self) -> impl Iterator<Item = (usize, V, f32)> + '_ {
        self.0.iter().enumerate().filter_map(|(i, slot)| {
            // Incoming hits on the same substep see the same geometry.
            // Zero-HP blocks leave in blocks(), before the next contacts.
            slot.filter(|w| !w.launched).map(|w| (i, w.at, HALF_WIDTH))
        })
    }

    pub(in crate::roster) fn at(&self, point: V) -> Option<usize> {
        self.standing()
            .find(|&(_, p, r)| dist(point, p) <= r)
            .map(|(i, _, _)| i)
    }

    pub(in crate::roster) fn hit(&mut self, slot: usize, damage: f32) {
        if let Some(w) = &mut self.0[slot] {
            w.hp = (w.hp - damage).max(0.);
        }
    }

    // Entry distance along the incoming segment, so an oblique shot
    // intercepted by two pieces only damages the one it meets first.
    pub(in crate::roster) fn intercept(&self, from: V, to: V) -> Option<usize> {
        let axis = towards(from, to);
        let length = dist(from, to);
        self.standing()
            .filter_map(|(i, p, r)| {
                let rel = sub(p, from);
                let along = dot(rel, axis);
                let across = dot(rel, side(axis));
                if along >= length || across.abs() > r {
                    return None;
                }
                let half = (r * r - across * across).max(0.).sqrt();
                (along + half >= 0.).then_some((i, (along - half).max(0.)))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i)
    }

    pub(in crate::roster) fn target(&self, p: V, aim: V) -> Option<usize> {
        self.0
            .iter()
            .enumerate()
            .filter_map(|(i, slot)| {
                let w = slot.as_ref()?;
                if !w.standing() || !w.reachable(p) {
                    return None;
                }
                let alignment = dot(towards(p, w.at), aim);
                (alignment > 0.54).then_some((i, alignment, dist(p, w.at)))
            })
            .max_by(|a, b| a.1.total_cmp(&b.1).then_with(|| b.2.total_cmp(&a.2)))
            .map(|(i, _, _)| i)
    }

    pub(super) fn digest(&self, add: &mut impl FnMut(u32)) {
        for slot in &self.0 {
            add(u32::from(slot.is_some()));
            if let Some(w) = slot {
                add(u32::from(w.launched));
                for v in w.at.into_iter().chain(w.d).chain([w.age, w.hp, w.travel]) {
                    add((v * 1024.).round() as i32 as u32);
                }
            }
        }
    }
}

impl Ice {
    pub(super) fn wall_plan(a: &Arena) -> Option<[V; WALL_PIECES.len()]> {
        let at = a.reach(a.p, a.aim, WALL_RANGE, 22.);
        if dist(at, a.p) < 32. {
            return None;
        }
        let across = side(a.aim);
        // Keep the original piece in front of the caster. Near an edge,
        // try moving the row by one piece instead of clipping the wall.
        [0., 1., -1.].into_iter().find_map(|shift| {
            let row = WALL_PIECES.map(|i| offset(at, across, (shift + i) * HALF_WIDTH * 2.));
            row.iter()
                .all(|&p| {
                    dist(a.reach(at, towards(at, p), dist(at, p), 22.), p) < 0.01
                        && !a.foes.iter().any(|f| dist(f.p, p) < 27.)
                })
                .then_some(row)
        })
    }

    pub(super) fn raise_wall(&self, a: &mut Arena, row: [V; WALL_PIECES.len()]) {
        a.ice_wall.0 = row.map(|at| {
            a.fx.shock(at, 66., SNOW, 0.27);
            a.fx.debris("shard", pt(at, 3.), 19, ICE, 121.);
            Some(Block {
                at,
                d: self.axis,
                age: 0.,
                hp: HP,
                launched: false,
                travel: 0.,
            })
        });
    }

    pub(super) fn launch_block(&mut self, a: &mut Arena, slot: usize) {
        // Do not redirect a punch if its target shattered during wind-up.
        if let Some(w) = a.ice_wall.0[slot].as_mut().filter(|w| w.standing()) {
            w.launched = true;
            // Aim from the selected piece. A wing is 86 units off the
            // caster's axis, so parallel fire would miss a centered cursor.
            // A click on the ice itself still punches it straight outward.
            // The mouse heading uses the fighter's chest plane. Its
            // ground point gives us distance but is offset by camera tilt.
            let point = if a.unassisted || a.target.is_some() {
                a.goal
            } else {
                offset(a.p, a.aim, dist(a.p, a.goal))
            };
            let goal = sub(point, w.at);
            w.d = if dot(goal, a.aim) > HALF_WIDTH {
                dir(goal)
            } else {
                a.aim
            };
            self.launched += 1;
            a.fx.flash(pt(w.at, 37.), 38., SNOW);
        }
    }

    pub(super) fn blocks(&self, a: &mut Arena) {
        let selected = match self.action {
            Hurl(i) if self.time < 0.4 => Some(i),
            _ => a.ice_wall.target(a.p, a.aim),
        };
        for i in 0..a.ice_wall.0.len() {
            let Some(mut w) = a.ice_wall.0[i].take() else {
                continue;
            };
            w.age += STEP;
            let active = if w.launched { w.fly(a) } else { w.standing() };
            if active {
                if !w.launched {
                    w.keep_clear(a);
                }
                w.show(a, selected == Some(i));
                a.ice_wall.0[i] = Some(w);
            } else {
                a.fx.debris("shard", pt(w.at, 39.), 23, WHITE, 180.);
                a.fx.shock(w.at, 68., ICE, 0.27);
                a.fx.flash(pt(w.at, 37.), 38., ICE);
            }
        }
    }
}
