//! Exercise Wind Sphere against live actors, their own projectile simulators and both target-slot
//! mappings. The sparring dummies use a separate, simpler shot model.
use super::*;
use crate::tests::art;

fn cast(slot: usize, from: V, to: V) -> Command {
    let mut k = Keys {
        primary: slot == L,
        ..Default::default()
    };
    k.skills[0] = slot == Q;
    k.skills[1] = slot == E;
    k.skills[2] = slot == B;
    k.hero.giant = slot == C;
    k.hero.jump = slot == JUMP;
    Command::from_keys(&k, 0., Some(towards(from, to)), Some(to), true)
}

#[test]
fn simultaneous_shots_return_to_both_casters_and_keep_their_own_damage() {
    let heroes = [StarBoy, WindDancer, Scorch];
    let (mut game, mut boards) = Contest::new(art(), heroes).unwrap();
    let [left, mid, right] = [
        offset(HOME, [-1., 0.], 178.),
        HOME,
        offset(HOME, [1., 0.], 178.),
    ];
    game.stage([left, mid, right]);
    game.phase = Phase::Live(LIMIT);
    let inputs = [cast(L, left, mid), cast(Q, mid, right), cast(L, right, mid)];
    for t in 0..80 {
        game.step(
            &mut boards,
            art(),
            if t == 0 {
                inputs
            } else {
                inputs.map(Command::hold)
            },
        );
    }
    let [star, dancer, fire] = game.players.each_ref();
    assert_eq!(dancer.roster.wind.guard.count, 2);
    assert_eq!(dancer.roster.a.hp, WindDancer.hp());
    assert_eq!(star.roster.a.hp, StarBoy.hp() - 8.);
    assert_eq!(fire.roster.a.hp, Scorch.hp() - 16.);
    assert_eq!(star.roster.a.foes[0].hit_count, 0);
}

#[test]
fn a_reflected_crescent_keeps_its_charge_damage() {
    let (mut game, mut boards) = Contest::new(art(), [WindDancer; 2]).unwrap();
    let left = offset(HOME, [-1., 0.], 178.);
    game.stage([left, HOME]);
    game.phase = Phase::Live(LIMIT);
    for frame in 0..100 {
        let mut k = Keys::default();
        k.skills[2] = frame == 0;
        k.hero.guard_held = frame < 54;
        let guard = if frame == 54 {
            cast(Q, left, HOME)
        } else {
            Command::default()
        };
        game.step(&mut boards, art(), [guard, Command::free_point(&k, left)]);
    }
    let [defender, attacker] = game.players.each_ref();
    assert_eq!(defender.roster.wind.guard.count, 1);
    assert_eq!(defender.roster.a.hp, WindDancer.hp());
    assert_eq!(attacker.roster.a.hp, WindDancer.hp() - 30.);
}

#[test]
fn a_beam_still_hits_through_the_sphere() {
    let (mut game, mut boards) = Contest::new(art(), [WindDancer, Abaraku]).unwrap();
    let left = offset(HOME, [-1., 0.], 178.);
    game.stage([left, HOME]);
    game.phase = Phase::Live(LIMIT);
    game.step(
        &mut boards,
        art(),
        [cast(Q, left, HOME), cast(L, HOME, left)],
    );
    let dancer = &game.players[0].roster;
    assert!(dancer.wind.guard.active());
    assert_eq!(dancer.wind.guard.count, 0);
    assert_eq!(dancer.a.hp, WindDancer.hp() - 6.5);
}

#[test]
fn a_catch_prevents_venom_nets_knockback_and_burst_effects() {
    for (hero, slot, damage) in [
        (Bekonto, L, 11.492),
        (Bekonto, Q, 9.),
        (Colossus, L, 36.),
        (WindDancer, L, 11.),
        (WindDancer, B, 22.),
        (WindDancer, E, 12.),
    ] {
        let (mut game, mut boards) = Contest::new(art(), [WindDancer, hero]).unwrap();
        let left = offset(HOME, [-1., 0.], 178.);
        game.stage([left, HOME]);
        game.phase = Phase::Live(LIMIT);
        // Raise the wall before punching its middle block at the sphere.
        // Permafrost Fist replaced the old projectile on C.
        if hero == Colossus {
            game.step(
                &mut boards,
                art(),
                [Command::default(), cast(Q, HOME, left)],
            );
            for _ in 0..90 {
                game.step(&mut boards, art(), [Command::default(); 2]);
            }
        }
        let mut inputs = [cast(Q, left, HOME), cast(slot, HOME, left)];
        if hero == Bekonto {
            game.players[1].roster.hunter.tip = bekonto::Tip::Poison;
        }
        for _ in 0..180 {
            game.step(&mut boards, art(), inputs);
            inputs = inputs.map(Command::hold);
            assert_eq!(game.control(0).net, 0.);
        }
        let [dancer, shooter] = game.players.each_ref();
        assert_eq!(dancer.roster.wind.guard.count, 1, "{} {slot}", hero.name());
        assert_eq!(dancer.position, left);
        assert_eq!(dancer.roster.a.hp, WindDancer.hp());
        assert!(
            (shooter.roster.a.hp - (hero.hp() - damage)).abs() < 0.001,
            "{} {slot} hp {}",
            hero.name(),
            shooter.roster.a.hp
        );
        assert_eq!(shooter.roster.a.foes[0].hit_count, 0);
    }
}

#[test]
fn an_already_grounded_net_is_still_a_trap() {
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
        [Command::default(), cast(Q, goal, HOME)],
    );
    let dancer = &game.players[1].roster;
    assert!(dancer.wind.guard.active());
    assert_eq!(dancer.wind.guard.count, 0);
    assert!(game.control(1).net > 0.);
    assert_eq!(dancer.a.hp, WindDancer.hp() - 9.);
}

#[test]
fn one_sphere_can_catch_each_of_six_air_blades() {
    let (mut game, mut boards) = Contest::new(art(), [Kumbaba, WindDancer]).unwrap();
    let left = offset(HOME, [-1., 0.], 178.);
    game.stage([left, HOME]);
    game.phase = Phase::Live(LIMIT);
    for t in 0..125 {
        let attack = match t {
            0 => cast(JUMP, left, HOME),
            10 => cast(L, left, HOME),
            _ => Command::default(),
        };
        let guard = if t == 30 {
            cast(Q, HOME, left)
        } else {
            Command::default()
        };
        game.step(&mut boards, art(), [attack, guard]);
    }
    let [swordsman, dancer] = game.players.each_ref();
    assert_eq!(dancer.roster.wind.guard.count, 6);
    assert_eq!(dancer.roster.a.hp, WindDancer.hp());
    assert_eq!(swordsman.roster.a.hp, Kumbaba.hp() - 36.);
}
