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
    if hero == Elder && slot == B {
        cmd.buttons |= 1 << 9; // Hold after raising the wall to launch a branch.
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
fn bekonto_bolts_reach_a_retreating_colossus_but_do_not_follow_a_sidestep() {
    for siege in [false, true] {
        let (initial, mut boards) = game([Bekonto, Colossus], siege, [[-150., 0.], [150., 0.]]);
        for slot in [L, B] {
            for lock in [true, false] {
                let mut front_damage = 0.;
                for (pose, facing_x, movement) in [
                    ("front", -1., [0, 0]),
                    ("back", 1., [0, 0]),
                    ("towards", -1., [-127, 0]),
                    ("away", 1., [127, 0]),
                    ("winter", 1., [0, 0]),
                    ("sidestep", 1., [0, 127]),
                ] {
                    let mut d = initial.clone();
                    let angle = facing([facing_x, 0.]);
                    d.players[1].yaw = angle;
                    d.players[1].roster.a.yaw = angle;
                    for frame in 0..30 {
                        let [from, to] = d.players.each_ref().map(|p| p.position);
                        let mut keys = Keys::default();
                        keys.primary = frame == 0 && slot == L;
                        keys.skills[2] = frame == 0 && slot == B;
                        let fire =
                            Command::from_keys(&keys, 0., Some(towards(from, to)), Some(to), lock);
                        let mut target = if pose == "winter" && frame == 0 {
                            at(E, from)
                        } else {
                            Command::default()
                        };
                        target.mv = movement;
                        d.step(&mut boards, crate::tests::art(), [fire, target]);
                    }
                    assert_eq!(d.players[0].roster.hunter.shots, 1);
                    let victim = &d.players[1].roster.a;
                    let lost = Colossus.hp() - victim.hp;
                    if pose == "front" {
                        assert!(lost > 0.);
                        front_damage = lost;
                    }
                    let absorbed = if pose == "winter" { 45. - victim.shield } else { 0. };
                    let expected = if pose == "sidestep" { 0. } else { front_damage };
                    assert!(
                        (lost + absorbed - expected).abs() < 0.001,
                        "siege={siege} slot={slot} lock={lock} {pose}: {lost} HP, {absorbed} shield"
                    );
                    assert!((d.labels[1].hp - lost).abs() < 0.001);
                    assert!((d.labels[1].absorbed - absorbed).abs() < 0.001);
                }
            }
        }
    }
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
        (Elder, B, 135),
        (Elder, E, 150),
    ] {
        for (siege, lock) in [(false, true), (true, false)] {
            for gap in [675., 676.] {
                let hp = cast(hero, slot, gap, [1., 0.], siege, lock, frames);
                assert_eq!(
                    hp > 0.,
                    gap <= 675.,
                    "{hero:?} slot {slot} gap {gap} siege {siege} damage {hp}"
                );
            }
        }
    }
}

#[test]
fn steel_traps_arm_at_the_outer_wire_even_when_the_aim_point_exceeds_cast_range() {
    // Along the aim line the outer wire ends at about 401.14 units:
    // 277.875 to the centre, then 126.4 * cos(30 degrees) plus 13.8.
    for (siege, lock) in [(false, true), (true, false)] {
        for (gap, frames, damage) in [(400., 22, 0.), (400., 23, 29.), (402., 30, 0.)] {
            let hit = cast(Bekonto, E, gap, [1., 0.], siege, lock, frames);
            assert_eq!(hit, damage, "siege {siege}, gap {gap}, frame {frames}");
        }
    }
}

#[test]
fn sky_volley_loses_a_target_who_leaves_the_original_shot_radius() {
    let (mut d, mut boards) = game([Bekonto, Scorch], false, [[-317.5, 0.], [317.5, 0.]]);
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
    assert!(dist(d.players[0].position, d.players[1].position) > 675.);
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp());
    let p = d.players[1].position;
    play(&mut d, &mut boards, 0, at(L, p), 1);
    assert_eq!(d.players[0].roster.hunter.shots, 1);
}
