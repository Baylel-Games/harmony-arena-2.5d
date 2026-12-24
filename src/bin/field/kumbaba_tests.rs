use super::super::tests::{art, start};
use super::*;

fn practice() -> (Scene, Field) {
    let (mut scene, mut f) = start();
    f.select(&mut scene, art(), Hero::Kumbaba, false);
    f.combat.target = Some(1);
    (scene, f)
}

fn step(f: &mut Field, s: &mut Scene, k: Keys, hz: u32) {
    f.update(s, art(), &k, 0., 1. / hz as f32);
    assert!(f.ward.terrain.depth(f.position, RADIUS, HEIGHT) < 0.01);
    if !matches!(f.ward.act, Whirl | Cyclone) {
        assert!(f.world.depth(f.position, RADIUS, HEIGHT) < 0.01);
    }
    let hero = &s.objects[f.hero];
    assert!(hero.alt.is_finite() && hero.alt >= 0.);
}

#[test]
fn three_swings_and_single_hit_per_cut() {
    for hz in [30, 60, 120, 144, 240] {
        for hold in [false, true] {
            let (mut s, mut f) = practice();
            f.position = along(TARGETS[1], [-1., 0.], 58.);
            for n in 0..3 * hz {
                f.combat.held = hold && n < hz;
                let primary = n == 0 || !hold && (n == hz / 3 || n == 3 * hz / 4);
                step(
                    &mut f,
                    &mut s,
                    Keys {
                        primary,
                        ..Default::default()
                    },
                    hz,
                )
            }
            assert_eq!(f.ward.swings, [1, 1, 1], "hz {hz}, hold {hold}");
            assert_eq!(f.combat.hits, [0, 3]);
            assert_eq!(f.ward.act, Free)
        }
    }
}

#[test]
fn guard_reflects_to_shooter_and_release_cannot_bypass_cooldown() {
    for hold in [true, false] {
        let (mut s, mut f) = practice();
        for n in 0..92 {
            let mut k = Keys::default();
            k.hero.spar = n == 0 || n == 50;
            k.hero.guard_held = hold && n < 41;
            k.skills[2] = n == 0 || n == 54;
            step(&mut f, &mut s, k, 60);
        }
        assert_eq!(f.ward.reflects, hold as u32);
        assert_eq!(f.combat.hits, [0, hold as u32]);
        assert_eq!(f.ward.casts[0], 1);
        assert_eq!(f.ward.act, Free);
    }
}

#[test]
fn single_eruption_and_locked_five_strike_flurry() {
    for hz in [30, 60, 144] {
        for flurry in [false, true] {
            let (mut s, mut f) = practice();
            for n in 0..hz * 3 {
                let mut k = Keys::default();
                if n > hz / 6 {
                    f.combat.target = Some(0)
                }
                if n == 0 || n == hz * 5 / 2 {
                    k.secondary = flurry;
                    k.skills[0] = !flurry
                }
                step(&mut f, &mut s, k, hz);
            }
            assert_eq!(f.combat.hits, [0, if flurry { 5 } else { 1 }], "hz {hz}");
            assert_eq!(f.ward.act, Free);
            assert_eq!(f.ward.casts[if flurry { 4 } else { 2 }], 1);
        }
    }
}

