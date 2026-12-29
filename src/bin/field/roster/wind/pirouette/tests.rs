use super::super::tests::{advance, court, tap};
use super::*;
use crate::tests::art;
use susuki::{assets::Solid, collide::Collider};

fn press() -> Keys {
    let mut k = Keys::default();
    k.hero.jump = true;
    k
}

fn launch(s: &mut Scene, f: &mut Field, at: V) {
    f.combat.skills.ground = Some(at);
    f.update(s, art(), &press(), 0., STEP);
}

#[test]
fn one_complete_turn_locks_the_floor_point_ignoring_wasd_and_target_lock() {
    for distance in [64_f32, 600.] {
        let (mut s, mut f) = court();
        let axis = [0., 1.];
        let end = offset(HOME, axis, distance.min(REACH));
        f.combat.skills.ground = Some(offset(HOME, axis, distance));
        let mut previous = facing(axis);
        let mut poses = vec![];
        for tick in 0..TURN {
            let mut k = if tick == 0 { press() } else { Keys::default() };
            if tick < TURN - 1 {
                k.mv = [-1., 0.];
            }
            k.hero.space_held = true;
            f.update(&mut s, art(), &k, 0., STEP);
            f.combat.skills.ground = Some(offset(HOME, [-1., 0.], 250.));
            let a = &f.roster.a;
            assert_eq!(a.current().id, "wind-pirouette");
            assert!(a.yaw > previous);
            previous = a.yaw;
            poses.push(a.model().phase);
            assert!((a.p[0] - HOME[0]).abs() < 0.01);
            assert_eq!(a.immune, tick < DODGE_TICKS);
            let u = (tick + 1) as f32 / TURN as f32;
            assert!((a.z - 4. * HOP * u * (1. - u)).abs() < 0.01);
            assert_eq!(a.z > 0., tick + 1 < TURN);
            if tick + 1 == TURN {
                assert_eq!((a.vz, a.air_time), (0., 0.));
            }
        }
        poses.dedup();
        assert_eq!(poses.len(), 15);
        assert!((previous - facing(axis) - TAU).abs() < 0.001);
        assert!(dist(f.position, end) < 0.01);
        advance(&mut s, &mut f, 4);
        assert!(dist(f.position, end) < 0.01);
        assert_eq!(f.action_counts()[JUMP], 1);
        assert_eq!(f.roster.a.current().id, "wind-idle");
    }
}

#[test]
fn boost_starts_on_landing_and_expires_even_if_space_is_held() {
    let (mut s, mut f) = court();
    f.combat.skills.ground = Some(offset(HOME, [0., 1.], 900.));
    let mut k = press();
    k.mv = [0., 1.];
    k.hero.space_held = true;
    for _ in 0..TURN {
        f.update(&mut s, art(), &k, 0., STEP);
        k.hero.jump = false;
        assert_eq!(f.recharge(JUMP), (0., 0.));
    }
    let landing = f.position;
    assert_eq!(
        f.roster.wind.footwork.recharge,
        RECHARGE - (TURN as u16 - 1)
    );
    for _ in 0..TAILWIND {
        k.hero.attack_held = true;
        f.update(&mut s, art(), &k, 0., STEP);
        let expected = 216. * SPEED;
        // Braking from boosted running speed takes one simulation tick.
        assert!((expected - 0.01..=tempo::RUN * SPEED + 0.01).contains(&len(f.roster.a.vel)));
    }
    assert!((dist(landing, f.position) - 1.5 * 216. * SPEED).abs() < 0.1);
    assert_eq!(f.roster.wind.footwork.haste(), 0.);
    for _ in 0..6 {
        f.update(&mut s, art(), &k, 0., STEP);
    }
    assert_eq!(f.roster.a.speed, tempo::RUN);
    assert!((len(f.roster.a.vel) - 216.).abs() < 0.01);
    assert_eq!(f.action_counts()[JUMP], 1);
    assert!(f.action_counts()[L] > 1);
}

