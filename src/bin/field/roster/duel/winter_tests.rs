//! Colossus's two new casts in the real fixed-step combat pipeline.
use super::kit_tests::{at, game, play};
use super::*;
use crate::tests::art;

#[test]
fn winter_absorbs_silver_stake_damage_but_not_its_stun() {
    for siege in [false, true] {
        let (mut d, mut b) = game([Varek, Colossus], siege, [[-246., 0.], O]);
        let [hunter, target] = d.players.each_ref().map(|f| f.position);
        play(&mut d, &mut b, 1, at(E, hunter), 1);
        assert_eq!(d.players[1].roster.a.shield, 45.);
        play(&mut d, &mut b, 0, at(C, target), 22);
        assert_eq!(d.players[1].roster.a.hp, Colossus.hp());
        assert_eq!(d.players[1].roster.a.shield, 11.);
        assert!((d.control(1).stun - 0.8).abs() < 0.01);
        assert_eq!(d.players[0].roster.a.shield, 0.);
        play(&mut d, &mut b, 1, at(SHIFT, hunter), 8);
        assert_eq!(d.players[1].roster.a.uses[SHIFT], 0);
        assert_eq!(d.players[1].position, target);
        assert!(d.players[1].roster.ice.winter_live());
        play(&mut d, &mut b, 1, Command::default(), 41);
        assert_eq!(d.control(1).stun, 0.);
    }
}

#[test]
fn winter_absorbs_hunter_net_damage_but_not_the_full_root() {
    for siege in [false, true] {
        let (mut d, mut b) = game([Bekonto, Colossus], siege, [[-230., 0.], O]);
        let [hunter, target] = d.players.each_ref().map(|f| f.position);
        play(&mut d, &mut b, 1, at(E, hunter), 1);
        play(&mut d, &mut b, 0, at(Q, target), 1);
        for _ in 0..40 {
            if d.control(1).net > 0. {
                break;
            }
            play(&mut d, &mut b, 0, Command::default(), 1);
        }
        assert!((d.control(1).net - 1.8).abs() < 0.02);
        assert_eq!(d.players[1].roster.a.hp, Colossus.hp());
        assert_eq!(d.players[1].roster.a.shield, 36.);
        play(&mut d, &mut b, 1, Command::default(), 107);
        assert!(d.control(1).net > 0.);
        play(&mut d, &mut b, 1, Command::default(), 2);
        assert_eq!(d.control(1).net, 0.);
        assert!(d.players[1].roster.ice.winter_live());
    }
}

#[test]
fn winter_still_blocks_the_root_from_fully_absorbed_thornfruit() {
    for siege in [false, true] {
        let (mut d, mut b) = game([Elder, Colossus], siege, [[-246., 0.], O]);
        let caster = d.players[0].position;
        play(&mut d, &mut b, 1, at(E, caster), 1);
        // A marked hero has just stopped dashing inside the warning circle.
        let slot = enemy_slot(0, 1, siege).unwrap();
        let target = &mut d.players[0].roster.a.foes[slot];
        target.parasite = elder::Parasite::apply();
        target.moving_fast = true;
        let mut partial = d.clone();
        partial.players[1].roster.a.absorb(35.);
        play(&mut d, &mut b, 0, Command::default(), 25);
        assert_eq!(d.players[1].roster.a.shield, 30.);
        assert_eq!(d.players[1].roster.a.hp, Colossus.hp());
        assert_eq!(d.control(1).net, 0.);

        play(&mut partial, &mut b, 0, Command::default(), 25);
        assert_eq!(partial.players[1].roster.a.shield, 0.);
        assert_eq!(partial.players[1].roster.a.hp, Colossus.hp() - 5.);
        assert!(partial.control(1).net > 0.);
    }
}

