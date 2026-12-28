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
fn ground_combo_loops_at_the_same_pace_on_hold_and_buffered_clicks() {
    for hz in [30, 60, 120] {
        let interval = 2 * hz / 5; // 0.4 seconds between swing starts
        for hold in [true, false] {
            let (mut scene, mut f) = practice();
            f.position = along(TARGETS[1], [-1., 0.], 58.);
            for frame in 0..6 * interval {
                let mut keys = Keys::default();
                keys.hero.attack_held = hold;
                // Queue each subsequent cut 0.1 seconds before it can start.
                keys.primary = frame == 0
                    || (!hold && frame < 5 * interval && frame % interval == 3 * interval / 4);
                step(&mut f, &mut scene, keys, hz);
                assert_eq!(
                    f.ward.swings.iter().sum::<u32>(),
                    1 + frame / interval,
                    "hz {hz}, hold {hold}, frame {frame}"
                );
            }
            step(&mut f, &mut scene, Keys::default(), hz);
            assert_eq!(f.ward.swings, [2, 2, 2]);
            assert_eq!(f.combat.hits, [0, 6]);
        }
    }
}

#[test]
fn next_slash_radius_tracks_the_combo_window_and_momentum() {
    let (_, mut f) = practice();
    let w = &mut f.ward;
    assert_eq!(w.next_slash_radius(), 112.5);
    w.charge(MOMENTUM_RANGE);
    assert!((w.next_slash_radius() - 150.75).abs() < 0.01);
    w.momentum = 0.;
    for (i, radius) in [(0, 118.5), (1, 124.5)] {
        w.start(Slash(i), HOME, UNIT);
        assert_eq!(w.next_slash_radius(), radius);
        w.start(Recover(i), HOME, UNIT);
        assert_eq!(w.next_slash_radius(), radius);
        w.time = 0.25;
        assert_eq!(w.next_slash_radius(), 112.5);
    }
}

