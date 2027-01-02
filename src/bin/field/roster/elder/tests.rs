use super::*;
use crate::tests::{art, start};

fn practice() -> (Scene, Field) {
    let (mut scene, mut f) = start();
    f.select(&mut scene, art(), Elder, true);
    f.combat.target = Some(1);
    (scene, f)
}
fn key(i: usize) -> Keys {
    let mut k = Keys::default();
    match i {
        L => k.primary = true,
        B => k.skills[2] = true,
        C => k.hero.giant = true,
        Q => k.skills[0] = true,
        E => k.skills[1] = true,
        R => k.secondary = true,
        SHIFT => k.hero.dash = true,
        JUMP => k.hero.jump = true,
        _ => unreachable!(),
    }
    k
}
fn tick(s: &mut Scene, f: &mut Field, k: Keys, n: usize) {
    for _ in 0..n {
        f.update(s, art(), &k, 0., STEP);
    }
}
fn tap(s: &mut Scene, f: &mut Field, i: usize, n: usize) {
    tick(s, f, key(i), 1);
    tick(s, f, Keys::default(), n - 1);
}
fn near(x: f32, y: f32) {
    assert!((x - y).abs() < 0.03, "{x} vs {y}");
}

#[test]
fn three_distinct_throws_and_parasite_only_after_a_dash() {
    let (mut s, mut f) = practice();
    let mut held = key(L);
    held.hero.attack_held = true;
    tick(&mut s, &mut f, held, 178);
    tick(&mut s, &mut f, Keys::default(), 22);
    let victim = f.roster.a.foes[1];
    assert_eq!(victim.hit_count, 3);
    near(victim.damage, 36.);
    assert_eq!(victim.net, 0.);
    for escapes in [true, false] {
        let mut game = f.clone();
        let body = &mut game.roster.a.foes[1];
        body.moving_fast = true;
        tick(&mut s, &mut game, Keys::default(), 4);
        game.roster.a.foes[1].moving_fast = false;
        tick(&mut s, &mut game, Keys::default(), 8);
        if escapes {
            game.roster.a.foes[1].p[0] += 70.;
        }
        tick(&mut s, &mut game, Keys::default(), 37);
        let t = game.roster.a.foes[1];
        near(t.damage, if escapes { 36. } else { 51. });
        assert_eq!(t.net > 0., !escapes);
    }
}
#[test]
fn wall_has_nine_independent_colliders_and_can_pause_throws() {
    let (mut s, mut f) = practice();
    tap(&mut s, &mut f, B, 135);
    assert_eq!(f.roster.grove.obstacles().count(), 9);
    tap(&mut s, &mut f, B, 112);
    assert_eq!(f.roster.grove.obstacles().count(), 8);
    near(f.roster.a.foes[1].damage, 12.);
    let mut held = Keys::default();
    held.hero.guard_held = true;
    tick(&mut s, &mut f, held, 570);
    tick(&mut s, &mut f, Keys::default(), 50);
    assert_eq!(f.roster.grove.spears, 9);
    assert_eq!(f.roster.grove.branches(), 0);
    near(f.roster.a.foes[1].damage, 108.);
    assert_eq!(f.roster.a.uses[B], 1);
    assert_eq!(f.roster.a.uses[Q], 0);
    assert!(f.roster.a.ready(Q));
    assert!(!f.roster.a.ready(B));
    near(f.roster.a.total[B], 12.);
}
#[test]
fn held_spears_fire_twenty_percent_faster_without_rounding_every_throw_up() {
    let (mut s, mut f) = practice();
    let mut held = key(B);
    held.hero.guard_held = true;
    let mut releases = vec![];
    for frame in 1..=651 {
        tick(&mut s, &mut f, held, 1);
        held.skills[2] = false;
        if f.roster.grove.spears as usize != releases.len() {
            releases.push(frame);
        }
    }
    // The initial cast still takes 126 ticks. Every three consecutive
    // spears now take 175 ticks rather than the old 210.
    assert_eq!(releases, [166, 225, 283, 341, 400, 458, 516, 575, 633]);
    assert!(f.roster.grove.cast.is_none());
    assert_eq!(f.roster.a.uses[B], 1);
    near(f.roster.a.total[B], 12.);
}
#[test]
fn holding_from_wall_placement_stops_on_release_and_never_automatically_recasts() {
    let (mut s, mut f) = practice();
    let mut held = key(B);
    held.hero.guard_held = true;
    tick(&mut s, &mut f, held, 1);
    held.skills[2] = false;
    // Let the first spear fly, then release before its recovery ends.
    tick(&mut s, &mut f, held, 180);
    tick(&mut s, &mut f, Keys::default(), 131);
    assert_eq!(f.roster.grove.spears, 1);
    assert_eq!(f.roster.a.charges[B], Some(8));
    assert_eq!(f.roster.a.charges[Q], None);
    tap(&mut s, &mut f, Q, 72);
    assert_eq!(f.roster.grove.branches(), 8);
    assert!(f.roster.grove.pet(SAPLING).is_some());
    tick(&mut s, &mut f, held, 1190);
    assert_eq!(f.roster.grove.spears, 9);
    assert_eq!(f.roster.a.uses[B], 1);
    assert!(f.roster.a.ready(B));
}
#[test]
fn pressing_wall_during_the_end_of_q_buffers_a_single_wall_without_a_throw() {
    let (mut s, mut f) = practice();
    tap(&mut s, &mut f, Q, 40);
    tap(&mut s, &mut f, B, 170);
    assert_eq!(f.roster.a.uses[Q], 1);
    assert_eq!(f.roster.a.uses[B], 1);
    assert_eq!(f.roster.grove.branches(), 9);
    assert_eq!(f.roster.grove.spears, 0);
    assert!(f.roster.grove.pet(SAPLING).is_some());
}

