//! A caught defender cannot change the outcome by mashing escape buttons.
//! Compare against the same cast on an idle player so the finisher can still
//! move or launch the victim without being mistaken for voluntary movement.
use super::*;
use crate::tests::art;

fn skill(slot: usize) -> Keys {
    let mut keys = Keys {
        secondary: slot == R,
        ..Default::default()
    };
    keys.hero.giant = slot == C;
    keys.skills[1] = slot == E;
    keys
}

fn escape(t: usize) -> Command {
    let mut keys = Keys {
        mv: [0., 1.],
        ..Default::default()
    };
    match t % 8 {
        0 => keys.hero.dash = true,
        1 => keys.hero.jump = true,
        2 => keys.hero.choose = Colossus as u8 + 1,
        3 => keys.skills[0] = true,
        4 => keys.secondary = true,
        5 => keys.primary = true,
        6 => keys.hero.attack_held = true,
        _ => {}
    }
    Command::from_keys(&keys, 0., Some([0., 1.]), None, false)
}

// Subtracting fractional cuts from a hero's HP rounds each hit separately.
fn assert_damage(actual: f32, expected: f32) {
    assert!((actual - expected).abs() < 0.001, "{actual} != {expected}");
}

fn captured<const N: usize>(
    heroes: [Hero; N],
    spawn: [V; N],
    slot: usize,
    caught: usize,
    hits: &[f32],
    twin: bool,
) {
    let (mut game, mut boards) = Contest::new(art(), heroes).unwrap();
    if twin {
        game.set_siege();
        game.siege
            .as_mut()
            .unwrap()
            .progress
            .fill(Progress::complete());
    }
    game.stage(spawn);
    game.phase = Phase::Live(LIMIT);
    let mut idle = game.clone();
    let victim = N - 1;
    let cast = skill(slot);
    let opener = Command::from_keys(
        &cast,
        0.,
        Some(towards(spawn[0], spawn[victim])),
        Some(spawn[victim]),
        true,
    );
    let mut damage = Vec::new();
    for frame in 0..160 {
        let mut commands = [Command::default(); N];
        commands[0] = if frame == 0 || (slot == E && frame == caught) {
            opener
        } else {
            opener.hold()
        };
        if N == 4 && frame == caught {
            // P2 has the same hero as P4 but is outside the attack.
            commands[1] = escape(0);
        }
        idle.step(&mut boards, art(), commands);
        if frame >= caught {
            commands[victim] = escape(frame - caught);
        }
        let before = game.players[victim].roster.a.hp;
        game.step(&mut boards, art(), commands);
        let p = &game.players[victim];
        let reference = &idle.players[victim];
        assert_eq!(p.roster.hero(), Bekonto, "switched on frame {frame}");
        assert_eq!(p.action_counts(), [0; 8], "acted on frame {frame}");
        assert_eq!(p.position, reference.position, "moved on frame {frame}");
        assert_eq!(p.roster.height(), reference.roster.height());
        assert_eq!(p.roster.a.hp, reference.roster.a.hp);
        if p.roster.a.hp < before {
            damage.push(before - p.roster.a.hp);
            assert_eq!(game.labels[victim].source, Some(0));
            if damage.len() == hits.len() {
                break;
            }
        }
    }
    assert_eq!(damage.len(), hits.len());
    for (actual, &expected) in damage.into_iter().zip(hits) {
        assert_damage(actual, expected);
    }
    assert_damage(
        Bekonto.hp() - game.players[victim].roster.a.hp,
        hits.iter().sum(),
    );
    if N == 4 {
        assert_eq!(game.players[1].action_counts()[SHIFT], 1);
        assert!(dist(game.players[1].position, spawn[1]) > 50.);
        for i in [1, 2] {
            assert_eq!(game.players[i].roster.a.hp, heroes[i].hp());
        }
    }

    // Let the authored knockdown and get-up play. Suppressed inputs must
    // not fire afterwards. Fresh movement, roll and switch must all work.
    for _ in 0..96 {
        game.step(&mut boards, art(), [Command::default(); N]);
    }
    assert_eq!(game.players[victim].roster.hero(), Bekonto);
    assert_eq!(game.players[victim].action_counts(), [0; 8]);
    let landed = game.players[victim].position;
    let mut commands = [Command::default(); N];
    commands[victim] = escape(7);
    for _ in 0..12 {
        game.step(&mut boards, art(), commands);
    }
    assert!(game.players[victim].position[1] > landed[1] + 5.);
    commands[victim] = escape(0);
    game.step(&mut boards, art(), commands);
    assert_eq!(game.players[victim].action_counts()[SHIFT], 1);
    commands[victim] = escape(2);
    game.step(&mut boards, art(), commands);
    assert_eq!(game.players[victim].roster.hero(), Colossus);
}