#[test]
fn ground_slashes_trim_forward_and_diagonal_reach_without_hitting_behind() {
    let (mut scene, mut f) = practice();
    let origin = add(HOME, [-300., 220.]);
    for (i, radius) in [112.5, 118.5, 124.5].into_iter().enumerate() {
        for momentum in [0., 1.] {
            let edge = radius * (1. + 0.34 * momentum) + 14.;
            for axis in [[1., 0.], [0.6, 0.8], [0.6, -0.8]] {
                for (gap, expected) in [(edge - 0.1, 1), (edge + 0.1, 0), (-80., 0)] {
                    // The side dummy stops the forward step, isolating the blade radius.
                    f.position = origin;
                    f.ward.targets = vec![add(origin, [0., 25.]), along(origin, axis, gap)];
                    f.ward.momentum = momentum;
                    f.ward.start(Slash(i as u8), origin, [1., 0.]);
                    f.ward.time = 0.16;
                    f.combat.hits = [0; 2];
                    step(&mut f, &mut scene, Keys::default(), 120);
                    assert_eq!(
                        f.combat.hits,
                        [0, expected],
                        "cut {i}, gap {gap}, axis {axis:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn ground_slash_spends_momentum_once_on_nearest_unit_and_cleaves_late_arrivals() {
    let at = |distance| add(HOME, [distance, 0.]);
    let last = MAX_TARGETS - 1;
    for (step, base) in [12., 12., 18.].into_iter().enumerate() {
        let (_, mut f) = practice();
        let w = &mut f.ward;
        w.targets.resize(MAX_TARGETS, at(600.));
        w.hero_targets = 1;
        f.combat.lane_targets = 1 << last;
        w.targets[0] = at(84.);
        w.targets[1] = at(43.); // A nearer structure cannot take the primary hit.
        w.targets[last] = at(64.);
        w.charge(MOMENTUM_RANGE);
        w.start(Slash(step as u8), HOME, [1., 0.]);
        w.slash(&mut f.combat, HOME, step as u8);
        assert_eq!(w.momentum, 0.);
        w.charge(0.25 * MOMENTUM_RANGE);
        // The trailing edge reaches a fourth target only with the original
        // charge. It cannot claim another primary hit or spend new charge.
        w.targets[4] = at(158.);
        w.slash(&mut f.combat, HOME, step as u8);
        assert_eq!(w.momentum, 0.25);
        for (i, contact) in f.combat.fire.contacts.iter().enumerate() {
            let fraction = if i == last {
                1.
            } else if matches!(i, 0 | 1 | 4) {
                0.4
            } else {
                0.
            };
            assert!(
                (contact.damage - base * 2. * fraction).abs() < 0.001,
                "step {step} slot {i}"
            );
        }
    }
}

#[test]
fn slash_skips_cover_and_rear_targets_and_can_still_destroy_a_lone_tower() {
    use susuki::{assets::Solid, collide::Collider};
    let (_, mut f) = practice();
    let w = &mut f.ward;
    w.targets = vec![
        add(HOME, [80., 0.]),
        add(HOME, [-32., 0.]),
        add(HOME, [70., 60.]),
    ];
    w.terrain = World::new(vec![Collider::new(
        Solid::Box([5., 12.]),
        add(HOME, [44., 0.]),
        0.,
        1.,
        [0., 150.],
        1,
    )]);
    w.start(Slash(0), HOME, [1., 0.]);
    w.slash(&mut f.combat, HOME, 0);
    assert_eq!(f.combat.fire.contacts[0].damage, 0.);
    assert_eq!(f.combat.fire.contacts[1].damage, 0.);
    assert_eq!(f.combat.fire.contacts[2].damage, 12.);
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
fn sand_eruption_recharges_in_eight_seconds() {
    let (mut scene, mut f) = practice();
    let mut keys = Keys::default();
    keys.skills[0] = true;
    step(&mut f, &mut scene, keys, 120);
    assert_eq!(f.ward.recharge(3), (8., 8.));
    for _ in 0..(8 * 120 - 30) {
        step(&mut f, &mut scene, Keys::default(), 120);
    }
    step(&mut f, &mut scene, keys, 120);
    assert_eq!(f.ward.casts[2], 1);
    for _ in 0..30 {
        step(&mut f, &mut scene, Keys::default(), 120);
    }
    step(&mut f, &mut scene, keys, 120);
    assert_eq!(f.ward.casts[2], 2);
}

#[test]
fn flurry_in_practice_ignores_swaps_and_does_not_buffer_a_late_dash() {
    let (mut scene, mut f) = practice();
    let mut keys = Keys {
        secondary: true,
        ..Default::default()
    };
    step(&mut f, &mut scene, keys, 120);
    assert_eq!(f.ward.recharge(5), (25., 25.));
    keys.secondary = false;
    keys.hero.choose = Hero::Bekonto as u8 + 1;
    keys.hero.dash = true;
    for _ in 1..195 {
        assert!(f.ward.flurry_active());
        step(&mut f, &mut scene, keys, 120);
    }
    assert_eq!(f.roster.hero(), Hero::Kumbaba);
    assert_eq!(f.combat.hits, [0, 5]);
    assert!(!f.ward.flurry_active());
    step(&mut f, &mut scene, Keys::default(), 120);
    assert_eq!(f.ward.act, Free);
    assert_eq!(f.ward.casts[5], 0);
}

#[test]
fn flurry_cancels_before_the_dash_when_the_only_hero_vanishes() {
    let (mut scene, mut f) = practice();
    f.ward.hero_targets = 1 << 1;
    step(
        &mut f,
        &mut scene,
        Keys {
            secondary: true,
            ..Default::default()
        },
        120,
    );
    assert_eq!(f.ward.act, Flurry);
    f.ward.hidden_targets = 1 << 1;
    for _ in 0..120 {
        step(&mut f, &mut scene, Keys::default(), 120);
    }
    assert_eq!(f.position, HOME);
    assert_eq!(f.ward.act, Free);
    assert_eq!(f.ward.flurry_holds(), 0);
    assert_eq!(f.combat.hits, [0; 2]);
}

fn flurry_at(f: &mut Field, t: f32) {
    f.ward.time = t;
    f.ward.flurry(&mut f.combat, &mut f.position, &f.world, t);
}

#[test]
fn flurry_has_a_hard_cast_range_and_ignores_troops_and_towers_on_every_cut() {
    let range = tempo::court(975.) * 1.30;
    let hero = MAX_TARGETS - 1;
    for inside in [true, false] {
        let (_, mut f) = practice();
        let at = |distance| add(HOME, [distance, 0.]);
        f.ward.targets.resize(MAX_TARGETS, at(600.));
        f.ward.hero_targets = 1 | (1 << hero);
        f.ward.hidden_targets = 1;
        // A hidden hero, tower and minion all lie closer than the visible
        // hero in the final 2v2 slot. All three are inside the cut radius.
        f.ward.targets[0] = at(224.);
        f.ward.targets[1] = at(238.);
        f.ward.targets[8] = at(250.);
        f.ward.targets[hero] = at(range + if inside { -1. } else { 1. });
        f.ward.start(Flurry, HOME, [1., 0.]);
        assert_eq!(f.ward.flurry_holds(), 0);
        flurry_at(&mut f, 0.5);
        let expected = if inside { 1 << hero } else { 0 };
        assert_eq!(f.ward.flurry_holds(), expected);
        if !inside {
            assert_eq!(f.ward.act, Free);
            assert_eq!(f.position, HOME);
        }
        for i in 0..5 {
            if inside {
                flurry_at(&mut f, ghost_at(i) + GHOST_LEAD);
            }
            assert_eq!(f.ward.flurry_holds(), if i < 4 { expected } else { 0 });
        }
        for (i, contact) in f.combat.fire.contacts.iter().enumerate() {
            let hit = i == hero && inside;
            let expected = if hit { 62.1 } else { 0. };
            assert!((contact.damage - expected).abs() < 0.001);
            assert_eq!(f.ward.stunned[i] > 0., hit);
        }
    }
}

#[test]
fn flurry_holds_each_entrant_from_their_first_cut_until_the_final_impact() {
    let (_, mut f) = practice();
    f.ward.targets = vec![add(HOME, [166., 0.]), add(HOME, [-200., 0.])];
    f.ward.start(Flurry, HOME, [1., 0.]);
    flurry_at(&mut f, 0.5);
    assert_eq!(f.ward.flurry_holds(), 1);
    flurry_at(&mut f, ghost_at(0) + GHOST_LEAD);
    f.ward.targets[1] = add(HOME, [198., 0.]);
    assert_eq!(f.ward.flurry_holds(), 1);
    for i in 1..4 {
        flurry_at(&mut f, ghost_at(i) + GHOST_LEAD);
        assert_eq!(f.ward.flurry_holds(), 3);
    }
    flurry_at(&mut f, ghost_at(4));
    assert_eq!(f.ward.flurry_holds(), 3);
    flurry_at(&mut f, ghost_at(4) + GHOST_LEAD);
    assert_eq!(f.ward.flurry_holds(), 0);
    assert_eq!(f.combat.hits, [5, 4]);
}

#[test]
fn missed_flurry_cannot_recapture_a_defender_and_interruption_drops_all_holds() {
    let (_, mut f) = practice();
    f.ward.targets = vec![add(HOME, [162., 0.]), add(HOME, [190., 0.])];
    f.ward.start(Flurry, HOME, [1., 0.]);
    flurry_at(&mut f, 0.5);
    f.ward.miss_flurry(0);
    assert_eq!(f.ward.flurry_holds(), 0);
    flurry_at(&mut f, ghost_at(0) + GHOST_LEAD);
    assert_eq!(f.ward.flurry_holds(), 2);
    f.ward.miss_flurry(1);
    for i in 1..5 {
        flurry_at(&mut f, ghost_at(i) + GHOST_LEAD);
        assert_eq!(f.ward.flurry_holds(), 0);
    }
    assert_eq!(f.combat.hits, [0, 1]);
    assert_eq!(&f.ward.stunned[..2], &[0., 0.]);
    f.ward.finish();
    f.ward.start(Flurry, HOME, [1., 0.]);
    flurry_at(&mut f, 0.5);
    assert_eq!(f.ward.flurry_holds(), 1);
    f.ward.interrupt();
    assert_eq!(f.ward.flurry_holds(), 0);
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
        // Bound each update by the fastest point of the current parabola.
        // Cyclone now covers a taller arc in the same time as before.
        let max_delta = (4. * f.ward.arc + f.ward.air_start) / (60. * f.ward.air_span);
        assert!((f.ward.height - h).abs() <= max_delta + 0.001, "frame {n}");
        h = f.ward.height;
    }
    assert_eq!(f.ward.casts[1], 1);
    assert_eq!(f.ward.casts[6], 1);
    assert_eq!(f.ward.casts[7], 1);
    assert!(f.combat.hits[1] >= 3)
}
#[test]
fn sandwhirl_ignores_bolts_from_windup_until_the_action_finishes() {
    let (mut s, mut f) = practice();
    // No hero in the path. Exercise the maximum duration.
    f.ward.hero_targets = 0;
    for n in 0..116 {
        let mut k = Keys::default();
        k.hero.giant = n == 0;
        if matches!(n, 0 | 44 | 101) {
            f.ward.spawn(Bolt(0, false), f.position, UNIT, 0.3);
        }
        step(&mut f, &mut s, k, 120);
        if n <= 101 {
            assert!(f.ward.whirling());
            assert!(!f.ward.phasing());
        }
        assert_eq!(f.ward.flash, 0.);
    }
    assert!(!f.ward.whirling());
    f.ward.spawn(Bolt(0, false), f.position, UNIT, 0.3);
    step(&mut f, &mut s, Keys::default(), 120);
    assert!(f.ward.flash > 0.);
}

#[test]
fn opposing_sandwhirls_stop_at_first_contact_without_pushing_each_other() {
    use crate::roster::duel::{Command, Duel, Phase, LIMIT};
    let (mut d, mut boards) = Duel::new(art(), [Hero::Kumbaba; 2]).unwrap();
    let starts = [add(HOME, [-200., 0.]), add(HOME, [200., 0.])];
    d.stage(starts);
    d.phase = Phase::Live(LIMIT);
    for frame in 0..60 {
        let mut keys = Keys::default();
        keys.hero.giant = frame == 0;
        let c = Command::from_keys(&keys, 0., None, None, true);
        d.step(&mut boards, art(), [c; 2]);
    }
    for (i, player) in d.players.iter().enumerate() {
        // Both offensive sweeps made contact. Neither hero was displaced.
        assert_eq!(player.combat.hits[0], 1);
        assert!(!player.roster.tumbling() && !player.ward.whirling());
        let direction = unit(sub(starts[1 - i], starts[i]));
        let advance = dot(sub(player.position, starts[i]), direction);
        assert!((170.0..183.0).contains(&advance), "{advance}");
    }
}

#[test]
fn air_blades_land_faster_with_twenty_percent_more_area_per_sword() {
    let (mut scene, mut f) = practice();
    let start = add(HOME, [-300., 220.]);
    let center = add(start, [540., 0.]);
    let radius = 15. + tempo::court(130.) * 1.20_f32.sqrt();
    f.ward.targets = vec![
        add(center, [0., radius - 0.1]),
        add(center, [0., radius + 0.1]),
    ];
    f.combat.target = None;
    f.combat.skills.ground = Some(center);
    f.ward.height = 40.;
    f.ward.rain(&f.combat, start, [1., 0.]);
    // The first blade leaves after 200 ms, 12 units forward and 38 above the caster.
    let arrival = 0.2 + (540_f32 - 12.).hypot(40. + 38.) / (tempo::court(4200.) * 1.25);
    for _ in 1..(arrival / STEP).ceil() as usize {
        step(&mut f, &mut scene, Keys::default(), 120);
    }
    assert_eq!(f.combat.hits, [0, 0]);
    step(&mut f, &mut scene, Keys::default(), 120);
    assert_eq!(f.combat.hits, [1, 0]);
}

#[test]
fn air_blades_reach_three_times_the_old_limit_and_keep_the_original_spread() {
    let start = add(HOME, [-745., 310.]);
    let axis = [1., 0.];
    let edge = along(start, axis, tempo::court(2100.) * 3.);
    let beyond = along(edge, axis, 100.);
    // Both the locked target and the manual ground point lie outside
    // the new range. The six swords should land on the near dummy.
    for (lock, ground) in [(Some(1), None), (None, Some(beyond)), (None, None)] {
        let (mut s, mut f) = practice();
        f.position = start;
        f.ward.targets = vec![edge, beyond];
        f.combat.target = lock;
        f.combat.skills.ground = ground;
        f.combat.aim = Some(axis);
        for n in 0..300 {
            let mut k = Keys::default();
            k.hero.jump = n == 0;
            k.primary = n == 20;
            step(&mut f, &mut s, k, 120);
        }
        assert_eq!(f.ward.casts[7], 1);
        assert_eq!(f.combat.hits, [6, 0]);
    }
}
#[test]
fn sandwhirl_ignores_troops_but_stops_at_the_first_hero_or_wall() {
    use susuki::{assets::Solid, collide::Collider};
    for wall in [false, true] {
        let (mut s, mut f) = practice();
        let origin = along(TARGETS[0], [-1., 0.], 170.);
        f.position = origin;
        f.combat.aim = Some([1., 0.]);
        f.ward.hero_targets = 0b10;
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
            assert!((TARGETS[1][0] - f.position[0] - WHIRL_RADIUS).abs() < 0.1);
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
    let order = [
        (Hero::Scorch, "scorch-idle"),
        (Hero::Abaraku, "shadow-idle"),
        (Hero::Colossus, "ice-idle"),
        (Hero::Bekonto, "hunt-idle"),
        (Hero::StarBoy, "star-idle"),
        (Hero::Elder, "elder-idle"),
        (Hero::Saya, "saya-idle"),
        (Hero::Varek, "varek-idle"),
        (Hero::Ghoul, "gh-idle"),
        #[cfg(not(target_arch = "wasm32"))]
        (Hero::Boran, "boran-idle"),
        (Hero::Kumbaba, "kum-idle"),
    ];
    assert_eq!(order.len(), crate::roster::arena_heroes().len());
    for (expected, idle) in order {
        let mut k = Keys::default();
        k.hero.change = true;
        step(&mut f, &mut s, k, 60);
        let hero = &s.objects[f.hero];
        assert_eq!(s.objects.len(), count);
        assert_eq!(hero.opacity, 1.);
        assert_eq!(f.roster.hero(), expected);
        assert_eq!(hero.def, art().def(idle).unwrap());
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
        let mut peak = 0_f32;
        for n in 0..(18 + ticks) {
            let mut k = Keys::default();
            k.hero.jump = n == 0 || n == 18;
            if n == 18 {
                k.mv = movement;
            }
            step(&mut f, &mut s, k, 120);
            if n == 17 {
                assert!((30.0..32.0).contains(&f.ward.height));
            }
            peak = peak.max(f.ward.height);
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
        assert!((112.0..115.0).contains(&peak));
        let distance = 1.5 * tempo::body(1180. * CYCLONE_DURATION * 0.48 / 1_f32.hypot(0.48));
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
        if (1.25..1.41).contains(&t) {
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

#[test]
fn sandwhirl_contacts_nearer_hero_even_if_both_enter_in_the_same_tick() {
    let (mut s, mut f) = practice();
    let start = add(HOME, [-300., 200.]);
    f.position = start;
    f.ward.targets = vec![along(start, UNIT, 171.), along(start, UNIT, 170.)];
    f.combat.aim = Some(UNIT);
    for n in 0..122 {
        let mut k = Keys::default();
        k.hero.giant = n == 0;
        step(&mut f, &mut s, k, 120);
    }
    assert_eq!(f.combat.hits, [0, 1]);
    assert!((len(sub(f.position, start)) - 170. + WHIRL_RADIUS).abs() < 0.1);
}

#[test]
fn sandwhirl_widens_the_hitbox_by_twenty_percent_for_heroes_and_troops() {
    let start = add(HOME, [-300., 200.]);
    let radius = tempo::court(204.) * 1.4_f32.sqrt() * 1.20;
    for heroes in [false, true] {
        let (mut s, mut f) = practice();
        f.position = start;
        f.combat.target = None;
        f.combat.aim = Some([1., 0.]);
        f.ward.hero_targets = if heroes { 0b11 } else { 0 };
        // The first target lies just outside the path. Only the second is hit.
        f.ward.targets = vec![
            add(start, [110., radius + 0.5]),
            add(start, [170., radius - 0.5]),
        ];
        for n in 0..122 {
            let mut k = Keys::default();
            k.hero.giant = n == 0;
            step(&mut f, &mut s, k, 120);
        }
        assert_eq!(f.combat.hits, [0, 1]);
        if heroes {
            assert!((len(sub(f.position, f.ward.targets[1])) - radius).abs() < 0.1);
        } else {
            assert!((len(sub(f.position, start)) - WHIRL_RANGE).abs() < 0.1);
        }
    }
}

#[test]
fn mirage_bends_toward_a_visible_forward_hero_and_ignores_troops() {
    let origin = add(HOME, [-300., 200.]);
    for (offset, hidden, expected) in [(86., false, 1), (86., true, 0), (316., false, 0)] {
        let (mut s, mut f) = practice();
        f.ward.targets = vec![add(origin, [96., 0.]), add(origin, [332., offset])];
        f.ward.hero_targets = 2;
        f.ward.hidden_targets = if hidden { 2 } else { 0 };
        f.ward.spawn(Double, origin, [1., 0.], MIRAGE_LIFE / E_RATE);
        for n in 0..222 {
            step(&mut f, &mut s, Keys::default(), 120);
            if n == 11 {
                let p = f.ward.decoy().unwrap();
                assert!(
                    (p[1] - origin[1]).abs() < 7.,
                    "must curve instead of snapping"
                );
            }
        }
        assert_eq!(f.combat.hits, [0, expected], "{offset} hidden={hidden}");
    }
}

#[test]
fn eruption_widens_the_current_ground_radius_by_twenty_percent_and_hits_once_per_foe() {
    let (mut s, mut f) = practice();
    let origin = add(HOME, [-300., 220.]);
    let first = along(origin, [1., 0.], tempo::court(135.));
    let previous_radius = tempo::court(103.) * 1.30 * 1.25;
    let radius = 15. + previous_radius * 1.20;
    f.ward.targets = vec![
        add(first, [0., radius - 0.1]),
        add(first, [0., radius + 0.1]),
    ];
    f.ward.spawn(Ridge, origin, [1., 0.], 1.47);
    for _ in 0..180 {
        step(&mut f, &mut s, Keys::default(), 120);
    }
    assert_eq!(f.combat.hits, [1, 0]);
}

#[test]
fn mirage_hides_the_rush_trail_without_refreshing_stealth() {
    let (mut scene, mut f) = practice();
    for frame in 0..75 {
        let mut keys = Keys::default();
        keys.skills[1] = frame == 0;
        step(&mut f, &mut scene, keys, 60);
    }
    assert!(f.ward.concealed());
    let remaining = f.ward.vanish;
    let before = f.position;
    for frame in 0..15 {
        let mut keys = Keys::default();
        keys.hero.dash = frame == 0;
        step(&mut f, &mut scene, keys, 60);
        assert!(f.ward.rushing() && f.ward.concealed());
        let trail = f.ward.tracks["rush"].def;
        let ring = art().def("kum-ring").unwrap();
        assert!(!f
            .combat
            .fire
            .pieces
            .iter()
            .any(|o| o.def == trail || (o.def == ring && len(sub(o.pos, before)) < 1.)));
    }
    assert!(len(sub(before, f.position)) > 1.);
    assert!((f.ward.vanish - (remaining - 0.25)).abs() < 0.0001);
    step(
        &mut f,
        &mut scene,
        Keys {
            primary: true,
            ..Default::default()
        },
        60,
    );
    assert_eq!(f.ward.act, Slash(0));
    assert!(!f.ward.concealed());
}
