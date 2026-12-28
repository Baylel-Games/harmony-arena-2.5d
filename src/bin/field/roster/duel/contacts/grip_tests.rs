//! Real command packets, 60 Hz player input and both 120 Hz physics ticks.
use super::*;
use crate::roster::duel::kit_tests::{at, game, play};

fn near(got: f32, expected: f32) {
    assert!((got - expected).abs() < 0.03, "{got} vs {expected}");
}

fn whip(dash: bool, mv: V) -> Command {
    let mut keys = Keys::default();
    keys.hero.attack_held = true;
    keys.hero.dash = dash;
    keys.mv = mv;
    Command::free_point(&keys, HOME)
}

fn switch_to(hero: Hero) -> Command {
    let mut keys = Keys::default();
    keys.hero.choose = hero as u8 + 1;
    Command::free_point(&keys, HOME)
}

fn pillar(f: &mut Field, at: V) {
    let mut walls = f.roster.a.walls.colliders.clone();
    walls.push(Collider::new(Solid::Round(21.), at, 0., 1., HEIGHT, 42));
    f.roster.a.walls = World::new(walls);
}

#[test]
fn varek_all_three_lashes_keep_their_reach_and_stop_tracking_after_contact() {
    for (range, damage) in [(291.87, 54.), (335.6505, 54.), (336., 0.)] {
        let (mut d, mut b) = game([Varek, Scorch], false, [[-range, 0.], O]);
        play(&mut d, &mut b, 0, whip(false, O), 80);
        assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - damage);
        assert_eq!(d.players[0].roster.a.uses[L], 3);
    }
    let (mut d, mut b) = game([Varek, Saya], false, [[-180., 0.], O]);
    play(&mut d, &mut b, 0, at(L, HOME), 25);
    let start = d.players[0].position;
    d.stage([start, add(HOME, [125., 0.])]);
    play(&mut d, &mut b, 0, Command::default(), 5);
    let c = d.players[0].roster.varek.cast.unwrap();
    near(dist(c.goal, start), 180.);
    assert_eq!(d.players[1].roster.a.hp, Saya.hp() - 14.);
}

#[test]
fn varek_whipnado_deals_six_pulses_without_capturing_and_replays_identically() {
    for siege in [false, true] {
        for range in [240., 241.] {
            let (mut d, mut b) = game([Varek, Scorch], siege, [[-range, 0.], O]);
            let [start, victim] = d.players.each_ref().map(|f| f.position);
            let per_turn = if range <= 240. { 11. } else { 0. };
            play(&mut d, &mut b, 0, at(B, victim), 14);
            assert_eq!(d.players[1].roster.a.hp, Scorch.hp());
            let mut replay = d.clone();
            for state in [&mut d, &mut replay] {
                for turn in 1..=6 {
                    play(state, &mut b, 0, Command::default(), 1);
                    let hp = state.players[1].roster.a.hp;
                    let expected = Scorch.hp() - per_turn * turn as f32;
                    assert!((hp - expected).abs() < 0.0001, "turn {turn}: {hp} vs {expected}");
                    assert!(!state.captured(1));
                    near(dist(start, state.players[1].position), range);
                    let frames = if turn == 6 { 15 } else { 29 };
                    play(state, &mut b, 0, Command::default(), frames);
                    assert_eq!(state.players[1].roster.a.hp, hp);
                }
                let actor = &state.players[0].roster;
                assert!(actor.varek.cast.is_none());
                assert_eq!(actor.a.total[B], 8.);
                assert_eq!(actor.a.uses[B], 1);
                play(state, &mut b, 0, at(L, victim), 1);
                assert_eq!(state.players[0].roster.a.uses[L], 1);
            }
            assert_eq!(d.signature(), replay.signature());
        }
    }
}

#[test]
fn varek_whipnado_hits_enemies_on_both_sides_and_lane_troops_but_not_allies() {
    let (mut d, mut b) = game(
        [Varek, Scorch, Saya, Elder],
        true,
        [O, [-184., 0.], [0., 160.], [184., 0.]],
    );
    let [start, target, ..] = d.players.each_ref().map(|f| f.position);
    let id = siege::TROOPS * 2 - 1;
    let u = &mut d.siege.as_mut().unwrap().units[id];
    u.team = 1;
    u.p = add(start, [0., -160.]);
    u.hp = 80.;
    play(&mut d, &mut b, 0, at(B, target), 15);
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 11.);
    assert_eq!(d.players[2].roster.a.hp, Saya.hp());
    assert_eq!(d.players[3].roster.a.hp, Elder.hp() - 11.);
    assert!(d.siege.as_ref().unwrap().units[id].hp < 80.);
}

