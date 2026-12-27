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