#[test]
fn separate_ground_and_aerial_cooldowns_and_smooth_leap() {
    let (mut s, mut f) = practice();
    // Both targets are on the longer crossing. Land within dagger range
    // and tap jump during the recovery, after the last driving frame.
    f.position = along(TARGETS[1], [-1., 0.], 580.);
    let mut h = 0.;
    for n in 0..222 {
        let mut k = Keys::default();
        k.hero.jump = matches!(n, 0 | 15 | 80 | 120 | 188 | 198);
        k.hero.giant = n == 40 || n == 70;
        k.primary = n == 132;
        step(&mut f, &mut s, k, 60);
        assert!((f.ward.height - h).abs() < 6., "frame {n}");
        h = f.ward.height;
    }
    assert_eq!(f.ward.casts[1], 1);
    assert_eq!(f.ward.casts[6], 1);
    assert_eq!(f.ward.casts[7], 1);
    assert!(f.combat.hits[1] >= 3)
}
#[test]
fn sandwhirl_charges_then_crosses_opponents_but_never_a_wall() {
    use susuki::{assets::Solid, collide::Collider};
    for wall in [false, true] {
        let (mut s, mut f) = practice();
        let origin = along(TARGETS[0], [-1., 0.], 170.);
        f.position = origin;
        if wall {
            let mut list = f.ward.terrain.colliders.clone();
            list.push(Collider::new(
                Solid::Box([4., 80.]),
                along(origin, [1., 0.], 320.),
                0.,
                1.,
                [0., 200.],
                77,
            ));
            f.ward.terrain = World::new(list);
        }
        for n in 0..144 {
            let mut k = Keys::default();
            k.hero.giant = n == 0;
            step(&mut f, &mut s, k, 120);
            if n < 18 {
                assert_eq!(f.position, origin);
            }
            if wall {
                assert!(f.position[0] <= origin[0] + 306.1);
            }
        }
        assert_eq!(f.combat.hits, if wall { [1, 0] } else { [1, 1] });
        if !wall {
            assert!((f.position[0] - origin[0] - tempo::court(3250.)).abs() < 0.1);
        }
        assert_eq!(f.ward.act, Free);
    }
}

#[test]
fn momentum_grows_blade_and_extra_reach_fades() {
    let (mut s, mut f) = practice();
    step(&mut f, &mut s, Keys::default(), 60);
    let blade = art().def("kum-blade").unwrap();
    let size = |f: &Field| {
        f.combat
            .fire
            .pieces
            .iter()
            .find(|o| o.def == blade)
            .unwrap()
            .scale
    };
    let before = size(&f);
    f.ward.charge(tempo::court(7000.));
    step(&mut f, &mut s, Keys::default(), 60);
    assert!((size(&f) / before - 1.45).abs() < 0.01);
    for _ in 0..250 {
        step(&mut f, &mut s, Keys::default(), 60)
    }
    assert_eq!(f.ward.momentum, 0.);
}

#[test]
fn swap_removes_mirage_and_projectiles_without_growing_pool() {
    let (mut s, mut f) = practice();
    let count = s.objects.len();
    for n in 0..30 {
        let mut k = Keys::default();
        k.skills[1] = n == 0;
        step(&mut f, &mut s, k, 60)
    }
    assert!(f.ward.vanish > 2.);
    assert!(s.objects[f.hero].opacity < 0.5);
    for n in 0..6 {
        let mut k = Keys::default();
        k.hero.change = true;
        step(&mut f, &mut s, k, 60);
        let hero = &s.objects[f.hero];
        assert_eq!(s.objects.len(), count);
        assert_eq!(hero.opacity, 1.);
        assert_eq!(
            hero.def,
            art()
                .def(
                    [
                        "scorch-idle",
                        "shadow-idle",
                        "ice-idle",
                        "hunt-idle",
                        "star-idle",
                        "kum-idle"
                    ][n]
                )
                .unwrap()
        );
        assert!(f.ward.effects.is_empty())
    }
}

#[test]
fn scripted_drill() {
    for moving in [false, true] {
        let (mut scene, mut f) = practice();
        f.moving_demo = moving;
        f.demo = "kumbaba".into();
        while !f.done() {
            f.auto(&mut scene, art(), 0., 1. / 60.);
            assert!(
                f.ward.terrain.depth(f.position, RADIUS, HEIGHT) < 0.01
                    && (matches!(f.ward.act, Whirl | Cyclone)
                        || f.world.depth(f.position, RADIUS, HEIGHT) < 0.01),
                "{}",
                f.frames
            );
            assert!(f.combat.fire.pieces.len() < 512);
        }
        assert!(f.report(false))
    }
}