#[test]
fn varek_whipnado_moves_at_full_speed_and_can_end_early() {
    let (mut d, mut b) = game([Varek, Scorch], false, [[-190., 0.], O]);
    let start = d.players[0].position;
    let mut keys = Keys::default();
    keys.skills[2] = true;
    keys.mv = [0., 1.];
    play(&mut d, &mut b, 0, Command::free_point(&keys, HOME), 10);
    near(dist(d.players[0].position, start), 252. / 6.);
    for cancel in [B, SHIFT, Q] {
        let mut state = d.clone();
        if cancel == Q {
            state.players[1].roster.a.foes[0].stun = 0.3;
        }
        play(&mut state, &mut b, 0, at(cancel, HOME), 1);
        let actor = &state.players[0].roster;
        if cancel == SHIFT {
            assert_eq!(actor.varek.cast.unwrap().kind, varek::Move::Pursuit);
        } else {
            assert!(actor.varek.cast.is_none());
        }
        assert_eq!(actor.a.uses[B], 1);
        assert!(actor.a.cd[B] > 7.);
        assert_eq!(actor.a.reduction, 1.);
        play(&mut state, &mut b, 0, Command::default(), 40);
        assert_eq!(state.players[1].roster.a.hp, Scorch.hp());
    }
}

#[test]
fn varek_whipnado_reduces_damage_before_absorption_only_while_spinning() {
    for siege in [false, true] {
        let (mut d, mut b) = game([Varek, Abaraku], siege, [[-260., 0.], O]);
        let target = d.players[1].position;
        let hit = Strike::touch([-1., 0.]);
        assert_eq!(d.players[0].roster.a.hp, 240.);
        play(&mut d, &mut b, 0, at(B, target), 10);
        // Two independent contacts in one frame must each deal 75% damage.
        d.players[1].roster.a.dealt.add(20., hit);
        d.substep(&mut b, true);
        assert_eq!(d.players[0].roster.a.hp, 225.);
        d.players[0].roster.a.shield = 45.;
        d.players[1].roster.a.dealt.add(20., hit);
        d.substep(&mut b, true);
        assert_eq!(d.players[0].roster.a.shield, 30.);
        assert_eq!(d.players[0].roster.a.hp, 225.);

        for cancel in [Some(B), Some(SHIFT), None] {
            let mut state = d.clone();
            if let Some(slot) = cancel {
                play(&mut state, &mut b, 0, at(slot, target), 1);
            } else {
                play(&mut state, &mut b, 0, Command::default(), 180 - 11);
                assert!(state.players[0].roster.varek.cast.is_none());
            }
            state.players[1].roster.a.dealt.add(40., hit);
            state.substep(&mut b, true);
            let actor = &state.players[0].roster.a;
            assert_eq!(actor.shield, 0.);
            assert_eq!(actor.hp, 215., "cancel={cancel:?} siege={siege}");
        }
    }
}

#[test]
fn varek_whipnado_respects_parry_and_checks_cover_each_turn() {
    for blocked in [true, false] {
        let (mut d, mut b) = game([Varek, Saya], false, [[-210., 0.], O]);
        let start = d.players[0].position;
        if blocked {
            pillar(&mut d.players[0], add(start, [105., 0.]));
        } else {
            play(&mut d, &mut b, 1, at(E, start), 1);
        }
        play(&mut d, &mut b, 0, at(B, HOME), 15);
        assert_eq!(d.players[1].roster.a.hp, Saya.hp());
        assert_eq!(d.players[1].roster.swallow.parries, (!blocked) as u32);
        assert!(!d.captured(1));
        if blocked {
            d.players[0].roster.a.walls = d.players[1].roster.a.walls.clone();
            play(&mut d, &mut b, 0, Command::default(), 30);
            assert_eq!(d.players[1].roster.a.hp, Saya.hp() - 11.);
        }
    }
}

#[test]
fn varek_pursuit_can_bridge_lash_two_to_three_with_one_or_two_dashes() {
    for count in 1..=2 {
        let (mut d, mut b) = game([Varek, Scorch], false, [[-120., 0.], O]);
        let start = d.players[0].position;
        play(&mut d, &mut b, 0, whip(false, O), 50);
        assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 30.);
        play(&mut d, &mut b, 0, whip(true, [0., 1.]), 1);
        play(&mut d, &mut b, 0, whip(count == 2, [0., -1.]), 1);
        play(&mut d, &mut b, 0, whip(false, O), count * 17 - 2);
        near(
            dist(start, d.players[0].position),
            if count == 2 { 0. } else { 262.5 },
        );
        assert_eq!(d.players[0].roster.a.uses[SHIFT], count as u32);
        assert_eq!(d.players[0].roster.a.uses[L], 2);
        play(&mut d, &mut b, 0, whip(false, O), 22);
        assert_eq!(d.players[0].roster.a.uses[L], 3);
        assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 54.);
    }
}

#[test]
fn varek_second_pursuit_and_a_tapped_cleave_do_not_overwrite_each_other() {
    let (mut d, mut b) = game([Varek, Scorch], false, [[-120., 0.], O]);
    let start = d.players[0].position;
    play(&mut d, &mut b, 0, whip(false, O), 50);
    for direction in [1., -1.] {
        let mut keys = Keys::default();
        keys.hero.dash = true;
        keys.mv = [0., direction];
        play(&mut d, &mut b, 0, Command::free_point(&keys, HOME), 1);
    }
    play(&mut d, &mut b, 0, at(L, HOME), 32);
    near(dist(d.players[0].position, start), 0.);
    assert_eq!(d.players[0].roster.a.uses[SHIFT], 2);
    assert_eq!(d.players[0].roster.a.uses[L], 2);
    play(&mut d, &mut b, 0, at(L, HOME).hold(), 22);
    assert_eq!(d.players[0].roster.a.uses[L], 3);
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 54.);
}

