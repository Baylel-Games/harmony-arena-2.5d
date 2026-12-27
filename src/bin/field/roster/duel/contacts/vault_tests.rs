//! Vault is the second Space edge of an actual jump. Run it at normal
//! command rate, including gravity and both physics ticks on each frame.
use super::*;
use crate::roster::duel::kit_tests::{at, game, play};

fn held_jump(aim: V) -> Command {
    let mut keys = Keys::default();
    keys.hero.jump = true;
    keys.hero.space_held = true;
    Command::free_point(&keys, aim)
}

#[test]
fn varek_vault_boosts_once_on_frame_eight_without_damage_or_pursuit_cost() {
    for siege in [false, true] {
        let (mut d, mut b) = game([Varek, Scorch], siege, [[-126., 0.], O]);
        let enemy = d.players[1].position;
        // Holding the ground jump does not produce a second press.
        play(&mut d, &mut b, 0, held_jump(enemy), 23);
        assert_eq!(d.players[0].roster.a.uses[JUMP], 1);
        assert!(!d.players[0].roster.a.jump_used);
        play(&mut d, &mut b, 0, Command::default(), 1);
        play(&mut d, &mut b, 0, held_jump(enemy), 7);
        let actor = &d.players[0].roster;
        let cast = actor.varek.cast.unwrap();
        assert_eq!(cast.kind, varek::Move::Vault);
        assert!(!cast.hit);
        let before = actor.a.z;
        play(&mut d, &mut b, 0, held_jump(enemy).hold(), 1);
        let actor = &d.players[0].roster;
        let cast = actor.varek.cast.unwrap();
        assert_eq!(cast.f, 8.);
        assert!(cast.hit && actor.a.jump_used && actor.a.vz > 0.);
        assert_eq!(actor.a.uses[JUMP], 2);
        play(&mut d, &mut b, 0, at(JUMP, enemy), 18);
        let actor = &d.players[0].roster;
        assert!(actor.a.z > before + 50.);
        assert!(actor.varek.cast.is_none());
        // Releasing and pressing again after recovery cannot grant a third lift.
        play(&mut d, &mut b, 0, at(JUMP, enemy), 12);
        let actor = &d.players[0].roster;
        assert!(actor.a.jump_used && actor.a.z > 0.);
        assert_eq!(actor.a.uses[JUMP], 2);
        assert_eq!(actor.a.uses[SHIFT], 0);
        assert_eq!(actor.a.charges[SHIFT], Some(2));
        assert_eq!(d.players[1].roster.a.hp, Scorch.hp());
        play(&mut d, &mut b, 0, Command::default(), 60);
        assert_eq!(d.players[0].roster.a.z, 0.);
        assert!(!d.players[0].roster.a.jump_used);
        play(&mut d, &mut b, 0, at(JUMP, enemy), 1);
        assert!(d.players[0].roster.a.z > 0.);
        assert_eq!(d.players[0].roster.a.uses[JUMP], 3);
    }
}

#[test]
fn varek_vault_uses_the_front_corridor_or_the_ground_under_his_feet() {
    for (delta, hit) in [
        ([150., 0.], true),
        ([151., 0.], false),
        ([95., 52.], true),
        ([95., -53.], false),
        ([-51., 0.], true),
        ([-53., 0.], false),
    ] {
        let (mut d, mut b) = game([Varek, Scorch], false, [O, delta]);
        let aim = add(HOME, [240., 0.]);
        play(&mut d, &mut b, 0, at(JUMP, aim), 24);
        play(&mut d, &mut b, 0, at(JUMP, aim), 15);
        let actor = &d.players[0].roster;
        assert_eq!(actor.a.vz > 0., hit, "target at {delta:?}");
        assert_eq!(d.players[1].roster.a.hp, Scorch.hp());
    }
}

#[test]
fn varek_vault_does_not_get_a_boost_from_empty_ground_or_through_a_wall() {
    for wall in [false, true] {
        let at_enemy = if wall { [130., 0.] } else { [308., 0.] };
        let (mut d, mut b) = game([Varek, Scorch], false, [O, at_enemy]);
        let enemy = d.players[1].position;
        play(&mut d, &mut b, 0, at(JUMP, enemy), 24);
        if wall {
            let a = &mut d.players[0].roster.a;
            let mut colliders = a.walls.colliders.clone();
            colliders.push(Collider::new(
                Solid::Round(21.),
                add(HOME, [68., 0.]),
                0.,
                1.,
                HEIGHT,
                42,
            ));
            a.walls = World::new(colliders);
        }
        let mut plain = d.clone();
        play(&mut plain, &mut b, 0, Command::default(), 15);
        play(&mut d, &mut b, 0, at(JUMP, enemy), 15);
        let actor = &d.players[0].roster;
        assert!(actor.a.z <= plain.players[0].roster.a.z + 0.02);
        assert!(actor.a.vz < 0.);
        assert!(actor.varek.cast.is_none_or(|c| !c.hit));
        assert_eq!(d.players[1].roster.a.hp, Scorch.hp());
    }
}

