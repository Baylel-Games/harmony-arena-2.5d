//! Run the actual map snapshot, command decoder and two physics steps per frame.
use super::kit_tests::{at, game, play};
use super::*;
use crate::tests::art;

#[test]
fn saya_slot_eight_switch_vote_and_personal_xp() {
    assert_eq!(Hero::from_scene("saya"), Saya);
    assert!((Saya.move_speed(RUN) - 252.).abs() < 0.001);
    let mut keys = Keys::default();
    keys.hero.choose = 8;
    let cmd = Command::from_keys(&keys, 0., None, None, false);
    assert_eq!(cmd.switch_to(), Some(Saya));
    for command in [cmd, Command::vote(Saya)] {
        assert_eq!(
            Command::decode(command.encode(41, 32, 14), 41).unwrap().0,
            command
        );
    }
    let mut xp = Progress::default();
    for (i, key) in [Q, C, SHIFT, R, B, E, JUMP].into_iter().enumerate() {
        xp.xp = progression::THRESHOLDS[i];
        assert_eq!(xp.bot_pick(Saya), Some(key));
        assert!(xp.learn(key));
    }
    let (mut d, mut b) = game([Saya, Scorch], true, [[-90., 0.], [0., 0.]]);
    d.siege.as_mut().unwrap().progress[0] = Progress::default();
    let target = d.players[1].position;
    for key in [R, B, SHIFT, E, Q, C] {
        play(&mut d, &mut b, 0, at(key, target), 2);
    }
    assert_eq!(d.players[0].roster.a.uses, [0; 8]);
    play(&mut d, &mut b, 0, at(JUMP, target), 7);
    play(&mut d, &mut b, 0, at(JUMP, target), 2);
    assert_eq!(d.players[0].roster.a.uses[JUMP], 1);
    play(&mut d, &mut b, 0, at(L, target), 15);
    assert_eq!(d.players[0].roster.swallow.rebounds, 1);
}

#[test]
fn saya_ground_combo_fan_and_timed_sweep() {
    let (mut d, mut b) = game([Saya, Scorch], false, [[-95., 0.], [0., 0.]]);
    let at_enemy = at(L, HOME);
    play(&mut d, &mut b, 0, at_enemy, 25);
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 14.);
    play(&mut d, &mut b, 0, at_enemy, 33);
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 32.);
    play(&mut d, &mut b, 0, at(B, HOME), 20);
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 56.);
    play(&mut d, &mut b, 0, at(C, HOME), 14);
    assert_eq!(d.control(1).slow, 0.);
    play(&mut d, &mut b, 0, Command::default(), 2);
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 74.);
    assert_eq!(d.control(1).slow, 0.30);
    play(&mut d, &mut b, 0, Command::default(), 61);
    assert_eq!(d.control(1).slow, 0.);
}

#[test]
fn saya_feathers_cannot_pierce_an_enemy_or_pass_cover() {
    let (mut d, mut b) = game(
        [Saya, Scorch, Elder],
        false,
        [[-240., 0.], [-140., 0.], [130., 0.]],
    );
    let mut blocked = d.clone();
    let mut walls = blocked.players[0].roster.a.walls.colliders.clone();
    walls.push(Collider::new(
        Solid::Round(31.),
        add(HOME, [-183., 0.]),
        0.,
        1.,
        HEIGHT,
        42,
    ));
    blocked.players[0].roster.a.walls = World::new(walls);
    play(&mut blocked, &mut b, 0, at(B, HOME), 46);
    assert_eq!(blocked.players[1].roster.a.hp, Scorch.hp());
    play(&mut d, &mut b, 0, at(B, HOME), 46);
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 24.);
    assert_eq!(d.players[2].roster.a.hp, Elder.hp());
}

#[test]
fn saya_two_distinct_rebounds_then_land_even_on_a_third_hero() {
    let (mut d, mut b) = game(
        [Saya, Scorch, Elder, StarBoy],
        false,
        [[-280., 0.], [-110., 0.], [65., 0.], [223., 0.]],
    );
    play(&mut d, &mut b, 0, at(JUMP, HOME), 12);
    for j in 1..4 {
        let q = d.players[j].position;
        play(&mut d, &mut b, 0, at(L, q), 18);
        let f = &d.players[0].roster;
        assert_eq!(f.swallow.rebounds, j.min(2) as u32);
        assert_eq!(f.a.z > 0., j < 3);
        assert_eq!(
            d.players[j].roster.a.hp,
            d.players[j].roster.hero().hp() - 16.
        );
    }
}

