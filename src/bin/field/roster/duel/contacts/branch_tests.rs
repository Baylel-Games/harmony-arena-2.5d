use super::*;
use crate::roster::duel::kit_tests::{at, game, play};

fn last_branch(enemy: Hero) -> (Duel, Boards, V) {
    let (mut d, mut b) = game([Elder, enemy], false, [[-130., 0.], [130., 0.]]);
    let [me, them] = d.players.each_ref().map(|p| p.position);
    play(&mut d, &mut b, 0, at(B, them), 74);
    for _ in 0..8 {
        play(&mut d, &mut b, 0, at(B, add(me, [0., -220.])), 31);
    }
    let grove = &d.players[0].roster.grove;
    assert_eq!(grove.obstacles().count(), 1);
    let trunk = grove.obstacles().next().unwrap().pos;
    d.stage([add(trunk, [-34., 0.]), add(trunk, [124., 0.])]);
    (d, b, trunk)
}

#[test]
fn lone_branch_stops_a_hunter_net_until_the_last_spear_is_spent() {
    let (mut d, mut b, trunk) = last_branch(Bekonto);
    let [me, them] = d.players.each_ref().map(|p| p.position);
    let a = &d.players[1].roster.a;
    assert!(a.branch_cover(them, me));
    assert!(!d.players[0].roster.a.branch_cover(me, them));
    assert!(d.players[0].roster.grove.covers(them, me));
    for (dy, blocked) in [(11.6, true), (11.8, false)] {
        assert_eq!(
            a.branch_cover(add(them, [0., dy]), add(me, [0., dy])),
            blocked
        );
    }
    assert!(!a.branch_cover(add(trunk, [-95., 0.]), me));
    let mut open = d.clone();
    play(&mut d, &mut b, 1, at(Q, me), 30);
    assert_eq!(d.players[0].roster.a.hp, Elder.hp());
    assert_eq!(d.control(0).net, 0.);
    play(&mut open, &mut b, 0, at(B, them), 2);
    assert_eq!(open.players[0].roster.grove.branches(), 0);
    play(&mut open, &mut b, 1, at(Q, me), 30);
    assert!(open.players[0].roster.a.hp < Elder.hp());
    assert!(open.control(0).net > 0.);
}

#[test]
fn varek_stake_and_flame_respect_the_last_branch_and_the_open_gap() {
    let (base, mut b, trunk) = last_branch(Varek);
    for slot in [C, E] {
        for open in [false, true] {
            let mut d = base.clone();
            let gap = if slot == C { 72. } else { 124. };
            let elder = add(trunk, [-34., 0.]);
            d.stage([elder, add(trunk, [gap, 0.])]);
            if open {
                play(&mut d, &mut b, 0, at(B, add(elder, [0., -220.])), 2);
            }
            play(&mut d, &mut b, 1, at(slot, elder), 24);
            let damage = if slot == C { 34. } else { 36. };
            if slot == C {
                assert_eq!(d.control(0).stun > 0., open);
                assert_eq!(d.players[1].roster.a.shield > 0., open);
                assert_eq!(d.players[1].roster.varek.cast.unwrap().hit, open);
            } else {
                play(&mut d, &mut b, 1, at(L, elder), 50);
            }
            assert_eq!(
                d.players[0].roster.a.hp,
                Elder.hp() - if open { damage } else { 0. }
            );
        }
    }
}

#[test]
fn final_contact_uses_the_local_source_and_the_incoming_direction() {
    let (base, mut b, trunk) = last_branch(StarBoy);
    let side = add(trunk, [-34., 100.]);
    for (strike, blocked) in [
        (Strike::touch([-1., 0.]), true),
        (Strike::touch([0., -1.]), false),
        (
            Strike::touch([-1., 0.]).sounding(HitSound::PoisonTick),
            false,
        ),
        (Strike::touch([-1., 0.]).from(side), false),
        (Strike::touch([0., -1.]).from(add(trunk, [75., 0.])), true),
    ] {
        let mut d = base.clone();
        d.players[1].roster.a.dealt.add(15., strike);
        d.substep(&mut b, true);
        assert_eq!(
            d.players[0].roster.a.hp,
            Elder.hp() - if blocked { 0. } else { 15. }
        );
    }
}

