use super::*;
use crate::tests::art;
use std::collections::VecDeque;
use sync::Simulation;

type Four = Contest<4>;
const HEROES4: [Hero; 4] = [Scorch, Bekonto, Abaraku, StarBoy];

#[test]
fn team_picks_are_unique_at_start_during_switches_and_on_rematch() {
    fn check<const N: usize>(heroes: [Hero; N]) {
        let mut invalid = heroes;
        invalid[N - 1] = heroes[1];
        assert!(Simulation::on_map(art(), invalid, 0, true).is_err());
        let mut sim = Simulation::on_map(art(), heroes, 0, true).unwrap();
        let d = &mut sim.view;
        let last = *HEROES.last().unwrap();
        let swap = |hero| Command {
            buttons: SWITCH | (hero as u16 + 1),
            ..Default::default()
        };
        // All players press the same shortcut at once. Each team gets one copy.
        d.step(&mut sim.boards, art(), [swap(last); N]);
        let mut expected = heroes;
        expected[..2].fill(last);
        for p in &d.players[2..] {
            assert!(p.roster.a.notice > 0.);
            assert_eq!(p.roster.a.last, HERO_TAKEN);
        }
        assert_eq!(d.players.each_ref().map(|p| p.roster.hero()), expected);
        d.phase = Phase::Live(LIMIT);
        d.players[N - 2].roster.a.hp = 0.;
        let mut input = [Command::default(); N];
        input[0] = swap(heroes[N - 2]);
        input[N - 1] = swap(last);
        d.step(&mut sim.boards, art(), input);
        assert_eq!(d.players.each_ref().map(|p| p.roster.hero()), expected);
        d.phase = Phase::Won(0);
        d.step(&mut sim.boards, art(), [Command::vote(Scorch); N]);
        assert_eq!(d.phase, Phase::Ready(READY));
        assert_eq!(d.players.each_ref().map(|p| p.roster.hero()), heroes);
    }
    check([Scorch, Scorch, Bekonto, Bekonto]);
    check([Scorch, Scorch, Bekonto, Bekonto, Elder, Elder]);
    let mut ffa = Simulation::on_map(art(), [Scorch; 4], 0, false).unwrap();
    ffa.view.phase = Phase::Won(0);
    ffa.view
        .step(&mut ffa.boards, art(), [Command::vote(Elder); 4]);
    assert_eq!(
        ffa.view.players.each_ref().map(|p| p.roster.hero()),
        [Elder; 4]
    );
}

fn staged(heroes: [Hero; 4], twin: bool) -> (Four, Stages<4>) {
    let (mut d, b) = Four::new(art(), heroes).unwrap();
    if twin {
        d.set_siege();
    }
    let center = if twin {
        siege::at(0., siege::ROAD)
    } else {
        HOME
    };
    d.stage([[-90., -33.], [90., -33.], [-90., 33.], [90., 33.]].map(|v| add(center, v)));
    d.phase = Phase::Live(LIMIT);
    (d, b)
}

fn aim(from: V, to: V, tick: usize) -> Command {
    let mut keys = Keys {
        primary: tick.is_multiple_of(30),
        ..Default::default()
    };
    keys.hero.attack_held = tick < 90;
    Command::from_keys(&keys, 0., Some(towards(from, to)), Some(to), true)
}

#[test]
fn each_kit_hits_the_second_enemy_in_both_modes_without_harming_allies() {
    for siege in [false, true] {
        let middle = if siege {
            siege::at(0., siege::ROAD)
        } else {
            HOME
        };
        for h in HEROES {
            let (mut d, mut boards) = staged([h, Colossus, Colossus, Colossus], siege);
            let ally = if siege { [24., 0.] } else { [-328., -12.] };
            d.stage([[0., 0.], [328., 0.], ally, [54., 0.]].map(|v| add(middle, v)));
            let slot = if siege {
                siege::Target::Hero(3).slot()
            } else {
                2
            };
            assert_eq!(enemy_slot(0, 3, siege), Some(slot));
            for t in 0..107 {
                let mut actions = [Command::default(); 4];
                actions[0] = aim(d.players[0].position, d.players[3].position, t);
                if t == 0 {
                    assert_eq!(
                        actions[0].lock(0, d.players[0].position, &d.snapshot(), siege),
                        Some(slot)
                    );
                }
                d.step(&mut boards, art(), actions);
            }
            assert!(
                d.players[3].roster.a.hp < Colossus.hp(),
                "missed slot {slot} with {h:?} on twin={siege}"
            );
            assert_eq!(
                d.players[2].roster.a.hp,
                Colossus.hp(),
                "friendly fire / extra target {h:?} on twin={siege}"
            );
            if siege {
                assert_eq!(enemy_slot(0, 2, siege), None);
            }
        }
    }
}

