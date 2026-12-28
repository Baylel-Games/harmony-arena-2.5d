use super::kit_tests::{at, game, play};
use super::*;
use crate::tests::art;

#[test]
fn rampage_drives_through_two_heroes_once_and_spills_them_to_opposite_sides() {
    let (mut d, mut b) = game(
        [Boran, Scorch, Colossus],
        false,
        [[-295., 0.], [-92., 21.], [288., -28.]],
    );
    // WASD wins over the cursor. Releasing it during the load doesn't turn the run.
    let mut dash = at(SHIFT, add(HOME, [-491., 0.]));
    dash.mv = [127, 0];
    play(&mut d, &mut b, 0, dash, 1);
    let start = d.players[0].position;
    play(&mut d, &mut b, 0, Command::default(), 9);
    assert!(dist(start, d.players[0].position) < 0.01);
    play(&mut d, &mut b, 0, Command::default(), 39);
    assert!(dist(add(start, [576., 0.]), d.players[0].position) < 0.05);
    play(&mut d, &mut b, 0, at(SHIFT, HOME), 43);
    let caster = &d.players[0];
    assert!(
        dist(add(start, [600., 0.]), caster.position) < 0.05,
        "{:?}",
        sub(caster.position, start)
    );
    assert!(!caster.roster.boran.charging() && !caster.roster.a.crossing);
    assert_eq!(caster.action_counts()[SHIFT], 1);
    assert_eq!(caster.roster.a.total[SHIFT], 8.);
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 18.);
    assert_eq!(d.players[2].roster.a.hp, Colossus.hp() - 18.);
    assert!(d.players[1].position[1] > HOME[1] + 106.);
    assert!(d.players[2].position[1] < HOME[1] - 106.);
}

#[test]
fn rampage_uses_cursor_at_rest_and_scales_the_stride_once_with_storm() {
    let (mut d, mut b) = game(
        [Boran, Scorch, Varek],
        false,
        [[-354., 0.], [-414., 0.], [30., 96.]],
    );
    d.players[0].roster.boran.storm.form = crate::boran::Form::Charged;
    play(&mut d, &mut b, 0, at(SHIFT, HOME), 70);
    assert!(dist(d.players[0].position, add(HOME, [354., 0.])) < 0.05);
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp());
    assert_eq!(d.players[2].roster.a.hp, Varek.hp());
}

#[test]
fn rampage_brakes_at_a_wall_and_cannot_shoulder_through_it() {
    let (mut d, mut b) = game([Boran, Scorch], false, [[-215., 0.], [34., 0.]]);
    let a = &mut d.players[0].roster.a;
    let mut walls = a.walls.colliders.clone();
    walls.push(Collider::new(Solid::Round(22.), HOME, 0., 1., HEIGHT, 42));
    a.walls = World::new(walls);
    play(&mut d, &mut b, 0, at(SHIFT, HOME), 62);
    let caster = &d.players[0];
    assert!(!caster.roster.boran.charging());
    let p = sub(caster.position, HOME);
    assert!((-60.0..-22.0).contains(&p[0]), "{p:?}");
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp());
}

#[test]
fn rampage_shield_absorbs_contact_without_a_launch() {
    let (mut d, mut b) = game([Boran, Boran], false, [[-153., 0.], [15., 0.]]);
    let target = d.players[1].position;
    d.step(&mut b, art(), [at(SHIFT, target), at(Q, HOME)]);
    for _ in 1..68 {
        d.step(&mut b, art(), [Command::default(); 2]);
        assert!(!d.players[1].roster.tumbling());
    }
    let victim = &d.players[1].roster.a;
    assert_eq!(victim.shield, 45. - 18.);
    assert_eq!(victim.hp, Boran.hp());
    assert!(dist(victim.p, target) < 0.05);
}

#[test]
fn rampage_is_interruptible_and_a_net_never_refunds_the_cast() {
    let (mut d, mut b) = game([Boran, Scorch], false, [[-200., 0.], [145., 0.]]);
    play(&mut d, &mut b, 0, at(SHIFT, HOME), 16);
    assert!(d.players[0].roster.boran.charging());
    d.players[1].roster.a.foes[0].net = 0.35;
    play(&mut d, &mut b, 0, Command::default(), 2);
    let stopped = d.players[0].position;
    assert!(!d.players[0].roster.boran.charging());
    play(&mut d, &mut b, 0, at(SHIFT, HOME), 64);
    assert_eq!(d.players[0].position, stopped);
    assert!(d.players[0].roster.a.cd[SHIFT] > 6.5);
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp());
}

#[test]
fn rampage_sweeps_the_wider_shoulders_once_and_scales_only_once_in_storm() {
    for (form, width) in [
        (crate::boran::Form::Base, 80.5),
        (crate::boran::Form::Charged, 80.5 * 1.18),
    ] {
        let (mut d, mut b) = game(
            [Boran, Scorch, Saya],
            false,
            [[-270., 0.], [-94., width - 0.2], [55., -width - 0.2]],
        );
        d.players[0].roster.boran.storm.form = form;
        play(&mut d, &mut b, 0, at(SHIFT, HOME), 64);
        assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 18.);
        assert_eq!(d.players[2].roster.a.hp, Saya.hp());
    }
}