fn positions() -> [V; 2] {
    [add(HOME, [-80., 0.]), add(HOME, [80., 0.])]
}

#[test]
fn parried_star_boy_openers_do_not_cancel_simultaneous_damage() {
    for (slot, frame) in [(C, 10), (R, 11)] {
        for parry in [false, true] {
            let (mut game, mut boards) =
                Contest::new(art(), [StarBoy, Colossus, Kumbaba, Scorch]).unwrap();
            let [from, to] = positions();
            game.stage([from, add(HOME, [0., 200.]), to, add(HOME, [0., -200.])]);
            game.phase = Phase::Live(LIMIT);
            let cast = Command::from_keys(&skill(slot), 0., Some([1., 0.]), None, false);
            let mut block = Keys::default();
            block.hero.guard_held = parry;
            block.skills[2] = parry;
            let guard = Command::from_keys(&block, 0., Some([-1., 0.]), None, false);
            for n in 0..frame - 1 {
                let mut keys = [Command::default(); 4];
                keys[0] = if n == 0 { cast } else { cast.hold() };
                keys[2] = if n == 0 { guard } else { guard.hold() };
                game.step(&mut boards, art(), keys);
            }
            // Both beams open on the second combat substep of their input frame.
            for (i, cmd) in [
                cast.hold(),
                Command::default(),
                guard.hold(),
                Command::default(),
            ]
            .iter()
            .enumerate()
            {
                game.players[i].begin_action(&mut boards.boards[i], art(), &cmd.keys());
            }
            game.substep(&mut boards, true);
            assert!(!game.captured(2));
            assert_eq!(game.players[2].ward.guarding(), parry);
            let blast = Strike::blow([0., -1.], 3, 110., 1300.);
            game.players[1].roster.a.dealt.add(12., blast);
            game.substep(&mut boards, true);
            let hp = game.players[0].roster.a.hp;
            assert_eq!(game.captured(2), !parry);
            assert_eq!(game.players[0].roster.a.immune, !parry);
            assert_eq!(hp, StarBoy.hp() - if parry { 12. } else { 0. });
            assert_eq!(game.players[0].roster.tumbling(), parry);
        }
    }
}

#[test]
fn star_boy_openers_catch_near_misses_on_either_side_without_a_target_lock() {
    for slot in [C, R] {
        for offset in [-25.5_f32, -24.5, 24.5, 25.5] {
            let (mut game, mut boards) = Duel::new(art(), [StarBoy, Bekonto]).unwrap();
            let [from, to] = positions();
            game.stage([from, add(to, [0., offset])]);
            game.phase = Phase::Live(LIMIT);
            let cast = Command::from_keys(&skill(slot), 0., Some([1., 0.]), None, false);
            for frame in 0..12 {
                let cmd = if frame == 0 { cast } else { cast.hold() };
                game.step(&mut boards, art(), [cmd, Command::default()]);
            }
            assert_eq!(game.players[0].roster.a.immune, offset.abs() < 25.);
            assert_eq!(
                game.captured(1),
                offset.abs() < 25.,
                "slot {slot}, offset {offset}"
            );
        }
    }
}