#[test]
fn consecutive_hops_never_repeat_the_dash_or_extend_tailwind() {
    let (mut s, mut f) = court();
    let end = offset(HOME, [0., 1.], REACH);
    // Try to dash back immediately after landing, with no WASD input.
    for turn in 0..7 {
        launch(&mut s, &mut f, if turn == 0 { end } else { HOME });
        assert!(f.roster.wind.footwork.turning());
        assert!(f.roster.a.z > 0.);
        assert_eq!(f.roster.a.immune, turn == 0);
        assert_eq!(f.roster.a.crossing, turn == 0);
        advance(&mut s, &mut f, TURN as usize - 1);
        assert_eq!(f.action_counts()[JUMP], turn + 1);
        assert_eq!(f.recharge(JUMP), (0., 0.));
        assert!(dist(f.position, end) < 0.01);
        let elapsed = turn as u16 * TURN as u16;
        let foot = &f.roster.wind.footwork;
        assert_eq!(foot.boost as u16, (TAILWIND as u16).saturating_sub(elapsed));
        assert_eq!(foot.recharge, RECHARGE - elapsed - (TURN as u16 - 1));
    }
}

#[test]
fn only_a_hop_started_after_six_seconds_grants_the_dash_and_speed_again() {
    for ticks in [719, 720] {
        let (mut s, mut f) = court();
        let end = offset(HOME, [0., 1.], REACH);
        launch(&mut s, &mut f, end);
        advance(&mut s, &mut f, ticks - 1);
        f.combat.skills.ground = Some(HOME);
        f.begin_action(&mut s, art(), &press());
        let granted = ticks == 720;
        assert_eq!(f.roster.wind.footwork.clears_ground(&f.roster.a), granted);
        f.tick(&mut s, &press());
        assert_eq!(f.roster.a.immune, granted);
        advance(&mut s, &mut f, TURN as usize - 1);
        assert!(dist(f.position, if granted { HOME } else { end }) < 0.01);
        assert_eq!(f.roster.wind.footwork.haste() > 0., granted);
        assert_eq!(f.recharge(JUMP), (0., 0.));
        assert_eq!(f.action_counts()[JUMP], 2);
    }
}

#[test]
fn plain_hop_uses_wasd_even_if_pirouette_is_learned_in_midair() {
    let (mut s, mut f) = court();
    f.roster.a.basic_jump_only = true;
    f.combat.skills.ground = Some(add(HOME, [0., REACH]));
    let mut k = press();
    k.mv = [1., 0.];
    for tick in 0..TURN {
        f.begin_action(&mut s, art(), &k);
        assert!(!f.roster.wind.footwork.clears_ground(&f.roster.a));
        f.tick(&mut s, &k);
        assert!(!f.roster.a.immune && !f.roster.a.crossing);
        assert_eq!(f.roster.a.z > 0., tick + 1 < TURN);
        assert!(len(f.roster.a.vel) <= tempo::RUN);
        k.hero.jump = false;
        f.roster.a.basic_jump_only = false;
    }
    assert!(f.position[0] > HOME[0] + 40.);
    assert!((f.position[1] - HOME[1]).abs() < 0.01);
    assert_eq!(f.roster.wind.footwork.haste(), 0.);
    assert_eq!(f.roster.wind.footwork.ready_in(), 0.);
    launch(&mut s, &mut f, HOME);
    assert!(f.roster.a.immune);
}

#[test]
fn a_late_tap_chains_once() {
    let (mut s, mut f) = court();
    let k = press();
    let end = offset(HOME, [0., 1.], REACH);
    f.combat.skills.ground = Some(end);
    f.update(&mut s, art(), &k, 0., STEP);
    advance(&mut s, &mut f, TURN as usize - 6);
    launch(&mut s, &mut f, HOME);
    advance(&mut s, &mut f, 4);
    assert_eq!(f.action_counts()[JUMP], 1);
    assert!(dist(f.position, end) < 0.01);
    advance(&mut s, &mut f, TURN as usize + 12);
    assert_eq!(f.action_counts()[JUMP], 2);
    assert!(dist(f.position, end) < 0.01);
    assert_eq!(f.roster.a.z, 0.);
}