#[test]
fn vertical_and_moving_cyclones_keep_the_high_guard() {
    for movement in [[0., 0.], [1., 0.]] {
        let (mut s, mut f) = practice();
        let initial = f.yaw;
        let lift = art().def("kum-silk").unwrap();
        let pose = art().def("kum-cyclone").unwrap();
        let ticks = (CYCLONE_DURATION / (MOBILITY * STEP)).ceil() as usize;
        for n in 0..(18 + ticks) {
            let mut k = Keys::default();
            k.hero.jump = n == 0 || n == 18;
            if n == 18 {
                k.mv = movement;
            }
            step(&mut f, &mut s, k, 120);
            if (19..(18 + ticks - 2)).contains(&n) {
                assert_eq!(f.ward.act, Cyclone);
                assert_eq!(s.objects[f.hero].def, pose);
                assert!(f.combat.fire.pieces.iter().any(|o| o.def == lift));
                let bearing = if movement == [0., 0.] {
                    initial
                } else {
                    facing(movement)
                };
                assert!((f.yaw - bearing).abs() < 0.001);
            }
        }
        assert_eq!(f.ward.act, Free);
        let distance = tempo::body(1180. * CYCLONE_DURATION * 0.48 / 1_f32.hypot(0.48));
        let expected = along(HOME, movement, distance);
        assert!(len(sub(f.position, expected)) < 0.03);
    }
}

#[test]
fn distinct_silhouettes_for_sand_moves() {
    let spiral = art().def("kum-spiral").unwrap();
    let cut = art().def("kum-rift").unwrap();
    let floor = art().def("kum-furrow").unwrap();
    for action in [Whirl, Flurry, Guard] {
        let (mut s, mut f) = practice();
        let mut observed = [false; 3];
        for n in 0..122 {
            let mut k = Keys::default();
            k.hero.giant = n == 0 && action == Whirl;
            k.secondary = n == 0 && action == Flurry;
            k.skills[2] = n == 0 && action == Guard;
            k.hero.guard_held = action == Guard;
            step(&mut f, &mut s, k, 60);
            if f.ward.act == Whirl {
                assert_eq!(s.objects[f.hero].def, art().def("kum-whirl").unwrap());
                assert!((f.yaw - facing(f.ward.axis)).abs() < 0.001);
            }
            for o in &f.combat.fire.pieces {
                for (i, id) in [floor, cut, spiral].into_iter().enumerate() {
                    observed[i] |= o.def == id;
                }
            }
        }
        assert_eq!(
            observed,
            [action == Whirl, action == Flurry, action == Guard]
        );
    }
}

#[test]
fn ridge_can_chain_into_one_early_dodge_but_never_a_released_parry() {
    for hz in [30, 60, 120, 144, 240] {
        for guard in [false, true] {
            let (mut s, mut f) = practice();
            for n in 0..hz * 2 {
                let mut k = Keys::default();
                k.skills[0] = n == 0;
                if n == hz / 4 {
                    k.hero.dash = !guard;
                    k.skills[2] = guard;
                    k.hero.guard_held = guard;
                    k.mv = [-1., 0.];
                }
                step(&mut f, &mut s, k, hz);
                if n < hz / 3 {
                    assert_eq!(f.ward.casts[5], 0);
                }
            }
            assert_eq!(f.ward.casts[0], 0);
            assert_eq!(f.ward.casts[5], if guard { 0 } else { 1 });
            // Rush itself can strike the other target.
            assert_eq!(f.combat.hits[1], 1);
            if !guard {
                assert!(f.position[0] < HOME[0] - 100., "{hz} {:?}", f.position);
            }
        }
    }
}

#[test]
fn the_flurry_finisher_relights_the_same_four_strokes_without_extra_hits() {
    let (mut s, mut f) = practice();
    let rift = art().def("kum-rift").unwrap();
    let mut peaks = 0;
    for n in 0..280 {
        let k = Keys {
            secondary: n == 0,
            ..Default::default()
        };
        step(&mut f, &mut s, k, 120);
        let t = (n + 1) as f32 * STEP;
        if (1.60..1.76).contains(&t) {
            for j in 0..4 {
                let (p, d, slope) = slash_line(f.ward.flurry_center, f.ward.axis, j);
                assert!(
                    f.combat.fire.pieces.iter().any(|o| o.def == rift
                        && o.opacity > 0.1
                        && len(sub(o.pos, p)) < 0.01
                        && (o.turn - facing(d) - PI * 0.5).abs() < 0.001
                        && (o.roll - slope).abs() < 0.001),
                    "cut {j} at {t}"
                );
            }
            peaks += 1;
        }
    }
    assert!(peaks > 15);
    assert_eq!(f.combat.hits, [0, 5]);
    assert!(f.framing_shift == [0.; 2]);
    assert!((f.court_zoom - 1.).abs() < 0.014);
}
