use super::kit_tests::{at, game, play};
use super::*;
use crate::boran::Form;

#[test]
fn vault_commits_to_the_cursor_and_matches_clap_range_in_both_forms() {
    for form in [Form::Base, Form::Charged] {
        let reach = crate::boran::clap::RANGE * form.scale();
        for distance in [104., 650.] {
            let (mut d, mut b) = game([Boran, Scorch], false, [O, [-360., 0.]]);
            let q = add(HOME, [distance, 0.]);
            d.players[0].roster.boran.storm.form = form;
            play(&mut d, &mut b, 0, at(JUMP, HOME), 28);
            let r = &d.players[0].roster;
            assert!((r.a.z - 60.).abs() < 0.01 && r.boran.brace_ready());
            assert_eq!(r.a.cd[JUMP], 0.);
            play(&mut d, &mut b, 0, at(JUMP, q), 15);
            let r = &d.players[0].roster;
            assert!(r.a.z > 95. && r.boran.brace_effect().is_some());
            let mut steer = at(JUMP, add(HOME, [-200., 0.]));
            steer.mv = [-127, 0];
            play(&mut d, &mut b, 0, steer, 15);
            let r = &d.players[0].roster;
            assert!(r.a.z == 0. && r.a.total[JUMP] == 6.);
            assert!(dist(r.a.p, add(HOME, [distance.min(reach), 0.])) < 0.01);
            play(&mut d, &mut b, 0, Command::default(), 16);
            play(&mut d, &mut b, 0, at(JUMP, q), 28);
            play(&mut d, &mut b, 0, at(JUMP, q), 8);
            let r = &d.players[0].roster;
            assert!(r.a.z > 0. && r.boran.brace_effect().is_none() && r.a.cd[JUMP] > 4.);
        }
    }
}

#[test]
fn vault_cannot_cross_a_wall_and_a_net_still_grounds_it() {
    let (mut d, mut b) = game([Boran, Scorch], false, [[-145., 0.], [320., 0.]]);
    let q = d.players[1].position;
    let a = &mut d.players[0].roster.a;
    let mut walls = a.walls.colliders.clone();
    walls.push(Collider::new(Solid::Round(22.), HOME, 0., 1., HEIGHT, 42));
    a.walls = World::new(walls);
    play(&mut d, &mut b, 0, at(JUMP, q), 28);
    play(&mut d, &mut b, 0, at(JUMP, q), 18);
    assert!(d.players[0].position[0] < HOME[0] - 22.);
    d.players[1].roster.a.foes[0].net = 0.35;
    play(&mut d, &mut b, 0, Command::default(), 2);
    assert!(!d.players[0].roster.boran.jumping());
    assert_eq!(d.players[0].roster.a.z, 0.);
    assert!(d.players[0].roster.a.cd[JUMP] > 5.);
}

#[test]
fn war_cry_releases_movement_after_half_a_second_in_both_forms() {
    for form in [Form::Base, Form::Charged] {
        for siege in [false, true] {
            let (mut d, mut b) = game([Boran, Scorch], siege, [O, [240., 0.]]);
            d.players[0].roster.boran.storm.form = form;
            let start = d.players[0].position;
            let mut q = at(Q, start);
            q.mv = [127, 0];
            play(&mut d, &mut b, 0, q, 1);
            assert_eq!(d.players[0].roster.a.shield, 45.);
            play(&mut d, &mut b, 0, q.hold(), 29);
            let r = &d.players[0].roster;
            assert_eq!(r.a.p, start);
            assert_eq!(r.boran.body.pose().0, crate::boran::Clip::Idle);
            assert!((r.boran.cry.remaining() - 6.5).abs() < 0.001);
            assert!((r.a.cd[Q] - 8.5).abs() < 0.001);
            play(&mut d, &mut b, 0, q.hold(), 1);
            assert_ne!(
                d.players[0].roster.boran.body.pose().0,
                crate::boran::Clip::Idle
            );
            play(&mut d, &mut b, 0, q.hold(), 14);
            let r = &d.players[0].roster;
            assert!(r.a.p[0] > start[0] + 1.);
            assert_eq!(r.a.shield, 45.);
            assert!(r.boran.cry.busy());
        }
    }
}

