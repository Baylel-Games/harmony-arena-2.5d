//! Frostbone and the ten inward-running Voidbones. The two attacks use
//! different clocks. Frostbone's contact belongs to the fist animation,
//! while a runner detonates on the first body its path actually crosses.
use super::*;

const RISE: f32 = 0.72;
const PUNCH: f32 = 0.94;
const CONTACT: f32 = 0.50;
const STRIDE: f32 = 110.;
pub(super) const PET_RADIUS: f32 = 17.;
const IMP_STRIDE: f32 = 64.;
const IMP_RADIUS: f32 = 14.;
const RING: f32 = 280.;
const RUSH: f32 = 260.;
const POP: f32 = 0.27;
const FADE: f32 = 0.15;

#[derive(Clone, Copy)]
pub(super) struct Pet {
    pub pos: V,
    pub hp: f32,
    pub yaw: f32,
    pub emerge: f32,
    pub flash: f32,
    cooldown: f32,
    swing: Option<(usize, f32)>,
    gait: f32,
    weight: f32,
}

impl Pet {
    pub fn new(pos: V, yaw: f32) -> Self {
        Self {
            pos,
            hp: 150.,
            yaw,
            emerge: RISE,
            flash: 0.,
            cooldown: 0.,
            swing: None,
            gait: 0.,
            weight: 0.,
        }
    }

    fn turn(&mut self, yaw: f32, dt: f32) {
        let d = yaw - self.yaw;
        self.yaw += d.sin().atan2(d.cos()).clamp(-9. * dt, 9. * dt);
    }

    fn pose(&self, time: f32, tracks: &Tracks) -> (&'static str, f32, bool) {
        if self.emerge > 0. {
            ("be-emerge", 1. - self.emerge / RISE, false)
        } else if self.weight >= 0.875 {
            ("be-run", self.gait, true)
        } else if self.weight >= 0.125 {
            (
                "be-run-ease",
                transition(
                    self.gait,
                    (self.weight * 4.).round() as usize,
                    tracks["be-run-ease"].len(),
                ),
                false,
            )
        } else if let Some((_, age)) = self.swing {
            ("be-punch", age / PUNCH, false)
        } else {
            ("be-idle", (time / 2.4).fract(), true)
        }
    }
}

#[derive(Clone, Copy)]
enum State {
    Running,
    // Preserve the victim for the entire cast, even after the visual fades.
    Hit(usize),
    Fading,
}

#[derive(Clone, Copy)]
pub(super) struct Imp {
    pub pos: V,
    yaw: f32,
    goal: V,
    state: State,
    age: f32,
    phase: f32,
}

impl Imp {
    fn finished(self) -> bool {
        match self.state {
            State::Running => false,
            State::Hit(_) => self.age >= POP,
            State::Fading => self.age >= FADE,
        }
    }
}

// Distance along a unit direction at which the two silhouettes first touch.
// A thick step must produce the same victim as several short steps.
fn contact(from: V, direction: V, distance: f32, target: V, radius: f32) -> Option<f32> {
    let v = sub(target, from);
    let along = v[0] * direction[0] + v[1] * direction[1];
    let across = v[0] * direction[1] - v[1] * direction[0];
    let span = radius * radius - across * across;
    if span < 0. {
        return None;
    }
    let half = span.sqrt();
    (along + half >= 0. && along - half <= distance).then_some((along - half).max(0.))
}

// The only possible obstacle between Frostbone and its target is the other
// training partner. Aim around its nearer shoulder, breaking exact ties consistently.
fn approach(from: V, toward: V, distance: f32, blocker: &Foe) -> V {
    let clearance = PET_RADIUS + meadow::TARGET_RADIUS + 1.;
    let side = [-toward[1], toward[0]];
    let v = sub(blocker.pos, from);
    let along = v[0] * toward[0] + v[1] * toward[1];
    let across = v[0] * side[0] + v[1] * side[1];
    if blocker.hp > 0. && along > 0. && along < distance && across.abs() < clearance {
        let offset = if across > 0. { -1. } else { 1. };
        return add(blocker.pos, mul(side, offset * (clearance + PET_RADIUS)));
    }
    add(from, mul(toward, distance - 75.))
}

// Stop the sight line just outside the target's own collider.
fn clear_to_foe(world: &World, from: V, to: V) -> bool {
    let v = sub(to, from);
    let v = mul(unit(v), (len(v) - meadow::TARGET_RADIUS - 3.).max(0.));
    let steps = (len(v) / 5.).ceil() as usize;
    (1..=steps).all(|step| {
        world.depth(add(from, mul(v, step as f32 / steps as f32)), 2., [0., 55.]) < 0.01
    })
}