#[test]
fn trail_follows_the_crossed_ground_stops_at_a_thin_wall_and_fades() {
    let (mut s, mut f) = court();
    let axis = [0., 1.];
    let wall = offset(HOME, axis, 93.);
    f.roster.a.walls = World::new(vec![Collider::new(
        Solid::Box([70., 1.]),
        wall,
        0.,
        1.,
        [0., 78.],
        0,
    )]);
    launch(&mut s, &mut f, offset(HOME, axis, 450.));
    advance(&mut s, &mut f, TURN as usize - 1);
    let id = art().def("fx-wind-ribbon").unwrap();
    let active = |s: &Scene| {
        s.objects
            .iter()
            .filter(|o| o.def == id && o.opacity > 0.05)
            .count()
    };
    assert!(active(&s) > 4);
    assert!((76. ..84.).contains(&dist(HOME, f.position)));
    for o in s.objects.iter().filter(|o| o.def == id && o.opacity > 0.) {
        assert!(o.pos[1] < wall[1]);
    }
    advance(&mut s, &mut f, 55);
    assert_eq!(active(&s), 0);
}

#[test]
fn q_tracks_the_spin_and_rmb_queues_without_a_second_move() {
    let (mut s, mut f) = court();
    let mut k = Keys::default();
    let shell = art().def("fx-wind-shell").unwrap();
    f.combat.skills.ground = Some(offset(HOME, [0., 1.], 400.));
    k.mv = [1., 0.];
    for i in 0..TURN {
        k.hero.jump = i == 0;
        k.skills[0] = i == 5;
        k.skills[2] = i == 10;
        f.update(&mut s, art(), &k, 0., STEP);
        let a = &f.roster.a;
        assert_eq!(a.current().id, "wind-pirouette");
        if i >= 5 {
            let orb = a.fx.still.iter().find(|o| o.def == shell).unwrap();
            assert_eq!(orb.pos, f.position);
        }
    }
    assert!(dist(f.position, offset(HOME, [0., 1.], REACH)) < 0.01);
    assert_eq!(f.action_counts()[B], 0);
    advance(&mut s, &mut f, 18);
    assert_eq!(f.action_counts()[B], 1);
    assert!(f.roster.wind.guard.active());
}

#[test]
fn cancelling_a_windup_does_not_fire_and_launched_blasts_survive_the_dash() {
    for released in [false, true] {
        let (mut s, mut f) = court();
        tap(&mut s, &mut f);
        if released {
            advance(&mut s, &mut f, BEATS[0].release as usize);
        }
        launch(&mut s, &mut f, offset(HOME, [0., 1.], REACH));
        advance(&mut s, &mut f, 80);
        assert_eq!(f.combat.hits[1], u32::from(released));
        assert_eq!(f.action_counts()[L], 1);
    }
}

#[test]
fn pressing_rmb_in_a_turn_fires_once_after_landing_and_skips_spent_recovery() {
    for fired in [false, true] {
        let (mut s, mut f) = court();
        f.combat.skills.ground = Some(offset(HOME, [0., 1.], 100.));
        let mut k = Keys::default();
        k.skills[2] = true;
        k.hero.guard_held = true;
        k.hero.jump = !fired;
        f.update(&mut s, art(), &k, 0., STEP);
        if fired {
            advance(&mut s, &mut f, 37);
            assert_eq!(f.action_counts()[B], 1);
            f.update(&mut s, art(), &press(), 0., STEP);
        }
        advance(&mut s, &mut f, TURN as usize - 1);
        assert_eq!(f.action_counts()[B], u32::from(fired));
        advance(&mut s, &mut f, 1);
        assert_eq!(
            f.roster.a.current().id,
            if fired { "wind-idle" } else { "wind-cleave" }
        );
        advance(&mut s, &mut f, 15);
        assert_eq!(f.action_counts()[B], 1);
        advance(&mut s, &mut f, 80);
        assert_eq!(f.action_counts()[B], 1);
    }
}

