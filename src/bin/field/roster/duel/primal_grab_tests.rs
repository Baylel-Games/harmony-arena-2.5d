use super::kit_tests::{at, game, play};
use super::*;
use crate::boran::motion::{RUN_SPEED, WALK_SPEED};
use crate::tests::art;

fn arena() -> (Contest<3>, Stages<3>) {
    let (mut game, boards) = Contest::new(art(), [Boran, Scorch, Colossus]).unwrap();
    game.stage([HOME, add(HOME, [100., 0.]), add(HOME, [34., 155.])]);
    game.phase = Phase::Live(LIMIT);
    (game, boards)
}

fn grab(aim: V) -> Command {
    let mut keys = Keys::default();
    keys.skills[1] = true;
    Command::from_keys(&keys, 0., Some(aim), None, false)
}

fn click(aim: V) -> Command {
    let mut keys = Keys::default();
    keys.primary = true;
    keys.hero.attack_held = true;
    Command::from_keys(&keys, 0., Some(aim), None, false)
}

#[test]
fn twin_gates_leap_catches_at_the_rim_and_late_in_the_arc() {
    let (start, mut b) = game(
        [Boran, Scorch, Saya, Varek],
        true,
        [[-250., 0.], [165., 0.], [-450., 0.], [470., 0.]],
    );
    let center = add(start.players[0].position, [250., 0.]);
    for (radius, delay, degrees) in [
        (0., 20, 0_f32),
        (120., 25, 20.),
        (150., 0, 0.),
        (165., 9, 40.),
        (165., 30, 0.),
    ] {
        let mut d = start.clone();
        let mut seats = d.players.each_ref().map(|f| f.position);
        seats[1] = add(center, [radius, 0.]);
        d.stage(seats);
        play(&mut d, &mut b, 0, at(C, center), 45 + delay);
        assert!(d.players[1].roster.tumbling());
        let angle = degrees.to_radians();
        play(&mut d, &mut b, 0, grab([angle.cos(), angle.sin()]), 7);
        assert!(
            d.captured(1),
            "radius {radius}, delay {delay}, angle {degrees}"
        );
        assert!(!d.players[1].roster.tumbling());
        play(&mut d, &mut b, 0, click([-1., 0.]), 32);
        assert!(!d.captured(1) && d.players[1].roster.tumbling());
    }
}

#[test]
fn leap_assist_does_not_extend_normal_grab_or_reach_behind_the_caster() {
    let (mut d, mut b) = game([Boran, Scorch], false, [O, [180., 0.]]);
    let mut normal = d.clone();
    play(&mut normal, &mut b, 0, grab([1., 0.]), 14);
    assert!(!normal.captured(1));
    play(&mut d, &mut b, 0, at(C, add(HOME, [40., 0.])), 45);
    assert!(d.players[1].roster.tumbling());
    play(&mut d, &mut b, 0, grab([-1., 0.]), 14);
    assert!(!d.captured(1) && d.players[1].roster.tumbling());
}

#[test]
fn leap_prefers_the_hovered_hero_in_a_group() {
    let (mut d, mut b) = game(
        [Boran, Scorch, Saya, Varek],
        true,
        [[-250., 0.], [75., 24.], [-450., 0.], [160., 0.]],
    );
    let center = add(d.players[0].position, [250., 0.]);
    play(&mut d, &mut b, 0, at(C, center), 60);
    assert!(d.players[1].roster.tumbling() && d.players[3].roster.tumbling());
    let mut keys = Keys::default();
    keys.skills[1] = true;
    let aim = d.players[3].position;
    let cmd = Command::from_keys(&keys, 0., Some([1., 0.]), Some(aim), true);
    play(&mut d, &mut b, 0, cmd, 7);
    assert!(d.captured(3) && !d.captured(1));
}