#[test]
fn shatter_spends_only_the_remaining_native_shield_and_never_resets_the_clock() {
    let (mut d, mut b) = game([Colossus, Scorch], false, [[0., 0.], [158., 0.]]);
    let goal = d.players[1].position;
    play(&mut d, &mut b, 0, at(E, goal), 30);
    let a = &mut d.players[0].roster.a;
    assert_eq!(a.shield, 45.);
    assert_eq!(a.absorb(23.), 23.);
    assert_eq!(a.shield, 22.);
    let cd = a.cd[E];
    play(&mut d, &mut b, 0, at(E, goal), 1);
    let a = &d.players[0].roster.a;
    assert!(a.cd[E] < cd && a.cd[E] > 15.);
    assert_eq!(a.uses[E], 1);
    assert_eq!(a.shield, 0.);
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 10.);
    play(&mut d, &mut b, 0, at(E, goal), 242);
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 10.);
    assert_eq!(d.players[0].roster.ice.shatters, 1);
}

#[test]
fn frost_is_per_enemy_and_a_fully_broken_shield_can_still_shatter() {
    for siege in [true, false] {
        let (mut d, mut b) = game(
            [Colossus, Scorch, Saya, StarBoy],
            siege,
            [[0., 0.], [140., 0.], [-140., 0.], [0., 140.]],
        );
        let goal = d.players[1].position;
        play(&mut d, &mut b, 0, at(E, goal), 2);
        let a = &mut d.players[0].roster.a;
        assert_eq!(a.absorb(45.), 45.);
        for (seat, count) in [(1, 3), (2, 1), (3, 2)] {
            if let Some(slot) = enemy_slot(0, seat, siege) {
                a.foes[slot].frost = count;
            }
        }
        play(&mut d, &mut b, 0, at(E, goal), 1);
        assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 25.);
        assert!((d.control(1).freeze - 0.75).abs() < 0.01);
        assert_eq!(
            d.players[2].roster.a.hp,
            Saya.hp() - if siege { 0. } else { 15. }
        );
        assert_eq!(d.control(2).slow, if siege { 0. } else { 0.25 });
        assert_eq!(d.players[3].roster.a.hp, StarBoy.hp() - 20.);
        assert_eq!(d.control(3).slow, 0.40);
        let before = d.players[1].position;
        let escape = at(SHIFT, d.players[0].position);
        play(&mut d, &mut b, 1, escape, 44);
        assert_eq!(d.players[1].position, before);
        assert_eq!(d.players[1].action_counts()[SHIFT], 0);
        // Input is sampled once per 60 Hz frame. The final half-frame of
        // freeze expires before the next new command can be accepted.
        assert!(d.control(1).freeze > 0.);
        play(&mut d, &mut b, 1, Command::default(), 1);
        assert_eq!(d.control(1).freeze, 0.);
        play(&mut d, &mut b, 1, escape, 1);
        assert_eq!(d.players[1].action_counts()[SHIFT], 1);
        play(&mut d, &mut b, 1, Command::default(), 16);
        assert_eq!(d.control(3).slow, 0.);
    }
}

#[test]
fn sandstorm_guard_allows_punches_frost_and_shatter() {
    let (mut d, mut b) = game([Colossus, Kumbaba], false, [[0., 0.], [56., 0.]]);
    let goal = d.players[1].position;
    play(&mut d, &mut b, 0, at(E, goal), 2);
    let mut guard = at(B, d.players[0].position);
    guard.buttons |= 1 << 9;
    for n in 0..28 {
        let fist = if n == 0 {
            at(L, goal)
        } else {
            Command::default()
        };
        d.step(&mut b, art(), [fist, guard]);
        guard = guard.hold();
    }
    assert!(d.players[1].ward.guarding());
    let after_punch = d.players[1].roster.a.hp;
    assert!(after_punch < Kumbaba.hp());
    assert_eq!(d.players[0].roster.a.foes[0].frost, 1);
    d.players[0].roster.a.foes[0].frost = 3;
    d.step(&mut b, art(), [at(E, goal), guard]);
    assert_eq!(d.players[1].roster.a.hp, after_punch - 25.);
    assert!((d.control(1).freeze - 0.75).abs() < 0.01);
    assert_eq!(d.players[0].roster.a.foes[0].frost, 0);
    assert_eq!(d.players[0].roster.a.shield, 0.);
}

