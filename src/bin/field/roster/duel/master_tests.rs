//! Master Ghoul in the real match loop. These commands are identical to the
//! ones used by remote players, including the third enemy's fixed slot.
use super::*;
use crate::tests::art;
use kit_tests::{at, game, play};

#[test]
fn master_ghoul_match_paints_the_authored_effects_without_changing_simulation() {
    for (slot, frames, action, effect) in [
        (L, 19, 1, "fx-laser"),
        (B, 25, 3, "be-emerge"),
        (C, 22, 4, "fx-seal"),
        (Q, 8, 11, "gh-jump"),
        (E, 27, 12, "imp-run"),
        (R, 36, 9, "gh-echo"),
    ] {
        let (mut d, mut b) = game([Ghoul, Scorch], false, [O, [88., 0.]]);
        let target = d.players[1].position;
        play(&mut d, &mut b, 0, at(slot, target), frames);
        let signature = d.signature();
        let size = b.boards[0].objects.len();
        let visible = |sc: &Scene, id: &str| {
            let def = art().def(id).unwrap();
            sc.objects
                .iter()
                .filter(|o| o.def == def && o.opacity > 0.)
                .count()
        };
        let lights = d.players[0].roster.ghoul_lighting();
        assert_eq!(lights[1][0], action as f32);
        for _ in 0..2 {
            d.players[0].paint(&mut b.boards[0], art());
            let sc = &b.boards[0];
            assert_eq!(sc.objects.len(), size);
            assert!(visible(sc, "gh-flame") >= 6);
            assert!(visible(sc, effect) > 0, "missing {effect}");
            if slot == E {
                assert_eq!(visible(sc, "imp-run"), 14);
                assert_eq!(visible(sc, "gh-swarm"), 0);
            }
            assert_eq!(signature, d.signature());
        }
        if slot == R {
            // At 1s the cast pose is gone, but the second wave is visible.
            play(&mut d, &mut b, 0, Command::default(), 60 - frames);
            assert_ne!(d.players[0].roster.ghoul_lighting()[1][0], 9.);
            d.players[0].paint(&mut b.boards[0], art());
            assert!(visible(&b.boards[0], "gh-echo") > 0);
        }
        play(&mut d, &mut b, 0, Command::default(), 315);
        d.players[0].paint(&mut b.boards[0], art());
        assert_eq!(visible(&b.boards[0], effect), 0, "stale {effect}");
    }
}

fn battle() -> (Contest<6>, Stages<6>) {
    game(
        [Ghoul, Elder, Scorch, Saya, Varek, StarBoy],
        true,
        [O, [88., -46.], [56., 4.], [88., 46.], [-60., 0.], [98., 0.]],
    )
}

#[test]
fn master_ghoul_rake_and_hunt_hit_all_three_opponents_but_never_allies() {
    let (mut d, mut b) = battle();
    let target = d.players[5].position;
    play(&mut d, &mut b, 0, at(B, target), 47);
    play(&mut d, &mut b, 0, at(B, target), 1);
    play(&mut d, &mut b, 0, at(L, target), 11);
    for f in &d.players {
        assert_eq!(f.roster.a.hp, f.roster.hero().hp());
    }
    play(&mut d, &mut b, 0, Command::default(), 2);
    for (i, p) in d.players.iter().enumerate() {
        let damage = match i {
            1 | 3 => 17.,
            5 => 17. * 1.15,
            _ => 0.,
        };
        assert_eq!(p.roster.a.hp, p.roster.hero().hp() - damage, "seat {i}");
    }
    // Send Frostbone away to isolate the claw bonus from its own shots.
    let away = add(d.players[0].position, [-350., 0.]);
    play(&mut d, &mut b, 0, at(B, away), 23);
    play(&mut d, &mut b, 0, at(L, target), 20);
    assert!((d.players[5].roster.a.hp - (StarBoy.hp() - 34. * 1.15)).abs() < 0.001);
}

#[test]
fn master_ghoul_buffered_grasp_and_pounce_keep_their_pressed_point() {
    for spell in [C, Q] {
        let (mut d, mut b) = game([Ghoul, Scorch], false, [O, [240., 0.]]);
        let target = d.players[1].position;
        let other = add(target, [0., -180.]);
        play(&mut d, &mut b, 0, at(L, target), 32);
        play(&mut d, &mut b, 0, at(spell, target), 1);
        let away = Command::free_point(&Keys::default(), other);
        play(&mut d, &mut b, 0, away, 45);
        assert_eq!(d.players[0].roster.a.uses[spell], 1);
        if spell == Q {
            assert_eq!(d.control(1).slow, 0.70);
        } else {
            assert!(d.control(1).net > 0.);
            assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 15.);
        }
    }
}

#[test]
fn black_grasp_warns_the_enemy_immediately_and_allows_a_late_dodge() {
    for siege in [false, true] {
        let (mut d, mut b) = game([Ghoul, Scorch], siege, [O, [315., 0.]]);
        let center = add(d.players[0].position, [210., 0.]);
        let mut scene = meadow::arena().scene;
        let enemy = camera::View {
            viewer: Some(1),
            ..Default::default()
        };
        play(&mut d, &mut b, 0, at(C, center), 1);
        for frame in [1, 15] {
            if frame > 1 {
                play(&mut d, &mut b, 0, Command::default(), frame - 1);
            }
            enemy.paint(&mut d, &mut b, art(), &mut scene);
            let fx = &d.players[0].roster.a.fx;
            let visible = |id: &str, scale: f32| {
                scene.objects.iter().any(|o| {
                    o.def == fx.def_for(id)
                        && dist(o.pos, center) < 0.01
                        && (o.scale - scale).abs() < 0.001
                        && o.opacity > 0.8
                })
            };
            assert!(visible("rim", 110. / 104.));
            let inner = 93. * (1. - frame as f32 / 21.);
            assert!(if inner > 84. {
                visible("rim", inner / 104.)
            } else {
                visible("ring", inner / 50.)
            });
        }
        assert!(dist(d.players[1].position, center) < 110.);
        let dodge = Command {
            mv: [127, 0],
            ..Default::default()
        };
        play(&mut d, &mut b, 1, dodge, 6);
        assert!(dist(d.players[1].position, center) > 110.);
        assert_eq!(d.players[1].roster.a.hp, Scorch.hp());
        assert_eq!(d.control(1).net, 0.);
    }
}

