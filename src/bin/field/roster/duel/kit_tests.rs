//! Use the same command packets and two combat substeps as a real lobby.
use super::*;
use crate::tests::art;

pub(super) fn game<const N: usize>(
    heroes: [Hero; N],
    siege: bool,
    pos: [V; N],
) -> (Contest<N>, Stages<N>) {
    let (mut d, b) = Contest::new(art(), heroes).unwrap();
    let center = if siege {
        siege::at(0., -siege::ROAD)
    } else {
        HOME
    };
    if siege {
        d.set_siege();
        d.siege
            .as_mut()
            .unwrap()
            .progress
            .fill(progression::Progress::base_kit());
    }
    d.stage(pos.map(|p| add(center, p)));
    d.phase = Phase::Live(LIMIT);
    (d, b)
}
pub(super) fn at(slot: usize, p: V) -> Command {
    let mut keys = Keys::default();
    match slot {
        B => keys.skills[2] = true,
        C => keys.hero.giant = true,
        Q => keys.skills[0] = true,
        E => keys.skills[1] = true,
        R => keys.secondary = true,
        L => keys.primary = true,
        JUMP => keys.hero.jump = true,
        SHIFT => keys.hero.dash = true,
        _ => unreachable!(),
    }
    Command::free_point(&keys, p)
}
pub(super) fn play<const N: usize>(
    d: &mut Contest<N>,
    b: &mut Stages<N>,
    id: usize,
    c: Command,
    n: usize,
) {
    for frame in 0..n {
        let mut cmds = [Command::default(); N];
        cmds[id] = if frame == 0 { c } else { c.hold() };
        d.step(b, art(), cmds);
    }
}

#[test]
fn evading_a_poison_arrow_prevents_delayed_damage() {
    for siege in [false, true] {
        let (mut d, mut b) = game([Bekonto, Bekonto], siege, [[-150., 0.], [150., 0.]]);
        let [caster, target] = d.players.each_ref().map(|f| f.position);
        d.players[0].roster.hunter.tip = bekonto::Tip::Poison;
        for poisoned in [false, true] {
            let mut duel = d.clone();
            if poisoned {
                // Land one arrow, then dodge the next between two poison ticks.
                play(&mut duel, &mut b, 0, at(L, target), 1);
                play(&mut duel, &mut b, 0, Command::default(), 41);
            }
            let before = duel.players[1].roster.a.hp;
            play(&mut duel, &mut b, 0, at(L, target), 5);
            play(&mut duel, &mut b, 1, at(SHIFT, caster), 20);
            assert_eq!(duel.players[0].roster.hunter.shots, 1 + usize::from(poisoned));
            assert_eq!(duel.labels[1].hint, "EVADE");
            if !poisoned {
                assert_eq!(duel.players[1].roster.a.hp, before);
            }
            play(&mut duel, &mut b, 1, Command::default(), 195);
            let loss = Bekonto.hp() - duel.players[1].roster.a.hp;
            let expected = if poisoned { 11.492 + 6. * 1.326 } else { 0. };
            assert!(
                (loss - expected).abs() < 0.001,
                "siege={siege} poisoned={poisoned} loss={loss}"
            );
        }
    }
}

#[test]
fn ultimate_cooldowns_start_on_cast_in_both_maps() {
    for siege in [false, true] {
        for (hero, seconds) in [
            (Scorch, 35.), (Kumbaba, 28.), (StarBoy, 32.), (Saya, 35.),
            (Bekonto, 40.), (Abaraku, 40.),
        ] {
            let (mut d, mut b) = game([hero, Elder], siege, [O, [110., 0.]]);
            let target = d.players[1].position;
            play(&mut d, &mut b, 0, at(R, target), 6);
            let (left, total) = d.players[0].recharge(R);
            assert_eq!(total, seconds, "{hero:?}, siege={siege}");
            assert!((left - (seconds - 0.1)).abs() < 0.02, "{hero:?}, siege={siege}, left={left}");
        }
    }
}