#[test]
fn free_for_all_elimination_waits_for_last_survivor_including_p3_or_p4() {
    for win in 0..4 {
        let (mut d, mut b) = staged(HEROES4, false);
        for round in 1..=2 {
            d.phase = Phase::Live(LIMIT);
            for offset in 1..=3 {
                d.players[(win + offset) % 4].roster.a.hp = 0.;
                d.step(&mut b, art(), [Command::default(); 4]);
                if offset != 3 {
                    assert!(matches!(d.phase, Phase::Live(_)));
                }
            }
            assert_eq!(d.phase, Phase::Finish(FINISH, win as u8));
            assert_eq!(d.score[win], round);
            for _ in 0..FINISH {
                d.step(&mut b, art(), [Command::default(); 4]);
            }
        }
        assert_eq!(d.phase, Phase::Won(win as u8));
        for n in 0..4 {
            let mut input = [Command::default(); 4];
            input[n] = Command::vote(HEROES4[3 - n]);
            d.step(&mut b, art(), input);
            if n < 3 {
                assert!(matches!(d.phase, Phase::Won(_)));
            }
        }
        assert_eq!(d.phase, Phase::Ready(READY));
        assert_eq!(d.score, [0; 4]);
        for i in 0..4 {
            assert_eq!(d.players[i].roster.hero(), HEROES4[3 - i]);
        }
    }
}
#[test]
fn a_timeout_compares_health_percentages_and_uses_a_distinct_draw_marker() {
    let (mut d, mut b) = staged([Colossus, Scorch, StarBoy, Scorch], false);
    for f in &mut d.players {
        f.roster.a.hp = f.roster.hero().hp() * 0.5;
    }
    d.phase = Phase::Live(1);
    d.step(&mut b, art(), [Command::default(); 4]);
    assert_eq!(d.phase, Phase::Finish(FINISH, 4));
    assert_eq!(d.score, [0; 4]);
    d.players[3].roster.a.hp = Scorch.hp() * 0.51;
    d.phase = Phase::Live(1);
    d.step(&mut b, art(), [Command::default(); 4]);
    assert_eq!(d.phase, Phase::Finish(FINISH, 3));
}