#[test]
fn black_grasp_yields_its_gesture_but_keeps_its_ground_warning() {
    let (mut d, mut b) = game([Ghoul, Scorch], false, [O, [30., -210.]]);
    let target = d.players[1].position;
    let start = d.players[0].position;
    play(&mut d, &mut b, 0, at(C, target), 5);
    let r = &d.players[0].roster;
    assert_eq!(r.a.current().id, "gh-point");
    assert!(dot(polar(r.a.yaw), towards(start, target)) > 0.99);
    for order in [
        Command {
            mv: [127, 0],
            ..Default::default()
        },
        at(B, target),
        at(L, target),
    ] {
        let mut branch = d.clone();
        play(&mut branch, &mut b, 0, order, 16);
        let r = &branch.players[0].roster;
        let lights = r.ghoul_lighting();
        assert_ne!(r.a.current().id, "gh-point");
        assert_eq!([lights[2][0], lights[2][1]], target);
        assert!((lights[2][2] - 1.).abs() < 0.001);
        assert_eq!(lights[2][3], 110.);
        if order.keys().skills[2] {
            assert_eq!(r.a.current().id, "gh-call");
            let site = [lights[5][0], lights[5][1]];
            assert!((dist(start, site) - 82.).abs() < 0.01);
        } else if order.keys().primary {
            assert_eq!(r.a.uses[L], 1);
        } else {
            assert!(dist(r.a.p, start) > 10.);
        }
        assert_eq!(branch.players[1].roster.a.hp, Scorch.hp() - 15.);
        assert_eq!(branch.control(1).net, 1.);
    }
}

#[test]
fn black_grasp_is_a_single_delayed_team_filtered_root_not_a_stun() {
    let (mut d, mut b) = game(
        [Ghoul, Elder, Scorch, Saya, Varek, StarBoy],
        true,
        [
            O,
            [215., 0.],
            [195., -54.],
            [210., 108.],
            [-140., 0.],
            [210., -113.],
        ],
    );
    let center = add(d.players[0].position, [210., 0.]);
    play(&mut d, &mut b, 0, at(C, center), 20);
    for f in &d.players {
        assert_eq!(f.roster.a.hp, f.roster.hero().hp());
    }
    assert_eq!(d.control(1).net, 0.);
    let mut replay = d.clone();
    play(&mut d, &mut b, 0, Command::default(), 1);
    for (i, p) in d.players.iter().enumerate() {
        let caught = matches!(i, 1 | 3);
        assert_eq!(
            p.roster.a.hp,
            p.roster.hero().hp() - if caught { 15. } else { 0. },
            "seat {i}"
        );
        assert_eq!(d.control(i).net, if caught { 1. } else { 0. });
        assert_eq!(d.control(i).stun, 0.);
    }
    let start = d.players[1].position;
    let mut cast = at(L, d.players[0].position);
    cast.mv = [127, 0];
    play(&mut d, &mut b, 1, cast, 30);
    assert_eq!(d.players[1].position, start);
    assert_eq!(d.players[1].roster.a.uses[L], 1);
    play(&mut d, &mut b, 0, Command::default(), 31);
    assert_eq!(d.control(1).net, 0.);
    assert_eq!(d.players[1].roster.a.hp, Elder.hp() - 15.);
    play(&mut replay, &mut b, 0, Command::default(), 1);
    play(&mut replay, &mut b, 1, cast, 30);
    play(&mut replay, &mut b, 0, Command::default(), 31);
    assert_eq!(d.signature(), replay.signature());
}

#[test]
fn black_grasp_samples_position_and_height_only_at_eruption() {
    for (range, motion, jumping, hit) in [
        (293., 127, false, false),
        (325., -127, false, true),
        (220., 0, true, false),
        (220., 0, false, true),
    ] {
        let (mut d, mut b) = game([Ghoul, Scorch], false, [O, [range, 0.]]);
        let center = add(d.players[0].position, [210., 0.]);
        let mut dodge = if jumping {
            at(JUMP, center)
        } else {
            Command::default()
        };
        dodge.mv = [motion, 0];
        d.step(&mut b, art(), [at(C, center), dodge]);
        play(&mut d, &mut b, 1, dodge.hold(), 20);
        assert_eq!(
            d.control(1).net > 0.,
            hit,
            "range {range}, jumping {jumping}"
        );
        let mut back = Command::default();
        back.mv = [-motion, 0];
        play(&mut d, &mut b, 1, back, 60);
        assert_eq!(
            d.players[1].roster.a.hp,
            Scorch.hp() - if hit { 15. } else { 0. }
        );
    }
}