#[test]
fn saya_knee_allows_an_immediate_dive_but_one_body_only_gives_one_rebound() {
    let (mut d, mut b) = game([Saya, Scorch], false, [[-105., 0.], [0., 0.]]);
    play(&mut d, &mut b, 0, at(Q, HOME), 14);
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 19.);
    assert!(d.players[0].roster.a.z > 0.);
    play(&mut d, &mut b, 0, at(L, HOME), 16);
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 35.);
    assert_eq!(d.players[0].roster.swallow.rebounds, 1);
    play(&mut d, &mut b, 0, at(L, HOME), 16);
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 51.);
    assert_eq!(d.players[0].roster.a.z, 0.);
    assert_eq!(d.players[0].roster.swallow.rebounds, 1);
}

#[test]
fn saya_wings_stop_midair_then_glide_or_convert_into_a_dive() {
    let (mut d, mut b) = game([Saya, Scorch], false, [[-180., 0.], [0., 0.]]);
    play(&mut d, &mut b, 0, at(JUMP, HOME), 14);
    let z = d.players[0].roster.a.z;
    play(&mut d, &mut b, 0, at(JUMP, HOME), 19);
    assert_eq!(d.players[0].roster.a.z, z);
    assert!(d.players[0].roster.a.jump_used);
    let mut dive = d.clone();
    play(&mut dive, &mut b, 0, at(L, HOME), 19);
    assert_eq!(dive.players[0].roster.swallow.rebounds, 1);
    play(&mut d, &mut b, 0, at(JUMP, HOME).hold(), 33);
    assert_eq!(d.players[0].roster.a.z, 0.);
    assert!((dist(d.players[0].position, HOME) - 45.).abs() < 0.5);
}

#[test]
fn saya_scissors_each_charge_recovers_on_its_own_clock_and_survives_switching() {
    let (mut d, mut b) = game([Saya, Scorch], false, [[-260., 0.], [210., 0.]]);
    play(&mut d, &mut b, 0, at(SHIFT, HOME), 16);
    assert!((dist(d.players[0].position, HOME) - 90.).abs() < 0.5);
    play(&mut d, &mut b, 0, at(SHIFT, HOME), 16);
    assert_eq!(d.players[0].roster.a.uses[SHIFT], 2);
    assert_eq!(d.players[0].roster.a.charges[SHIFT], Some(0));
    d.switch_hero(0, Elder);
    d.switch_hero(0, Saya);
    play(&mut d, &mut b, 0, at(SHIFT, HOME), 2);
    assert_eq!(d.players[0].roster.a.uses[SHIFT], 0);
    assert_eq!(d.players[0].roster.a.charges[SHIFT], Some(0));
    play(&mut d, &mut b, 0, Command::default(), 270);
    assert_eq!(d.players[0].roster.a.charges[SHIFT], Some(1));
    play(&mut d, &mut b, 0, Command::default(), 17);
    assert_eq!(d.players[0].roster.a.charges[SHIFT], Some(2));
}

#[test]
fn saya_parry_cancels_the_sweep_and_its_slow_only_during_the_window() {
    for seat in 0..2 {
        let (mut d, mut b) = game([Saya, Saya], false, [[-53., 0.], [53., 0.]]);
        let them = d.players[1 - seat].position;
        let me = d.players[seat].position;
        let mut cmds = [Command::default(); 2];
        cmds[seat] = at(E, them);
        cmds[1 - seat] = at(C, me);
        d.step(&mut b, art(), cmds);
        play(&mut d, &mut b, seat, Command::default(), 40);
        let r = &d.players[seat].roster;
        assert_eq!(r.swallow.parries, 1);
        assert_eq!(r.a.hp, Saya.hp());
        assert_eq!(d.control(seat).slow, 0.);
        assert!((dist(me, d.players[seat].position) - 150.).abs() < 1.);
    }
    let (mut d, mut b) = game([Saya, Saya], false, [[-53., 0.], [53., 0.]]);
    play(&mut d, &mut b, 0, at(E, HOME), 15);
    play(&mut d, &mut b, 1, at(C, HOME), 22);
    assert_eq!(d.players[0].roster.swallow.parries, 0);
    assert_eq!(d.players[0].roster.a.hp, 192.);
    assert_eq!(d.control(0).slow, 0.3);
}

