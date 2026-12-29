use super::*;
use crate::tests::art;

fn command(slot: usize, from: V, to: V) -> Command {
    let mut k = Keys {
        primary: slot == L,
        secondary: slot == R,
        ..Default::default()
    };
    k.hero.dash = slot == SHIFT;
    k.hero.giant = slot == C;
    k.skills[0] = slot == Q;
    k.skills[1] = slot == E;
    Command::from_keys(&k, 0., Some(towards(from, to)), Some(to), true)
}

#[test]
fn steel_traps_remain_armed_until_the_first_grounded_tick() {
    let foe = add(HOME, [-165., 0.]);
    let mut key = Keys::default();
    key.skills[1] = true;
    for seat in 0..2 {
        let mut heroes = [Bekonto; 2];
        heroes[seat] = WindDancer;
        let (mut game, mut boards) = Contest::new(art(), heroes).unwrap();
        let mut at = [foe; 2];
        // Start clear of the enlarged outer trap ring before testing takeoff.
        at[seat] = add(HOME, [0., 260.]);
        game.stage(at);
        game.phase = Phase::Live(LIMIT);
        let mut cast = [Command::default(); 2];
        cast[seat ^ 1] = Command::free_point(&key, HOME);
        game.step(&mut boards, art(), cast);
        for _ in 0..50 {
            game.step(&mut boards, art(), [Command::default(); 2]);
        }
        at[seat] = HOME;
        game.stage(at);
        let mut leap = [Command::default(); 2];
        leap[seat] = command(SHIFT, HOME, HOME);
        for frame in 0..47 {
            game.step(
                &mut boards,
                art(),
                if frame == 0 {
                    leap
                } else {
                    [Command::default(); 2]
                },
            );
            assert_eq!(
                game.players[seat].roster.a.hp,
                WindDancer.hp(),
                "seat {seat}, frame {frame}"
            );
            assert_eq!(game.control(seat).stun, 0.);
        }
        game.step(&mut boards, art(), [Command::default(); 2]);
        assert_eq!(game.players[seat].roster.a.hp, WindDancer.hp() - 29.);
        assert!(game.control(seat).stun > 0.);
        assert_eq!(game.players[seat].roster.a.z, 0.);
    }
}

#[test]
fn an_enemy_air_wave_can_interrupt_the_descent() {
    let (mut game, mut boards) = Contest::new(art(), [WindDancer, WindDancer]).unwrap();
    let foe = offset(HOME, [-1., 0.], 180.);
    game.stage([HOME, foe]);
    game.phase = Phase::Live(LIMIT);
    let mut launched = false;
    for frame in 0..135 {
        let mut cmds = [Command::default(); 2];
        if frame == 0 {
            cmds[0] = command(SHIFT, HOME, HOME);
        } else if frame == 30 {
            // Release after the apex so the wave reaches her below its 110-unit ceiling.
            assert!(game.players[0].roster.a.z > 110.);
            cmds[1] = command(E, foe, HOME);
        }
        game.step(&mut boards, art(), cmds);
        let roster = &game.players[0].roster;
        if roster.tumbling() && !launched {
            assert!(frame < 48, "must interrupt before landing");
            launched = true;
        }
        if launched {
            assert!(!roster.wind.jete.active());
        }
    }
    let f = &game.players[0];
    assert!(launched, "hp={}", f.roster.a.hp);
    assert!(!f.roster.tumbling());
    assert_eq!(f.roster.a.hp, WindDancer.hp() - 12.);
    assert_eq!(f.roster.a.z, 0.);
    assert!(f.roster.a.cd[SHIFT] > 6.);
}

#[test]
fn takeoff_clears_a_net_already_on_the_floor() {
    let (mut game, mut boards) = Contest::new(art(), [Bekonto, WindDancer]).unwrap();
    let goal = offset(HOME, [1., 0.], 178.);
    game.stage([HOME, offset(goal, [0., 1.], 156.)]);
    game.phase = Phase::Live(LIMIT);
    let mut net = Keys::default();
    net.skills[0] = true;
    game.step(
        &mut boards,
        art(),
        [Command::free_point(&net, goal), Command::default()],
    );
    for _ in 0..72 {
        game.step(&mut boards, art(), [Command::default(); 2]);
    }
    game.stage([HOME, goal]);
    game.step(
        &mut boards,
        art(),
        [Command::default(), command(SHIFT, goal, HOME)],
    );
    assert_eq!(game.control(1).net, 0.);
    assert_eq!(game.players[1].roster.a.hp, WindDancer.hp());
}

#[test]
fn wind_dodge_crosses_a_close_hero_without_shoving_them() {
    let (mut game, mut boards) = Contest::new(art(), [WindDancer, StarBoy]).unwrap();
    let foe = add(HOME, [30., 0.]);
    game.stage([HOME, foe]);
    game.phase = Phase::Live(LIMIT);
    let mut k = Keys::default();
    k.hero.jump = true;
    let spin = Command::from_keys(&k, 0., Some([1., 0.]), Some(add(HOME, [300., 0.])), false);
    game.step(&mut boards, art(), [spin, Command::default()]);
    assert!(game.snapshot()[0].pass_through);
    for _ in 0..22 {
        game.step(&mut boards, art(), [Command::default(); 2]);
        assert!(dist(foe, game.players[1].position) < 0.1);
    }
    assert!(!game.snapshot()[0].pass_through);
    assert!(game.players[0].position[0] > foe[0] + 170.);
}

