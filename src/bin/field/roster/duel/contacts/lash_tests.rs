//! Both single-target strokes use the live chain, including the lateral
//! bend well outside the old 38-unit strip. Exercise the actual commands.
use super::*;
use crate::roster::duel::kit_tests::{game, play};

fn attack(point: V) -> Command {
    let mut keys = Keys::default();
    keys.hero.attack_held = true;
    Command::free_point(&keys, point)
}

#[test]
fn varek_link_bends_hit_on_both_sides_even_with_the_tip_far_past_the_body() {
    for siege in [false, true] {
        for (off, first, second) in [(-54., 14., 0.), (46., 0., 16.)] {
            let (mut d, mut b) = game([Varek, Scorch], siege, [[-142., 0.], [0., off]]);
            let aim = add(d.players[0].position, [290., 0.]);
            let cmd = attack(aim);
            play(&mut d, &mut b, 0, cmd, 24);
            assert_eq!(d.players[1].roster.a.hp, Scorch.hp());
            let mut replay = d.clone();
            for state in [&mut d, &mut replay] {
                play(state, &mut b, 0, cmd, 1);
                let c = state.players[0].roster.varek.cast.unwrap();
                assert!(dist(c.goal, state.players[1].position) > 140.);
                assert_eq!(state.players[1].roster.a.hp, Scorch.hp() - first);
                play(state, &mut b, 0, cmd, 24);
                assert_eq!(state.players[1].roster.a.hp, Scorch.hp() - first);
                play(state, &mut b, 0, cmd, 1);
                let c = state.players[0].roster.varek.cast.unwrap();
                assert!(dist(c.goal, state.players[1].position) > 140.);
                play(state, &mut b, 0, cmd, 9);
                assert_eq!(state.players[1].roster.a.hp, Scorch.hp() - first - second);
            }
            assert_eq!(d.signature(), replay.signature());
        }
    }
}

#[test]
fn varek_link_contacts_are_single_target_and_the_finisher_still_cleaves() {
    let (mut d, mut b) = game(
        [Varek, Scorch, Saya],
        false,
        [[-144., 0.], [0., -54.], [0., 45.]],
    );
    let cmd = attack(HOME);
    for (n, one, two) in [
        (25, 14., 0.),
        (25, 14., 16.),
        (29, 14., 16.),
        (1, 38., 40.),
    ] {
        play(&mut d, &mut b, 0, cmd, n);
        assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - one);
        assert_eq!(d.players[2].roster.a.hp, Saya.hp() - two);
    }
    // Both the tip and a middle link overlap separate enemies on the
    // contact frame. The closest intercepted body gets the only hit.
    let (mut d, mut b) = game(
        [Varek, Scorch, Saya],
        false,
        [[-145., 0.], [125., 0.], [0., -54.]],
    );
    play(&mut d, &mut b, 0, cmd, 30);
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp());
    assert_eq!(d.players[2].roster.a.hp, Saya.hp() - 14.);
}

#[test]
fn varek_late_moving_link_can_connect_once_but_does_not_fill_a_cone() {
    let (mut d, mut b) = game(
        [Varek, Scorch, Saya],
        false,
        [[-140., 0.], [0., -87.], [0., -130.]],
    );
    let cmd = attack(HOME);
    play(&mut d, &mut b, 0, cmd, 25);
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp());
    play(&mut d, &mut b, 0, cmd, 32);
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 14.);
    assert_eq!(d.players[2].roster.a.hp, Saya.hp());
}

#[test]
fn varek_chain_bend_never_hits_through_cover() {
    for off in [-54., 46.] {
        let (mut d, mut b) = game([Varek, Scorch], false, [[-142., 0.], [0., off]]);
        let a = &mut d.players[0].roster.a;
        let mut walls = a.walls.colliders.clone();
        walls.push(Collider::new(
            Solid::Round(21.),
            add(HOME, [-71., off * 0.5]),
            0.,
            1.,
            HEIGHT,
            42,
        ));
        a.walls = World::new(walls);
        play(&mut d, &mut b, 0, attack(HOME), 55);
        assert_eq!(d.players[1].roster.a.hp, Scorch.hp());
    }
}