#[test]
fn simultaneous_hits_from_different_seats_use_one_shield_and_do_not_spill() {
    for siege in [true, false] {
        let (mut d, mut b) = staged(HEROES4, siege);
        d.step(&mut b, art(), [Command::default(); 4]);
        d.players[3].roster.a.shield = 10.;
        for (i, power) in [(0, 13.), (2, 27.)] {
            let slot = enemy_slot(i, 3, siege).unwrap();
            d.players[i].roster.a.hit(slot, power, SUN);
        }
        d.substep(&mut b, true);
        assert_eq!(d.players[3].roster.a.shield, 0.);
        assert_eq!(d.players[3].roster.a.hp, StarBoy.hp() - 30.);
        assert_eq!(d.labels[3].source, Some(2));
        for p in &d.players[..3] {
            assert_eq!(p.roster.a.hp, p.roster.hero().hp());
        }
        d.substep(&mut b, true);
        assert_eq!(d.players[3].roster.a.hp, StarBoy.hp() - 30.);
    }
}
#[test]
fn both_enemy_locks_remain_stable_when_the_first_is_eliminated() {
    let (mut d, mut b) = staged([Bekonto, Scorch, StarBoy, Colossus], false);
    d.stage([[-140., 0.], [-120., -165.], [-133., 190.], [150., 0.]].map(|v| add(HOME, v)));
    for t in 0..70 {
        if t == 12 {
            d.players[1].roster.a.hp = 0.;
        }
        let mut input = [Command::default(); 4];
        if t < 15 {
            input[0] = aim(d.players[0].position, d.players[3].position, t);
        } else {
            input[0] = aim(d.players[0].position, d.players[2].position, 102);
        }
        d.step(&mut b, art(), input);
    }
    assert!(d.players[3].roster.a.hp < Colossus.hp());
    assert_eq!(d.players[2].roster.a.hp, StarBoy.hp());
    assert_eq!(d.players[0].roster.a.foes[0].p, ABSENT);
    assert_eq!(d.players[0].roster.a.foes[2].p, d.players[3].position);
}
#[test]
fn teammates_who_fall_either_side_of_a_minute_have_independent_countdowns() {
    let (mut d, mut b) = staged(HEROES4, true);
    d.siege.as_mut().unwrap().time = 60 * 60 - 2;
    d.players[0].roster.a.hp = 0.;
    d.step(&mut b, art(), [Command::default(); 4]);
    d.players[2].roster.a.hp = 0.;
    d.step(&mut b, art(), [Command::default(); 4]);
    assert_eq!(
        d.siege.as_ref().unwrap().respawn,
        [12 * 60 - 1, 0, 13 * 60, 0]
    );
    d.reset_round();
    let map = d.siege.as_ref().unwrap();
    assert_eq!(map.time, 0);
    assert_eq!(map.respawn, [0; 4]);
}

#[test]
fn each_lane_has_two_enemies_respawns_are_independent_and_the_core_decides_the_team() {
    for team in 0..2 {
        let (mut d, mut b) = staged(HEROES4, true);
        let gone = team + 2;
        d.players[gone].roster.a.hp = 0.;
        d.step(&mut b, art(), [Command::default(); 4]);
        assert!(d.siege.as_ref().unwrap().down(gone));
        assert!(!d.siege.as_ref().unwrap().down(team));
        assert!(matches!(d.phase, Phase::Live(_)));
        d.siege.as_mut().unwrap().respawn[gone] = 1;
        d.step(&mut b, art(), [Command::default(); 4]);
        assert_eq!(d.players[gone].roster.a.hp, HEROES4[gone].hp());
        assert_eq!(
            d.players[gone].position,
            siege::Battlefield::<4>::spawn_point(gone)
        );
        assert_eq!(d.siege.as_ref().unwrap().safe[team], 0);
        assert!(d.siege.as_ref().unwrap().safe[gone] > 0);
        d.siege.as_mut().unwrap().posts[siege::CORE + team * siege::PER_SIDE].hp = 0.;
        for _ in 0..=FINISH {
            d.step(&mut b, art(), [Command::default(); 4]);
        }
        assert_eq!(d.phase, Phase::Won((1 - team) as u8));
        d.step(&mut b, art(), HEROES4.map(Command::vote));
        assert_eq!(d.phase, Phase::Ready(READY));
        assert!(d.siege.as_ref().unwrap().winner().is_none());
    }
}

#[test]
fn already_received_inputs_are_visible_while_one_guest_is_late() {
    let mut game = Simulation::<4>::on_map(art(), HEROES4, 0, false).unwrap();
    game.view.phase = Phase::Live(LIMIT);
    game.confirmed.phase = Phase::Live(LIMIT);
    let at = game.confirmed.players[1].position;
    let cmd = Command {
        mv: [-127, 0],
        ..Default::default()
    };
    let packet = game.submit(Command::default()).unwrap();
    let mut other = packet;
    other[14] = cmd.mv[0] as u8;
    game.reconcile(art()).unwrap();
    game.receive(1, other).unwrap();
    game.receive(2, packet).unwrap();
    game.reconcile(art()).unwrap();
    assert_eq!(game.confirmed.frame, 0);
    assert_eq!(game.view.frame, 1);
    assert_ne!(game.view.players[1].position, at);
    let prediction = game.view.signature();
    game.receive(3, packet).unwrap();
    game.reconcile(art()).unwrap();
    assert_eq!(game.confirmed.signature(), prediction);
    assert!(game.receive(0, packet).is_err());
    assert!(game.receive(4, packet).is_err());
    assert!(game.receive(3, packet).is_err());
}

