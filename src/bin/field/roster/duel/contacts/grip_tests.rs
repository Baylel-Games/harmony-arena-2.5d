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
fn varek_all_three_lashes_gain_reach_without_extra_power_or_tracking_after_contact() {
    for (range, damage) in [(253.8, 56.), (291.87, 56.), (292., 0.)] {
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
    assert_eq!(d.players[1].roster.a.hp, Saya.hp() - 15.);
}

#[test]
fn varek_snare_has_one_contact_reels_to_gap_and_replays_identically() {
    for siege in [false, true] {
        for (range, gap, damage) in [(425., 145., 16.), (90., 90., 16.), (426., 426., 0.)] {
            let (mut d, mut b) = game([Varek, Scorch], siege, [[-range, 0.], O]);
            let [start, victim] = d.players.each_ref().map(|f| f.position);
            play(&mut d, &mut b, 0, at(B, victim), 13);
            assert_eq!(d.players[1].roster.a.hp, Scorch.hp());
            assert!(!d.captured(1));
            play(&mut d, &mut b, 0, Command::default(), 1);
            assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - damage);
            assert_eq!(d.captured(1), damage > 0.);
            assert_eq!(d.players[0].roster.a.total[B], 8.);
            play(&mut d, &mut b, 0, Command::default(), 4);
            near(dist(start, d.players[1].position), range);
            let mut replay = d.clone();
            for state in [&mut d, &mut replay] {
                play(state, &mut b, 0, Command::default(), 8);
                near(dist(start, state.players[1].position), (range + gap) * 0.5);
                play(state, &mut b, 0, Command::default(), 8);
                near(dist(start, state.players[1].position), gap);
                assert!(!state.captured(1));
                assert_eq!(state.players[1].roster.a.hp, Scorch.hp() - damage);
                if damage > 0. {
                    let c = state.players[0].roster.varek.cast.unwrap();
                    near(dist(c.goal, state.players[1].position), 0.);
                    assert!(c.hit);
                }
                play(state, &mut b, 0, at(L, victim), 1);
                assert_eq!(state.players[0].roster.a.uses[L], 1);
            }
            assert_eq!(d.signature(), replay.signature());
        }
    }
}

#[test]
fn varek_snare_stops_on_first_enemy_in_a_lane_and_can_reel_a_minion() {
    let (mut d, mut b) = game(
        [Varek, Scorch, Saya, Elder],
        true,
        [[-415., 0.], O, [-318., 0.], [-102., 0.]],
    );
    let [start, far, ally, ..] = d.players.each_ref().map(|f| f.position);
    let mut minion = d.clone();
    play(&mut d, &mut b, 0, at(B, far), 34);
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp());
    assert_eq!(d.players[2].roster.a.hp, Saya.hp());
    assert_eq!(d.players[2].position, ally);
    assert_eq!(d.players[3].roster.a.hp, Elder.hp() - 16.);
    near(dist(start, d.players[3].position), 145.);

    let id = siege::TROOPS * 2 - 1;
    let u = &mut minion.siege.as_mut().unwrap().units[id];
    u.team = 1;
    u.p = add(start, [250., 0.]);
    u.hp = 80.;
    play(&mut minion, &mut b, 0, at(B, far), 34);
    let u = minion.siege.as_ref().unwrap().units[id];
    assert!(u.hp > 0. && u.hp < 80.);
    near(dist(start, u.p), 145.);
    assert_eq!(minion.players[3].roster.a.hp, Elder.hp());
}