#[test]
fn black_grasp_respects_immunity_and_a_fully_absorbing_shield() {
    for siege in [false, true] {
        let (mut d, mut b) = game([Ghoul, Ghoul], siege, [O, [235., 0.]]);
        let target = d.players[1].position;
        d.step(&mut b, art(), [at(C, target), at(SHIFT, target)]);
        play(&mut d, &mut b, 0, Command::default(), 20);
        assert!(d.players[1].roster.a.immune);
        assert_eq!(d.players[1].roster.a.hp, Ghoul.hp());
        assert_eq!(d.control(1).net, 0.);

        let (mut d, mut b) = game([Ghoul, Colossus], siege, [O, [235., 0.]]);
        let target = d.players[1].position;
        play(&mut d, &mut b, 1, at(E, target), 1);
        let mut partial = d.clone();
        let shield = d.players[1].roster.a.shield;
        partial.players[1].roster.a.absorb(shield - 10.);
        play(&mut d, &mut b, 0, at(C, target), 21);
        assert_eq!(d.players[1].roster.a.shield, shield - 15.);
        assert_eq!(d.players[1].roster.a.hp, Colossus.hp());
        assert_eq!(d.control(1).net, 0.);
        play(&mut partial, &mut b, 0, at(C, target), 21);
        assert_eq!(partial.players[1].roster.a.shield, 0.);
        assert_eq!(partial.players[1].roster.a.hp, Colossus.hp() - 5.);
        assert_eq!(partial.control(1).net, 1.);
    }
}

#[test]
fn black_grasp_and_frostbone_are_independent_first_level_choices() {
    for learned in [C, B] {
        let (mut d, mut b) = game([Ghoul, Scorch], true, [O, [235., 0.]]);
        let progress = &mut d.siege.as_mut().unwrap().progress[0];
        *progress = progression::Progress::default();
        assert_eq!(progress.level(), 1);
        assert!(progress.learn_for(Ghoul, learned));
        let target = d.players[1].position;
        play(&mut d, &mut b, 0, at(B, target), 48);
        play(&mut d, &mut b, 0, at(C, target), 21);
        assert_eq!(d.players[0].roster.master.pet.is_some(), learned == B);
        assert_eq!(d.control(1).net > 0., learned == C);
        assert_eq!(
            d.players[1].roster.a.hp,
            Scorch.hp() - if learned == C { 15. } else { 0. }
        );
        if learned == B {
            play(&mut d, &mut b, 0, at(B, target), 1);
            assert!(!d.players[0].roster.master.hunt_ready());
            assert_eq!(d.players[0].roster.a.uses[C], 0);
        }
    }
}

#[test]
fn black_grasp_scales_once_and_rejects_an_out_of_range_cast() {
    let (mut d, mut b) = game([Ghoul, Scorch], true, [O, [240., 0.]]);
    let target = d.players[1].position;
    let far = add(d.players[0].position, [451., 0.]);
    d.siege.as_mut().unwrap().progress[0] = progression::Progress::complete();
    play(&mut d, &mut b, 0, at(C, far), 1);
    assert!(d.players[0].roster.a.ready(C));
    play(&mut d, &mut b, 0, at(C, target), 21);
    assert!((d.players[1].roster.a.hp - (Scorch.hp() - 15. * 1.30)).abs() < 0.001);
    assert!((d.players[0].roster.a.cd[C] - 7.65).abs() < 0.01);
}

#[test]
fn right_click_retargets_without_moving_or_refreshing_the_hunt_bonus() {
    let (mut d, mut b) = game(
        [Ghoul, Elder, Scorch, Saya],
        true,
        [O, [245., -145.], [-245., 140.], [240., 150.]],
    );
    let first = d.players[1].position;
    let second = d.players[3].position;
    play(&mut d, &mut b, 0, at(B, first), 65);
    let id = d.players[0].roster.summon_id();
    assert!(d.players[0].roster.master.hunt_ready());
    play(&mut d, &mut b, 0, at(B, first), 1);
    let owner = &d.players[0].roster;
    assert_eq!(owner.master.info(&owner.a), "FROSTBONE  200");
    let bar = owner.master.hunt_meter();
    assert_eq!(bar.title, "HUNT");
    assert!(bar.value > 0.99);
    play(&mut d, &mut b, 0, at(B, second), 63);
    assert_eq!(d.players[0].roster.summon_id(), id);
    assert_eq!(d.players[1].roster.a.hp, Elder.hp());
    assert_eq!(d.players[3].roster.a.hp, Saya.hp() - 12.);
    play(&mut d, &mut b, 0, at(C, first), 21);
    assert!((d.players[1].roster.a.hp - (Elder.hp() - 15. * 1.15)).abs() < 0.001);
    assert!(!d.players[0].roster.master.hunt_ready());
    assert!(d.players[0].roster.a.ready(B));
    let guard = add(d.players[0].position, [-260., -45.]);
    play(&mut d, &mut b, 0, at(B, guard), 100);
    let pet = |d: &Contest<4>| d.players[0].roster.summon(elder::SAPLING).unwrap().0;
    assert!(dist(pet(&d), guard) < 5.);
    // Sample the original mark at five seconds, including the 21-frame C.
    let remaining = 5 * 60 - (1 + 63 + 21 + 100);
    play(&mut d, &mut b, 0, Command::default(), remaining);
    assert_eq!(d.players[0].roster.master.hunt_meter().title, "HUNT");
    play(&mut d, &mut b, 0, Command::default(), 1);
    assert_eq!(
        d.players[0].roster.master.hunt_meter().title,
        "HUNT RECHARGE"
    );
    play(&mut d, &mut b, 0, Command::default(), 178);
    assert!(!d.players[0].roster.master.hunt_ready());
    play(&mut d, &mut b, 0, Command::default(), 2);
    assert!(d.players[0].roster.master.hunt_ready());
    assert!(d.players[0].roster.master.hunt_meter().title.is_empty());
    play(&mut d, &mut b, 0, at(B, second), 1);
    assert!(!d.players[0].roster.master.hunt_ready());
    assert_eq!(d.players[0].roster.summon_id(), id);
    assert!(d.players[0].roster.a.cd[C] > 0.);
}