#[test]
fn varek_pursuit_resumes_a_tapped_lash_exactly_once_and_can_be_rooted_midair() {
    let (mut d, mut b) = game([Varek, Scorch], false, [[-395., 0.], O]);
    play(&mut d, &mut b, 0, at(L, HOME), 22);
    play(&mut d, &mut b, 0, at(SHIFT, HOME), 19);
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp());
    play(&mut d, &mut b, 0, Command::default(), 1);
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 14.);
    play(&mut d, &mut b, 0, Command::default(), 30);
    assert_eq!(d.players[0].roster.a.uses[L], 1);
    play(&mut d, &mut b, 0, at(JUMP, HOME), 5);
    let mut jumping = d.clone();
    let start = d.players[0].position;
    let away = add(start, [-215., 0.]);
    play(&mut d, &mut b, 0, at(SHIFT, away), 9);
    play(&mut jumping, &mut b, 0, Command::default(), 9);
    near(d.players[0].roster.a.z, jumping.players[0].roster.a.z);
    near(d.players[0].roster.a.vz, jumping.players[0].roster.a.vz);
    assert!(d.players[0].position[0] < start[0] - 25.);
    assert!(!d.players[0].roster.a.immune);
    d.players[1].roster.a.foes[0].net = 0.4;
    play(&mut d, &mut b, 0, Command::default(), 55);
    near(d.players[0].roster.a.z, 0.);
    assert!(dist(start, d.players[0].position) < 75.);
    assert_eq!(d.players[0].roster.a.uses[SHIFT], 2);
}

#[test]
fn varek_pursuit_stops_at_walls_recharges_in_sequence_and_survives_live_switch() {
    let (mut d, mut b) = game([Varek, Scorch], false, [[-350., 0.], O]);
    let start = d.players[0].position;
    pillar(&mut d.players[0], add(start, [140., 0.]));
    play(&mut d, &mut b, 0, at(SHIFT, HOME), 17);
    let stop = dist(start, d.players[0].position);
    assert!((90. ..118.).contains(&stop));
    play(&mut d, &mut b, 0, at(SHIFT, start), 17);
    play(&mut d, &mut b, 0, at(SHIFT, HOME), 1);
    assert_eq!(d.players[0].roster.a.uses[SHIFT], 2);
    let mut swapped = d.clone();
    play(&mut swapped, &mut b, 0, switch_to(Saya), 1);
    assert_eq!(swapped.players[0].roster.hero(), Saya);
    play(&mut swapped, &mut b, 0, switch_to(Varek), 1);
    assert_eq!(swapped.players[0].roster.hero(), Varek);
    assert_eq!(swapped.players[0].roster.a.charges[SHIFT], Some(0));
    // At 60 Hz each charge takes 270 frames. We already played 35 above.
    play(&mut d, &mut b, 0, Command::default(), 270 - 35);
    assert_eq!(d.players[0].roster.a.charges[SHIFT], Some(0));
    play(&mut d, &mut b, 0, Command::default(), 1);
    assert_eq!(d.players[0].roster.a.charges[SHIFT], Some(1));
    play(&mut d, &mut b, 0, Command::default(), 270 - 1);
    assert_eq!(d.players[0].roster.a.charges[SHIFT], Some(1));
    play(&mut d, &mut b, 0, Command::default(), 1);
    assert_eq!(d.players[0].roster.a.charges[SHIFT], Some(2));
}

#[test]
fn varek_pursuit_crosses_the_target_and_can_cleave_back_without_shoving() {
    for siege in [false, true] {
        let (mut d, mut b) = game([Varek, Scorch], siege, [[-138., 0.], O]);
        let [start, victim] = d.players.each_ref().map(|p| p.position);
        let strike = |dash: bool, mv: V| {
            let mut k = Keys::default();
            k.hero.dash = dash;
            k.hero.attack_held = true;
            k.mv = mv;
            Command::free_point(&k, victim)
        };
        play(&mut d, &mut b, 0, strike(false, O), 50);
        assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 30.);
        play(&mut d, &mut b, 0, strike(true, [1., 0.]), 1);
        play(&mut d, &mut b, 0, strike(false, O), 16);
        near(d.players[0].position[0], start[0] + 262.5);
        near(dist(victim, d.players[1].position), 0.);
        assert!(!d.players[0].roster.a.immune);
        assert!(!d.players[0].roster.a.crossing);
        play(&mut d, &mut b, 0, strike(false, O), 22);
        assert_eq!(d.players[0].roster.a.uses[L], 3);
        assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 54.);
    }
}