#[test]
fn sky_volley_only_lands_on_a_fresh_deliberate_press_after_ninety_frames() {
    for siege in [false, true] {
        let (mut d, mut b) = game([Bekonto, Scorch], siege, [O, [270., 0.]]);
        let ultimate = at(R, d.players[1].position);
        play(&mut d, &mut b, 0, ultimate, 89);
        let mut early = d.clone();
        play(&mut early, &mut b, 0, ultimate, 40);
        assert!(early.players[0].roster.hunter.airborne_volley());
        let mut spam = d.clone();
        for _ in 0..8 {
            play(&mut spam, &mut b, 0, ultimate, 10);
            assert!(spam.players[0].roster.hunter.airborne_volley());
        }
        play(&mut spam, &mut b, 0, Command::default(), 12);
        play(&mut spam, &mut b, 0, ultimate, 1);
        assert!(!spam.players[0].roster.hunter.airborne_volley());
        play(&mut d, &mut b, 0, Command::default(), 1);
        assert!(d.players[0].roster.hunter.airborne_volley());
        play(&mut d, &mut b, 0, ultimate, 1);
        assert!(!d.players[0].roster.hunter.airborne_volley());
        assert!(d.players[0].roster.height() > 0.);
        play(&mut d, &mut b, 0, Command::default(), 59);
        assert_eq!(d.players[0].roster.height(), 0.);
        assert_eq!(d.players[0].roster.a.uses[R], 1);
        assert!((d.players[0].recharge(R).0 - 37.5).abs() < 0.02);
    }
}