#[test]
fn shatter_spends_only_the_casters_shield_and_cannot_hurt_an_ally() {
    let (mut d, mut b) = game(
        [Colossus, Scorch, Colossus, StarBoy],
        true,
        [[0., 0.], [350., 0.], [-90., 0.], [500., 0.]],
    );
    let hero = d.players[0].position;
    play(&mut d, &mut b, 0, at(E, hero), 1);
    play(&mut d, &mut b, 2, at(E, hero), 3);
    for i in [0, 2] {
        assert_eq!(d.players[i].roster.a.total_shield(), 45.);
    }
    play(&mut d, &mut b, 0, at(E, hero), 1);
    assert_eq!(d.players[0].roster.a.total_shield(), 0.);
    assert_eq!(d.players[2].roster.a.total_shield(), 45.);
    assert_eq!(d.players[2].roster.a.hp, Colossus.hp());
}

#[test]
fn winter_and_fist_end_on_death_or_switch_without_leaving_a_detonation() {
    for death in [true, false] {
        let (mut d, mut b) = game([Colossus, Scorch], true, [[0., 0.], [150., 0.]]);
        let aim = d.players[1].position;
        play(&mut d, &mut b, 0, at(E, aim), 6);
        play(&mut d, &mut b, 0, at(C, aim), 12);
        assert_eq!(d.players[0].roster.a.uses[C], 1);
        if death {
            let f = &mut d.players[0];
            f.roster.a.hp = 0.;
            f.roster.check_impact(f.position, 0.);
        } else {
            d.switch_hero(0, Bekonto);
        }
        let a = &d.players[0].roster.a;
        assert_eq!(a.shield, 0.);
        assert!(!d.players[0].roster.ice.winter_live());
        play(&mut d, &mut b, 1, Command::default(), 245);
        assert_eq!(d.players[1].roster.a.hp, Scorch.hp());
    }
}

#[test]
fn winter_does_not_consume_a_charged_skyfall_click_or_grant_frost_on_landing() {
    let (mut d, mut b) = game([Colossus, Scorch], false, [[0., 0.], [300., 0.]]);
    let aim = d.players[1].position;
    play(&mut d, &mut b, 0, at(E, aim), 4);
    let mut leap = at(JUMP, aim);
    leap.buttons |= 1 << 10;
    play(&mut d, &mut b, 0, leap, 48);
    play(&mut d, &mut b, 0, Command::default(), 26);
    assert!(d.players[0].roster.ice.can_skyfall(&d.players[0].roster.a));
    play(&mut d, &mut b, 0, at(L, aim), 25);
    let f = &d.players[0].roster;
    assert_eq!(f.ice.landings, 1);
    assert!(f.ice.winter_live());
    assert_eq!(f.a.foes[0].frost, 0);
    assert!(d.players[1].roster.a.hp < Scorch.hp() - 26.);
}

#[test]
fn invulnerability_during_the_next_windup_does_not_cost_an_unblocked_hit_its_frost() {
    let (mut d, mut boards) = game([Colossus, Scorch], true, [[0., 0.], [54., 0.]]);
    let target = d.players[1].position;
    play(&mut d, &mut boards, 0, at(E, target), 2);
    let mut keys = at(L, target);
    keys.buttons |= 1 << 8;
    for frame in 0..52 {
        if frame == 24 {
            assert_eq!(d.players[0].roster.a.foes[0].frost, 1);
            // Protection spans the start of the second punch, not its hit.
            d.siege.as_mut().unwrap().safe[1] = 10;
        }
        d.step(&mut boards, art(), [keys, Command::default()]);
        keys = keys.hold();
    }
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 13. - 16.);
    assert_eq!(d.players[0].roster.a.foes[0].frost, 2);
}