#[test]
fn saya_empty_dive_locks_movement_and_attacks_for_the_full_recovery() {
    let (mut d, mut b) = game([Saya, Scorch], false, [[-275., 0.], [227., 0.]]);
    play(&mut d, &mut b, 0, at(JUMP, HOME), 12);
    // Keep this a 220-unit whiff so recovery starts on the same tick.
    let miss = add(HOME, [-55., 0.]);
    play(&mut d, &mut b, 0, at(L, miss), 14);
    let at_miss = d.players[0].position;
    assert!(dist(at_miss, miss) < 0.5);
    assert_eq!(d.players[0].roster.a.z, 0.);
    let moving = Command::free_point(
        &Keys {
            mv: [1., 0.],
            ..Default::default()
        },
        HOME,
    );
    play(&mut d, &mut b, 0, moving, 17);
    assert_eq!(d.players[0].position, at_miss);
    play(&mut d, &mut b, 0, at(SHIFT, HOME), 14);
    assert!((dist(d.players[0].position, at_miss) - 170.).abs() < 1.);
}

#[test]
fn saya_bicycle_can_bank_off_friendly_ice_in_twin_gates() {
    let (mut d, mut b) = game(
        [Saya, Scorch, Colossus, StarBoy],
        true,
        [[-179., 0.], [-80., 0.], [248., 0.], [502., 0.]],
    );
    let victim = d.players[1].position;
    let goal = d.players[2].position;
    play(&mut d, &mut b, 2, at(Q, victim), 35);
    let (_, wall, _) = d.players[2].roster.a.ice_wall.standing().nth(1).unwrap();
    play(&mut d, &mut b, 0, at(R, goal), 95);
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 74.);
    assert_eq!(d.players[2].roster.a.hp, Colossus.hp());
    assert!(d.players[1].position[0] < wall[0]);
}

#[test]
fn saya_bicycle_kick_needs_a_victim_and_obeys_real_wall_contact() {
    let (mut d, mut b) = game([Saya, Scorch], false, [[-215., 0.], [-115., 0.]]);
    let q = add(HOME, [260., 0.]);
    let mut miss = d.clone();
    miss.stage([add(HOME, [-230., 0.]), HOME]);
    play(&mut miss, &mut b, 0, at(R, q), 3);
    assert_eq!(miss.players[0].roster.a.uses[R], 0);
    play(&mut d, &mut b, 0, at(R, q), 12);
    assert!(d.captured(1));
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp());
    let mut wall = d.clone();
    let mut walls = wall.players[1].roster.a.walls.colliders.clone();
    walls.push(Collider::new(
        Solid::Round(30.),
        add(HOME, [51., 0.]),
        0.,
        1.,
        HEIGHT,
        123,
    ));
    wall.players[1].roster.a.walls = World::new(walls);
    for (battle, damage) in [(&mut d, 50.), (&mut wall, 74.)] {
        play(battle, &mut b, 0, at(R, q).hold(), 80);
        assert!(!battle.captured(1));
        assert_eq!(battle.players[1].roster.a.hp, Scorch.hp() - damage);
        assert_eq!(battle.players[0].roster.swallow.releases, 1);
    }
    assert!(dist(d.players[1].position, add(HOME, [205., 0.])) < 0.6);
}