#[test]
fn varek_vault_checks_the_live_target_on_contact_and_spends_even_a_missed_attempt() {
    let (mut d, mut b) = game([Varek, Scorch], false, [[-110., 0.], O]);
    let start = d.players[0].position;
    play(&mut d, &mut b, 0, at(JUMP, HOME), 6);
    play(&mut d, &mut b, 0, at(JUMP, HOME), 7);
    d.stage([start, add(HOME, [0., 95.])]);
    play(&mut d, &mut b, 0, Command::default(), 1);
    assert!(!d.players[0].roster.varek.cast.unwrap().hit);
    d.stage([start, HOME]);
    play(&mut d, &mut b, 0, Command::default(), 18);
    assert!(d.players[0].roster.a.jump_used);
    play(&mut d, &mut b, 0, at(JUMP, HOME), 9);
    let actor = &d.players[0].roster;
    assert!(actor.a.z > 0. && actor.a.vz < 0.);
    assert_eq!(actor.a.uses[JUMP], 2);
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp());
}

#[test]
fn varek_airborne_movement_returns_as_soon_as_pursuit_toss_or_cut_recovers() {
    let (mut initial, mut b) = game([Varek, Scorch], false, [[-125., 0.], O]);
    play(&mut initial, &mut b, 0, at(JUMP, HOME), 20);
    play(&mut initial, &mut b, 0, at(JUMP, HOME), 11);
    let start = initial.players[0].position;
    let mut keys = Keys::default();
    keys.mv = [0., 1.];
    let strafe = Command::free_point(&keys, HOME);
    for (kind, gate) in [
        (varek::Move::Pursuit, 17),
        (varek::Move::Toss, 47),
        (varek::Move::Cut, 69),
    ] {
        let mut d = initial.clone();
        if kind == varek::Move::Pursuit {
            play(
                &mut d,
                &mut b,
                0,
                at(SHIFT, add(start, [-240., 0.])),
                gate - 1,
            );
        } else if kind == varek::Move::Cut {
            // A normal Vault lands just before the cut ends. Give the
            // fixture more altitude to isolate recovery from landing.
            d.players[0].roster.a.z += 70.;
            play(&mut d, &mut b, 0, at(E, HOME), 22);
            play(&mut d, &mut b, 0, at(L, HOME), gate - 1 - 22);
        } else {
            play(&mut d, &mut b, 0, at(E, HOME), gate - 1);
        }
        play(&mut d, &mut b, 0, strafe, 1);
        let actor = &d.players[0].roster;
        assert_eq!(actor.varek.cast.unwrap().kind, kind);
        assert_eq!(actor.varek.cast.unwrap().f, gate as f32);
        assert!((actor.a.p[1] - start[1]).abs() < 0.05);
        play(&mut d, &mut b, 0, strafe, 3);
        let actor = &d.players[0].roster;
        assert!(actor.a.z > 0. && actor.varek.cast.is_none(), "{kind:?}");
        assert!((actor.a.p[1] - start[1]).abs() > 0.5, "{kind:?}");
        if kind != varek::Move::Pursuit {
            assert_eq!(actor.varek.water.unwrap().cut, kind == varek::Move::Cut);
        }
    }
}

#[test]
fn varek_vault_can_chain_into_pursuit_or_place_and_cut_water_while_airborne() {
    for siege in [false, true] {
        let (mut d, mut b) = game([Varek, Scorch], siege, [[-125., 0.], O]);
        let target = d.players[1].position;
        play(&mut d, &mut b, 0, at(JUMP, target), 20);
        play(&mut d, &mut b, 0, at(JUMP, target), 11);
        let start = d.players[0].position;
        let mut dash = d.clone();
        play(&mut dash, &mut b, 0, at(SHIFT, add(start, [-240., 0.])), 17);
        let actor = &dash.players[0].roster;
        assert!(actor.a.z > 0.);
        assert!((dist(start, actor.a.p) - 210.).abs() < 0.05);
        assert_eq!(actor.a.charges[SHIFT], Some(1));
        assert_eq!(actor.a.uses[JUMP], 2);

        let point = add(start, [188., 0.]);
        d.stage([start, point]);
        play(&mut d, &mut b, 0, at(E, point), 22);
        let actor = &d.players[0].roster;
        assert_eq!(actor.a.uses[E], 1);
        assert!(actor.a.z > 0. && actor.a.jump_used);
        assert!(dist(actor.varek.water.unwrap().centres[1], point) < 0.05);
        let mut cut = d.clone();
        play(&mut cut, &mut b, 0, at(L, add(start, [0., 200.])), 1);
        assert!(cut.players[0].roster.a.z > 0.);
        assert!(cut.players[0].roster.varek.water.unwrap().cut);
        play(&mut cut, &mut b, 0, Command::default(), 76);
        assert_eq!(cut.players[1].roster.a.hp, Scorch.hp() - 30.);
        assert_eq!(cut.control(1).slow, 0.);
        assert_eq!(cut.players[0].roster.a.uses[L], 1);
        play(&mut d, &mut b, 0, Command::default(), 44);
        assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 8.);
        assert_eq!(d.control(1).slow, 0.4);
    }
}