#[test]
fn render_rate_and_holding_space_do_not_change_range_or_repeat_the_turn() {
    for hz in [30, 60, 120, 144] {
        let (mut s, mut f) = court();
        let axis = dir([2., 3.]);
        f.combat.skills.ground = Some(offset(HOME, axis, 325.));
        let mut k = press();
        k.hero.space_held = true;
        for _ in 0..hz / 2 {
            f.update(&mut s, art(), &k, 0.7, 1. / hz as f32);
            k.hero.jump = false;
        }
        assert!(
            dist(f.position, offset(HOME, axis, REACH)) < 0.01,
            "{hz} Hz"
        );
        assert_eq!(f.action_counts()[JUMP], 1);
        assert!(!f.roster.wind.footwork.turning());
        assert!((f.roster.wind.footwork.haste() - 0.9).abs() < 0.01);
    }
}

#[test]
fn interrupt_and_reset_remove_the_turn_and_tailwind() {
    for ticks in [10, 53] {
        let (mut s, mut f) = court();
        launch(&mut s, &mut f, offset(HOME, [0., 1.], REACH));
        advance(&mut s, &mut f, ticks);
        let at = f.position;
        f.interrupt_launch();
        advance(&mut s, &mut f, 9);
        assert!(dist(f.position, at) < 0.01);
        assert_eq!(f.roster.wind.footwork.haste(), 0.);
        assert!(f.roster.wind.footwork.ready_in() > 0.);
        assert_eq!(f.roster.a.speed, tempo::RUN);
        let mut k = Keys::default();
        k.hero.reset = true;
        f.update(&mut s, art(), &k, 0., STEP);
        assert_eq!(f.action_counts(), [0; 8]);
        assert_eq!(f.roster.wind.footwork.ready_in(), 0.);
        assert_eq!(f.position, HOME);
    }
}

#[test]
fn a_leap_can_replace_a_spin_without_refunding_the_dodge() {
    let (mut s, mut f) = court();
    launch(&mut s, &mut f, add(HOME, [140., 0.]));
    advance(&mut s, &mut f, 12);
    let before = f.roster.a.z;
    let mut k = Keys::default();
    k.hero.dash = true;
    f.update(&mut s, art(), &k, 0., STEP);
    assert!(f.roster.a.z > before);
    assert!(f.roster.wind.jete.ascending());
    assert!(!f.roster.wind.footwork.turning());
    assert!(f.roster.wind.footwork.ready_in() > 5.);
}

#[test]
fn ground_protection_ends_on_landing_even_with_a_buffered_hop() {
    let (mut s, mut f) = court();
    for tick in 0..100 {
        let keys = if tick == 0 || tick == 38 {
            press()
        } else {
            Keys::default()
        };
        f.begin_action(&mut s, art(), &keys);
        let airborne = f.roster.wind.footwork.clears_ground(&f.roster.a);
        f.tick(&mut s, &keys);
        assert_eq!(airborne, tick < TURN - 1, "tick {tick}");
        if tick == TURN {
            assert!(f.roster.a.z > 0.);
        }
    }
    assert_eq!(f.action_counts()[JUMP], 2);
}

#[test]
fn dodge_is_spent_at_takeoff_and_free_hops_do_not_extend_it() {
    for ticks in [719, 720] {
        let (mut s, mut f) = court();
        launch(&mut s, &mut f, add(HOME, [0., REACH]));
        assert!(f.roster.a.immune);
        advance(&mut s, &mut f, 50);
        launch(&mut s, &mut f, HOME);
        assert!(!f.roster.a.immune);
        advance(&mut s, &mut f, ticks - 52);
        launch(&mut s, &mut f, add(HOME, [0., REACH]));
        assert_eq!(f.roster.a.immune, ticks == 720);
        assert_eq!(f.action_counts()[JUMP], 3);
    }
}

#[test]
fn dodge_still_stops_at_thin_cover() {
    let (mut s, mut f) = court();
    f.roster.a.walls = World::new(vec![Collider::new(
        Solid::Box([70., 1.]),
        add(HOME, [0., 93.]),
        0.,
        1.,
        [0., 78.],
        0,
    )]);
    let k = press();
    f.combat.skills.ground = Some(add(HOME, [0., 450.]));
    f.update(&mut s, art(), &k, 0., STEP);
    assert!(f.roster.a.immune);
    advance(&mut s, &mut f, TURN as usize - 1);
    assert!((76. ..84.).contains(&dist(HOME, f.position)));
}