impl Practice {
    pub(super) fn minions(&mut self, dt: f32) {
        if let Some(mut pet) = self.pet.take() {
            if pet.hp > 0. {
                let before = pet.pos;
                self.frostbone(&mut pet, dt);
                if len(sub(pet.pos, before)) > 0.01 {
                    pet.weight = (pet.weight + dt / 0.14).min(1.);
                } else {
                    // Plant the last moving foot during the first part of the
                    // wind-up, without delaying the actual punch or its hit.
                    let settle = if pet.swing.is_some() { 0.10 } else { 0.17 };
                    decay(&mut pet.weight, dt / settle);
                }
            }
            self.pet = Some(pet);
        }
        for j in 0..self.imps.len() {
            let mut imp = self.imps[j];
            imp.age += dt;
            if matches!(imp.state, State::Running) {
                self.runner(&mut imp, dt);
            }
            self.imps[j] = imp;
        }
        if self.imps.iter().all(|imp| imp.finished()) {
            self.imps.clear();
        }
    }

    fn frostbone(&mut self, pet: &mut Pet, dt: f32) {
        pet.flash = (pet.flash - dt * 6.).max(0.);
        pet.cooldown = (pet.cooldown - dt).max(0.);
        if pet.emerge > 0. {
            // Recalling a living Behemoth cannot refresh its swing timer.
            let age = RISE - pet.emerge;
            pet.emerge = (pet.emerge - dt).max(0.);
            pet.weight = 0.;
            if age < RISE * 0.65 && RISE - pet.emerge >= RISE * 0.65 {
                self.sounds
                    .pan(Cue::Stomp, (pet.pos[0] - self.pos[0]) / 400.);
                for sole in [2, 3] {
                    let [x, y, _] =
                        self.socket("be-emerge", 0.65, false, sole, pet.pos, 0., pet.yaw);
                    self.burst([x, y], 1., Kind::Dust);
                }
            }
            pet.swing = None;
            return;
        }
        if let Some((i, age)) = pet.swing {
            let next = age + dt;
            pet.swing = (next < PUNCH).then_some((i, next));
            if age < CONTACT && next >= CONTACT {
                let target = self.foes[i].pos;
                let [x, y, z] =
                    self.socket("be-punch", CONTACT / PUNCH, false, 1, pet.pos, 0., pet.yaw);
                // Keep the 75-unit gameplay reach independent of the baked
                // knuckle's small sideways offset. Light follows the knuckle.
                let fist = add(pet.pos, mul(dir(pet.yaw), 75.));
                if self.foes[i].hp > 0.
                    && len(sub(target, fist)) <= 37.
                    && clear_to_foe(&self.world, pet.pos, target)
                {
                    self.damage(i, 12.);
                    self.burst([x, y], z, Kind::Punch);
                    self.sounds
                        .pan(Cue::Punch, (target[0] - self.pos[0]) / 400.);
                }
            }
            return;
        }

        let target = self
            .mark
            .filter(|&i| self.foes.get(i).is_some_and(|f| f.hp > 0.))
            .or_else(|| {
                self.foes
                    .iter()
                    .enumerate()
                    .filter(|(_, f)| f.hp > 0. && len(sub(f.pos, self.pos)) <= 210.)
                    .min_by(|(_, a), (_, b)| {
                        len(sub(a.pos, pet.pos)).total_cmp(&len(sub(b.pos, pet.pos)))
                    })
                    .map(|(i, _)| i)
            });
        let (goal, look) = if let Some(i) = target {
            let at = self.foes[i].pos;
            let gap = sub(at, pet.pos);
            let d = len(gap);
            let toward = if d > 0.01 { unit(gap) } else { dir(pet.yaw) };
            let yaw = facing(toward);
            if (53.0..=88.0).contains(&d) && clear_to_foe(&self.world, pet.pos, at) {
                pet.turn(yaw, dt);
                if pet.cooldown == 0. && (yaw - pet.yaw).cos() > 0.99 {
                    pet.swing = Some((i, 0.));
                    pet.cooldown = 1.5;
                }
                return;
            }
            (approach(pet.pos, toward, d, &self.foes[1 - i]), yaw)
        } else {
            let shoulder = add(self.pos, mul(dir(self.yaw + 1.82), 90.));
            (shoulder, self.yaw)
        };

        let delta = sub(goal, pet.pos);
        let distance = len(delta);
        if distance < 10. {
            pet.turn(look, dt);
            return;
        }
        pet.turn(
            if target.is_some() {
                look
            } else {
                facing(delta)
            },
            dt,
        );
        // Catch up if left behind. The walk cycle advances by actual travel
        // so neither planted foot skates when the Behemoth meets a wall.
        let speed = STRIDE / 0.66 + (distance - 105.).clamp(0., 118.);
        let step = mul(unit(delta), (speed * dt).min(distance));
        let next = self
            .world
            .move_circle(pet.pos, step, PET_RADIUS, [0., 92.])
            .pos;
        let moved = len(sub(next, pet.pos));
        pet.pos = next;
        let cycle = pet.gait + moved / STRIDE;
        // The heels plant at phases .2975 and .7975 in minions.mjs.
        for (plant, sole) in [(0.2975, 3), (0.7975, 2)] {
            if pet.gait < plant && cycle >= plant {
                let [x, y, _] = self.socket("be-run", cycle, true, sole, pet.pos, 0., pet.yaw);
                self.sounds.pan(Cue::Stomp, (x - self.pos[0]) / 400.);
                self.burst([x, y], 1., Kind::Dust);
            }
        }
        pet.gait = cycle.fract();
    }