#[test]
fn colossus_cannot_launch_star_boy_until_the_finishing_hit() {
    for (slot, damage) in [(C, 35.), (R, 90.)] {
        let (mut game, mut boards) =
            Contest::new(art(), [StarBoy, Colossus, Bekonto, Scorch]).unwrap();
        let [from, to] = positions();
        game.stage([from, add(HOME, [0., 200.]), to, add(HOME, [0., -200.])]);
        game.phase = Phase::Live(LIMIT);
        let cast = Command::from_keys(&skill(slot), 0., Some([1., 0.]), None, false);
        let mut protected = false;
        let blast = Strike::blow([0., -1.], 3, 110., 1300.);
        for frame in 0..135 {
            let mut keys = [Command::default(); 4];
            keys[0] = if frame == 0 { cast } else { cast.hold() };
            // Player 1 is an independent attacker. Player 2 is held.
            if game.captured(2) {
                protected = true;
                game.players[1].roster.a.dealt.add(12., blast);
            }
            game.step(&mut boards, art(), keys);
            assert_eq!(game.players[0].roster.a.hp, StarBoy.hp());
            assert!(!game.players[0].roster.tumbling());
            if protected && !game.captured(2) {
                break;
            }
        }
        assert!(protected && !game.captured(2));
        assert_eq!(game.players[2].roster.a.hp, Bekonto.hp() - damage);
        game.players[1].roster.a.dealt.add(12., blast);
        game.step(&mut boards, art(), [Command::default(); 4]);
        assert_eq!(game.players[0].roster.a.hp, StarBoy.hp() - 12.);
    }
}

#[test]
fn light_volley_holds_from_the_beam_through_the_kick() {
    captured([StarBoy, Bekonto], positions(), C, 11, &[35.], false);
}

#[test]
fn vine_keeps_bekonto_held_through_the_poison_and_emergence() {
    captured([Elder, Bekonto], positions(), E, 36, &[3., 20.], false);
}

#[test]
fn divine_punishment_holds_for_all_four_hits() {
    captured(
        [StarBoy, Bekonto],
        positions(),
        R,
        12,
        &[15., 20., 20., 35.],
        false,
    );
}

#[test]
fn divine_punishment_deals_ninety_damage_on_the_original_beats() {
    let (mut game, mut boards) = Duel::new(art(), [StarBoy, Bekonto]).unwrap();
    game.stage(positions());
    game.phase = Phase::Live(LIMIT);
    let cast = Command::from_keys(&skill(R), 0., Some([1., 0.]), None, false);
    let mut hits = Vec::new();
    for frame in 1..=150 {
        let before = game.players[1].roster.a.hp;
        let attack = if frame == 1 { cast } else { cast.hold() };
        game.step(&mut boards, art(), [attack, Command::default()]);
        let damage = before - game.players[1].roster.a.hp;
        if damage > 0. {
            hits.push((frame, damage));
        }
    }
    assert_eq!(hits, [(30, 15.), (54, 20.), (81, 20.), (120, 35.)]);
    assert_eq!(Bekonto.hp() - game.players[1].roster.a.hp, 90.);
}

#[test]
fn flurry_holds_from_target_acquisition_through_the_fifth_cut() {
    captured(
        [Kumbaba, Bekonto],
        positions(),
        R,
        9,
        &[10.35, 10.35, 10.35, 10.35, 20.7],
        false,
    );
}

#[test]
fn twin_gates_divine_punishment_holds_p4_but_not_p2_or_the_ally_in_its_path() {
    captured(
        [StarBoy, Bekonto, Colossus, Bekonto],
        [
            siege::at(-80., siege::ROAD),
            siege::at(-90., -siege::ROAD),
            siege::at(0., siege::ROAD),
            siege::at(80., siege::ROAD),
        ],
        R,
        12,
        &[15., 20., 20., 35.],
        true,
    );
}

#[test]
fn an_active_dodge_can_avoid_the_opener_but_startup_is_interrupted() {
    for (hero, slot, beam) in [(StarBoy, C, 10_usize), (StarBoy, R, 11), (Kumbaba, R, 9)] {
        for early in [true, false] {
            let (mut game, mut boards) = Duel::new(art(), [hero, Bekonto]).unwrap();
            game.stage(positions());
            game.phase = Phase::Live(LIMIT);
            let k = skill(slot);
            let cast = Command::from_keys(&k, 0., Some([1., 0.]), None, false);
            let mut roll = Keys {
                mv: [1., 0.],
                ..Keys::default()
            };
            roll.hero.dash = true;
            let roll = Command::from_keys(&roll, 0., None, None, false);
            let mut held = false;
            for frame in 0..138 {
                let trigger = if early {
                    beam.saturating_sub(10)
                } else {
                    beam - 2
                };
                let input = if frame == trigger {
                    roll
                } else {
                    Command::default()
                };
                let attack = if frame == 0 { cast } else { cast.hold() };
                game.step(&mut boards, art(), [attack, input]);
                held |= game.captured(1);
            }
            assert_eq!(held, !early, "{hero:?} {slot} early={early}");
            let expected = match (hero, slot) {
                _ if early => 0.,
                (Kumbaba, R) => 62.1,
                (StarBoy, C) => 35.,
                _ => 90.,
            };
            assert_damage(Bekonto.hp() - game.players[1].roster.a.hp, expected);
            assert!(!game.captured(1));
        }
    }
}