#[test]
fn four_clients_with_unequal_latency_match_an_unpredicted_game_on_both_maps() {
    check_latency(HEROES4);
    check_latency([Elder, Elder, Bekonto, Scorch]);
}
#[test]
fn six_clients_with_unequal_latency_match_the_two_lane_simulation() {
    let heroes = [Scorch, Saya, Kumbaba, Abaraku, Elder, StarBoy];
    assert!(Simulation::<6>::on_map(art(), heroes, 0, false).is_err());
    check_latency(heroes);
}
fn check_latency<const N: usize>(heroes: [Hero; N]) {
    let skills = [Q, C, E, JUMP, B, SHIFT];
    for twin in [false, true].into_iter().filter(|&twin| twin || N <= 4) {
        let mut peers = Vec::new();
        for local in 0..N {
            peers.push(Box::new(
                Simulation::<N>::on_map(art(), heroes, local, twin).unwrap(),
            ));
        }
        let (mut original, mut boards) = Contest::<N>::new(art(), heroes).unwrap();
        if twin {
            original.set_siege();
        }
        let mut queues: [[VecDeque<Packet>; N]; N] =
            std::array::from_fn(|_| std::array::from_fn(|_| VecDeque::new()));
        let frames = if N == 6 { 225 } else { 490 };
        for frame in 0..frames {
            let input = std::array::from_fn(|i| {
                if twin && frame == 40 + i as u32 * 7 {
                    return Command::learn(skills[i]);
                }
                let mut c = Command {
                    buttons: LOCK,
                    mv: [
                        if i & 1 == 0 { 127 } else { -127 },
                        if i > 1 { -36 } else { 36 },
                    ],
                    ..Default::default()
                };
                if frame % 41 == i as u32 * 7 {
                    c.buttons |= 1 << L;
                }
                if frame % 143 == i as u32 * 13 {
                    c.buttons |= 1 << E;
                }
                if frame % 196 == i as u32 * 37 {
                    c.buttons |= 1 << C;
                }
                if heroes[i] == Elder && frame == 178 && !twin {
                    c.buttons |= 1 << R;
                }
                if frame == 325 && i > 1 {
                    c = Command {
                        buttons: SWITCH | if i == 2 { 1 } else { 4 },
                        ..Default::default()
                    };
                }
                c
            });
            original.step(&mut boards, art(), input);
            for i in 0..N {
                let packet = peers[i].submit(input[i]).unwrap();
                for (j, queue) in queues.iter_mut().enumerate() {
                    if i != j {
                        queue[i].push_back(packet);
                    }
                }
            }
            for (j, peer) in peers.iter_mut().enumerate() {
                for (i, queue) in queues[j].iter_mut().enumerate() {
                    let delay = ((i * 3 + j * 7 + frame as usize % 4) % 13) + 1;
                    while queue.len() > delay {
                        peer.receive(i, queue.pop_front().unwrap()).unwrap();
                    }
                }
                peer.reconcile(art()).unwrap();
                assert_eq!(peer.view.frame, frame + 1);
            }
        }
        for (j, peer) in peers.iter_mut().enumerate() {
            for (i, queue) in queues[j].iter_mut().enumerate() {
                for packet in queue.drain(..) {
                    peer.receive(i, packet).unwrap();
                }
            }
            peer.reconcile(art()).unwrap();
            assert_eq!(peer.view.signature(), original.signature());
            assert_eq!(peer.confirmed.signature(), original.signature());
            if let Some(map) = peer.confirmed.siege.as_ref() {
                for (i, key) in skills.into_iter().take(N).enumerate() {
                    assert!(map.progress[i].has(key) && map.progress[i].points() == 0);
                }
            }
        }
    }
}