#[test]
fn primal_leap_can_chain_into_an_air_catch_and_throw() {
    for siege in [false, true] {
        let (mut d, mut b) = game([Boran, Scorch], siege, [[-200., 0.], [90., 0.]]);
        let landing = add(d.players[0].position, [200., 0.]);
        play(&mut d, &mut b, 0, at(C, landing), 45);
        assert!(d.players[1].roster.tumbling());
        play(&mut d, &mut b, 0, grab([1., 0.]), 6);
        assert!(d.players[1].roster.a.z > 0. && !d.captured(1));
        play(&mut d, &mut b, 0, Command::default(), 1);
        assert!(d.captured(1) && !d.players[1].roster.tumbling());
        assert!(d.players[1].roster.a.carried.is_some());
        assert!(d.players[0].position[0] > landing[0] + 30.);
        play(&mut d, &mut b, 0, grab([-1., 0.]), 32);
        assert!(!d.captured(1) && d.players[1].roster.tumbling());
        assert!(d.players[1].roster.a.carried.is_none());
        assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 44.);
        let release = d.players[1].position;
        play(&mut d, &mut b, 0, Command::default(), 8);
        assert!(d.players[1].position[0] < release[0] - 30.);
    }
}

#[test]
fn primal_leap_catch_is_only_for_the_caster_and_only_before_touchdown() {
    let (mut d, mut b) = game(
        [Boran, Scorch, Boran],
        false,
        [[-200., 0.], [80., 0.], [210., 0.]],
    );
    play(&mut d, &mut b, 0, at(C, HOME), 45);
    play(&mut d, &mut b, 2, grab([-1., 0.]), 14);
    assert!(d.players[1].roster.a.z > 0. && !d.captured(1));
    play(&mut d, &mut b, 0, Command::default(), 20);
    assert_eq!(d.players[1].roster.a.z, 0.);
    play(&mut d, &mut b, 0, grab([1., 0.]), 14);
    assert!(d.players[1].roster.tumbling() && !d.captured(1));
    assert_eq!(d.players[1].roster.a.z, 0.);
    for i in [0, 2] {
        assert_eq!(d.players[i].action_counts()[E], 1);
    }
}

#[test]
fn fresh_lmb_during_carry_throws_like_e_without_starting_a_punch() {
    let (mut mouse, mut boards) = arena();
    play(&mut mouse, &mut boards, 0, grab([1., 0.]), 34);
    assert!(mouse.captured(1));
    let mut keyboard = mouse.clone();
    for frame in 0..60 {
        let aim = [0., 1.];
        for (game, press) in [(&mut mouse, click(aim)), (&mut keyboard, grab(aim))] {
            let cmd = if frame == 0 {
                press
            } else {
                Command::default()
            };
            play(game, &mut boards, 0, cmd, 1);
        }
        assert_eq!(mouse.captured(1), frame < 14, "frame {frame}");
        for i in [1, 2] {
            let a = &mouse.players[i];
            let b = &keyboard.players[i];
            assert_eq!(a.position, b.position, "frame {frame}, player {i}");
            assert_eq!(a.roster.a.hp, b.roster.a.hp, "frame {frame}, player {i}");
        }
    }
    assert_eq!(mouse.players[0].action_counts()[L], 0);
    assert_eq!(mouse.players[0].action_counts()[E], 1);
    assert_eq!(mouse.players[1].roster.a.hp, Scorch.hp() - 22. - 16.);
    assert_eq!(mouse.players[2].roster.a.hp, Colossus.hp() - 16.);
}

#[test]
fn lmb_held_from_before_contact_never_auto_throws() {
    let (mut game, mut boards) = arena();
    play(&mut game, &mut boards, 0, grab([1., 0.]), 8);
    let down = click([0., 1.]);
    for frame in 9..=74 {
        let cmd = if frame == 9 { down } else { down.hold() };
        play(&mut game, &mut boards, 0, cmd, 1);
        let holding = (14..74).contains(&frame);
        assert_eq!(game.captured(1), holding, "frame {frame}");
        assert_eq!(
            game.players[0].roster.boran.grab.hold_left().is_some(),
            holding,
            "frame {frame}"
        );
    }
    assert_eq!(game.players[0].action_counts()[L], 0);
    assert_eq!(game.players[0].action_counts()[E], 1);
    assert_eq!(game.players[1].roster.a.hp, Scorch.hp());
    assert_eq!(game.players[1].roster.height(), 0.);
}

