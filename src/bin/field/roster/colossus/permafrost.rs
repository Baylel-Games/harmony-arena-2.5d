//! A ground strike. The warning locks the point, never a particular target.
use super::*;

const CAST_RANGE: f32 = 420.;
const HIT_RADIUS: f32 = 85.;
const FIST_HEIGHT: f32 = 96.;
const WINDUP: f32 = 0.45;
const PULL: f32 = 140.;

#[derive(Clone)]
pub(super) struct Permafrost {
    origin: V,
    mark: V,
    age: f32,
}

impl Permafrost {
    pub(super) fn new(a: &Arena) -> Self {
        let range = dist(a.p, a.goal).min(CAST_RANGE);
        Self {
            origin: a.p,
            mark: a.reach(a.p, towards(a.p, a.goal), range, 5.),
            age: 0.,
        }
    }

    pub(super) fn digest(&self, add: &mut impl FnMut(u32)) {
        for value in self.origin.into_iter().chain(self.mark).chain([self.age]) {
            add((value * 120.).round() as i32 as u32);
        }
    }

    pub(super) fn impact(&self) -> Option<V> {
        cross_at(self.age, WINDUP).then_some(self.mark)
    }

    fn strike(&self, a: &mut Arena) {
        for i in 0..a.foes.len() {
            let t = &a.foes[i];
            if t.p == duel::ABSENT
                || t.ground_immune
                || t.z > FIST_HEIGHT
                || dist(t.p, self.mark) > HIT_RADIUS
                || !a.clear(self.mark, t.p)
            {
                continue;
            }
            let inward = towards(t.p, a.p);
            // Stop at Colossus' body clearance. Pulling any farther would
            // push the caster backwards on the next collision pass.
            let travel = if t.structure {
                0.
            } else {
                (dist(t.p, a.p) - (25. + ARM_OFFSET)).clamp(0., PULL)
            };
            a.strike(i, 26., ICE, Strike::draw_in(inward, travel).from(self.mark));
            if travel > 0. {
                a.push(i, inward, travel);
            }
        }
        if a.special(C) {
            Ice::extra_block(a, 5, self.mark, towards(self.origin, self.mark), 6.);
        }
        a.fx.shock(self.mark, HIT_RADIUS, SNOW, 0.21);
        a.fx.debris("shard", pt(self.mark, 9.), 18, WHITE, 310.);
        a.fx.flash(pt(self.mark, 16.), 37., ICE);
    }