    pub(super) fn spawn_imps(&mut self) {
        self.imps.clear();
        for j in 0..10 {
            let angle = self.yaw + std::f32::consts::TAU * j as f32 / 10.;
            let pos = add(self.pos, mul(dir(angle), RING));
            self.imps.push(Imp {
                pos,
                goal: self.pos,
                yaw: angle + std::f32::consts::PI,
                age: 0.,
                phase: (j as f32 * 0.382).fract(),
                state: State::Running,
            });
            self.burst(pos, 2., Kind::Dust);
        }
    }

    fn runner(&mut self, imp: &mut Imp, dt: f32) {
        let remaining = sub(imp.goal, imp.pos);
        let left = len(remaining);
        let travel = (dt * RUSH).min(left);
        let forward = if left > 0. {
            unit(remaining)
        } else {
            dir(imp.yaw)
        };
        let next = add(imp.pos, mul(forward, travel));
        let hit = self
            .foes
            .iter()
            .enumerate()
            .filter(|(_, f)| f.hp > 0.)
            .filter_map(|(i, f)| {
                let radius = IMP_RADIUS + spar::BODY_RADIUS[i];
                let d = contact(imp.pos, forward, travel, f.pos, radius)?;
                let at = add(imp.pos, mul(forward, d));
                clear_to_foe(&self.world, at, f.pos).then_some((i, at, d))
            })
            .min_by(|a, b| a.2.total_cmp(&b.2));
        if let Some((i, at, _)) = hit {
            imp.pos = at;
            imp.age = 0.;
            imp.state = State::Hit(i);
            let prior = self
                .imps
                .iter()
                .filter(|other| matches!(other.state, State::Hit(n) if n == i))
                .count();
            if prior < 3 {
                self.damage(i, 12.);
            }
            let [x, y, z] = self.socket("imp-burst", 0., false, 0, imp.pos, 0., imp.yaw);
            self.burst([x, y], z, Kind::Blast);
            self.sounds
                .pan(Cue::Blast, (imp.pos[0] - self.pos[0]) / 400.);
        } else if travel >= left || self.world.depth(next, 2., [0., 25.]) > 0.01 {
            if travel >= left {
                imp.pos = imp.goal;
            }
            imp.age = 0.;
            imp.state = State::Fading;
            self.burst(imp.pos, 7., Kind::Fizzle);
        } else {
            imp.pos = next;
            imp.phase = (imp.phase + travel / IMP_STRIDE).fract();
        }
    }