#[test]
fn frostbone_assists_the_aimed_cleave_victim_unless_ordered_elsewhere() {
    // Both enemies take the same cleave. Elder is much closer to the pet.
    let (mut base, mut b) = game(
        [Ghoul, Elder, Scorch, Saya],
        true,
        [O, [99., 45.], [-280., 0.], [102., -48.]],
    );
    let owner = base.players[0].position;
    let near = base.players[1].position;
    let aimed = base.players[3].position;
    play(&mut base, &mut b, 0, at(B, add(owner, [200., 0.])), 47);
    for (manual, reset) in [(false, false), (true, false), (true, true)] {
        let mut d = base.clone();
        if manual {
            play(&mut d, &mut b, 0, at(B, near), 1);
        }
        play(&mut d, &mut b, 0, at(L, aimed), 17);
        let hp = [d.players[1].roster.a.hp, d.players[3].roster.a.hp];
        assert!(hp[0] < Elder.hp() && hp[1] < Saya.hp());
        if reset {
            play(&mut d, &mut b, 0, at(B, owner), 1);
        }
        // Hovering Elder after the strike must not change the order.
        let mut replay = d.clone();
        for run in [&mut d, &mut replay] {
            play(
                run,
                &mut b,
                0,
                Command::free_point(&Keys::default(), near),
                55,
            );
        }
        assert_eq!(d.signature(), replay.signature());
        let separate = manual && !reset;
        let expected = if separate { 12. * 1.15 } else { 0. };
        assert!((hp[0] - d.players[1].roster.a.hp - expected).abs() < 0.001);
        assert_eq!(
            hp[1] - d.players[3].roster.a.hp,
            if separate { 0. } else { 12. }
        );
        assert_eq!(d.players[0].roster.master.hunt_ready(), !manual);
    }
}

#[test]
fn frostbone_switches_on_a_landed_grasp_but_not_an_evaded_one() {
    let (mut base, mut b) = game(
        [Ghoul, Scorch, Elder, Ghoul],
        true,
        [O, [153., 99.], [-200., 0.], [224., -108.]],
    );
    let owner = base.players[0].position;
    let far = base.players[3].position;
    play(&mut base, &mut b, 0, at(B, add(owner, [200., 0.])), 48);
    for evade in [false, true] {
        let mut d = base.clone();
        let mut input = [Command::default(); 4];
        input[0] = at(C, far);
        if evade {
            input[3] = at(SHIFT, far);
        }
        d.step(&mut b, art(), input);
        play(&mut d, &mut b, 0, Command::default(), 84);
        assert_eq!(
            d.players[1].roster.a.hp,
            Scorch.hp() - if evade { 12. } else { 0. }
        );
        assert_eq!(
            d.players[3].roster.a.hp,
            Ghoul.hp() - if evade { 0. } else { 27. }
        );
    }
}

#[test]
fn frostbone_respects_an_independent_order_during_a_marked_leap() {
    let (mut d, mut b) = game(
        [Ghoul, Elder, Scorch, Saya],
        true,
        [O, [295., -62.], [-200., 0.], [-240., 142.]],
    );
    let first = d.players[1].position;
    let second = d.players[3].position;
    play(&mut d, &mut b, 0, at(B, first), 52);
    play(&mut d, &mut b, 0, at(B, first), 1);
    play(&mut d, &mut b, 0, at(B, second), 1);
    play(&mut d, &mut b, 0, at(Q, first), 16);
    let p = d.players[0].roster.summon(elder::SAPLING).unwrap().0;
    assert!(dist(p, first) > 200.);
    play(&mut d, &mut b, 0, Command::default(), 56);
    assert_eq!(d.players[3].roster.a.hp, Saya.hp() - 12.);
    assert_eq!(d.players[1].roster.a.hp, Elder.hp() - 17. * 1.15);
}

#[test]
fn frostbone_bar_tracks_health_team_and_removal() {
    let (mut d, mut b) = game([Ghoul, Scorch], false, [O, [235., 0.]]);
    let target = d.players[1].position;
    let mut ui = Ui::default();
    let size = [800., 450.];
    ui.clear(size);
    d.players[0].summon_bars(&mut ui, true);
    assert!(ui.quads.is_empty());
    play(&mut d, &mut b, 0, at(B, target), 65);
    let owner = &mut d.players[0];
    let (p, _, _) = owner.roster.summon(elder::SAPLING).unwrap();
    ui.view.center = p;
    ui.view.rise = 0.6;
    owner.summon_bars(&mut ui, true);
    let full = ui.quads.last().unwrap();
    assert_eq!(full.colour, [129, 224, 129, 255]);
    assert_eq!(full.rect[0] + full.rect[2] * 0.5, 400.);
    assert!(full.rect[1] < 225.);
    assert_eq!(full.rect[2], 36.);
    owner.roster.hurt_summon(elder::SAPLING, 100.);
    ui.clear(size);
    ui.view.center = p;
    owner.summon_bars(&mut ui, false);
    let half = ui.quads.last().unwrap();
    assert_eq!(half.colour, [251, 98, 106, 255]);
    assert_eq!(half.rect[2], 18.);
    let hp = owner.roster.a.hp;
    owner.roster.a.hp = 0.;
    ui.clear(size);
    owner.summon_bars(&mut ui, true);
    assert!(ui.quads.is_empty());
    owner.roster.a.hp = hp;
    owner.roster.hurt_summon(elder::SAPLING, 100.);
    ui.clear(size);
    owner.summon_bars(&mut ui, true);
    assert!(ui.quads.is_empty());
}

