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
        play(&mut d, &mut b, 0, Command::default(), 90);
        assert_eq!(d.players[0].roster.a.z, 0.);
        assert!(!d.players[0].roster.a.jump_used);
        play(&mut d, &mut b, 0, at(JUMP, enemy), 1);
        assert!(d.players[0].roster.a.z > 0.);
        assert_eq!(d.players[0].roster.a.uses[JUMP], 3);
    }
}

#[test]
fn varek_vault_strikes_underfoot_and_rises_two_and_a_half_times_as_high() {
    for siege in [false, true] {
        let (mut d, mut b) = game([Varek, Scorch], siege, [[-200., 0.], [200., 0.]]);
        let [start, enemy] = d.players.each_ref().map(|p| p.position);
        play(&mut d, &mut b, 0, at(JUMP, enemy), 20);
        play(&mut d, &mut b, 0, at(JUMP, enemy), 8);
        let actor = &d.players[0].roster;
        let c = actor.varek.cast.unwrap();
        assert_eq!(c.goal, start);
        assert!(c.hit && actor.a.vz > 500.);
        let takeoff = actor.a.z - STEP * (actor.a.vz + 0.5 * G * STEP);
        let mut apex = takeoff;
        for _ in 0..55 {
            play(&mut d, &mut b, 0, Command::default(), 1);
            apex = apex.max(d.players[0].roster.a.z);
        }
        let old_rise = 340. * 340. / (2. * G);
        assert!(((apex - takeoff) / old_rise - 2.5).abs() < 0.001);
        assert_eq!(d.players[0].position, start);
        assert_eq!(d.players[1].roster.a.hp, Scorch.hp());
    }
}

#[test]
fn varek_vault_tracks_the_moving_feet_even_when_the_aim_is_blocked() {
    let (mut d, mut b) = game([Varek, Scorch], false, [O, [130., 0.]]);
    let [start, enemy] = d.players.each_ref().map(|p| p.position);
    play(&mut d, &mut b, 0, at(JUMP, enemy), 20);
    let a = &mut d.players[0].roster.a;
    let mut colliders = a.walls.colliders.clone();
    colliders.push(Collider::new(
        Solid::Round(21.),
        add(start, [68., 0.]),
        0.,
        1.,
        HEIGHT,
        42,
    ));
    a.walls = World::new(colliders);
    let mut keys = Keys::default();
    keys.hero.jump = true;
    keys.mv = [0., 1.];
    play(&mut d, &mut b, 0, Command::free_point(&keys, enemy), 8);
    let actor = &d.players[0].roster;
    assert!(dist(start, actor.a.p) > 1.);
    assert_eq!(actor.varek.cast.unwrap().goal, actor.a.p);
    assert!(actor.a.vz > 500.);
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp());
}

#[test]
fn varek_vault_commits_even_on_a_late_press_and_cannot_chain_a_third_jump() {
    let (mut d, mut b) = game([Varek, Scorch], false, [[-110., 0.], O]);
    play(&mut d, &mut b, 0, at(JUMP, HOME), 46);
    assert!(d.players[0].roster.a.z > 0.);
    play(&mut d, &mut b, 0, at(JUMP, HOME), 15);
    assert!(d.players[0].roster.a.vz > 0.);
    play(&mut d, &mut b, 0, at(JUMP, HOME), 12);
    let actor = &d.players[0].roster;
    assert!(actor.a.jump_used && actor.a.z > 0.);
    assert_eq!(actor.a.uses[JUMP], 2);
}

#[test]
fn varek_can_attack_spin_cast_judgment_stake_and_ring_the_bell_in_flight() {
    for siege in [false, true] {
        for (slot, frames, damage) in [
            (L, 25, 15.),
            (B, 15, 6.6125),
            (Q, 29, 40.),
            (C, 22, 34.),
            (R, 30, 20.),
        ] {
            let (mut d, mut b) = game([Varek, Scorch], siege, [[-190., 0.], O]);
            let target = d.players[1].position;
            play(&mut d, &mut b, 0, at(JUMP, target), 20);
            play(&mut d, &mut b, 0, at(JUMP, target), 23);
            assert!(d.players[0].roster.a.z > 150.);
            play(&mut d, &mut b, 0, at(slot, target), 1);
            assert_eq!(d.players[0].roster.a.uses[slot], 1, "slot {slot}");
            assert!(d.players[0].roster.a.z > 150.);
            play(&mut d, &mut b, 0, Command::default(), frames - 1);
            let a = &d.players[0].roster.a;
            assert!(
                (d.players[1].roster.a.hp - Scorch.hp() + damage).abs() < 0.001,
                "slot {slot}"
            );
            if slot == C {
                assert_eq!(a.z, 0.);
                assert_eq!(a.shield, 30.);
                play(&mut d, &mut b, 0, Command::default(), 46);
                assert_eq!(d.players[0].roster.a.z, 0.);
            } else {
                assert!(a.z > 200.);
            }
        }
    }
}

#[test]
fn varek_can_finish_a_held_three_hit_combo_before_touchdown() {
    for siege in [false, true] {
        let (mut d, mut b) = game([Varek, Scorch], siege, [[-225., 0.], O]);
        let target = d.players[1].position;
        play(&mut d, &mut b, 0, at(JUMP, target), 20);
        play(&mut d, &mut b, 0, at(JUMP, target), 11);
        let mut keys = Keys::default();
        keys.hero.attack_held = true;
        let attack = Command::free_point(&keys, target);
        play(&mut d, &mut b, 0, attack, 80);
        let actor = &d.players[0].roster;
        assert!(actor.a.z > 0.);
        assert_eq!(actor.a.uses[L], 3);
        assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 56.);
    }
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
        assert!((dist(start, actor.a.p) - 262.5).abs() < 0.05);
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
        assert_eq!(cut.players[1].roster.a.hp, Scorch.hp() - 36.);
        assert_eq!(cut.control(1).slow, 0.);
        assert_eq!(cut.players[0].roster.a.uses[L], 1);
        play(&mut d, &mut b, 0, Command::default(), 44);
        assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 9.);
        assert_eq!(d.control(1).slow, 0.4);
    }
}