#[test]
fn q_spawns_two_independent_treants_and_replaces_the_pair_on_recast() {
    let (mut s, mut f) = practice();
    tap(&mut s, &mut f, Q, 146);
    near(f.roster.a.total[Q], 10.);
    assert_eq!(f.roster.grove.spears, 0);
    near(f.roster.a.foes[1].damage, 18.);
    assert_eq!(f.roster.a.foes[1].hit_count, 2);
    let first = f.roster.grove.pet(SAPLING).unwrap().0;
    let second = f.roster.grove.pet(SAPLING + 1).unwrap().0;
    assert!(dist(first, second) >= 50.);
    assert_eq!(f.roster.a.foes[1].slow, 0.);
    f.roster.grove.hurt_pet(SAPLING, 64.);
    near(f.roster.grove.pet(SAPLING).unwrap().1, 1. / 65.);
    near(f.roster.grove.pet(SAPLING + 1).unwrap().1, 1.);
    f.roster.grove.hurt_pet(SAPLING + 1, 31.);
    tap(&mut s, &mut f, Q, 1060);
    assert_eq!(f.roster.a.uses[Q], 1);
    assert!(f.roster.a.ready(Q));
    let mut expired = f.clone();
    tick(&mut s, &mut expired, Keys::default(), 271);
    assert!((SAPLING..PETS).all(|k| expired.roster.grove.pet(k).is_none()));
    tap(&mut s, &mut f, Q, 94);
    assert_eq!(f.roster.a.uses[Q], 2);
    near(f.roster.grove.pet(SAPLING).unwrap().1, 1.);
    near(f.roster.grove.pet(SAPLING + 1).unwrap().1, 1.);
    f.roster.grove.hurt_pet(SAPLING, 65.);
    assert!(f.roster.grove.pet(SAPLING).is_none());
    near(f.roster.grove.pet(SAPLING + 1).unwrap().1, 1.);
    assert!(f
        .roster
        .grove
        .sapling_hint(&f.roster.a)
        .unwrap()
        .starts_with("1 "));
}
#[test]
fn q_rechecks_a_wall_raised_during_windup_before_planting_either_treant() {
    use susuki::{assets::Solid, collide::Collider};
    for wall_x in [130., 260.] {
        let (mut s, mut f) = practice();
        f.combat.target = None;
        f.combat.aim = Some([1., 0.]);
        f.combat.skills.ground = Some(add(HOME, [260., 0.]));
        tap(&mut s, &mut f, Q, 12);
        assert!(f.roster.grove.pet(SAPLING).is_none());
        f.roster.a.walls = World::new(vec![Collider::new(
            Solid::Box([10., 280.]),
            add(HOME, [wall_x, 0.]),
            0.,
            1.,
            [0., 86.],
            BARK,
        )]);
        tick(&mut s, &mut f, Keys::default(), 24);
        let first = f.roster.grove.pet(SAPLING).unwrap().0;
        let second = f.roster.grove.pet(SAPLING + 1).unwrap().0;
        assert!(dist(first, second) >= 34.);
        for p in [first, second] {
            assert!(p[0] <= HOME[0] + wall_x - 20.);
            assert!(f.roster.a.free(p, RADIUS) && f.roster.a.clear(f.position, p));
        }
    }
}
#[test]
fn q_keeps_the_previous_pair_and_refunds_cooldown_without_space() {
    use susuki::{assets::Solid, collide::Collider};
    let (mut s, mut f) = practice();
    tap(&mut s, &mut f, Q, 1205);
    assert!(f.roster.a.ready(Q));
    f.roster.grove.hurt_pet(SAPLING, 35.);
    f.roster.grove.hurt_pet(SAPLING + 1, 25.);
    let id = f.roster.grove.sapling_id;
    tap(&mut s, &mut f, Q, 12);
    // A tiny pocket can hold Elder but has no room for a pair.
    f.roster.a.walls = World::new(
        (0..4)
            .map(|i| {
                let yaw = i as f32 * PI / 2.;
                Collider::new(
                    Solid::Box([70., 10.]),
                    offset(HOME, polar(yaw), 27.),
                    yaw,
                    1.,
                    [0., 86.],
                    BARK,
                )
            })
            .collect(),
    );
    tick(&mut s, &mut f, Keys::default(), 24);
    assert_eq!(f.roster.grove.sapling_id, id);
    near(f.roster.grove.pet(SAPLING).unwrap().1, 30. / 65.);
    near(f.roster.grove.pet(SAPLING + 1).unwrap().1, 40. / 65.);
    assert!(f.roster.a.ready(Q));
}
#[test]
fn paired_blooms_share_recharge_without_sharing_health_or_plant_position() {
    let (mut s, mut f) = practice();
    tap(&mut s, &mut f, C, 158);
    let initial = f.roster.grove.refill;
    assert_eq!(f.roster.a.charges[C], Some(1));
    tap(&mut s, &mut f, C, 96);
    let g = &mut f.roster.grove;
    near(g.refill, initial - 96. * STEP);
    near(f.roster.a.cd[C], g.refill);
    assert!(dist(g.pet(0).unwrap().0, g.pet(1).unwrap().0) > 45.);
    g.hurt_pet(0, 46.875);
    assert!(g.pet(0).is_none());
    near(g.pet(1).unwrap().1, 1.);
    tick(&mut s, &mut f, Keys::default(), 975);
    assert_eq!(f.roster.a.charges[C], Some(2));
    assert!(f.roster.a.ready(C));
    assert!(f.roster.grove.pet(1).is_some());
}
#[test]
fn bloom_telegraphs_the_last_sixteen_hundredths_and_can_miss() {
    for dodge in [false, true] {
        let (mut s, mut f) = practice();
        tap(&mut s, &mut f, C, 103);
        assert_eq!(f.roster.a.foes[1].hit_count, 0);
        if dodge {
            f.roster.a.foes[1].p[1] += 75.;
        }
        tick(&mut s, &mut f, Keys::default(), 24);
        let t = f.roster.a.foes[1];
        near(t.damage, if dodge { 0. } else { 10. });
        near(t.slow, if dodge { 0. } else { 0.3 });
    }
}
#[test]
fn vine_miss_can_burrow_to_tip_or_expire_without_moving() {
    for travel in [true, false] {
        let (mut s, mut f) = practice();
        let goal = add(HOME, [0., -220.]);
        f.combat.target = None;
        f.combat.aim = Some([0., -1.]);
        f.combat.skills.ground = Some(goal);
        tap(&mut s, &mut f, E, 116);
        assert!(f.roster.grove.recast(E));
        if travel {
            tap(&mut s, &mut f, E, 2);
        }
        tick(&mut s, &mut f, Keys::default(), 350);
        near(f.roster.a.foes[1].damage, 0.);
        assert!(dist(f.position, if travel { goal } else { HOME }) < 6.);
        assert!(!f.roster.a.immune && !f.roster.grove.recast(E));
        assert_eq!(f.roster.a.uses[E], 1);
    }
}
#[test]
fn caught_hero_takes_burst_and_elder_emerges_on_the_near_side() {
    let (mut s, mut f) = practice();
    tap(&mut s, &mut f, E, 95);
    assert_eq!(f.roster.grove.held_target(), Some(1));
    tap(&mut s, &mut f, E, 88);
    let t = f.roster.a.foes[1];
    assert_eq!(f.roster.grove.held_target(), None);
    assert!(t.stun > 0.6 && t.damage >= 20.);
    near(dist(f.position, t.p), 34.);
    assert!(f.position[0] < t.p[0]);
}

