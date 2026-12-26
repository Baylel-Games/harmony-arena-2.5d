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
fn holding_from_wall_placement_stops_on_release_and_never_automatically_recasts() {
    let (mut s, mut f) = practice();
    let mut held = key(B);
    held.hero.guard_held = true;
    tick(&mut s, &mut f, held, 1);
    held.skills[2] = false;
    tick(&mut s, &mut f, held, 188);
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
fn q_spawns_one_killable_treant_with_a_separate_lifetime_and_cooldown() {
    let (mut s, mut f) = practice();
    tap(&mut s, &mut f, Q, 146);
    near(f.roster.a.total[Q], 10.);
    assert_eq!(f.roster.grove.spears, 0);
    near(f.roster.a.foes[1].damage, 9.);
    assert_eq!(f.roster.a.foes[1].slow, 0.);
    f.roster.grove.hurt_pet(SAPLING, 64.);
    near(f.roster.grove.pet(SAPLING).unwrap().1, 1. / 65.);
    tap(&mut s, &mut f, Q, 1060);
    assert_eq!(f.roster.a.uses[Q], 1);
    assert!(f.roster.a.ready(Q));
    let mut expired = f.clone();
    tick(&mut s, &mut expired, Keys::default(), 271);
    assert!(expired.roster.grove.pet(SAPLING).is_none());
    tap(&mut s, &mut f, Q, 94);
    assert_eq!(f.roster.a.uses[Q], 2);
    near(f.roster.grove.pet(SAPLING).unwrap().1, 1.);
    f.roster.grove.hurt_pet(SAPLING, 65.);
    assert!(f.roster.grove.pet(SAPLING).is_none());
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
    tick(&mut s, &mut f, Keys::default(), 88);
    let t = f.roster.a.foes[1];
    assert_eq!(f.roster.grove.held_target(), None);
    assert!(t.stun > 0.6 && t.damage >= 20.);
    near(dist(f.position, t.p), 34.);
    assert!(f.position[0] < t.p[0]);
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
    g.hurt_pet(5, 79.);
    assert!(g.pet(3).is_none());
    near(g.pet(5).unwrap().1, 1. / 80.);
    assert!(g.pet(0).is_some() && g.pet(1).is_some());
    tick(&mut s, &mut f, Keys::default(), 1705);
    assert!(!f.roster.grove.pets_alive());
    assert!(!f.roster.a.ready(R));
    near(f.roster.a.total[R], 30.);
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
fn spring_enables_exactly_one_airborne_spiral_on_left_click() {
    let (mut s, mut f) = practice();
    f.combat.target = None;
    f.combat.aim = Some([1., 0.]);
    f.combat.skills.ground = Some(add(HOME, [62., 0.]));
    tap(&mut s, &mut f, SHIFT, 62);
    let move_on_pad = Keys {
        mv: [1., 0.],
        ..Default::default()
    };
    tick(&mut s, &mut f, move_on_pad, 29);
    assert!(f.roster.a.z > 20.);
    f.combat.target = Some(1);
    tap(&mut s, &mut f, L, 87);
    near(f.roster.a.foes[1].damage, 25.);
    near(f.roster.a.z, 0.);
    assert_eq!(f.roster.grove.dives, 1);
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