    pub(super) fn draw_minions(&self, sc: &mut Scene, a: &Assets) {
        if let Some(pet) = self.pet.filter(|p| p.hp > 0.) {
            let (clip, u, looped) = pet.pose(self.time, &self.tracks);
            // A tiny roll on actor() makes Susuki clip buried slices at the floor.
            let z = -96. * (1. - smooth(0., 0.38, RISE - pet.emerge));
            self.actor(sc, a, clip, u, looped, pet.pos, z, pet.yaw);
            if let Some(body) = sc.objects.last_mut() {
                body.flash = pet.flash;
                body.opacity = self.visibility(pet.pos, 110., 49.);
            }
            if let Some((_, age)) = pet.swing {
                fx::trail(sc, a, age, 0.34, CONTACT, |when| {
                    self.socket("be-punch", when / PUNCH, false, 1, pet.pos, 0., pet.yaw)
                });
            }
        }
        for imp in self.imps.iter().filter(|imp| !imp.finished()) {
            let (clip, u, opacity, flash) = match imp.state {
                State::Running => ("imp-run", imp.phase, (imp.age / 0.08).min(1.), 0.),
                State::Hit(_) => {
                    let t = imp.age / POP;
                    let flash = 0.3 * (1. - smooth(0., 0.23, t))
                        + 0.86 * smooth(0.38, 0.65, t) * (1. - smooth(0.65, 1., t));
                    ("imp-burst", t, 1. - smooth(0.65, 1., t), flash)
                }
                State::Fading => ("imp-burst", 0.4 * imp.age / FADE, 1. - imp.age / FADE, 0.),
            };
            self.actor(
                sc,
                a,
                clip,
                u,
                matches!(imp.state, State::Running),
                imp.pos,
                0.,
                imp.yaw,
            );
            if let Some(body) = sc.objects.last_mut() {
                body.opacity = opacity;
                body.flash = flash;
            }
            // Keep the ember on the belly through the leap, tuck and burst.
            let running = matches!(imp.state, State::Running);
            let [x, y, z] = self.socket(clip, u, running, 0, imp.pos, 0., imp.yaw);
            let size = 1.15 + 0.15 * (imp.phase * TAU).cos() + flash;
            particle(
                sc,
                a,
                "fx-mote",
                [x, y],
                z - 3. * size,
                imp.yaw,
                size,
                [75, 255, 225],
                opacity,
            );
            particle(
                sc,
                a,
                "fx-orb",
                [x, y],
                z - 7.,
                imp.yaw,
                0.46,
                [33, 244, 218],
                opacity * 0.26,
            );

            let forward = dir(imp.yaw);
            for k in 0..4 {
                let (at, h, fade) = match imp.state {
                    State::Running => {
                        // Each mote stays in world space while the runner
                        // pulls away, then floats up and evaporates.
                        let t = (k as f32 + (imp.age * RUSH / 8.).fract()) * 0.25;
                        let back = 32. * t;
                        if back > RUSH * imp.age {
                            continue;
                        }
                        let origin = sub(imp.pos, mul(forward, back));
                        let phase = imp.phase - back / IMP_STRIDE;
                        let [x, y, h] = self.socket("imp-run", phase, true, 0, origin, 0., imp.yaw);
                        ([x, y], h + 8. * t, 1. - t)
                    }
                    State::Hit(_) => {
                        let angle = imp.yaw + TAU * (k as f32 * 0.25 + u * 0.45);
                        let radius = 15. * (1. - smooth(0., 0.45, u)) + 27. * smooth(0.48, 1., u);
                        let p = add([x, y], mul(dir(angle), radius));
                        (p, z + radius * (k as f32 - 1.) * 0.43, 1. - u)
                    }
                    State::Fading => break,
                };
                particle(
                    sc,
                    a,
                    "fx-mote",
                    at,
                    h,
                    imp.yaw,
                    0.38 + 0.38 * fade,
                    [96, 245, 234],
                    opacity * fade,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runner_hits_first_contact_even_when_a_step_crosses_the_entire_body() {
        let start = [0., 0.];
        let axis = [0., 1.];
        for body in spar::BODY_RADIUS {
            let r = IMP_RADIUS + body;
            assert_eq!(contact(start, axis, 140., [0., 70.], r), Some(70. - r));
            assert_eq!(contact(start, axis, 69. - r, [0., 70.], r), None);
            assert_eq!(contact(start, axis, 140., [r, 70.], r), Some(70.));
            assert_eq!(contact(start, axis, 140., [r + 1., 70.], r), None);
            assert_eq!(contact(start, axis, 1., [0., -5.], r), Some(0.));
            assert_eq!(contact(start, axis, 1., [0., -r - 1.], r), None);
        }
    }

    fn runner_between(from: V, goal: V) -> Imp {
        Imp {
            pos: from,
            yaw: facing(sub(goal, from)),
            goal,
            state: State::Running,
            age: 0.,
            phase: 0.,
        }
    }

    #[test]
    fn a_runner_only_blasts_the_first_living_target_even_with_a_long_step() {
        let mut game = Practice::new(false);
        let imp = runner_between([1130., 1090.], [870., 1090.]);
        game.imps.push(imp);
        game.minions(1.);
        assert!(matches!(game.imps[0].state, State::Hit(1)));
        assert_eq!(game.foes.map(|f| f.hp), [250., 238.]);
        game.minions(0.2);
        assert_eq!(game.fx.iter().filter(|e| e.kind == Kind::Blast).count(), 1);
        game.damage(1, 238.);
        game.imps.push(imp);
        for _ in 0..120 {
            game.minions(STEP);
        }
        assert_eq!(game.foes.map(|f| f.hp), [238., 0.]);
        game.sparring(3.);
        assert!(game.world.depth(PADS[1], 2., [0., 25.]) > 0.);
    }

    #[test]
    fn a_runner_can_hit_at_spawn_or_at_the_goal_but_not_just_outside() {
        let mut game = Practice::new(false);
        let r = IMP_RADIUS + spar::BODY_RADIUS[0];
        let start = sub(PADS[0], [0., r + 10.]);
        let edge = sub(PADS[0], [0., r]);
        game.imps.push(runner_between(PADS[0], start));
        game.imps.push(runner_between(start, edge));
        game.imps.push(runner_between(start, sub(edge, [0., 1.])));
        game.minions(0.1);
        assert!(matches!(game.imps[0].state, State::Hit(0)));
        assert!(matches!(game.imps[1].state, State::Hit(0)));
        assert!(matches!(game.imps[2].state, State::Fading));
        assert_eq!(game.foes[0].hp, 226.);
        assert_eq!(game.fx.iter().filter(|e| e.kind == Kind::Blast).count(), 2);
    }

    #[test]
    fn frostbone_uses_the_baked_contact_pose_and_turns_across_the_seam() {
        let mut pet = Pet::new([0., 0.], std::f32::consts::PI - 0.03);
        pet.turn(-std::f32::consts::PI + 0.03, 1. / 60.);
        assert!((pet.yaw - std::f32::consts::PI - 0.03).abs() < 0.0001);
        let game = Practice::new(false);
        assert_eq!(pet.pose(0., &game.tracks), ("be-emerge", 0., false));
        pet.emerge = 0.;
        pet.swing = Some((0, CONTACT));
        assert_eq!(pet.pose(1., &game.tracks), ("be-punch", 0.50 / 0.94, false));
    }

    #[test]
    fn frostbone_plants_from_a_run_without_postponing_contact() {
        let mut game = Practice::new(false);
        let mut pet = Pet::new(sub(game.foes[0].pos, [0., 162.]), 0.);
        pet.emerge = 0.;
        game.pet = Some(pet);
        game.mark = Some(0);
        let hp = game.foes[0].hp;
        let mut saw_run = false;
        for _ in 0..120 {
            game.minions(STEP);
            let pet = game.pet.unwrap();
            saw_run |= pet.pose(0., &game.tracks).0 == "be-run";
            if pet.swing.is_some() {
                break;
            }
        }
        let planted = game.pet.unwrap().pos;
        assert!(saw_run && game.pet.unwrap().swing.is_some());
        for tick in 1..=61 {
            game.minions(STEP);
            let pet = game.pet.unwrap();
            assert_eq!(pet.pos, planted);
            if tick == 4 {
                assert_eq!(pet.pose(0., &game.tracks).0, "be-run-ease");
            }
            if tick == 59 {
                assert_eq!(game.foes[0].hp, hp);
                assert_eq!(pet.pose(0., &game.tracks).0, "be-punch");
            }
        }
        assert_eq!(game.foes[0].hp, hp - 12.);
    }

    #[test]
    fn convergence_caps_at_three_contacts_per_target_and_finishes() {
        let mut game = Practice::new(false);
        game.pos = game.foes[0].pos;
        let hp = game.foes[0].hp;
        game.spawn_imps();
        assert_eq!(game.imps.len(), 10);
        assert!(game
            .imps
            .iter()
            .all(|imp| (len(sub(imp.pos, game.pos)) - RING).abs() < 0.001));
        for _ in 0..180 {
            game.minions(1. / 120.);
        }
        assert_eq!(game.foes[0].hp, hp - 36.);
        assert_eq!(game.fx.iter().filter(|e| e.kind == Kind::Blast).count(), 10);
        assert!(game.imps.is_empty());
    }

    #[test]
    fn behemoth_lands_one_hit_through_the_target_collider_and_keeps_recovery() {
        let mut game = Practice::new(false);
        let hp = game.foes[0].hp;
        let mut pet = Pet::new(sub(game.foes[0].pos, [0., 75.]), 0.);
        pet.hp = 80.;
        pet.emerge = 0.;
        game.pet = Some(pet);
        game.mark = Some(0);
        for _ in 0..55 {
            game.minions(1. / 120.);
        }
        assert_eq!(game.foes[0].hp, hp);
        for _ in 0..15 {
            game.minions(1. / 120.);
        }
        assert_eq!(game.foes[0].hp, hp - 12.);
        game.pet.as_mut().unwrap().emerge = RISE;
        game.minions(1. / 120.);
        let recalled = game.pet.unwrap();
        assert_eq!(recalled.hp, 80.);
        assert!(recalled.swing.is_none() && recalled.cooldown > 0.8);
    }
}