#[test]
fn confirmed_vine_accepts_the_last_tick_but_never_auto_dives_or_restarts_cooldown() {
    let (mut s, mut f) = practice();
    tap(&mut s, &mut f, E, 1);
    for _ in 0..160 {
        if f.roster.grove.held_target().is_some() {
            break;
        }
        tick(&mut s, &mut f, Keys::default(), 1);
    }
    assert_eq!(f.roster.grove.held_target(), Some(1));
    let remaining = f.roster.a.cd[E];
    let original = f.roster.a.foes[1].p;
    for wait in [0, 179, 180] {
        let mut trial = f.clone();
        tick(&mut s, &mut trial, Keys::default(), wait);
        assert_eq!(trial.roster.grove.recast(E), wait < 180);
        assert_eq!(trial.roster.grove.dives, 0);
        assert_eq!(trial.position, HOME);
        assert!(!trial.roster.a.immune);
        tap(&mut s, &mut trial, E, 145);
        assert_eq!(trial.roster.a.uses[E], 1);
        near(trial.roster.a.cd[E], remaining - (wait + 145) as f32 * STEP);
        assert_eq!(trial.roster.grove.held_target(), None);
        assert!(!trial.roster.grove.recast(E));
        if wait < 180 {
            near(dist(trial.position, original), 34.);
            assert_eq!(trial.roster.grove.dives, 1);
            near(trial.roster.a.foes[1].damage, 23.);
        } else {
            assert_eq!(trial.position, HOME);
            assert_eq!(trial.roster.grove.dives, 0);
            near(trial.roster.a.foes[1].damage, 3.);
            near(trial.roster.a.foes[1].stun, 0.);
        }
    }
}