#[test]
fn frostbone_breaks_attack_or_guard_beyond_500_and_returns_before_fighting() {
    for guard in [false, true] {
        let (mut d, mut b) = game([Ghoul, Scorch], true, [O, [250., 0.]]);
        let target = d.players[1].position;
        play(&mut d, &mut b, 0, at(B, target), 65);
        let pet = |d: &Contest<2>| d.players[0].roster.summon(elder::SAPLING).unwrap().0;
        let p = pet(&d);
        let id = d.players[0].roster.summon_id();
        let rival = add(p, [240., 0.]);
        d.stage([add(p, [-500., 0.]), rival]);
        play(&mut d, &mut b, 0, at(B, if guard { p } else { rival }), 2);
        assert!(dist(pet(&d), p) < 0.01);
        let owner = add(p, [-501., 0.]);
        d.stage([owner, rival]);
        play(&mut d, &mut b, 0, Command::default(), 5);
        assert!(dist(pet(&d), owner) < 480.);
        let mut replay = d.clone();
        play(&mut d, &mut b, 0, Command::default(), 70);
        play(&mut replay, &mut b, 0, Command::default(), 70);
        assert_eq!(d.signature(), replay.signature());
        assert!(dist(pet(&d), owner) <= 150.);
        assert_eq!(d.players[1].roster.a.hp, Scorch.hp());
        assert_eq!(d.players[0].roster.summon_id(), id);
        // A new nearby enemy is fair game after regrouping.
        d.stage([owner, add(owner, [180., 0.])]);
        play(&mut d, &mut b, 0, Command::default(), 86);
        assert!(d.players[1].roster.a.hp < Scorch.hp());
    }
}

#[test]
fn frostbone_can_rejoin_across_the_river_via_a_bridge() {
    let (mut d, mut b) = game([Ghoul, Scorch], true, [O, [1500., 0.]]);
    let start = siege::at(430., -445.);
    let enemy = siege::at(1700., -990.);
    let owner = siege::at(430., 445.);
    d.stage([start, enemy]);
    play(&mut d, &mut b, 0, at(B, add(start, [200., 0.])), 62);
    d.stage([owner, enemy]);
    let mut crossed = false;
    for _ in 0..360 {
        play(&mut d, &mut b, 0, Command::default(), 1);
        let p = d.players[0].roster.summon(elder::SAPLING).unwrap().0;
        assert!(siege::shore_distance(p) >= crate::ghoul_kit::PET_RADIUS - 0.1);
        if (p[1] - HOME[1]).abs() < 5. {
            assert!((p[0] - HOME[0]).abs() < siege::BRIDGE + 30.);
            crossed = true;
        }
        if dist(p, owner) <= 150. {
            assert!(crossed);
            return;
        }
    }
    panic!("Frostbone did not return across the river");
}

#[test]
fn frostbone_guards_the_near_side_of_a_wall_and_can_return_to_follow() {
    let (mut d, mut b) = game([Ghoul, Scorch], false, [[-205., 0.], [450., 0.]]);
    let owner = d.players[0].position;
    let a = &mut d.players[0].roster.a;
    let mut walls = a.walls.colliders.clone();
    walls.push(Collider::new(Solid::Round(45.), HOME, 0., 1., HEIGHT, 42));
    a.walls = World::new(walls);
    play(&mut d, &mut b, 0, at(B, HOME), 62);
    let pet = |d: &Contest<2>| d.players[0].roster.summon(elder::SAPLING).unwrap().0;
    let p = pet(&d);
    let goal = offset(p, towards(p, HOME), dist(p, HOME) + 115.);
    play(&mut d, &mut b, 0, at(B, goal), 95);
    let stopped = pet(&d);
    assert!(dist(stopped, HOME) >= 45.);
    assert!(dist(stopped, HOME) < 90.);
    assert!(stopped[0] < HOME[0]);
    play(&mut d, &mut b, 0, Command::default(), 25);
    assert_eq!(pet(&d), stopped);
    play(&mut d, &mut b, 0, at(B, owner), 70);
    assert!(dist(pet(&d), owner) < 100.);
    assert!(d.players[0].roster.master.hunt_ready());
}

#[test]
fn master_ghoul_wail_controls_the_enemy_team_and_releases_after_four_pulses() {
    let (mut d, mut b) = battle();
    let target = d.players[5].position;
    play(&mut d, &mut b, 0, at(R, target), 20);
    assert_eq!(d.control(5).stun, 0.);
    play(&mut d, &mut b, 0, Command::default(), 1);
    for i in 0..6 {
        let expected = if i % 2 == 1 { 1.75 } else { 0. };
        assert!((d.control(i).stun - expected).abs() < 0.001);
    }
    play(&mut d, &mut b, 0, Command::default(), 104);
    assert!(d.control(1).stun > 0.);
    play(&mut d, &mut b, 0, Command::default(), 2);
    for (i, p) in d.players.iter().enumerate() {
        assert_eq!(d.control(i).stun, 0.);
        assert_eq!(
            p.roster.a.hp,
            p.roster.hero().hp() - if i % 2 == 1 { 35. } else { 0. }
        );
    }
}

#[test]
fn master_ghoul_only_an_absent_frostbone_is_summoned_and_commands_preserve_hp() {
    let (mut d, mut b) = game([Ghoul, Scorch], false, [O, [340., 0.]]);
    let target = d.players[1].position;
    play(&mut d, &mut b, 0, at(B, target), 50);
    let slot = 2 + elder::SAPLING;
    let (p, fraction, _) = d.players[0].roster.summon(elder::SAPLING).unwrap();
    assert_eq!(fraction, 1.);
    assert_eq!(d.players[1].roster.a.foes[slot].p, p);
    d.players[1].roster.a.hit(slot, 51., ICE);
    play(&mut d, &mut b, 0, at(B, target), 54);
    assert_eq!(
        d.players[0].roster.summon(elder::SAPLING).unwrap().1,
        149. / 200.
    );
    d.players[1].roster.a.hit(slot, 100., ICE);
    play(&mut d, &mut b, 0, Command::default(), 2);
    assert_eq!(
        d.players[0].roster.summon(elder::SAPLING).unwrap().1,
        49. / 200.
    );
    d.players[1].roster.a.hit(slot, 49., ICE);
    play(&mut d, &mut b, 0, Command::default(), 2);
    assert_eq!(d.players[1].roster.a.foes[slot].p, ABSENT);
    assert!(d.players[0].roster.a.cd[B] > 9.9 && d.players[0].roster.a.cd[B] <= 10.);
    play(&mut d, &mut b, 0, at(B, target), 32);
    assert!(d.players[0].roster.summon(elder::SAPLING).is_none());
    assert_eq!(d.players[0].roster.a.uses[B], 2);
    let old = d.players[0].roster.summon_id();
    play(&mut d, &mut b, 0, Command::default(), 570);
    assert!(d.players[0].roster.summon(elder::SAPLING).is_none());
    play(&mut d, &mut b, 0, at(B, target), 22);
    assert_eq!(d.players[0].roster.summon_id(), old + 1);
    assert_eq!(d.players[0].roster.summon(elder::SAPLING).unwrap().1, 1.);
}