#[test]
fn ground_attacks_hit_a_standing_hero_but_clear_sky_volley_on_both_maps() {
    let mut failures = Vec::new();
    for siege in [false, true] {
        for (hero, slot, gap, frames) in [
            (Colossus, L, 100., 28),
            (Colossus, B, 270., 70),
            (Colossus, SHIFT, 220., 60),
            (Colossus, C, 240., 45),
            (Bekonto, E, 180., 45),
            (Bekonto, C, 170., 125),
            (Boran, SHIFT, 210., 58),
            (Boran, R, 210., 90),
            (Saya, C, 95., 30),
            (Varek, L, 110., 50),
            (Ghoul, R, 170., 105),
            (Kumbaba, C, 150., 90),
            (Scorch, E, 180., 110),
            (WindDancer, E, 180., 90),
        ] {
            let (mut air, mut boards) = game([hero, Bekonto], siege, [[-gap, 0.], O]);
            let [from, to] = air.players.each_ref().map(|f| f.position);
            let mut ground = air.clone();
            play(&mut air, &mut boards, 1, at(R, from), 45);
            let attack = at(slot, to);
            play(&mut ground, &mut boards, 0, attack, frames);
            play(&mut air, &mut boards, 0, attack, frames);
            for (check, ok) in [
                ("ground hit", ground.players[1].roster.a.hp < Bekonto.hp()),
                ("no air hit", air.players[1].roster.a.hp == Bekonto.hp()),
                ("free", !air.control(1).held()),
                ("stationary", air.players[1].position == to),
                ("still flying", air.players[1].roster.hunter.airborne_volley()),
            ] {
                if !ok {
                    failures.push(format!("{check}: {hero:?} slot={slot} siege={siege}"));
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn sky_volley_clears_ice_blocks_but_fault_line_can_still_launch_bekonto() {
    for siege in [false, true] {
        let (mut d, mut b) = game([Colossus, Bekonto], siege, [[-150., 0.], [150., 0.]]);
        let [caster, target] = d.players.each_ref().map(|f| f.position);
        play(&mut d, &mut b, 1, at(R, caster), 45);
        assert!(d.players[1].roster.hunter.airborne_volley());
        let mut fault = d.clone();
        play(&mut fault, &mut b, 0, at(R, target), 85);
        assert!(fault.players[1].roster.a.hp < Bekonto.hp());
        assert!(!fault.players[1].roster.hunter.airborne_volley());

        for banked in [false, true] {
            let mut volley = d.clone();
            if banked {
                for _ in 0..3 {
                    play(&mut volley, &mut b, 1, at(L, caster), 24);
                }
                play(&mut volley, &mut b, 1, Command::default(), 30);
                assert_eq!(volley.players[1].roster.hunter.salvos, 3);
            }
            let pos = volley.players[1].position;
            let height = volley.players[1].roster.a.z;
            assert!((height - if banked { 165. } else { 250. }).abs() < 0.1);
            play(&mut volley, &mut b, 0, at(Q, pos), 90);
            play(&mut volley, &mut b, 0, at(L, pos), 60);
            assert_eq!(volley.players[0].roster.ice.launched, 1);
            let hero = &volley.players[1];
            assert_eq!(hero.roster.a.hp, Bekonto.hp());
            assert_eq!(hero.position, pos);
            assert!(hero.roster.hunter.airborne_volley());
        }
    }
}

#[test]
fn ice_block_passes_under_sky_volley_and_hits_the_next_ground_target() {
    let (mut d, mut b) = game(
        [Colossus, Bekonto, Scorch, StarBoy],
        true,
        [[-200., 0.], [40., 0.], [-370., 0.], [195., 0.]],
    );
    let caster = d.players[0].position;
    let target = d.players[1].position;
    play(&mut d, &mut b, 1, at(R, caster), 45);
    play(&mut d, &mut b, 0, at(Q, target), 90);
    play(&mut d, &mut b, 0, at(L, target), 60);
    assert_eq!(d.players[1].roster.a.hp, Bekonto.hp());
    assert_eq!(d.players[3].roster.a.hp, StarBoy.hp() - 36.);
}

#[test]
fn sun_hounds_can_bite_a_running_hero_on_both_maps() {
    for siege in [false, true] {
        let (mut d, mut b) = game([Bekonto, Scorch], siege, [[-420., 0.], [-220., 0.]]);
        let target = d.players[1].position;
        let cast = at(C, target);
        let run = Command { mv: [127, 0], ..Default::default() };
        for frame in 0..150 {
            let hunter = if frame == 0 { cast } else { Command::default() };
            d.step(&mut b, art(), [hunter, run]);
        }
        let runner = &d.players[1];
        assert!(runner.position[0] - target[0] > 550., "siege={siege}");
        assert!(d.players[0].roster.hunter.bites > 0, "siege={siege}");
        assert!(runner.roster.a.hp < Scorch.hp(), "siege={siege}");
    }
}

#[test]
fn sun_hounds_keep_the_marked_hero_until_a_lethal_bite_on_both_maps() {
    for siege in [false, true] {
        let (mut d, mut b) = game(
            [Bekonto, Scorch, Saya, StarBoy],
            siege,
            [[-200., 0.], [40., 0.], [-370., 0.], [-35., 90.]],
        );
        // Star Boy starts closer to the pack, off the line of the cast.
        // The marked hero survives one bite and dies to the next.
        let mark = d.players[1].position;
        d.players[1].roster.a.hp = 14.;
        play(&mut d, &mut b, 0, at(C, mark), 120);
        assert_eq!(d.players[1].roster.a.hp, 5., "first bite siege={siege}");
        assert_eq!(d.players[3].roster.a.hp, StarBoy.hp(), "early swap siege={siege}");

        play(&mut d, &mut b, 0, Command::default(), 120);
        assert!(d.players[1].roster.a.hp <= 0., "mark survived siege={siege}");
        assert!(d.players[3].roster.a.hp < StarBoy.hp(), "no retarget siege={siege}");
        assert_eq!(d.players[2].roster.a.hp, Saya.hp(), "wrong target siege={siege}");
    }
}

#[test]
fn sand_eruption_deals_28_once_per_target_on_both_maps() {
    for siege in [false, true] {
        let (mut d, mut b) = game([Kumbaba, Saya], siege, [[-150., 0.], O]);
        let target = d.players[1].position;
        play(&mut d, &mut b, 0, at(Q, target), 120);
        assert_eq!(d.players[1].roster.a.hp, Saya.hp() - 28., "siege={siege}");
    }
}

#[test]
fn sandwhirl_hits_center_and_outer_edge_equally_and_mirage_hits_once() {
    for siege in [false, true] {
        for (slot, offset, damage) in [(C, 0., 24.), (C, 63., 24.), (C, 68., 0.), (E, 0., 20.)] {
            let (mut d, mut b) = game([Kumbaba, Saya], siege, [[-150., 0.], [0., offset]]);
            let aim = add(d.players[0].position, [200., 0.]);
            play(&mut d, &mut b, 0, at(slot, aim), 120);
            assert_eq!(
                d.players[1].roster.a.hp,
                Saya.hp() - damage,
                "siege={siege} slot={slot} offset={offset}"
            );
        }
    }
}

#[test]
fn twin_pulse_afterglow_never_hits_a_guard_or_shield_twice() {
    for siege in [false, true] {
        let (mut d, mut b) = game([StarBoy, Saya], siege, [[-205., 0.], O]);
        let [caster, target] = d.players.each_ref().map(|p| p.position);
        let mut shielded = d.clone();
        shielded.players[1].roster.a.shield = 18.;
        play(&mut shielded, &mut b, 0, at(L, target), 25);
        assert_eq!(shielded.players[1].roster.a.hp, Saya.hp());
        assert_eq!(shielded.players[1].roster.a.total_shield(), 10.);
        play(&mut d, &mut b, 1, at(E, caster), 1);
        play(&mut d, &mut b, 0, at(L, target), 25);
        assert_eq!(d.players[1].roster.swallow.parries, 1);
        assert_eq!(d.players[1].roster.a.hp, Saya.hp());
    }
}

#[test]
fn star_boy_barrage_takes_exactly_ten_hits_from_a_shield_in_both_modes() {
    for siege in [false, true] {
        let (mut d, mut b) = game([StarBoy, Saya], siege, [[-205., 0.], O]);
        let command = at(E, d.players[1].position);
        d.players[1].roster.a.shield = 60.;
        play(&mut d, &mut b, 0, command, 28);
        assert_eq!(d.players[1].roster.a.total_shield(), 60.);
        // A replay from a snapshot with a projectile in flight must
        // resolve the same contacts. Satellite glints cannot consume HP.
        let mut replay = d.clone();
        for game in [&mut d, &mut replay] {
            play(game, &mut b, 0, command.hold(), 115);
            assert_eq!(game.players[0].roster.light.orbs, 10);
            assert_eq!(game.players[1].roster.a.total_shield(), 10.);
            assert_eq!(game.players[1].roster.a.hp, Saya.hp());
        }
    }
}

#[test]
fn tempest_braces_only_the_first_of_two_independent_primal_leaps() {
    let (mut d, mut boards) = game(
        [Boran, WindDancer, Boran],
        false,
        [[-400., 0.], O, [400., 0.]],
    );
    // Both land within reach of Liora, five frames apart and too far
    // apart to hit each other. Only the second should get a follow-up.
    for frame in 0..53 {
        let mut cmds = [Command::default(); 3];
        match frame {
            0 => cmds[0] = at(C, add(HOME, [-140., 0.])),
            5 => cmds[2] = at(C, add(HOME, [140., 0.])),
            38 => cmds[1] = at(R, add(HOME, [0., 400.])),
            40 => cmds[1] = at(Q, add(HOME, [0., 400.])),
            _ => {}
        }
        d.step(&mut boards, art(), cmds);
        let a = &d.players[1].roster.a;
        if frame == 43 {
            assert!(a.tempest_brace > 0);
        }
        if frame == 45 {
            assert_eq!(a.tempest_brace, 0);
            assert!(!a.tumbling());
            assert_eq!(a.hp, WindDancer.hp() - 22.);
        }
    }
    let a = &d.players[1].roster.a;
    assert_eq!(a.hp, WindDancer.hp() - 44.);
    assert!(a.response.can_catch_leap(2));
    assert!(!a.response.can_catch_leap(0));
}