#[test]
fn simultaneous_attacks_are_screened_independently_on_opposite_sides() {
    let (base, mut boards, trunk) = last_branch(Bekonto);
    for reverse in [false, true] {
        let mut d = base.clone();
        let a = &mut d.players[1].roster.a;
        let source = a.p;
        let flank = add(trunk, [-34., -85.]);
        let mut attacks = [
            (15., Strike::touch([-1., 0.]).from(source)),
            (8., Strike::touch([0., 1.]).from(flank)),
        ];
        if reverse {
            attacks.reverse();
        }
        for (damage, strike) in attacks {
            a.strike(0, damage, WHITE, strike);
        }
        d.substep(&mut boards, true);
        assert_eq!(d.players[0].roster.a.hp, Elder.hp() - 8.);
    }
}

#[test]
fn sparring_bolt_cannot_drain_a_shield_through_the_last_branch() {
    let (mut d, _, trunk) = last_branch(Scorch);
    let r = &mut d.players[0].roster;
    let a = &mut r.a;
    a.spar = true;
    a.timer = 1.;
    a.p = add(trunk, [-20., 0.]);
    a.shield = 20.;
    // Both shots reach the 44-unit shield boundary before touching bark.
    for (dx, shield) in [(40., 20.), (-40., 8.)] {
        let p = add(a.p, [dx, 0.]);
        a.hostile.push(Hostile {
            source: 0,
            p,
            d: towards(p, a.p),
            remaining: 100.,
        });
        a.incoming(&r.grove, &mut r.swallow, None);
        assert!(a.hostile.is_empty());
        assert_eq!(a.shield, shield);
    }
}

#[test]
fn the_last_branch_stops_screening_after_expiry() {
    let (mut d, mut b, _) = last_branch(Abaraku);
    let [me, them] = d.players.each_ref().map(|p| p.position);
    assert!(d.players[1].roster.a.branch_cover(them, me));
    play(&mut d, &mut b, 0, Command::default(), 240);
    assert!(!d.players[1].roster.a.branch_cover(them, me));
    play(&mut d, &mut b, 1, at(L, me), 3);
    assert!(d.players[0].roster.a.hp < Elder.hp());
}

#[test]
fn branch_rejects_stun_and_blow_but_keeps_an_existing_burn_tick() {
    let (mut d, mut b, _) = last_branch(Kumbaba);
    let f = &mut d.players[1];
    let burn = &mut f.roster.a.foes[0].burn;
    burn.refresh();
    for _ in 0..53 {
        burn.tick();
    }
    f.ward.stunned[0] = 0.6;
    f.roster
        .a
        .dealt
        .add(24., Strike::blow([-1., 0.], 3, 70., 1200.));
    d.substep(&mut b, true);
    assert_eq!(
        d.players[0].roster.a.hp,
        Elder.hp() - crate::fire::BURN_DAMAGE
    );
    assert_eq!(d.control(0).stun, 0.);
    assert!(!d.players[0].roster.a.tumbling());
    d.substep(&mut b, true);
    assert_eq!(d.control(0).stun, 0.);
    assert_eq!(
        d.players[0].roster.a.hp,
        Elder.hp() - crate::fire::BURN_DAMAGE
    );
}

#[test]
fn twin_gates_branches_cover_allies_in_secondary_slots_but_allow_return_fire() {
    let (mut d, mut b) = game(
        [Elder, Scorch, StarBoy, Saya],
        true,
        [[0., 0.], [200., 0.], [-58., 0.], [210., 119.]],
    );
    let enemy = d.players[1].position;
    play(&mut d, &mut b, 0, at(B, enemy), 74);
    let slot = enemy_slot(1, 2, true).unwrap();
    let held = d.players[2].roster.a.hp;
    let other = d.players[1].roster.a.hp;
    d.players[1]
        .roster
        .a
        .collateral
        .push((slot, 11., Strike::touch([-1., 0.])));
    d.players[2]
        .roster
        .a
        .dealt
        .add(13., Strike::touch([1., 0.]));
    d.substep(&mut b, true);
    assert_eq!(d.players[2].roster.a.hp, held);
    assert_eq!(d.players[1].roster.a.hp, other - 13.);
}