#[test]
fn waiting_elder_can_walk_and_a_late_recast_goes_to_the_hit_point_not_the_fleeing_hero() {
    let (mut s, mut f) = practice();
    tap(&mut s, &mut f, E, 94);
    assert_eq!(f.roster.grove.held_target(), Some(1));
    let old = f.roster.a.foes[1].p;
    tick(
        &mut s,
        &mut f,
        Keys {
            mv: [0., 1.],
            ..Default::default()
        },
        86,
    );
    assert!(dist(f.position, HOME) > 80.);
    assert_eq!(f.roster.grove.held_target(), None);
    assert!(f.roster.grove.recast(E));
    f.roster.a.foes[1].p[0] += 175.;
    tap(&mut s, &mut f, E, 140);
    near(dist(f.position, old), 34.);
    near(f.roster.a.foes[1].damage, 3.);
    near(f.roster.a.foes[1].stun, 0.);
}

#[test]
fn holding_basic_attack_does_not_swallow_a_deliberate_follow_up() {
    let (mut s, mut f) = practice();
    tap(&mut s, &mut f, E, 95);
    let mut keys = Keys::default();
    keys.hero.attack_held = true;
    tick(&mut s, &mut f, keys, 8);
    assert!(matches!(f.roster.grove.cast, Some((Throw(_), _))));
    keys.skills[1] = true;
    tick(&mut s, &mut f, keys, 1);
    assert!(!f.roster.grove.recast(E));
    tick(&mut s, &mut f, Keys::default(), 88);
    assert_eq!(f.roster.grove.dives, 1);
    near(dist(f.position, f.roster.a.foes[1].p), 34.);
}