#[test]
fn saya_reaim_hits_a_second_enemy_only_once_and_never_hits_an_ally() {
    let (mut d, mut b) = game(
        [Saya, Scorch, Elder],
        false,
        [[-110., -80.], [0., -80.], [0., 113.]],
    );
    let [_, p, q] = d.players.each_ref().map(|f| f.position);
    play(&mut d, &mut b, 0, at(R, p), 11);
    play(&mut d, &mut b, 0, at(R, q).hold(), 96);
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 74.);
    assert_eq!(d.players[2].roster.a.hp, 185.);
    let (mut d, mut b) = game(
        [Saya, Scorch, Elder, StarBoy],
        true,
        [[-175., 0.], [-77., 0.], [48., 0.], [155., 0.]],
    );
    let q = d.players[3].position;
    play(&mut d, &mut b, 0, at(R, q), 94);
    assert_eq!(d.players[2].roster.a.hp, Elder.hp());
    assert_eq!(d.players[3].roster.a.hp, StarBoy.hp() - 40.);
}

#[test]
fn saya_ground_reach_matches_the_ring_and_the_second_kick_can_save_a_whiff() {
    for (slot, reach, damage) in [(L, 128., 14.), (C, 165., 18.), (R, 160., 50.)] {
        for gap in [0., 1.] {
            let (mut d, mut b) = game([Saya, Scorch], false, [[-reach - gap, 0.], O]);
            play(&mut d, &mut b, 0, at(slot, HOME), 24);
            let hurt = Scorch.hp() - d.players[1].roster.a.hp;
            assert_eq!(
                hurt,
                if gap == 0. { damage } else { 0. },
                "slot {slot}, gap {gap}"
            );
            if slot == R {
                assert_eq!(d.players[0].roster.a.uses[R], (gap == 0.) as u32);
            }
        }
    }
    for gap in [0., 1.] {
        let (mut d, mut b) = game([Saya, Scorch], false, [[-138. - gap, 0.], O]);
        play(&mut d, &mut b, 0, at(L, HOME), 27);
        assert_eq!(d.players[1].roster.a.hp, Scorch.hp());
        play(&mut d, &mut b, 0, at(L, HOME), 14);
        assert_eq!(d.players[0].roster.a.uses[L], 2);
        assert_eq!(
            Scorch.hp() - d.players[1].roster.a.hp,
            if gap == 0. { 18. } else { 0. }
        );
    }
}

#[test]
fn saya_knee_is_wider_but_flight_and_feather_recoil_are_unchanged() {
    for y in [41., 43.] {
        let (mut d, mut b) = game([Saya, Scorch], false, [[-130., 0.], [0., y]]);
        play(&mut d, &mut b, 0, at(Q, HOME), 14);
        assert!(dist(d.players[0].position, HOME) < 0.5);
        assert_eq!(
            Scorch.hp() - d.players[1].roster.a.hp,
            if y < 42. { 19. } else { 0. }
        );
        assert!(d.players[0].roster.a.z > 0.);
    }
    let (mut d, mut b) = game([Saya, Scorch], false, [[-160., 0.], [220., 0.]]);
    play(&mut d, &mut b, 0, at(JUMP, HOME), 7);
    let from = d.players[0].position;
    play(&mut d, &mut b, 0, at(B, HOME), 16);
    assert!((dist(from, d.players[0].position) - 75.).abs() < 0.5);
}

#[test]
fn saya_flip_commits_its_aimed_reach_and_keeps_the_jump_arc() {
    let (base, mut b) = game([Saya, Scorch], false, [[-160., 0.], [250., 0.]]);
    let from = base.players[0].position;
    let mut jump = base.clone();
    play(&mut jump, &mut b, 0, at(JUMP, HOME), 10);
    for (aim, reach) in [(50., 130.), (175., 175.), (360., 240.)] {
        let mut d = base.clone();
        play(&mut d, &mut b, 0, at(Q, add(from, [aim, 0.])), 1);
        let turn = at(Q, add(from, [-90., 0.])).hold();
        play(&mut d, &mut b, 0, turn, 9);
        let a = &d.players[0].roster.a;
        assert!(dist(a.p, add(from, [reach, 0.])) < 0.5, "aim {aim}");
        assert!((a.z - jump.players[0].roster.a.z).abs() < 0.001);
        assert_eq!(a.total[Q], 6.);
        assert_eq!(a.uses[Q], 1);
    }
}