#[test]
fn varek_snare_interrupts_a_live_dash_and_releases_on_cover_stun_or_swap() {
    let (mut d, mut b) = game([Varek; 2], false, [[-398., 0.], O]);
    let start = d.players[0].position;
    play(&mut d, &mut b, 0, at(B, HOME), 5);
    play(&mut d, &mut b, 1, at(SHIFT, start), 9);
    assert!(d.players[1].position[0] < HOME[0]);
    assert_eq!(d.players[1].roster.a.hp, Varek.hp() - 16.);
    assert!(d.players[1].roster.varek.cast.is_none());
    assert!(d.captured(1));
    play(&mut d, &mut b, 1, switch_to(Saya), 5);
    assert_eq!(d.players[1].roster.hero(), Varek);
    for cancel in 0..3 {
        let mut state = d.clone();
        let prior = state.players[1].position;
        match cancel {
            0 => pillar(&mut state.players[0], add(start, [170., 0.])),
            1 => state.players[1].roster.a.foes[0].stun = 0.3,
            _ => play(&mut state, &mut b, 0, switch_to(Saya), 1),
        }
        play(&mut state, &mut b, 0, Command::default(), 18);
        assert!(!state.captured(1));
        assert!(dist(prior, state.players[1].position) < 6.);
    }
}

#[test]
fn varek_parry_or_cover_prevents_snare_and_miss_releases_at_frame_28() {
    for blocked in [true, false] {
        let (mut d, mut b) = game([Varek, Saya], false, [[-290., 0.], O]);
        let start = d.players[0].position;
        if blocked {
            pillar(&mut d.players[0], add(start, [145., 0.]));
        } else {
            play(&mut d, &mut b, 1, at(E, start), 1);
        }
        play(&mut d, &mut b, 0, at(B, HOME), 28);
        assert_eq!(d.players[1].roster.a.hp, Saya.hp());
        assert_eq!(d.players[1].roster.swallow.parries, (!blocked) as u32);
        assert!(!d.captured(1));
        assert!(!d.players[0].roster.varek.cast.unwrap().hit);
        play(&mut d, &mut b, 0, at(L, HOME), 1);
        assert_eq!(d.players[0].roster.a.uses[L], 1);
    }
}

#[test]
fn varek_pursuit_can_bridge_lash_two_to_three_with_one_or_two_dashes() {
    for count in 1..=2 {
        let (mut d, mut b) = game([Varek, Scorch], false, [[-120., 0.], O]);
        let start = d.players[0].position;
        play(&mut d, &mut b, 0, whip(false, O), 50);
        assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 32.);
        play(&mut d, &mut b, 0, whip(true, [0., 1.]), 1);
        play(&mut d, &mut b, 0, whip(count == 2, [0., -1.]), 1);
        play(&mut d, &mut b, 0, whip(false, O), count * 17 - 2);
        near(
            dist(start, d.players[0].position),
            if count == 2 { 0. } else { 210. },
        );
        assert_eq!(d.players[0].roster.a.uses[SHIFT], count as u32);
        assert_eq!(d.players[0].roster.a.uses[L], 2);
        play(&mut d, &mut b, 0, whip(false, O), 22);
        assert_eq!(d.players[0].roster.a.uses[L], 3);
        assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 56.);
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
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 56.);
}

#[test]
fn varek_pursuit_resumes_a_tapped_lash_exactly_once_and_can_be_rooted_midair() {
    let (mut d, mut b) = game([Varek, Scorch], false, [[-395., 0.], O]);
    play(&mut d, &mut b, 0, at(L, HOME), 22);
    play(&mut d, &mut b, 0, at(SHIFT, HOME), 19);
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp());
    play(&mut d, &mut b, 0, Command::default(), 1);
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 15.);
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
    play(&mut d, &mut b, 0, Command::default(), 265);
    assert_eq!(d.players[0].roster.a.charges[SHIFT], Some(0));
    play(&mut d, &mut b, 0, Command::default(), 1);
    assert_eq!(d.players[0].roster.a.charges[SHIFT], Some(1));
    play(&mut d, &mut b, 0, Command::default(), 299);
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
        assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 32.);
        play(&mut d, &mut b, 0, strike(true, [1., 0.]), 1);
        play(&mut d, &mut b, 0, strike(false, O), 16);
        near(d.players[0].position[0], start[0] + 210.);
        near(dist(victim, d.players[1].position), 0.);
        assert!(!d.players[0].roster.a.immune);
        assert!(!d.players[0].roster.a.crossing);
        play(&mut d, &mut b, 0, strike(false, O), 22);
        assert_eq!(d.players[0].roster.a.uses[L], 3);
        assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 56.);
    }
}