#[test]
fn master_ghoul_swarm_pierces_a_pack_and_ticks_once_per_rank_pair() {
    let (mut d, mut b) = game(
        [Ghoul, Elder, Scorch, Saya, Varek, StarBoy],
        true,
        [
            O,
            [95., -95.],
            [80., 0.],
            [250., -95.],
            [-60., 0.],
            [145., 92.],
        ],
    );
    let target = add(d.players[0].position, [200., 0.]);
    play(&mut d, &mut b, 0, at(E, target), 25);
    assert_eq!(d.players[1].roster.a.hp, Elder.hp() - 20.);
    assert_eq!(d.players[3].roster.a.hp, Saya.hp());
    assert_eq!(d.players[0].roster.a.z, 0.);
    let mut replay = d.clone();
    play(&mut d, &mut b, 0, Command::default(), 30);
    assert_eq!(d.players[1].roster.a.hp, Elder.hp() - 22.);
    assert_eq!(d.players[3].roster.a.hp, Saya.hp() - 20.);
    play(&mut d, &mut b, 0, Command::default(), 109);
    play(&mut replay, &mut b, 0, Command::default(), 139);
    assert_eq!(d.signature(), replay.signature());
    for (i, p) in d.players.iter().enumerate() {
        let damage = if i % 2 == 1 { 26. } else { 0. };
        assert_eq!(p.roster.a.hp, p.roster.hero().hp() - damage, "seat {i}");
    }
}

#[test]
fn master_ghoul_swarm_ignores_enemies_behind_and_outside_the_wave() {
    for point in [[-65., 0.], [195., 165.], [505., 0.]] {
        let (mut d, mut b) = game([Ghoul, Scorch], false, [O, point]);
        let target = add(d.players[0].position, [150., 0.]);
        play(&mut d, &mut b, 0, at(E, target), 112);
        assert_eq!(d.players[1].roster.a.hp, Scorch.hp(), "{point:?}");
    }
}

#[test]
fn master_ghoul_frostbone_closes_to_ranged_distance_at_a_run() {
    let (mut d, mut b) = game([Ghoul, Scorch], false, [O, [445., 0.]]);
    let target = d.players[1].position;
    let cast = at(B, add(d.players[0].position, [0., 100.]));
    play(&mut d, &mut b, 0, cast, 62);
    let at = |d: &Contest<2>| d.players[0].roster.summon(elder::SAPLING).unwrap().0;
    let before = at(&d);
    play(&mut d, &mut b, 0, Command::default(), 16);
    assert!(dist(before, at(&d)) > 56.);
    play(&mut d, &mut b, 0, Command::default(), 18);
    assert!((444. ..=450.).contains(&dist(at(&d), target)));
}

#[test]
fn master_ghoul_frostbone_fires_a_traveling_bolt_and_replays_impact() {
    let (mut d, mut b) = game([Ghoul, Scorch], false, [O, [270., 0.]]);
    let target = d.players[1].position;
    play(&mut d, &mut b, 0, at(B, target), 88);
    let pos = d.players[0].roster.summon(elder::SAPLING).unwrap().0;
    assert!(dist(pos, target) > 250.);
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp());
    let mut replay = d.clone();
    play(&mut d, &mut b, 0, Command::default(), 27);
    play(&mut replay, &mut b, 0, Command::default(), 27);
    assert_eq!(d.signature(), replay.signature());
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 12.);
}

#[test]
fn sandstorm_guard_reflects_a_frostbone_bolt_back_to_the_summon() {
    let (mut d, mut b) = game([Ghoul, Kumbaba], false, [O, [270., 0.]]);
    let target = d.players[1].position;
    play(&mut d, &mut b, 0, at(B, target), 88);
    let pos = d.players[0].roster.summon(elder::SAPLING).unwrap().0;
    let mut guard = at(B, pos);
    guard.buttons |= 1 << 9;
    play(&mut d, &mut b, 1, guard, 27);
    assert_eq!(d.players[1].roster.a.hp, Kumbaba.hp());
    assert_eq!(d.players[0].roster.a.hp, Ghoul.hp());
    assert!(d.players[0].roster.summon(elder::SAPLING).unwrap().1 < 1.);
}

#[test]
fn master_ghoul_wail_hits_out_to_the_new_edge() {
    for (range, hits) in [(330., true), (360., true), (361., false)] {
        let (mut d, mut b) = game([Ghoul, Scorch], false, [O, [range, 0.]]);
        let target = d.players[1].position;
        play(&mut d, &mut b, 0, at(R, target), 25);
        assert_eq!(d.control(1).stun > 1.5, hits);
        assert_eq!(
            d.players[1].roster.a.hp,
            Scorch.hp() - if hits { 8.75 } else { 0. }
        );
    }
}