#[test]
fn saya_flip_follows_the_selected_feet_and_both_moves_stop_at_cover() {
    let (mut d, mut b) = game([Saya, Scorch], false, [[-175., 0.], O]);
    let mut blocked = d.clone();
    let mut walls = blocked.players[0].roster.a.walls.colliders.clone();
    walls.push(Collider::new(
        Solid::Round(24.),
        add(HOME, [-72., 0.]),
        0.,
        1.,
        HEIGHT,
        123,
    ));
    blocked.players[0].roster.a.walls = World::new(walls);
    // A selected hero overrides the raw cursor heading and ground point.
    let flip = Command::from_keys(
        &at(Q, HOME).keys(),
        0.,
        Some([-1., 0.]),
        Some(add(HOME, [110., 0.])),
        true,
    );
    play(&mut d, &mut b, 0, flip, 10);
    assert!(dist(d.players[0].position, HOME) < 0.5);
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 19.);
    for first in [Q, JUMP] {
        let mut trial = blocked.clone();
        play(&mut trial, &mut b, 0, at(first, HOME), 12);
        if first == JUMP {
            play(&mut trial, &mut b, 0, at(L, HOME), 16);
        }
        let travelled = dist(blocked.players[0].position, trial.players[0].position);
        assert!((62.0..70.0).contains(&travelled), "{travelled}");
        assert_eq!(trial.players[1].roster.a.hp, Scorch.hp());
        assert_eq!(trial.players[0].roster.swallow.rebounds, 0);
    }
}

#[test]
fn saya_long_feathers_have_a_finite_end_and_do_not_pierce() {
    for (range, damage) in [(600., 14.), (683., 14.), (685., 0.)] {
        let (mut d, mut b) = game([Saya, Scorch], false, [[-range / 2., 0.], [range / 2., 0.]]);
        let foe = d.players[1].position;
        play(&mut d, &mut b, 0, at(B, foe), 44);
        assert_eq!(
            Scorch.hp() - d.players[1].roster.a.hp,
            damage,
            "range {range}"
        );
    }
}

#[test]
fn saya_dive_preserves_short_timing_and_the_landing_edge_at_full_reach() {
    for (range, frames, gap) in [
        (110., 11, -1.),
        (220., 14, -1.),
        (220., 14, 1.),
        (276., 15, -1.),
        (360., 16, -1.),
        (360., 16, 1.),
    ] {
        let (mut d, mut b) = game([Saya, Scorch], false, [[-range, 0.], [42. + gap, 0.]]);
        // Aim beyond maximum range to test clipping as well as the hit radius.
        let goal = if range == 360. {
            d.players[1].position
        } else {
            HOME
        };
        play(&mut d, &mut b, 0, at(JUMP, goal), 10);
        let will_bounce = d.players[0]
            .roster
            .swallow
            .info(&d.players[0].roster.a)
            .contains("BOUNCE");
        assert_eq!(will_bounce, gap < 0.);
        play(&mut d, &mut b, 0, at(L, goal), frames - 1);
        assert_eq!(d.players[1].roster.a.hp, Scorch.hp());
        assert!(d.players[0].roster.a.z > 0.);
        play(&mut d, &mut b, 0, at(L, goal).hold(), 1);
        assert!(dist(d.players[0].position, HOME) < 0.5);
        assert_eq!(d.players[0].roster.swallow.rebounds, (gap < 0.) as u32);
        assert_eq!(
            Scorch.hp() - d.players[1].roster.a.hp,
            if gap < 0. { 16. } else { 0. }
        );
    }
}

#[test]
fn saya_fast_repeat_reduces_damage_across_jumps_but_preserves_each_bounce() {
    let (mut d, mut b) = game([Saya, Scorch], false, [[-122., 0.], O]);
    for (n, damage) in [16., 16., 11., 11., 16.].into_iter().enumerate() {
        let goal = d.players[1].position;
        if n == 4 {
            play(&mut d, &mut b, 0, Command::default(), 73);
            assert_eq!(d.players[0].roster.a.foes[0].dives.signature(), 0);
        }
        if n % 2 == 0 {
            play(&mut d, &mut b, 0, at(JUMP, goal), 6);
        }
        let hp = d.players[1].roster.a.hp;
        play(&mut d, &mut b, 0, at(L, goal), 16);
        assert_eq!(hp - d.players[1].roster.a.hp, damage, "dive {n}");
        assert_eq!(d.players[0].roster.a.z > 0., n % 2 == 0);
        assert_eq!(d.players[0].roster.swallow.rebounds, n as u32 / 2 + 1);
        if n == 1 {
            let before = d.players[0].roster.a.foes[0].dives.signature();
            let mut clone = d.clone();
            clone.players[0].roster.a.foes[0].dives = Default::default();
            assert_ne!(d.signature(), clone.signature());
            clone = d.clone();
            clone.switch_hero(0, Elder);
            clone.switch_hero(0, Saya);
            assert_eq!(before, clone.players[0].roster.a.foes[0].dives.signature());
        }
    }
}