    pub(super) fn step(&mut self, a: &mut Arena) -> bool {
        self.age += STEP;
        let t = self.age - WINDUP;
        let yaw = facing(towards(self.mark, self.origin));
        if t < -0.00001 {
            let u = smooth(self.age / WINDUP);
            a.fx.ring(self.mark, HIT_RADIUS, ICE, 0.94);
            a.fx.sight(self.mark, HIT_RADIUS * (1. - 0.85 * u), SNOW, yaw + u);
            a.fx.piece("rime", pt(self.mark, 0.9), 0.4 + 1.2 * u, yaw, WHITE, 0.94);
            return true;
        }
        if self.impact().is_some() {
            // A branch raised during the warning can intercept the strike.
            if !a.free(self.mark, 1.) || !a.clear(self.origin, self.mark) {
                a.fx.debris("shard", pt(self.mark, 4.), 6, WHITE, 86.);
                return false;
            }
            self.strike(a);
        }
        if t >= 0.45 {
            return false;
        }
        let fade = 1. - smooth((t - 0.245) / 0.205);
        let rise = 1. - (1. - sat((t + 0.014) / 0.135)).powi(3);
        let buried = FIST_HEIGHT * (1. - rise * fade);
        // Lead the uppercut with the thumb, then turn the knuckles into
        // view as the wrist clears the ice.
        let turn = yaw - 0.67 - 0.45 * smooth(t / 0.18);
        let mut fist =
            a.fx.obj("ice-fist", pt(self.mark, -buried), 1., turn, WHITE, fade);
        fist.layer_range[0] = (buried / susuki::scene::SLICE_THICK).ceil() as u16;
        a.fx.still.push(fist);
        a.fx.piece("rime", pt(self.mark, 0.9), 1.6, yaw, WHITE, fade);
        if cross_at(t, 0.245) {
            a.fx.debris("shard", pt(self.mark, 54.), 12, WHITE, 135.);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::art;
    use susuki::{assets::Solid, collide::Collider};

    #[test]
    fn warning_stays_fixed_and_hits_once_at_450ms_even_behind_a_minion() {
        let mut a = Arena::new(art(), &World::new(vec![]), Colossus).unwrap();
        a.goal = add(HOME, [620., 0.]);
        let mut fist = Permafrost::new(&a);
        assert_eq!(fist.mark, add(HOME, [420., 0.]));
        a.foes = [
            [145., 0.],
            [420., 0.],
            [420., 85.],
            [420., 85.1],
            [401., 0.],
        ]
        .map(|delta| Dummy {
            p: add(HOME, delta),
            ..Default::default()
        })
        .to_vec();
        a.foes[0].lane_unit = true;
        a.foes[4].z = 108.;
        a.goal = a.foes[0].p;
        for _ in 1..54 {
            a.fx.tick();
            assert!(fist.step(&mut a));
            assert!(fist.impact().is_none());
            assert!(a.foes.iter().all(|t| t.hit_count == 0));
            assert!(a.fx.still.iter().any(|o| o.def == a.fx.def_for("rim")
                && o.pos == fist.mark
                && (o.scale * 104. - 85.).abs() < 0.01));
        }
        assert!(fist.step(&mut a));
        assert_eq!(fist.impact(), Some(fist.mark));
        for _ in 0..55 {
            a.fx.tick();
            if !fist.step(&mut a) {
                break;
            }
            assert!(fist.impact().is_none());
        }
        assert_eq!(
            a.foes.iter().map(|t| t.damage).collect::<Vec<_>>(),
            [0., 26., 26., 0., 0.]
        );
    }

    #[test]
    fn cover_blocks_the_cast_and_a_new_wall_can_stop_it_during_the_warning() {
        let wall = Collider::new(
            Solid::Box([10., 135.]),
            add(HOME, [210., 0.]),
            0.,
            1.,
            [0., 86.],
            0,
        );
        for late in [false, true] {
            let mut a = Arena::new(art(), &World::new(vec![]), Colossus).unwrap();
            a.goal = add(HOME, [250., 0.]);
            a.foes[0].p = a.goal;
            if !late {
                a.walls = World::new(vec![wall]);
            }
            let mut fist = Permafrost::new(&a);
            assert_eq!(fist.mark == a.goal, late);
            a.walls = World::new(vec![wall]);
            for _ in 0..54 {
                a.fx.tick();
                fist.step(&mut a);
            }
            assert_eq!(a.foes[0].damage, 0.);
        }
    }

    #[test]
    fn duel_fist_pulls_up_to_140_without_crossing_the_caster() {
        use duel::{Command, Duel, Phase, LIMIT};
        for (gap, expected) in [(290., 150.), (78., 47.)] {
            let (mut d, mut boards) = Duel::new(art(), [Colossus, Scorch]).unwrap();
            d.stage([HOME, add(HOME, [gap, 0.])]);
            d.phase = Phase::Live(LIMIT);
            let mut k = Keys::default();
            k.hero.giant = true;
            let cast = Command::from_keys(&k, 0., None, Some(d.players[1].position), false);
            for frame in 0..100 {
                d.step(
                    &mut boards,
                    art(),
                    [
                        if frame == 0 { cast } else { Command::default() },
                        Command::default(),
                    ],
                );
                if frame == 25 {
                    assert_eq!(d.players[1].roster.a.hp, Scorch.hp());
                }
                if frame == 26 {
                    assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 26.);
                }
            }
            let delta = sub(d.players[1].position, d.players[0].position);
            assert_eq!(d.players[0].position, HOME);
            assert!(
                dist(delta, [expected, 0.]) < 0.2,
                "gap {gap} ended at {delta:?}"
            );
            assert_eq!(d.players[0].roster.a.total[C], 8.);
        }
    }
}
