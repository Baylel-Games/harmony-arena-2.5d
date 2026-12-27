//! Play the same input packets as a live match. The half-width of a
//! projectile must not extend the distance from the shooter's feet.
use super::kit_tests::{at, game, play};
use super::*;

fn cast(hero: Hero, slot: usize, gap: f32, axis: V, siege: bool, lock: bool, frames: usize) -> f32 {
    let offsets = [mul(axis, -0.5 * gap), mul(axis, 0.5 * gap)];
    let (mut d, mut boards) = game([hero, Scorch], siege, offsets);
    let at_start = d.players[1].position;
    let mut cmd = at(slot, at_start);
    if lock {
        cmd.buttons |= LOCK;
    }
    if hero == Scorch && slot == L {
        let from = d.players[0].position;
        let lunge = d.players[0].combat.opening_lunge();
        d.stage([offset(from, axis, -lunge), at_start]);
        play(&mut d, &mut boards, 0, cmd, 19);
        let origin = d.players[0].combat.shot_origin().unwrap();
        assert!(
            (dist(origin, at_start) - gap).abs() < 0.002,
            "{origin:?} vs {at_start:?}"
        );
        play(&mut d, &mut boards, 0, cmd.hold(), frames - 19);
    } else {
        play(&mut d, &mut boards, 0, cmd, frames);
    }
    Scorch.hp() - d.players[1].roster.a.hp
}

#[test]
fn ranged_basics_stop_at_the_same_world_boundary_in_both_maps() {
    let mut misses = Vec::new();
    for hero in [Scorch, Abaraku, Bekonto, StarBoy, Elder] {
        let reach = 450.;
        for (siege, axis, lock) in [
            (false, [1., 0.], false),
            (false, [-0.6, 0.8], true),
            (true, [-1., 0.], false),
        ] {
            for gap in [reach, reach + 1.] {
                let hp = cast(hero, L, gap, axis, siege, lock, 63);
                if (hp > 0.) != (gap <= reach) {
                    misses.push((hero, gap, siege, axis, lock, hp));
                }
            }
        }
    }
    assert!(misses.is_empty(), "{misses:?}");
}

#[test]
fn ranged_skills_cannot_extend_the_cap_by_locking_or_grazing_a_target() {
    for (hero, slot, frames) in [
        (StarBoy, B, 60),
        (StarBoy, E, 140),
        (StarBoy, C, 60),
        (StarBoy, R, 158),
        (Bekonto, B, 65),
        (Bekonto, Q, 79),
        (Scorch, R, 115),
        (Elder, E, 116),
    ] {
        for gap in [450., 451.] {
            let hp = cast(hero, slot, gap, [1., 0.], false, true, frames);
            assert_eq!(
                hp > 0.,
                gap <= 450.,
                "{hero:?} slot {slot} gap {gap} damage {hp}"
            );
        }
    }
}

#[test]
fn sky_volley_loses_a_target_who_leaves_the_original_shot_radius() {
    let (mut d, mut boards) = game([Bekonto, Scorch], false, [[-205., 0.], [205., 0.]]);
    let target = d.players[1].position;
    play(&mut d, &mut boards, 0, at(R, target), 50);
    play(&mut d, &mut boards, 0, at(L, target), 1);
    assert_eq!(d.players[0].roster.hunter.shots, 1);
    let mut still = d.clone();
    play(&mut still, &mut boards, 0, Command::default(), 40);
    assert!(still.players[1].roster.a.hp < Scorch.hp());
    let retreat = Command {
        mv: [127, 0],
        ..Default::default()
    };
    play(&mut d, &mut boards, 1, retreat, 40);
    assert!(dist(d.players[0].position, d.players[1].position) > 450.);
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp());
    let p = d.players[1].position;
    play(&mut d, &mut boards, 0, at(L, p), 1);
    assert_eq!(d.players[0].roster.hunter.shots, 1);
}