#[test]
fn steel_trap_catches_a_plain_hop_but_not_pirouette_at_the_same_height() {
    for spent in [false, true] {
        let (mut game, mut boards) = Contest::new(art(), [WindDancer, Bekonto]).unwrap();
        let safe = add(HOME, [0., 260.]);
        let foe = add(HOME, [-165., 0.]);
        game.stage([safe, foe]);
        game.phase = Phase::Live(LIMIT);
        let mut k = Keys::default();
        k.hero.jump = true;
        let jump = Command::free_point(&k, safe);
        let mut trap = Keys::default();
        trap.skills[1] = true;
        let first = if spent { jump } else { Command::default() };
        game.step(
            &mut boards,
            art(),
            [first, Command::free_point(&trap, HOME)],
        );
        for _ in 0..50 {
            game.step(&mut boards, art(), [Command::default(); 2]);
        }
        game.step(&mut boards, art(), [jump, Command::default()]);
        for _ in 0..9 {
            game.step(&mut boards, art(), [Command::default(); 2]);
        }
        // Put her over the armed plate near the apex, after the dodge ends.
        assert!(game.players[0].roster.a.z > 60.);
        assert!(!game.players[0].roster.a.immune);
        game.stage([HOME, foe]);
        game.step(&mut boards, art(), [Command::default(); 2]);
        let damage = WindDancer.hp() - game.players[0].roster.a.hp;
        assert_eq!(damage, if spent { 29. } else { 0. });
        assert_eq!(game.control(0).stun > 0., spent);
    }
}

#[test]
fn pirouette_recharges_during_a_live_swap_without_refunding_the_dash() {
    let (mut game, mut boards) = Contest::new(art(), [WindDancer, StarBoy]).unwrap();
    game.stage([HOME, add(HOME, [400., 0.])]);
    game.phase = Phase::Live(LIMIT);
    let mut k = Keys::default();
    k.hero.jump = true;
    let jump = Command::from_keys(&k, 0., Some([0., 1.]), Some(add(HOME, [0., 400.])), false);
    game.step(&mut boards, art(), [jump, Command::default()]);
    assert!(game.players[0].roster.a.immune);
    let remaining = game.players[0].roster.wind.footwork.recharge;
    game.switch_hero(0, Elder);
    for _ in 0..30 {
        game.step(&mut boards, art(), [Command::default(); 2]);
    }
    game.switch_hero(0, WindDancer);
    let at = game.players[0].position;
    game.step(&mut boards, art(), [jump, Command::default()]);
    let f = &game.players[0];
    assert_eq!(f.roster.wind.footwork.recharge, remaining - 31 * 2);
    assert!(f.roster.a.z > 0.);
    assert!(!f.roster.a.immune && !f.roster.a.crossing);
    assert!(dist(at, f.position) < 0.01);
}

#[test]
fn wind_dodge_evades_cannon_but_a_repeat_hop_cannot() {
    for (spent, expected) in [(false, 0.), (true, 35.)] {
        let (mut game, mut boards) = Contest::new(art(), [WindDancer, StarBoy]).unwrap();
        game.stage([HOME, add(HOME, [-180., 0.])]);
        game.phase = Phase::Live(LIMIT);
        for tick in 0..72 {
            let mut k = Keys::default();
            k.hero.jump = tick == 71 || (tick == 0 && spent);
            let mut foe = Keys::default();
            foe.hero.guard_held = tick < 57;
            let p = game.players[0].position;
            let q = game.players[1].position;
            let dodge =
                Command::from_keys(&k, 0., Some([0., 1.]), Some(add(HOME, [0., 4.])), false);
            let bot = Command::from_keys(&foe, 0., Some(towards(q, p)), Some(p), true);
            game.step(&mut boards, art(), [dodge, bot]);
        }
        assert_eq!(game.players[1].action_counts()[B], 1);
        let taken = WindDancer.hp() - game.players[0].roster.a.hp;
        assert!(
            (taken - expected).abs() < 0.01,
            "spent={spent} damage={taken}"
        );
    }
}

#[test]
fn star_boy_loses_lock_on_ascent_then_gets_pushed_away_without_damage() {
    for x in [60., 180., 260.] {
        let (mut game, mut boards) = Contest::new(art(), [WindDancer, StarBoy]).unwrap();
        let foe = add(HOME, [x, 0.]);
        let end = add(HOME, [105., 0.]);
        game.stage([HOME, foe]);
        game.phase = Phase::Live(LIMIT);
        for frame in 0..48 {
            let mut k = Keys::default();
            k.hero.dash = frame == 0;
            let leap = Command::from_keys(&k, 0., Some([1., 0.]), Some(end), false);
            game.step(&mut boards, art(), [leap, Command::default()]);
            assert_eq!(game.snapshot()[0].hidden, frame < 18);
            assert_eq!(game.players[0].roster.a.immune, frame < 18);
        }
        let expected = if x < 105. {
            -110.
        } else if x < 245. {
            110.
        } else {
            0.
        };
        assert!(dist(game.players[0].position, end) < 0.1);
        assert_eq!(game.players[1].roster.a.hp, StarBoy.hp());
        let moved = sub(game.players[1].position, foe);
        assert!(dist(moved, [expected, 0.]) < 0.1, "x={x}, moved={moved:?}");
    }
}