#[test]
fn recast_during_a_summon_preserves_both_the_treants_and_the_ride() {
    let (mut s, mut f) = practice();
    tap(&mut s, &mut f, E, 95);
    tap(&mut s, &mut f, Q, 10);
    tap(&mut s, &mut f, E, 170);
    assert_eq!(f.roster.grove.dives, 1);
    assert_eq!(f.roster.a.uses[E], 1);
    assert_eq!(f.roster.a.uses[Q], 1);
    assert!(f.roster.grove.pet(SAPLING).is_some());
    assert!(f.roster.grove.pet(SAPLING + 1).is_some());
}

#[test]
fn forest_is_independent_of_c_and_expires_as_one_group() {
    let (mut s, mut f) = practice();
    tap(&mut s, &mut f, C, 60);
    tap(&mut s, &mut f, C, 59);
    tap(&mut s, &mut f, R, 157);
    assert!((0..SAPLING).all(|k| f.roster.grove.pet(k).is_some()));
    assert!(f.roster.grove.pet(SAPLING).is_none());
    let g = &mut f.roster.grove;
    g.hurt_pet(3, 37.5);
    g.hurt_pet(garden::TREANT, 79.);
    assert!(g.pet(3).is_none());
    near(g.pet(garden::TREANT).unwrap().1, 1. / 80.);
    assert!(g.pet(0).is_some() && g.pet(1).is_some());
    tick(&mut s, &mut f, Keys::default(), 1705);
    assert!(!f.roster.grove.pets_alive());
    assert!(!f.roster.a.ready(R));
    near(f.roster.a.total[R], 35.);
}

#[test]
fn forest_cooldown_waits_for_the_last_tree_then_counts_down() {
    let (mut s, mut f) = practice();
    tap(&mut s, &mut f, R, 59);
    assert!(!f.roster.grove.garden.forest_active());
    near(f.roster.a.cd[R], 35.);
    tick(&mut s, &mut f, Keys::default(), 2);
    assert!(f.roster.grove.garden.forest_active());
    tap(&mut s, &mut f, R, 1797);
    assert_eq!(f.roster.a.uses[R], 1);
    assert!(f.roster.grove.garden.forest_active());
    near(f.roster.a.cd[R], 35.);
    tick(&mut s, &mut f, Keys::default(), 4);
    assert!(!f.roster.grove.garden.forest_active());
    near(f.roster.a.cd[R], 35.);
    tick(&mut s, &mut f, Keys::default(), 120);
    near(f.roster.a.cd[R], 34.);
}

#[test]
fn forest_roots_only_grounded_heroes_on_summon() {
    let (_, mut f) = practice();
    let a = &mut f.roster.a;
    for (i, z) in [0., 165.].into_iter().enumerate() {
        a.foes[i].form = Some(Bekonto);
        a.foes[i].p = add(HOME, [40., 0.]);
        a.foes[i].z = z;
    }
    f.roster.grove.garden.summon(a, HOME);
    assert!(a.foes[0].net > 0.);
    assert_eq!(a.foes[1].net, 0.);
}

#[test]
fn forest_ignores_nonheroes_and_never_shortens_a_longer_root() {
    let (_, mut f) = practice();
    let a = &mut f.roster.a;
    a.dueling = true;
    a.foes[0].p = HOME;
    a.foes[0].form = None;
    a.foes[1].p = add(HOME, [40., 0.]);
    a.foes[1].form = Some(Scorch);
    a.foes[1].net = 1.5;
    f.roster.grove.garden.summon(a, HOME);
    assert_eq!(a.foes[0].net, 0.);
    assert_eq!(a.foes[1].net, 1.5);
}