#[test]
fn saya_parried_dive_never_marks_its_target() {
    let (mut d, mut b) = game([Saya, Saya], false, [[-140., 0.], O]);
    play(&mut d, &mut b, 0, at(JUMP, HOME), 10);
    d.step(&mut b, art(), [at(L, HOME), at(E, HOME)]);
    play(&mut d, &mut b, 0, Command::default(), 14);
    assert_eq!(d.players[1].roster.swallow.parries, 1);
    assert_eq!(d.players[1].roster.a.hp, Saya.hp());
    assert_eq!(d.players[0].roster.a.foes[0].dives.signature(), 0);
}

#[test]
fn saya_landing_preview_respects_hidden_and_high_targets() {
    let (mut d, mut b) = game([Saya, Kumbaba], false, [[-142., 0.], O]);
    play(&mut d, &mut b, 0, at(JUMP, HOME), 10);
    let r = &mut d.players[0].roster;
    assert!(r.swallow.info(&r.a).contains("BOUNCE"));
    let mut hidden = r.a.clone();
    hidden.foes[0].hidden = true;
    let mut absent = r.a.clone();
    absent.foes[0].p = ABSENT;
    assert_eq!(r.swallow.info(&hidden), r.swallow.info(&absent));
    let mut high = r.a.clone();
    high.foes[0].z = 67.;
    assert_eq!(r.swallow.info(&high), r.swallow.info(&absent));
    play(&mut d, &mut b, 0, at(L, HOME), 14);
    let goal = d.players[1].position;
    play(&mut d, &mut b, 0, at(L, goal).hold(), 1);
    let r = &d.players[0].roster;
    assert!(r.swallow.info(&r.a).contains("LAND"));
    assert_eq!(r.a.uses[L], 1);
}

#[test]
fn saya_early_air_click_keeps_its_point_during_the_flip() {
    // At 2/60 s the knee still has 130 ms to run. The pointer can be
    // elsewhere by the frame on which the queued dive actually launches.
    let away = add(HOME, [-360., 0.]);
    // At 280 the last 40 units are in knee range. At 300 the flip stops
    // short, so only the click on the original target should deal damage.
    for (range, knee, lock) in [
        (280., 19., true),
        (280., 19., false),
        (300., 0., true),
        (300., 0., false),
    ] {
        let (mut d, mut b) = game([Saya, Scorch], false, [[-range, 0.], O]);
        play(&mut d, &mut b, 0, at(Q, HOME), 2);
        let point = if lock { HOME } else { away };
        let click = Command::from_keys(
            &Keys {
                primary: true,
                ..Default::default()
            },
            0.,
            None,
            Some(point),
            lock,
        );
        play(&mut d, &mut b, 0, click, 1);
        let mut replay = d.clone();
        let other = if lock { away } else { HOME };
        let turn = Command::from_keys(&Keys::default(), 0., None, Some(other), !lock);
        for trial in [&mut d, &mut replay] {
            play(trial, &mut b, 0, turn, 25);
            assert_eq!(trial.players[0].roster.a.uses[L], 1);
            assert_eq!(trial.players[0].roster.swallow.rebounds, lock as u32);
            if !lock {
                assert!(dist(trial.players[0].position, away) < 0.5);
            }
            assert_eq!(
                trial.players[1].roster.a.hp,
                Scorch.hp() - knee - if lock { 16. } else { 0. }
            );
        }
        assert_eq!(replay.signature(), d.signature());
    }
}