#[test]
fn flurry_commits_through_windup_cuts_and_recovery_even_when_the_caster_tries_to_switch() {
    let (mut game, mut boards) = Duel::new(art(), [Kumbaba, Bekonto]).unwrap();
    game.stage(positions());
    game.phase = Phase::Live(LIMIT);
    let cast = Command::from_keys(&skill(R), 0., Some([1., 0.]), None, false);
    let mut hits = vec![];
    for frame in 0..98 {
        let input = if frame == 0 { cast } else { escape(frame) };
        let before = game.players[1].roster.a.hp;
        game.step(&mut boards, art(), [input, Command::default()]);
        assert_eq!(game.players[0].roster.hero(), Kumbaba);
        if frame <= 8 {
            assert_eq!(game.captured(1), frame == 8, "150 ms windup, frame {frame}");
        }
        if game.players[1].roster.a.hp < before {
            hits.push(frame);
        }
    }
    assert_eq!(hits.len(), 5);
    assert_damage(Bekonto.hp() - game.players[1].roster.a.hp, 62.1);
    assert_eq!(game.players[0].action_counts(), [0, 0, 0, 0, 0, 1, 0, 0]);
    assert!(!game.players[0].ward.flurry_active());
    game.step(&mut boards, art(), [escape(2), Command::default()]);
    assert_eq!(game.players[0].roster.hero(), Colossus);
}

#[test]
fn switching_out_the_caster_releases_the_target_immediately() {
    for (hero, slot, frames) in [(StarBoy, C, 12), (StarBoy, R, 16), (Elder, E, 39)] {
        let (mut game, mut boards) = Duel::new(art(), [hero, Bekonto]).unwrap();
        game.stage(positions());
        game.phase = Phase::Live(LIMIT);
        let k = skill(slot);
        let point = (slot == E).then_some(positions()[1]);
        let attack = Command::from_keys(&k, 0., Some([1., 0.]), point, false);
        for n in 0..frames {
            let c = if n == 0 { attack } else { attack.hold() };
            game.step(&mut boards, art(), [c, Command::default()]);
        }
        assert!(game.captured(1));
        game.step(&mut boards, art(), [escape(2), Command::default()]);
        assert!(!game.captured(1));
        game.step(&mut boards, art(), [Command::default(), escape(0)]);
        assert_eq!(game.players[1].action_counts()[SHIFT], 1);
    }
}

#[test]
fn every_hero_loses_control_during_a_confirmed_combo() {
    for victim in HEROES {
        for (hero, slot, hits) in [
            (StarBoy, C, 35.),
            (StarBoy, R, 90.),
            (Kumbaba, R, 62.1),
            (Elder, E, 23.),
        ] {
            let (mut game, mut boards) = Duel::new(art(), [hero, victim]).unwrap();
            game.stage(positions());
            game.phase = Phase::Live(LIMIT);
            let point = (slot == E).then_some(positions()[1]);
            let cast = Command::from_keys(&skill(slot), 0., Some([1., 0.]), point, false);
            let mut duration = 0;
            for frame in 0..135 {
                let attack = if frame == 0 || (slot == E && duration == 0 && game.captured(1)) {
                    cast
                } else {
                    cast.hold()
                };
                let input = if game.captured(1) {
                    duration += 1;
                    escape(duration - 1)
                } else {
                    Command::default()
                };
                game.step(&mut boards, art(), [attack, input]);
                if duration > 0 && !game.captured(1) {
                    break;
                }
            }
            assert!(duration > 0 && !game.captured(1));
            let fighter = &game.players[1];
            assert_eq!(fighter.roster.hero(), victim);
            assert_eq!(fighter.action_counts(), [0; 8]);
            assert_damage(victim.hp() - fighter.roster.a.hp, hits);
        }
    }
}
