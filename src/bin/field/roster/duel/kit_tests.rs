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
            .fill(progression::Progress::complete());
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
