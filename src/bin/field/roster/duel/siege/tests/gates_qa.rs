//! Native Twin Gates integration checks. Even and odd seats are opposing teams.
#![cfg(not(target_arch = "wasm32"))]

use super::*;
use crate::roster::duel::kit_tests::at as cast;

const LINEUP: [Hero; 6] = [Scorch, Elder, Varek, Saya, StarBoy, Boran];

#[test]
fn rampage_ends_respawn_protection_before_it_damages_an_enemy() {
    use crate::roster::duel::kit_tests::{game, play};
    let (mut d, mut b) = game([Boran, Scorch], true, [[-90., 0.], [90., 0.]]);
    d.siege.as_mut().unwrap().safe[0] = SAFE;
    let enemy = d.players[1].position;
    play(&mut d, &mut b, 0, cast(SHIFT, enemy), 25);
    assert_eq!(d.players[0].action_counts()[SHIFT], 1);
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 18.);
    assert_eq!(d.siege.as_ref().unwrap().safe[0], 0);
}

#[test]
fn the_hud_stops_showing_accelerated_cooldowns_during_respawn() {
    use crate::roster::duel::kit_tests::{game, play};
    use crate::roster::hud::storm_timer_sample;
    let (mut d, mut b) = game([Boran, Varek], true, [[-350., 0.], [350., 0.]]);
    play(&mut d, &mut b, 0, cast(R, HOME), 90);
    let f = &mut d.players[0];
    assert_eq!(storm_timer_sample(&f.roster), [12., 2., 2.]);
    f.roster.a.hp = 0.;
    f.roster.check_impact(f.position, 0.);
    play(&mut d, &mut b, 0, Command::default(), 61);
    assert!(d.siege.as_ref().unwrap().down(0));
    assert_eq!(storm_timer_sample(&d.players[0].roster), [0., 4., 4.]);
}

fn bots(d: &Contest<6>) -> [Command; 6] {
    let m = d.siege.as_ref().unwrap();
    std::array::from_fn(|i| m.bot(d, i))
}

#[test]
fn silver_storm_six_bots_learn_fight_and_replay_the_same_gate_state() {
    let (mut d, mut boards) = Contest::new(art(), LINEUP).unwrap();
    d.set_siege();
    let start = d.players.each_ref().map(|f| f.position);
    for _ in 0..READY {
        let cmds = bots(&d);
        d.step(&mut boards, art(), cmds);
    }
    assert_eq!(d.phase, Phase::Live(LIMIT));
    let m = d.siege.as_ref().unwrap();
    for (i, slot) in [Q, C, Q, Q, E, C].into_iter().enumerate() {
        assert!(m.progress[i].has(slot), "opening skill, seat {i}");
        assert_eq!(m.progress[i].points(), 0);
    }

    let mut moved = [false; 6];
    let mut acted = [false; 6];
    let mut hurt = false;
    for _ in 0..60 * 30 {
        let cmds = bots(&d);
        d.step(&mut boards, art(), cmds);
        for (i, f) in d.players.iter().enumerate() {
            let a = &f.roster.a;
            assert_eq!(a.hero, LINEUP[i]);
            assert!(f.position.into_iter().all(f32::is_finite));
            assert!(a.cd.iter().all(|t| t.is_finite()));
            assert!(a.hp.is_finite() && a.shield.is_finite() && a.z.is_finite());
            moved[i] |= dist(f.position, start[i]) > 80.;
            acted[i] |= f.action_counts().iter().any(|&count| count > 0);
            hurt |= a.hp < a.max_hp();
        }
    }
    assert_eq!(moved, [true; 6]);
    assert_eq!(acted, [true; 6]);
    assert!(hurt);
    assert_eq!(d.siege.as_ref().unwrap().time, 60 * 30);

    // Re-simulate from a live checkpoint, including the bots' delayed sightings.
    let mut replay = d.clone();
    for _ in 0..120 {
        let cmds = bots(&d);
        let repeated = bots(&replay);
        assert_eq!(cmds, repeated);
        d.step(&mut boards, art(), cmds);
        replay.step(&mut boards, art(), repeated);
        assert_eq!(d.signature(), replay.signature(), "frame {}", d.frame);
    }
}

#[test]
fn silver_storm_down_swaps_keep_ultimate_clock_and_respawn_without_storm() {
    let (mut d, mut boards) = Contest::new(art(), LINEUP).unwrap();
    d.set_siege();
    d.phase = Phase::Live(LIMIT);
    d.siege.as_mut().unwrap().progress[5] = Progress::complete();
    // The highest seat is player-controlled. The other five use live AI.
    let mut tick = |d: &mut Contest<6>, input| {
        let mut cmds = bots(d);
        cmds[5] = input;
        d.step(&mut boards, art(), cmds);
    };
    tick(&mut d, cast(R, HOME));
    for _ in 1..90 {
        tick(&mut d, Command::default());
    }
    assert!(d.players[5].roster.boran.storm_left() > 0.);
    assert_eq!(d.players[5].action_counts()[R], 1);
    let f = &mut d.players[5];
    f.roster.a.hp = 0.;
    f.roster.check_impact(f.position, 0.);
    tick(&mut d, Command::default());
    assert_eq!(d.siege.as_ref().unwrap().respawn[5], BASE_RESPAWN);

    // An ally's pick stays reserved. Enemy picks are legal, including Scorch
    // whose cooldowns live outside the regular roster array.
    for hero in [Elder, Scorch, Varek, StarBoy, Boran] {
        let mut keys = Keys::default();
        keys.hero.choose = hero as u8 + 1;
        let cmd = Command::from_keys(&keys, 0., None, None, false);
        let packet = cmd.encode(d.frame, 0, 0);
        let received = Command::decode(packet, d.frame).unwrap().0;
        let prior = d.players[5].recharge(R).0;
        tick(&mut d, received);
        let f = &d.players[5];
        assert_eq!(f.roster.hero(), if hero == Elder { Boran } else { hero });
        assert_eq!(f.roster.a.hp, 0.);
        assert!(d.siege.as_ref().unwrap().down(5));
        assert!((f.recharge(R).0 - (prior - 1. / 60.)).abs() < 0.001);
    }
    for _ in 5..BASE_RESPAWN {
        tick(&mut d, Command::default());
    }
    let m = d.siege.as_ref().unwrap();
    assert_eq!(m.deaths[5], 1);
    assert!(!m.down(5) && m.safe[5] > 0);
    assert_eq!(m.progress[5].xp, Progress::complete().xp + m.time / 30);
    assert_eq!(m.progress[5].learned, Progress::complete().learned);
    assert_eq!(m.progress[5].points(), 0);
    let f = &d.players[5];
    assert_eq!(f.roster.hero(), Boran);
    assert_eq!(f.roster.a.hp, Boran.hp() * 1.30);
    assert_eq!(f.roster.a.shield, 0.);
    assert_eq!(f.roster.boran.storm_left(), 0.);
    assert_eq!(f.action_counts(), [0; 8]);
    assert!((f.recharge(R).0 - 18.).abs() < 0.05);
    tick(&mut d, cast(R, HOME));
    assert_eq!(d.players[5].action_counts()[R], 0);
    assert_eq!(d.players[5].roster.boran.storm_left(), 0.);
}