#[test]
fn early_recast_locks_the_throw_axis_and_hits_both_enemies_once() {
    let (mut game, mut boards) = arena();
    let cast = grab([1., 0.]);
    for frame in 1..=110 {
        // Turn towards Colossus during the lift, then aim back at the opener.
        let input = match frame {
            1 => cast,
            15 => grab([0., 1.]),
            _ => cast.hold(),
        };
        game.step(
            &mut boards,
            art(),
            [input, Command::default(), Command::default()],
        );
        assert_eq!(game.captured(1), (14..42).contains(&frame), "frame {frame}");
        assert!(!game.captured(2));
        if frame <= 42 {
            let damage = if frame == 42 { 22. } else { 0. };
            assert_eq!(game.players[1].roster.a.hp, Scorch.hp() - damage);
            assert_eq!(game.players[2].roster.a.hp, Colossus.hp());
        }
    }
    assert_eq!(game.players[0].action_counts()[E], 1);
    assert_eq!(game.players[1].roster.a.hp, Scorch.hp() - 22. - 16.);
    assert_eq!(game.players[2].roster.a.hp, Colossus.hp() - 16.);
    for i in [1, 2] {
        assert_eq!(game.labels[i].source, Some(0));
    }
}

#[test]
fn carry_runs_at_full_speed_suppresses_escape_and_drops_unharmed_after_one_second() {
    let (mut game, mut boards) = arena();
    let cast = grab([1., 0.]);
    let mut run = cast.hold();
    run.mv = [0, -127];
    let mut dash = run;
    dash.buttons |= 1 << SHIFT;
    let mut start = HOME;
    for frame in 1..=74 {
        let mut cmd = [Command::default(); 3];
        cmd[0] = if frame == 1 { cast } else { cast.hold() };
        if frame > 14 {
            cmd[0] = run;
            cmd[1] = match frame % 3 {
                0 => dash,
                1 => grab([0., -1.]),
                _ => Command {
                    buttons: SWITCH | (Colossus as u16 + 1),
                    ..Default::default()
                },
            };
        }
        game.step(&mut boards, art(), cmd);
        assert_eq!(game.captured(1), (14..74).contains(&frame), "frame {frame}");
        if frame == 14 {
            start = game.players[0].position;
            assert_eq!(game.players[0].roster.boran.grab.hold_left(), Some(1.));
        } else if frame > 14 {
            let expected = add(start, [0., -RUN_SPEED * (frame - 14) as f32 / 60.]);
            assert!(
                dist(game.players[0].position, expected) < 0.03,
                "frame {frame}"
            );
        }
        let victim = &game.players[1];
        assert_eq!(victim.roster.hero(), Scorch);
        assert_eq!(victim.action_counts(), [0; 8]);
        assert_eq!(victim.roster.a.hp, Scorch.hp());
        if (14..74).contains(&frame) {
            let (_, grip) = game.players[0].roster.boran.carried().unwrap();
            assert!(dist(victim.position, xy(grip.hand)) < 0.03, "frame {frame}");
        }
        if frame == 32 {
            assert!(victim.roster.height() > 20.);
        }
    }
    assert_eq!(game.players[1].roster.height(), 0.);
    game.step(
        &mut boards,
        art(),
        [Command::default(), dash, Command::default()],
    );
    assert_eq!(game.players[1].action_counts()[SHIFT], 1);
}

#[test]
fn carry_walks_at_ctrl_speed_then_stops_as_soon_as_movement_is_released() {
    let (mut game, mut boards) = arena();
    play(&mut game, &mut boards, 0, grab([1., 0.]), 14);
    let start = game.players[0].position;
    let mut keys = Keys::default();
    keys.mv = [1., 0.];
    keys.sprint = true;
    let walk = Command::from_keys(&keys, 0., None, None, false);
    play(&mut game, &mut boards, 0, walk, 30);
    let stopped = game.players[0].position;
    assert!(dist(stopped, add(start, [WALK_SPEED * 0.5, 0.])) < 0.03);
    play(&mut game, &mut boards, 0, Command::default(), 20);
    assert!(game.captured(1));
    assert_eq!(game.players[0].position, stopped);
}