#[test]
fn storm_burst_matches_war_cry_and_halves_the_five_and_a_half_second_leap_recharge() {
    let reach = crate::boran::cry::radius(Form::Base);
    let (mut d, mut b) = game(
        [Boran, Saya, Scorch],
        false,
        [O, [reach, 0.], [-reach - 1., 0.]],
    );
    play(&mut d, &mut b, 0, at(R, HOME), 90);
    assert_eq!(d.players[1].roster.a.hp, Saya.hp() - 35.);
    assert_eq!(d.players[2].roster.a.hp, Scorch.hp());
    play(&mut d, &mut b, 0, at(C, HOME), 1);
    assert_eq!(d.players[0].roster.a.total[C], 5.5);
    play(&mut d, &mut b, 0, Command::default(), 163);
    assert!(d.players[0].roster.a.cd[C] > 0.);
    play(&mut d, &mut b, 0, Command::default(), 2);
    assert_eq!(d.players[0].roster.a.cd[C], 0.);
}

#[test]
fn storm_has_twelve_full_seconds_after_awakening_and_only_accelerates_leap_and_grab() {
    let (mut d, mut b) = game([Boran, Scorch], false, [O, [330., 0.]]);
    let q = d.players[1].position;
    play(&mut d, &mut b, 0, at(R, q), 90);
    let r = &mut d.players[0].roster;
    assert_eq!(r.boran.storm.form, Form::Charged);
    assert_eq!(r.boran.storm_left(), 12.);
    assert_eq!(r.a.total[R], 30.);
    r.a.cd[C] = 7.;
    r.a.cd[E] = 10.;
    r.a.cd[Q] = 8.;
    r.boran.inherit_recharge(&r.a.cd);
    play(&mut d, &mut b, 0, at(R, q), 60);
    let r = &d.players[0].roster;
    assert_eq!(r.a.uses[R], 1);
    for (slot, left) in [(C, 5.), (E, 8.), (Q, 7.)] {
        assert!(
            (r.a.cd[slot] - left).abs() < 0.001,
            "slot {slot}: {}",
            r.a.cd[slot]
        );
    }
    play(&mut d, &mut b, 0, Command::default(), 659);
    assert!(d.players[0].roster.boran.storm_left() > 0.);
    assert_eq!(d.players[0].roster.a.cd[R], 30.);
    play(&mut d, &mut b, 0, Command::default(), 1);
    assert_eq!(d.players[0].roster.boran.storm_left(), 0.);
    assert!(matches!(
        d.players[0].roster.boran.storm.form,
        Form::Release(_)
    ));
    play(&mut d, &mut b, 0, Command::default(), 48);
    let r = &d.players[0].roster;
    assert_eq!(r.boran.storm.form, Form::Base);
    assert!((r.a.cd[R] - 29.2).abs() < 0.02);
}

#[test]
fn storm_can_expire_during_a_jump_without_cutting_it_short_or_refilling() {
    let (mut d, mut b) = game([Boran, Scorch], false, [O, [260., 0.]]);
    let q = d.players[1].position;
    d.players[0].roster.boran.storm.form = Form::Charged;
    play(&mut d, &mut b, 0, Command::default(), 692);
    play(&mut d, &mut b, 0, at(JUMP, q), 28);
    let r = &d.players[0].roster;
    assert_eq!(r.boran.storm_left(), 0.);
    assert!(r.a.z > 59. && !r.a.armored);
    play(&mut d, &mut b, 0, Command::default(), 90);
    let r = &d.players[0].roster;
    assert_eq!(r.boran.storm.form, Form::Base);
    assert_eq!(r.a.z, 0.);
}

#[test]
fn storm_chains_once_from_the_primary_fist_and_handles_non_contiguous_target_slots() {
    for (range, damage) in [(160., 6.), (211., 0.)] {
        let (mut d, mut b) = game(
            [Scorch, Saya, Boran],
            false,
            [[120. + range, 0.], [120., 0.], O],
        );
        let q = d.players[1].position;
        d.players[2].roster.boran.storm.form = Form::Charged;
        play(&mut d, &mut b, 2, at(L, q), 14);
        assert_eq!(d.players[1].roster.a.hp, Saya.hp() - 11.);
        assert_eq!(d.players[0].roster.a.hp, Scorch.hp() - damage);
        assert_eq!(
            d.players[2].roster.boran.chain_effect().is_some(),
            damage > 0.
        );
    }
}
