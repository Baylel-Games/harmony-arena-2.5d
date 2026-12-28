//! Integration coverage for Silver Storm using live Arena command packets.
#![cfg(test)]

use super::*;
use crate::roster::duel::kit_tests::{at, game, play};

#[test]
fn war_cry_range_decides_whether_silver_stake_earns_its_shield_and_stun() {
    // Sample the Q radius BEFORE the lunge. Both positions are within C reach.
    for (range, shield, excess) in [(360., 45., 0.), (361., 30., 4.)] {
        let (mut d, mut b) = game([Varek, Boran], false, [[-range, 0.], O]);
        let [hunter, storm] = d.players.each_ref().map(|f| f.position);
        play(&mut d, &mut b, 1, at(Q, hunter), 1);
        assert_eq!(d.players[1].roster.a.total_shield(), shield);
        play(&mut d, &mut b, 0, at(C, storm), 22);
        assert_eq!(d.players[1].roster.a.hp, Boran.hp() - excess);
        let breached = excess > 0.;
        let remaining = if breached { 0. } else { 11. };
        assert_eq!(d.players[1].roster.a.total_shield(), remaining);
        assert_eq!(
            d.players[0].roster.a.total_shield(),
            if breached { 45. } else { 0. }
        );
        assert!((d.control(1).stun - if breached { 0.8 } else { 0. }).abs() < 0.001);
        play(&mut d, &mut b, 0, Command::default(), 8);
        assert_eq!(d.players[1].roster.a.total_shield(), remaining);
        let shove = dist(storm, d.players[1].position);
        assert!((shove - if breached { 50. } else { 0. }).abs() < 0.03);
    }
}

#[test]
fn awakening_on_stake_impact_resists_control_but_pays_the_hunter() {
    let (mut d, mut b) = game([Varek, Boran], false, [[-246., 0.], O]);
    let [hunter, storm] = d.players.each_ref().map(|f| f.position);
    play(&mut d, &mut b, 0, at(C, storm), 21);
    play(&mut d, &mut b, 1, at(R, hunter), 1);
    assert!(d.players[1].roster.a.resists_control());
    assert_eq!(d.players[1].roster.a.hp, Boran.hp() - 34.);
    assert_eq!(d.players[0].roster.a.foes[0].stun, 0.);
    assert_eq!(d.players[0].roster.a.total_shield(), 45.);
    // The flip should still happen. The blast spends exactly 35 shield.
    let contact = d.players[0].position;
    play(&mut d, &mut b, 0, Command::default(), 89);
    assert_eq!(d.players[1].position, storm);
    assert!((dist(contact, d.players[0].position) - 160.).abs() < 0.03);
    assert_eq!(d.players[0].roster.a.total_shield(), 10.);
    assert_eq!(d.players[0].roster.a.hp, Varek.hp());
    assert_eq!(d.players[1].roster.boran.storm_left(), 12.);
}

#[test]
fn vault_clears_primal_grab_by_height_while_an_ordinary_jump_is_caught() {
    for vault in [false, true] {
        let (mut d, mut b) = game([Boran, Varek], false, [O, [110., 0.]]);
        let [storm, hunter] = d.players.each_ref().map(|f| f.position);
        play(&mut d, &mut b, 1, at(JUMP, storm), 20);
        let second = if vault {
            at(JUMP, storm)
        } else {
            Command::default()
        };
        play(&mut d, &mut b, 1, second, 8);
        play(&mut d, &mut b, 0, at(E, hunter), 13);
        let a = &d.players[1].roster.a;
        assert!(a.z > 0. && !a.immune);
        assert_eq!(a.z > 65., vault);
        assert!(!d.captured(1));
        play(&mut d, &mut b, 0, Command::default(), 1);
        assert_eq!(d.captured(1), !vault);
        assert_eq!(d.players[1].roster.a.carried.is_some(), !vault);
        assert!(d.players[0].roster.a.cd[E] > 9.);
    }
}

#[test]
fn rejected_star_boy_locks_cannot_dodge_the_simultaneous_awakening_blast() {
    // Both openers acquire their targets on the second substep. Align this
    // with frame 40 of awakening and compare the adjacent input frames.
    for (slot, lock_frame) in [(C, 10), (R, 11)] {
        for contact_frame in [39, 40, 41] {
            let (mut d, mut b) = game([Boran, StarBoy], false, [O, [220., 0.]]);
            let [storm, star] = d.players.each_ref().map(|f| f.position);
            let lead = contact_frame - lock_frame;
            play(&mut d, &mut b, 0, at(R, star), lead);
            play(&mut d, &mut b, 1, at(slot, storm), 42 - lead);
            assert_eq!(d.players[1].roster.a.uses[slot], 1);
            assert!(d.players[0].roster.a.resists_control());
            assert!(!d.captured(0) && !d.players[1].roster.a.immune);
            assert_eq!(
                d.players[1].roster.a.hp,
                StarBoy.hp() - 35.,
                "slot {slot}, opener on frame {contact_frame}"
            );
        }
    }
}

#[test]
fn awakening_takes_inferno_and_all_three_burn_ticks_without_launch() {
    let (mut d, mut b) = game([Boran, Scorch], false, [O, [220., 0.]]);
    let [storm, fire] = d.players.each_ref().map(|f| f.position);
    play(&mut d, &mut b, 0, at(R, fire), 1);
    let mut hits = Vec::new();
    for frame in 1..=180 {
        let cast = if frame == 1 {
            at(R, storm)
        } else {
            Command::default()
        };
        let hp = d.players[0].roster.a.hp;
        play(&mut d, &mut b, 1, cast, 1);
        let victim = &d.players[0].roster;
        let damage = hp - victim.a.hp;
        if damage > 0. {
            if hits.is_empty() {
                assert!(victim.a.resists_control());
            }
            hits.push(damage);
        }
        assert!(!victim.tumbling());
    }
    assert_eq!(hits, [80., 3., 3., 3.]);
    assert!(d.players[0].roster.boran.storm_left() > 0.);
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 35.);
}