#[test]
fn recast_plants_the_carrier_and_locks_the_throw_opposite_the_run() {
    let (mut game, mut boards) = arena();
    let cast = grab([1., 0.]);
    play(&mut game, &mut boards, 0, cast, 14);
    let start = game.players[0].position;
    let mut run = cast.hold();
    run.mv = [127, 0];
    play(&mut game, &mut boards, 0, run, 30);
    let planted = game.players[0].position;
    assert!(dist(planted, add(start, [RUN_SPEED * 0.5, 0.])) < 0.03);
    // Keep moving right and turn the pointer back right after one frame.
    // Only the leftward aim on the E press should determine the flight.
    let mut throw = grab([-1., 0.]);
    throw.mv = run.mv;
    let mut release = HOME;
    for frame in 0..32 {
        let cmd = if frame == 0 { throw } else { run };
        play(&mut game, &mut boards, 0, cmd, 1);
        assert_eq!(game.players[0].position, planted, "frame {frame}");
        assert_eq!(game.captured(1), frame < 14, "frame {frame}");
        if frame == 14 {
            release = game.players[1].position;
            assert!(game.players[1].roster.tumbling());
        }
    }
    let flight = sub(game.players[1].position, release);
    assert!(flight[0] < -100. && flight[1].abs() < 0.03, "{flight:?}");
    assert_eq!(game.players[1].roster.a.hp, Scorch.hp() - 22.);
}

#[test]
fn whiff_spends_the_cooldown_without_offering_a_throw() {
    let (mut game, mut boards) = arena();
    for frame in 1..=45 {
        let mut cmd = [Command::default(); 3];
        if frame == 1 {
            cmd[0] = grab([-1., 0.]);
        }
        game.step(&mut boards, art(), cmd);
        assert!(!game.captured(1) && !game.captured(2));
        assert_eq!(game.players[0].roster.boran.grab.hold_left(), None);
    }
    let caster = &game.players[0].roster;
    assert!(!caster.boran.grab.busy());
    assert!(caster.a.cd[E] > 9.);
}

#[test]
fn awakening_rejects_the_initial_grip_but_sandstorm_guard_does_not() {
    for hero in [Kumbaba, Boran] {
        let (mut d, mut b) = Contest::new(art(), [Boran, hero]).unwrap();
        d.stage([HOME, add(HOME, [100., 0.])]);
        d.phase = Phase::Live(LIMIT);
        let mut keys = Keys::default();
        keys.hero.guard_held = hero == Kumbaba;
        keys.skills[2] = hero == Kumbaba;
        keys.secondary = hero == Boran;
        let mut defend = Command::from_keys(&keys, 0., Some([-1., 0.]), None, false);
        let mut cast = grab([1., 0.]);
        let mut caught = false;
        for _ in 0..28 {
            d.step(&mut b, art(), [cast, defend]);
            caught |= d.captured(1);
            if hero == Boran {
                assert!(d.players[1].roster.a.carried.is_none());
            }
            cast = cast.hold();
            defend = defend.hold();
        }
        assert_eq!(caught, hero == Kumbaba);
    }
}

#[test]
fn storm_grab_throws_a_shielded_target_without_bypassing_the_shield() {
    let (mut d, mut b) = Contest::new(art(), [Boran, Boran]).unwrap();
    d.stage([HOME, add(HOME, [175., 0.])]);
    d.phase = Phase::Live(LIMIT);
    d.players[0].roster.boran.storm.form = crate::boran::Form::Charged;
    let mut keys = Keys::default();
    keys.skills[0] = true;
    let mut shield = Command::from_keys(&keys, 0., Some([-1., 0.]), None, false);
    for frame in 1..=51 {
        let cast = if matches!(frame, 1 | 30) {
            grab([1., 0.])
        } else {
            Command::default()
        };
        d.step(&mut b, art(), [cast, shield]);
        shield = shield.hold();
        if frame == 28 {
            assert!(d.captured(1));
        }
    }
    let victim = &d.players[1].roster.a;
    assert!(victim.tumbling() && victim.carried.is_none());
    assert_eq!(victim.hp, Boran.hp());
    assert_eq!(victim.shield, 45. - 22.);
}

#[test]
fn launching_boran_interrupts_a_queued_throw() {
    let (mut game, mut boards) = arena();
    for frame in 1..=45 {
        let mut cmd = [Command::default(); 3];
        if frame == 1 || frame == 17 {
            cmd[0] = grab([1., 0.]);
        }
        if frame == 25 {
            assert!(game.captured(1));
            let blast = Strike::blow([0., -1.], 3, 110., 1300.);
            game.players[2].roster.a.strike(1, 12., ICE, blast);
        }
        game.step(&mut boards, art(), cmd);
        if frame >= 25 {
            assert!(game.players[0].roster.tumbling());
            assert!(!game.captured(1));
            assert_eq!(game.players[1].roster.height(), 0.);
            assert_eq!(game.players[1].roster.a.hp, Scorch.hp());
        }
    }
}