#[test]
fn master_ghoul_rake_chases_and_hunt_can_be_cast_mid_swing() {
    let (mut d, mut b) = game([Ghoul, Scorch], false, [O, [167., 0.]]);
    let start = d.players[0].position;
    let target = d.players[1].position;
    play(&mut d, &mut b, 0, at(B, target), 47);
    let mut claw = at(L, target);
    claw.mv = [127, 0];
    play(&mut d, &mut b, 0, claw, 6);
    let mut hunt = at(B, target);
    hunt.mv = claw.mv;
    play(&mut d, &mut b, 0, hunt, 8);
    assert_eq!(d.players[0].roster.a.uses[B], 2);
    assert!(dist(start, d.players[0].position) > 20.);
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 17. * 1.15);
    let p = d.players[0].position;
    play(&mut d, &mut b, 0, hunt.hold(), 12);
    assert!((dist(p, d.players[0].position) - 252. * 0.75 * 1.15 * 0.2).abs() < 0.1);
}

#[test]
fn master_ghoul_only_marked_pounces_bring_frostbone_and_add_no_second_hit() {
    for marked in [false, true] {
        let (mut d, mut b) = game([Ghoul, Scorch], false, [O, [300., 0.]]);
        let target = d.players[1].position;
        play(&mut d, &mut b, 0, at(B, target), 65);
        if marked {
            play(&mut d, &mut b, 0, at(B, target), 1);
        }
        play(&mut d, &mut b, 0, at(Q, target), 15);
        let p = d.players[0].roster.summon(elder::SAPLING).unwrap().0;
        assert_eq!(dist(p, target) < 100., marked);
        let multiplier = if marked { 1.15 } else { 1. };
        assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 17. * multiplier);
        play(&mut d, &mut b, 0, Command::default(), 86);
        assert!((d.players[1].roster.a.hp - (Scorch.hp() - 29. * multiplier)).abs() < 0.01);
    }
}

#[test]
fn master_ghoul_swarm_heals_frostbone_once_per_hero() {
    let (mut d, mut b) = battle();
    let target = d.players[5].position;
    play(&mut d, &mut b, 0, at(B, target), 60);
    d.players[0].roster.hurt_summon(elder::SAPLING, 60.);
    play(&mut d, &mut b, 0, at(E, target), 120);
    assert_eq!(
        d.players[0].roster.summon(elder::SAPLING).unwrap().1,
        185. / 200.
    );
}

#[test]
fn master_ghoul_can_land_three_claws_before_wail_releases_a_nearby_enemy() {
    let (mut d, mut b) = game([Ghoul, Scorch], false, [O, [100., 0.]]);
    let target = d.players[1].position;
    play(&mut d, &mut b, 0, at(R, target), 42);
    let mut keys = Keys::default();
    keys.hero.attack_held = true;
    let claw = Command::free_point(&keys, target);
    play(&mut d, &mut b, 0, claw, 83);
    assert!(d.control(1).stun > 0.);
    assert_eq!(d.players[0].roster.a.uses[L], 3);
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 35. - 3. * 17.);
}

#[test]
fn master_ghoul_last_waves_stay_in_place_while_ghoul_attacks_and_moves_away() {
    let (mut d, mut b) = game([Ghoul, Scorch], false, [O, [300., 0.]]);
    let target = d.players[1].position;
    let start = d.players[0].position;
    play(&mut d, &mut b, 0, at(R, target), 41);
    let mut claw = at(L, target);
    claw.mv = [-127, 0];
    play(&mut d, &mut b, 0, claw, 1);
    assert_eq!(d.players[0].position, start);
    assert_eq!(d.players[0].roster.a.uses[L], 0);
    assert_eq!(d.players[0].roster.a.total[R], 36.);
    assert!((d.players[0].roster.a.cd[R] - 35.30).abs() < 0.01);
    play(&mut d, &mut b, 0, claw, 1);
    assert_eq!(d.players[0].roster.a.uses[L], 1);
    assert!(d.players[0].position[0] < start[0]);
    play(&mut d, &mut b, 0, claw.hold(), 65);
    assert!(dist(d.players[0].position, target) > 400.);
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 35.);
}

#[test]
fn master_ghoul_wail_accelerates_frostbone_even_outside_the_wave() {
    for ult in [false, true] {
        let (mut d, mut b) = game([Ghoul, Scorch], false, [O, [380., 0.]]);
        let target = d.players[1].position;
        play(&mut d, &mut b, 0, at(B, target), 65);
        let cmd = if ult {
            at(R, target)
        } else {
            Command::default()
        };
        play(&mut d, &mut b, 0, cmd, 180);
        assert_eq!(
            d.players[1].roster.a.hp,
            Scorch.hp() - if ult { 36. } else { 24. }
        );
    }
}

#[test]
fn moving_claws_keep_their_aim_and_animate_the_feet_in_both_gaits() {
    for (mv, walking, gait, direction) in [
        ([127, 0], false, "gh-legs-run", [1., 0.]),
        ([-127, 0], false, "gh-legs-run", [1., 0.]),
        ([0, 127], true, "gh-legs-walk", [0., 1.]),
    ] {
        let (mut d, mut b) = game([Ghoul, Scorch], false, [O, [400., 0.]]);
        let target = d.players[1].position;
        for upper in ["gh-left-upper", "gh-right-upper"] {
            let mut claw = at(L, target);
            claw.mv = mv;
            if walking {
                claw.buttons |= 1 << 11;
            }
            play(&mut d, &mut b, 0, claw, 12);
            let player = &mut d.players[0];
            let sc = &mut b.boards[0];
            player.paint(sc, art());
            let torso = &sc.objects[player.hero];
            assert_eq!(art().defs[torso.def].id, upper);
            assert!(dot(polar(torso.turn), towards(player.position, target)) > 0.98);
            let feet = |scene: &Scene| {
                let mut legs = scene
                    .objects
                    .iter()
                    .filter(|o| o.opacity > 0. && o.def == art().def(gait).unwrap());
                let pair = legs.next().expect("moving claw needs its own legs");
                assert!(legs.next().is_none());
                assert!(dot(polar(pair.turn), direction) > 0.99);
                pair.phase
            };
            let first = feet(sc);
            play(&mut d, &mut b, 0, claw.hold(), 10);
            d.players[0].paint(&mut b.boards[0], art());
            assert_ne!(first, feet(&b.boards[0]));
            play(&mut d, &mut b, 0, claw.hold(), 14);
        }
    }
}