#[test]
fn the_victims_slow_or_freeze_does_not_shorten_permafrost() {
    for freeze in [false, true] {
        let (mut d, mut boards) = game([Colossus, Scorch], false, [[0., 0.], [290., 0.]]);
        let aim = d.players[1].position;
        play(&mut d, &mut boards, 0, at(E, aim), 4);
        if freeze {
            d.players[0].roster.a.foes[0].freeze = 2.;
        }
        play(&mut d, &mut boards, 0, at(C, aim), 78);
        let gap = dist(d.players[0].position, d.players[1].position);
        assert!((gap - 150.).abs() < 0.2, "frozen={freeze}, gap={gap}");
        assert_eq!(d.control(1).slow, 0.2);
        assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 26.);
    }
}

// The same charge, input delay and locked point from either side. Read HP
// and launch state on the first frame that includes the impact.
fn skyfall_vs_saya(seat: usize, range: f32, delay: usize, reply: Command) -> (f32, bool, usize) {
    let mut heroes = [Colossus, Saya];
    let mut positions = [[-455., 0.], [range, 0.]];
    heroes.swap(0, seat);
    positions.swap(0, seat);
    let (mut d, mut b) = game(heroes, false, positions);
    let mut charge = at(JUMP, HOME);
    charge.buttons |= 1 << 10;
    play(&mut d, &mut b, seat, charge, 56);
    play(
        &mut d,
        &mut b,
        seat,
        Command::free_point(&Keys::default(), HOME),
        48,
    );
    assert!(d.players[seat].roster.a.z > 219.);
    for frame in 0..40 {
        let mut keys = [Command::default(); 2];
        if frame == 0 {
            keys[seat] = at(L, HOME);
        }
        if frame == delay {
            keys[1 - seat] = reply;
        }
        d.step(&mut b, art(), keys);
        if d.players[seat].roster.ice.landings == 1 {
            let a = &d.players[1 - seat].roster.a;
            if a.hp == Saya.hp() && range <= 140. {
                assert_eq!(d.labels[1 - seat].hint, "EVADE");
                assert_eq!(d.labels[1 - seat].at, d.frame);
            }
            return (
                Saya.hp() - a.hp,
                a.tumbling() || d.control(1 - seat).held(),
                frame + 1,
            );
        }
    }
    panic!("expected Skyfall to land");
}

#[test]
fn skyfall_wave_has_a_real_jump_window_and_preserves_the_direct_hit() {
    for seat in 0..2 {
        let jump = at(JUMP, HOME);
        let (direct, _, frames) = skyfall_vs_saya(seat, 50., 12, jump);
        assert!((direct - 43.7).abs() < 0.01);
        assert_eq!(frames, 21);
        let (damage, cc, _) = skyfall_vs_saya(seat, 140., 12, jump);
        assert_eq!((damage, cc), (0., false));
        // A late tap with the feet still on the ground is not an evade.
        assert!(skyfall_vs_saya(seat, 140., 18, jump).0 > 0.);
        let idle = Command::default();
        assert!((skyfall_vs_saya(seat, 96., 0, idle).0 - 43.7).abs() < 0.01);
        assert!((skyfall_vs_saya(seat, 97., 0, idle).0 - 39.1).abs() < 0.01);
        assert!((skyfall_vs_saya(seat, 335., 0, idle).0 - 26.588).abs() < 0.01);
        assert_eq!(skyfall_vs_saya(seat, 336., 0, idle).0, 0.);
    }
}

#[test]
fn skyfall_escape_needs_real_travel_and_must_land_outside_the_core() {
    for seat in 0..2 {
        let mut side = at(SHIFT, add(HOME, [0., 340.]));
        side.mv = [0, 127];
        let mut into = at(SHIFT, HOME);
        into.mv = [-127, 0];
        let (damage, cc, _) = skyfall_vs_saya(seat, 0., 12, side);
        assert_eq!((damage, cc), (0., false));
        assert!(skyfall_vs_saya(seat, 140., 12, into).0 > 0.);
        assert!(skyfall_vs_saya(seat, 140., 18, side).0 > 0.);
    }
}