#[test]
fn larger_forest_and_all_five_flowers_stay_in_bounds_against_a_wall() {
    use susuki::{assets::Solid, collide::Collider};
    let (mut s, mut f) = practice();
    let center = add(HOME, [185., 0.]);
    f.roster.a.walls = World::new(vec![Collider::new(
        Solid::Box([10., 480.]),
        add(center, [23., 0.]),
        0.,
        1.,
        [0., 480.],
        1,
    )]);
    f.combat.target = None;
    f.combat.aim = Some([1., 0.]);
    f.combat.skills.ground = Some(center);
    f.roster.a.foes[0].p = add(center, [0., 369.]);
    f.roster.a.foes[1].p = add(center, [0., -370.]);
    tap(&mut s, &mut f, R, 59);
    assert_eq!(f.roster.a.foes[0].net, 0.);
    tick(&mut s, &mut f, Keys::default(), 1);
    let inside = f.roster.a.foes[0];
    assert_eq!(inside.tag, "ROOTED");
    assert_eq!(inside.tag_left, 1.33);
    assert_eq!(inside.net, 1.33);
    assert_eq!(f.roster.a.foes[1].net, 0.);
    tick(&mut s, &mut f, Keys::default(), 98);
    let a = &f.roster.a;
    near(garden::FOREST_RADIUS, 369.6);
    near(a.foes[0].slow, 0.20);
    near(a.foes[1].slow, 0.);
    let mut sites = vec![];
    for slot in 2..garden::TREANT {
        let p = f.roster.grove.pet(slot).unwrap().0;
        assert!(a.free(p, 12.) && a.clear(center, p));
        assert!(dist(p, center) <= garden::FOREST_RADIUS);
        assert!(sites.iter().all(|&q| dist(p, q) >= 57.));
        sites.push(p);
    }
    assert_eq!(sites.len(), 5);
    assert!(f.roster.grove.pet(garden::TREANT).is_some());
}
#[test]
fn forest_blooms_stay_clear_when_a_branch_covers_the_center_after_cast() {
    use susuki::{assets::Solid, collide::Collider};
    let (mut s, mut f) = practice();
    let center = add(HOME, [185., 0.]);
    f.combat.target = None;
    f.combat.aim = Some([1., 0.]);
    f.combat.skills.ground = Some(center);
    tap(&mut s, &mut f, R, 76);
    assert!(f.roster.grove.pet(garden::TREANT).is_some());
    assert!(f.roster.grove.pet(2).is_none());
    f.roster.a.walls = World::new(vec![Collider::new(
        Solid::Round(11.7),
        center,
        0.,
        1.,
        [0., 86.],
        BARK,
    )]);
    tick(&mut s, &mut f, Keys::default(), 85);
    let mut sites = vec![];
    for slot in 2..garden::TREANT {
        let p = f.roster.grove.pet(slot).unwrap().0;
        assert!(f.roster.a.free(p, 12.));
        assert!(dist(p, center) <= garden::FOREST_RADIUS);
        assert!(sites.iter().all(|&q| dist(p, q) >= 57.));
        sites.push(p);
    }
    assert_eq!(sites.len(), 5);
}
#[test]
fn normal_jump_stays_available_while_root_rush_recharges() {
    let (mut s, mut f) = practice();
    let mut second = key(JUMP);
    second.mv = [0., 1.];
    tap(&mut s, &mut f, JUMP, 25);
    tick(&mut s, &mut f, second, 1);
    near(f.roster.a.cd[JUMP], 5.5);
    tick(&mut s, &mut f, Keys::default(), 176);
    near(f.roster.a.z, 0.);
    assert!(dist(f.position, HOME) > 242.);
    tap(&mut s, &mut f, JUMP, 21);
    assert!(f.roster.a.z > 26.);
    tap(&mut s, &mut f, JUMP, 3);
    assert!(f.roster.a.jump_used);
    assert!(f.roster.a.cd[JUMP] > 3.);
}
#[test]
fn thornbound_launches_in_place_steers_and_applies_one_slow_on_landing() {
    let (mut s, mut f) = practice();
    f.combat.target = None;
    f.combat.aim = Some([1., 0.]);
    f.combat.skills.ground = Some(add(HOME, [490., 0.]));
    tap(&mut s, &mut f, SHIFT, 1);
    assert_eq!(f.position, HOME);
    assert!(f.roster.a.z > 3. && f.roster.grove.can_spiral());
    near(f.roster.a.cd[SHIFT], 10.);
    assert!(!f.roster.a.immune);
    let steer = Keys {
        mv: [1., 0.],
        ..Default::default()
    };
    tick(&mut s, &mut f, steer, 42);
    assert!(f.roster.a.z > 80. && f.position[0] > HOME[0] + 45.);
    f.combat.target = Some(1);
    f.roster.a.foes[0].p = add(f.roster.a.foes[1].p, [0., 52.]);
    tap(&mut s, &mut f, L, 71);
    for t in &f.roster.a.foes {
        near(t.damage, 25.);
        near(t.slow, 0.30);
        near(t.chill, 1.5);
    }
    assert!(!f.roster.grove.can_spiral());
    near(f.roster.a.foes[1].damage, 25.);
    near(f.roster.a.z, 0.);
    assert_eq!(f.roster.grove.dives, 1);
    tap(&mut s, &mut f, SHIFT, 181);
    assert_eq!(f.roster.a.uses[SHIFT], 1);
    near(f.roster.a.foes[1].slow, 0.);
    near(f.roster.a.z, 0.);
}