#[test]
fn shadow_turns_with_movement_and_recharges_only_after_rising() {
    let (mut d, mut b) = game([Ghoul, Scorch], false, [O, [300., 0.]]);
    let mut cmd = at(SHIFT, d.players[1].position);
    for mv in [[127, 0], [0, 127], [-127, 0], [0, -127]] {
        cmd.mv = mv;
        play(&mut d, &mut b, 0, cmd, 25);
        cmd = cmd.hold();
        let r = &d.players[0].roster;
        let fx = r.ghoul_lighting()[1];
        assert_eq!(fx[0], 7.);
        assert_eq!(fx[3], 1.);
        assert!(dot(polar(fx[2]), dir(mv.map(|v| v as f32))) > 0.99);
        assert_eq!(r.a.cd[SHIFT], 6.);
    }
    // 0.12s sink + 1.75s underground + 0.26s rise finishes during frame 128.
    play(&mut d, &mut b, 0, Command::default(), 27);
    let r = &d.players[0].roster;
    assert!(!r.a.immune);
    assert_eq!(r.a.current().id, "gh-rise");
    assert_eq!(r.a.cd[SHIFT], 6.);
    play(&mut d, &mut b, 0, Command::default(), 61);
    assert!((d.players[0].roster.a.cd[SHIFT] - 5.).abs() < 0.01);
    play(&mut d, &mut b, 0, Command::default(), 299);
    assert!(!d.players[0].roster.a.ready(SHIFT));
    play(&mut d, &mut b, 0, Command::default(), 2);
    assert!(d.players[0].roster.a.ready(SHIFT));
}

#[test]
fn master_ghoul_shadow_travels_at_bonus_speed_for_one_and_three_quarter_seconds() {
    let (mut d, mut b) = game([Ghoul, Scorch], false, [[-300., 0.], [0., 200.]]);
    let mut shadow = at(SHIFT, d.players[1].position);
    shadow.mv = [127, 0];
    play(&mut d, &mut b, 0, shadow, 7);
    assert!(!d.players[0].roster.a.immune);
    play(&mut d, &mut b, 0, shadow.hold(), 20);
    let p = d.players[0].position;
    play(&mut d, &mut b, 0, shadow.hold(), 60);
    assert!((dist(p, d.players[0].position) - 252. * 1.4).abs() < 0.1);
    play(&mut d, &mut b, 0, shadow.hold(), 25);
    assert!(d.players[0].roster.a.immune);
    play(&mut d, &mut b, 0, shadow.hold(), 1);
    assert!(!d.players[0].roster.a.immune);
}

#[test]
fn master_ghoul_pounce_needs_a_valid_target_before_spending_cooldown() {
    for (range, miss) in [(390., O), (200., [0., 130.])] {
        let (mut d, mut b) = game([Ghoul, Scorch], false, [O, [range, 0.]]);
        let target = add(d.players[1].position, miss);
        play(&mut d, &mut b, 0, at(Q, target), 20);
        assert_eq!(d.players[0].roster.a.uses[Q], 0);
        assert!(d.players[0].roster.a.ready(Q));
        assert_eq!(d.players[1].roster.a.hp, Scorch.hp());
    }
}

#[test]
fn master_ghoul_pounce_shadow_and_double_jump_use_the_match_clock() {
    let (mut d, mut b) = game([Ghoul, Ghoul], false, [O, [290., 0.]]);
    let p = d.players[0].position;
    let target = d.players[1].position;
    play(&mut d, &mut b, 0, at(Q, target), 8);
    assert!(d.players[0].roster.a.z > 40.);
    assert_eq!(d.control(1).slow, 0.);
    play(&mut d, &mut b, 0, Command::default(), 6);
    assert_eq!(d.players[0].roster.a.z, 0.);
    assert!(dist(d.players[0].position, target) < 60.);
    assert_eq!(d.control(1).slow, 0.70);
    assert!(d.control(1).chill > 1.98);
    assert_eq!(d.players[1].roster.a.hp, Ghoul.hp() - 17.);
    play(&mut d, &mut b, 0, Command::default(), 118);
    assert!(d.control(1).chill > 0.);
    play(&mut d, &mut b, 0, Command::default(), 3);
    assert_eq!(d.control(1).chill, 0.);
    play(&mut d, &mut b, 0, at(SHIFT, target), 18);
    assert!(d.players[0].roster.a.immune);
    play(&mut d, &mut b, 1, at(L, p), 22);
    assert_eq!(d.players[0].roster.a.hp, Ghoul.hp());
    play(&mut d, &mut b, 0, Command::default(), 70);
    assert!(d.players[0].roster.a.immune);
    play(&mut d, &mut b, 0, Command::default(), 19);
    assert!(!d.players[0].roster.a.immune);
    for _ in 0..3 {
        play(&mut d, &mut b, 0, at(JUMP, target), 12);
    }
    assert_eq!(d.players[0].roster.a.uses[JUMP], 2);
    assert!(d.players[0].roster.a.z > 70.);
    play(&mut d, &mut b, 0, Command::default(), 68);
    assert_eq!(d.players[0].roster.a.z, 0.);
}