#[test]
fn thornbound_ignores_held_attacks_and_never_bounces_a_second_time() {
    let (mut s, mut f) = practice();
    let mut held = Keys::default();
    held.hero.attack_held = true;
    tick(&mut s, &mut f, held, 8);
    let mut leap = held;
    leap.hero.dash = true;
    tick(&mut s, &mut f, leap, 1);
    tick(&mut s, &mut f, held, 125);
    assert!(f.roster.grove.can_spiral());
    tick(&mut s, &mut f, Keys::default(), 180);
    assert_eq!(f.roster.grove.dives, 0);
    assert_eq!(f.roster.a.uses[SHIFT], 1);
    assert!(!f.roster.grove.can_spiral());
    near(f.roster.a.z, 0.);
    near(f.roster.a.foes[1].damage, 0.);
    assert_eq!(f.position, HOME);
}

#[test]
fn thornbound_locks_its_aim_on_click_and_respects_range_and_cover() {
    for cover in [false, true] {
        let (mut s, mut f) = practice();
        f.combat.target = None;
        if cover {
            f.toggle_cover();
        }
        tap(&mut s, &mut f, SHIFT, 26);
        let axis = if cover {
            towards(HOME, f.roster.a.foes[1].p)
        } else {
            [0., -1.]
        };
        f.combat.aim = Some(axis);
        f.combat.skills.ground = Some(offset(HOME, axis, 650.));
        tap(&mut s, &mut f, L, 1);
        f.combat.aim = Some([1., 0.]);
        tick(&mut s, &mut f, Keys::default(), 85);
        if cover {
            assert!(dist(f.position, HOME) < 90.);
            assert!(f.roster.a.free(f.position, RADIUS));
            near(f.roster.a.foes[1].damage, 0.);
            near(f.roster.a.foes[1].slow, 0.);
        } else {
            near(dist(f.position, offset(HOME, axis, 390.)), 0.);
        }
    }
}
#[test]
fn course_is_mouse_guided_and_cannot_pass_solid_cover() {
    let (mut s, mut f) = practice();
    f.combat.target = None;
    f.combat.aim = Some([0., -1.]);
    f.combat.skills.ground = Some(add(HOME, [0., -480.]));
    tap(&mut s, &mut f, E, 72);
    f.combat.aim = Some([1., 0.]);
    f.combat.skills.ground = Some(add(HOME, [580., -126.]));
    tick(&mut s, &mut f, Keys::default(), 78);
    tap(&mut s, &mut f, E, 253);
    assert!(f.position[0] > HOME[0] + 122. && f.position[1] < HOME[1] - 125.);
    let (mut s, mut f) = practice();
    f.toggle_cover();
    tap(&mut s, &mut f, E, 94);
    tap(&mut s, &mut f, E, 189);
    assert!(f.position[0] < HOME[0] + 90. && f.roster.a.free(f.position, RADIUS));
    near(f.roster.a.foes[1].damage, 0.);
}

#[test]
fn movement_ends_an_unclaimed_vine_without_using_a_second_charge() {
    let (mut s, mut f) = practice();
    f.combat.target = None;
    f.combat.aim = Some([0., -1.]);
    f.combat.skills.ground = Some(add(HOME, [0., -230.]));
    tap(&mut s, &mut f, E, 260);
    assert!(f.roster.grove.recast(E));
    let walk = Keys {
        mv: [1., 0.],
        ..Default::default()
    };
    tick(&mut s, &mut f, walk, 20);
    assert!(!f.roster.grove.recast(E) && !f.roster.a.immune);
    assert!(f.position[0] > HOME[0] + 16.);
    near(f.position[1], HOME[1]);
    assert_eq!(f.roster.a.uses[E], 1);
    assert!(f.roster.a.cd[E] > 3.);
}
