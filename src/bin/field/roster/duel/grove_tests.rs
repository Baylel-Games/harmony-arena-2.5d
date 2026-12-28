//! Use the same command packets and two combat substeps as a real lobby.
use super::*;
use crate::tests::art;

use super::kit_tests::{at, game, play};

#[test]
fn six_seats_have_distinct_hero_targets_and_the_last_summon_block_is_reachable() {
    let heroes = [Kumbaba, Abaraku, Saya, StarBoy, Scorch, Elder];
    let (mut d, mut b) = game(
        heroes,
        true,
        [
            [-320., 0.],
            [245., -145.],
            [-320., -145.],
            [245., 145.],
            [-320., 145.],
            [245., 0.],
        ],
    );
    let target = add(d.players[5].position, [-159., 0.]);
    play(&mut d, &mut b, 5, at(Q, target), 56);
    for (i, p) in d.players.iter().enumerate() {
        assert_eq!(p.ward.hero_targets.count_ones(), 3);
        for (j, other) in d.players.iter().enumerate() {
            if i & 1 == j & 1 {
                assert_eq!(enemy_slot(i, j, true), None);
                continue;
            }
            let slot = enemy_slot(i, j, true).unwrap();
            let foe = p.roster.a.foes[slot];
            assert_eq!(foe.form, Some(heroes[j]));
            assert_eq!(foe.p, other.position);
            let mut aim = at(L, other.position);
            aim.buttons |= LOCK;
            assert_eq!(aim.lock(i, p.position, &d.snapshot(), true), Some(slot));
        }
    }
    let attacker = &mut d.players[4];
    assert_eq!(attacker.roster.a.foes.len(), MAX_TARGETS);
    let sapling = siege::Battlefield::<6>::SLOTS + 2 * elder::PETS + elder::SAPLING;
    assert!(sapling >= 64 && !attacker.roster.a.foes[sapling].hidden);
    attacker.roster.a.hit(sapling, 999., SUN);
    attacker
        .roster
        .a
        .hit(enemy_slot(4, 5, true).unwrap(), 15., SUN);
    d.substep(&mut b, true);
    assert!(d.players[5].roster.grove.pet(elder::SAPLING).is_none());
    assert_eq!(d.players[5].roster.a.hp, Elder.hp() - 15.);
    for i in 0..5 {
        assert_eq!(d.players[i].roster.a.hp, heroes[i].hp());
    }
}
#[test]
fn hostile_wall_blocks_shots_and_movement_until_the_branch_is_spent() {
    for opponent in [StarBoy, Scorch] {
        let (mut d, mut b) = game([Elder, opponent], false, [[-130., 0.], [130., 0.]]);
        let [me, them] = d.players.each_ref().map(|p| p.position);
        play(&mut d, &mut b, 0, at(B, them), 74);
        let count = |d: &Duel| {
            d.players[1]
                .roster
                .a
                .walls
                .colliders
                .iter()
                .filter(|c| c.tag == elder::BARK)
                .count()
        };
        assert_eq!(count(&d), 9);
        assert!(d.players[0].roster.a.clear(me, them));
        assert!(!d.players[1].roster.a.clear(them, me));
        play(&mut d, &mut b, 1, at(L, me), 62);
        assert_eq!(
            d.players[0].roster.a.hp,
            Elder.hp(),
            "{opponent:?} shot went through bark"
        );
        play(&mut d, &mut b, 0, at(B, them), 45);
        assert_eq!(count(&d), 8);
        assert!(d.players[1].roster.a.clear(them, me));
        // A single gap clears a ray. A fireball starts at Scorch's
        // kicking foot and needs room for its entire radius.
        if opponent == Scorch {
            for _ in 0..2 {
                play(&mut d, &mut b, 0, at(B, them), 39);
            }
            assert_eq!(count(&d), 6);
        }
        play(&mut d, &mut b, 1, at(L, me), 62);
        assert!(
            d.players[0].roster.a.hp < Elder.hp(),
            "{opponent:?} could not fire through the gap"
        );
        d.switch_hero(0, Colossus);
        play(&mut d, &mut b, 0, Command::default(), 2);
        assert_eq!(count(&d), 0);
    }
}
#[test]
fn heroes_can_walk_through_a_spent_section_of_an_enemy_wall() {
    let (mut d, mut b) = game([Elder, StarBoy], false, [[-130., 0.], [130., 0.]]);
    let [me, them] = d.players.each_ref().map(|p| p.position);
    play(&mut d, &mut b, 0, at(B, them), 74);
    let walk = Command {
        mv: [-127, 0],
        ..Command::default()
    };
    play(&mut d, &mut b, 1, walk, 54);
    assert!(d.players[1].position[0] - me[0] > 108.);
    assert!(d.players[1].position[0] - me[0] < 150.);
    for _ in 0..3 {
        play(&mut d, &mut b, 0, at(B, them), 39);
    }
    play(&mut d, &mut b, 1, walk, 24);
    assert!(d.players[1].position[0] - me[0] < 75.);
}
#[test]
fn enemy_projectiles_kill_a_plant_without_hitting_the_hero_behind_it() {
    for siege in [true, false] {
        for h in [StarBoy, Scorch, Elder] {
            let (mut d, mut b) = game([Elder, h], siege, [[-256., 0.], [270., 0.]]);
            let p = d.players[0].position;
            let at_center = add(p, [246., 0.]);
            play(&mut d, &mut b, 0, at(C, at_center), 35);
            assert!(d.players[0].roster.grove.pet(0).is_some());
            let mut k = Keys::default();
            k.hero.attack_held = true;
            let cmd = Command::free_point(&k, at_center);
            for _ in 0..280 {
                d.step(&mut b, art(), [Command::default(), cmd]);
                if d.players[0].roster.grove.pet(0).is_none() {
                    break;
                }
            }
            assert!(
                d.players[0].roster.grove.pet(0).is_none(),
                "{h:?} siege {siege}"
            );
            assert_eq!(d.players[0].roster.a.hp, Elder.hp());
            let i = if siege {
                siege::Battlefield::<2>::SLOTS
            } else {
                2
            };
            play(&mut d, &mut b, 0, Command::default(), 2);
            assert!(d.players[1].roster.a.foes[i].hidden);
            assert_eq!(d.players[1].ward.hero_targets & (1 << i), 0);
        }
    }
}
#[test]
fn two_enemy_forests_use_disjoint_slots_and_never_award_troop_xp() {
    let (mut d, mut b) = game(
        [Kumbaba, Elder, Scorch, Elder],
        true,
        [[-325., -115.], [245., -145.], [-325., 115.], [245., 145.]],
    );
    for t in 0..167 {
        let mut cmds = [Command::default(); 4];
        if matches!(t, 0 | 27 | 54 | 86) {
            for j in [1, 3] {
                cmds[j] = at(
                    match t {
                        54 => Q,
                        86 => R,
                        _ => C,
                    },
                    add(d.players[j].position, [-159., 0.]),
                );
            }
        }
        d.step(&mut b, art(), cmds);
    }
    let base = siege::Battlefield::<4>::SLOTS;
    for attacker in [0, 2] {
        let f = &d.players[attacker];
        assert_eq!(f.roster.a.foes.len(), base + 2 * elder::PETS);
        assert_eq!(f.ward.hero_targets, 1 | (1 << (base - 1)));
        for owner in [1, 3] {
            for k in 0..elder::PETS {
                let t = f.roster.a.foes[base + owner / 2 * elder::PETS + k];
                let (p, _, _) = d.players[owner]
                    .roster
                    .grove
                    .pet(k)
                    .unwrap_or_else(|| panic!("missing pet {k} on {owner}"));
                // Only the giant and the two small Treants can walk between
                // the opening snapshot and the end of the substep.
                if k >= elder::SAPLING - 1 {
                    assert!(dist(t.p, p) <= tempo::court(1050.) * STEP + 0.001);
                } else {
                    assert_eq!(t.p, p);
                }
                assert!(!t.hidden && t.form.is_none() && !t.structure && !t.lane_unit);
            }
        }
    }
    d.siege.as_mut().unwrap().progress[0] = progression::Progress::default();
    let previous = d.siege.as_ref().unwrap().progress[0].xp;
    let high = base + 2 * elder::PETS - 1;
    assert_eq!(high, d.players[0].roster.a.foes.len() - 1);
    assert!(high >= 64, "exercise the high half of the hit mask");
    d.players[0].roster.a.hit(high, 100., SUN);
    d.players[0].roster.a.hit(base + elder::PETS + 2, 100., SUN);
    d.step(&mut b, art(), Default::default());
    assert!(d.players[3].roster.grove.pet(2).is_none());
    assert!(d.players[3].roster.grove.pet(elder::SAPLING + 1).is_none());
    assert!(d.players[3].roster.grove.pet(elder::SAPLING).is_some());
    assert!(d.players[1].roster.grove.pet(elder::SAPLING + 1).is_some());
    assert!(d.players[1].roster.grove.pet(2).is_some());
    assert_eq!(d.siege.as_ref().unwrap().progress[0].xp, previous);
}
#[test]
fn vine_passes_plants_and_allies_and_catches_first_enemy_hero() {
    let (mut d, mut b) = game(
        [Elder, Elder, Bekonto, StarBoy],
        true,
        [[-230., 0.], [224., 0.], [-99., 0.], [89., 0.]],
    );
    let first = d.players[3].position;
    let far = d.players[1].position;
    play(&mut d, &mut b, 1, at(C, add(first, [-90., 0.])), 37);
    play(&mut d, &mut b, 0, at(E, far), 61);
    assert!(d.captured(3));
    assert!(!d.captured(1) && !d.captured(2));
    let swap = Command {
        buttons: SWITCH | 5,
        ..Default::default()
    };
    play(&mut d, &mut b, 3, swap, 2);
    assert_eq!(d.players[3].roster.hero(), StarBoy);
    play(&mut d, &mut b, 0, at(E, far), 1);
    play(&mut d, &mut b, 3, at(SHIFT, far), 51);
    assert!(!d.captured(3));
    assert!(d.players[3].roster.a.hp < StarBoy.hp());
    assert!(d.control(3).stun > 0.);
    assert!(dist(d.players[0].position, first) < 42.);
}

#[test]
fn passing_on_the_vine_releases_the_target_and_leaves_a_replayable_ground_mark() {
    for twin in [false, true] {
        let (mut d, mut b) = game([Elder, Bekonto], twin, [[-80., 0.], [80., 0.]]);
        let [from, to] = d.players.each_ref().map(|p| p.position);
        let cast = at(E, to);
        play(&mut d, &mut b, 0, cast, 39);
        assert!(d.captured(1));
        play(&mut d, &mut b, 0, cast.hold(), 40);
        assert!(!d.captured(1));
        assert_eq!(d.players[0].position, from);
        assert!(d.players[0].roster.grove.recast(E));
        let mut replay = d.clone();
        let mut follow = d.clone();
        play(&mut d, &mut b, 0, cast.hold(), 72);
        assert!(!d.players[0].roster.grove.recast(E));
        assert_eq!(d.players[0].position, from);
        assert_eq!(d.players[0].roster.grove.dives, 0);
        for g in [&mut follow, &mut replay] {
            play(g, &mut b, 0, at(E, from), 72);
            assert!(dist(g.players[0].position, to) < 40.);
            assert_eq!(g.players[0].roster.grove.dives, 1);
        }
        assert_eq!(follow.signature(), replay.signature());
        assert_ne!(d.signature(), follow.signature());
    }
}

// All five blooms have spawned 0.8 s after release. Isolate the forest's
// own root, slow and air snare from the blooms' bites and the Treant's slam.
fn clear_forest_summons(d: &mut Contest<2>) {
    for slot in 2..elder::SAPLING {
        d.players[0].roster.grove.hurt_pet(slot, 1000.);
    }
}

#[test]
fn forest_roots_for_1330_ms_at_release_but_allows_attacks() {
    let (mut d, mut b) = game([Elder, Abaraku], false, [[-144., 0.], [144., 0.]]);
    let [caster, victim] = d.players.each_ref().map(|p| p.position);
    // Keep the new Treant out of the return beam's path.
    play(&mut d, &mut b, 0, at(R, add(HOME, [0., -220.])), 29);
    d.substep(&mut b, true);
    assert!(!d.control(1).held());
    d.substep(&mut b, true); // 60th physics tick, exactly 0.50 seconds.
    assert_eq!(d.control(1).net, 1.33);
    assert_eq!(d.control(1).stun, 0.);
    assert_eq!(d.players[1].roster.a.hp, Abaraku.hp());

    let mut attack = at(L, caster);
    attack.mv = [127, 0];
    play(&mut d, &mut b, 1, attack, 1);
    assert_eq!(d.players[1].roster.a.uses[L], 1);
    assert!(d.players[0].roster.a.hp < Elder.hp());
    let mut run = at(JUMP, caster);
    run.mv = attack.mv;
    play(&mut d, &mut b, 1, run, 47);
    clear_forest_summons(&mut d);
    play(&mut d, &mut b, 1, run.hold(), 31);
    assert_eq!(d.players[1].roster.a.uses[JUMP], 0);
    assert_eq!(d.players[1].position, victim);
    // At 120 Hz, 1.33 s expires between physics ticks 159 and 160.
    d.substep(&mut b, true);
    assert!((d.control(1).net - (1.33 - 159. * STEP)).abs() < 0.00001);
    d.substep(&mut b, true);
    assert_eq!(d.control(1).net, 0.);
    assert_eq!(d.control(1).slow, 0.2);
    play(&mut d, &mut b, 1, run.hold(), 3);
    assert!(d.players[1].position[0] > victim[0]);
    assert_eq!(d.control(1).net, 0.);
}

#[test]
fn sandwhirl_avoids_the_forest_root_without_a_delayed_reapplication() {
    let (mut d, mut b) = game([Elder, Kumbaba], false, [[-246., 0.], O]);
    play(&mut d, &mut b, 0, at(R, HOME), 29);
    let caster = d.players[0].position;
    play(&mut d, &mut b, 1, at(C, caster), 1);
    assert!(d.players[1].ward.whirling());
    assert_eq!(d.control(1).net, 0.);
    play(&mut d, &mut b, 1, Command::default(), 60);
    assert!(!d.players[1].ward.whirling());
    assert!(d.control(1).slow > 0.);
    assert_eq!(d.control(1).net, 0.);
}

#[test]
fn forest_roots_all_three_enemy_heroes_but_neither_ally_in_twin_gates() {
    let (mut d, mut b) = game(
        [Elder, Scorch, Bekonto, Abaraku, Saya, Varek],
        true,
        [
            [-270., 0.],
            [120., 0.],
            [-120., -70.],
            [190., -70.],
            [-120., 70.],
            [240., 70.],
        ],
    );
    play(&mut d, &mut b, 0, at(R, siege::at(0., -siege::ROAD)), 30);
    for seat in 0..6 {
        let cc = d.control(seat);
        assert_eq!(cc.net, if seat % 2 == 1 { 1.33 } else { 0. }, "seat {seat}");
        assert_eq!(cc.stun, 0.);
    }
}

#[test]
fn forest_only_grounds_a_jumping_hero_after_the_warning() {
    let (mut d, mut b) = game([Elder, StarBoy], false, [[-154., 0.], [131., 0.]]);
    let [me, them] = d.players.each_ref().map(|p| p.position);
    play(&mut d, &mut b, 0, at(R, me), 30 + 48);
    clear_forest_summons(&mut d);
    play(&mut d, &mut b, 0, Command::default(), 32);
    assert_eq!(d.control(1).net, 0.);
    assert_eq!(d.players[1].roster.a.hp, StarBoy.hp());
    assert!(d.control(1).slow >= 0.19);
    play(&mut d, &mut b, 1, at(JUMP, them), 13);
    assert!(d.players[1].roster.a.z > 16.);
    assert_eq!(d.control(1).stun, 0.);
    play(&mut d, &mut b, 1, Command::default(), 10);
    assert_eq!(d.players[1].roster.a.z, 0.);
    assert!(d.control(1).stun > 0.6);
    assert_eq!(d.players[1].roster.a.hp, StarBoy.hp() - 10.);
}

#[test]
fn thornfruit_punishes_a_real_flicker_but_not_running_or_switching_out() {
    for case in 0..3 {
        let (mut d, mut b) = game([Elder, StarBoy], false, [[-95., 0.], [95., 0.]]);
        let them = d.players[1].position;
        let mut keys = Keys::default();
        keys.hero.attack_held = true;
        play(&mut d, &mut b, 0, Command::free_point(&keys, them), 86);
        play(&mut d, &mut b, 0, Command::default(), 19);
        assert_eq!(d.players[1].roster.a.hp, StarBoy.hp() - 36.);
        if case == 2 {
            d.switch_hero(0, Scorch);
            d.switch_hero(0, Elder);
        }
        let mut action = if case == 0 {
            Command::default()
        } else {
            at(SHIFT, add(them, [180., 0.]))
        };
        action.mv = [127, 0];
        play(&mut d, &mut b, 1, action, 9);
        play(&mut d, &mut b, 1, Command::default(), 29);
        if case == 1 {
            assert_eq!(d.players[1].roster.a.hp, StarBoy.hp() - 51.);
            assert!(d.control(1).net > 0.);
        } else {
            assert_eq!(d.players[1].roster.a.hp, StarBoy.hp() - 36.);
            assert_eq!(d.control(1).net, 0.);
        }
    }
}

#[test]
fn sapling_parry_faces_the_swing_not_the_distant_elder() {
    for face_treant in [true, false] {
        let (mut d, mut b) = game([Elder, Kumbaba], false, [[-300., 0.], [0., 0.]]);
        let owner = d.players[0].position;
        let site = add(HOME, [60., 0.]);
        play(&mut d, &mut b, 0, at(Q, site), 30);
        let mut keys = Keys::default();
        keys.hero.guard_held = true;
        keys.skills[2] = true;
        let guard = Command::free_point(&keys, if face_treant { site } else { owner });
        play(&mut d, &mut b, 1, guard, 46);
        assert!(d.players[1].ward.guarding());
        assert_eq!(
            d.players[1].roster.a.hp,
            Kumbaba.hp() - if face_treant { 0. } else { 18. }
        );
        assert_eq!(d.players[0].roster.a.hp, Elder.hp());
        assert_eq!(d.players[0].roster.grove.pet(elder::SAPLING).unwrap().1, 1.);
        assert_eq!(d.labels[1].hint == "PARRY", face_treant);
    }
}

#[test]
fn parry_at_the_edge_of_a_treants_swing_reflects_to_the_treant() {
    let (mut d, mut b) = game([Elder, Kumbaba], false, [[-300., 0.], [0., 0.]]);
    let site = add(HOME, [60., 0.]);
    play(&mut d, &mut b, 0, at(Q, site), 49);
    // Back up while the arm is raised, just beyond the 80-unit parry
    // threshold but still within the 83-unit reach of a committed swing.
    d.stage([d.players[0].position, add(HOME, [-21., 0.])]);
    let mut keys = Keys::default();
    keys.hero.guard_held = true;
    keys.skills[2] = true;
    play(&mut d, &mut b, 1, Command::free_point(&keys, site), 27);
    assert_eq!(d.labels[1].hint, "PARRY");
    assert_eq!(d.players[1].roster.a.hp, Kumbaba.hp());
    assert_eq!(d.players[0].roster.a.hp, Elder.hp());
    let hp = d.players[0].roster.grove.pet(elder::SAPLING).unwrap().1 * 65.;
    assert!((hp - (65. - 9. * 0.65)).abs() < 0.001);
}

#[test]
fn elder_and_sapling_striking_on_the_same_substep_are_parried_independently() {
    for face_treant in [false, true] {
        let (mut d, mut b) = game([Elder, Kumbaba], false, [[-300., 0.], [0., 0.]]);
        let owner = d.players[0].position;
        let site = add(HOME, [60., 0.]);
        play(&mut d, &mut b, 0, at(Q, site), 23);
        let mut keys = Keys::default();
        keys.hero.guard_held = true;
        keys.skills[2] = true;
        let guard = Command::free_point(&keys, if face_treant { site } else { owner });
        play(&mut d, &mut b, 1, guard, 10);
        let a = &mut d.players[0].roster.a;
        a.hit(0, 10., SUN);
        a.sapling_hit[0] = Some((0, site, 9.));
        d.substep(&mut b, true);
        assert_eq!(
            d.players[1].roster.a.hp,
            Kumbaba.hp() - if face_treant { 10. } else { 9. }
        );
        assert_eq!(
            d.players[0].roster.a.hp,
            Elder.hp() - if face_treant { 0. } else { 6.5 }
        );
    }
}

#[test]
fn replacing_a_sapling_drops_damage_already_queued_for_the_old_body() {
    let (mut d, mut b) = game([Scorch, Elder], false, [[-256., 0.], [256., 0.]]);
    let owner = d.players[1].position;
    play(&mut d, &mut b, 1, at(Q, add(owner, [0., -92.])), 604);
    play(&mut d, &mut b, 1, at(Q, add(owner, [0., 180.])), 1);
    let slot = 2 + elder::SAPLING;
    let summon = |d: &Duel| d.players[1].roster.grove.pet(elder::SAPLING).unwrap().1;
    // Queue damage for the opening snapshot on every substep until Q releases.
    // Only the substep that replaces the target must discard the queued damage.
    for _ in 0..40 {
        let hp = summon(&d);
        let a = &mut d.players[0].roster.a;
        a.hit(slot, 1., SUN);
        a.foes[slot].burn.refresh();
        d.substep(&mut b, true);
        if d.players[1].roster.grove.sapling_id == 2 {
            assert_eq!(summon(&d), 1.);
            play(&mut d, &mut b, 0, Command::default(), 65);
            assert_eq!(summon(&d), 1.);
            return;
        }
        assert!(summon(&d) < hp);
    }
    panic!("Q did not replace the first Treant");
}

#[test]
fn parrying_a_detonating_thornfruit_reflects_exactly_once() {
    let (mut d, mut b) = game([Elder, StarBoy], false, [[-95., 0.], [95., 0.]]);
    let [me, them] = d.players.each_ref().map(|p| p.position);
    let mut basic = Keys::default();
    basic.hero.attack_held = true;
    play(&mut d, &mut b, 0, Command::free_point(&basic, them), 86);
    play(&mut d, &mut b, 0, Command::default(), 19);
    assert_eq!(d.players[1].roster.a.hp, StarBoy.hp() - 36.);
    let mut blink = at(SHIFT, add(them, [180., 0.]));
    blink.mv = [127, 0];
    play(&mut d, &mut b, 1, blink, 9);
    play(&mut d, &mut b, 1, Command::default(), 7);
    d.switch_hero(1, Kumbaba);
    let before = d.players[1].roster.a.hp;
    let mut guard = Keys::default();
    guard.hero.guard_held = true;
    guard.skills[2] = true;
    play(&mut d, &mut b, 1, Command::free_point(&guard, me), 48);
    assert_eq!(d.players[0].roster.a.hp, Elder.hp() - 15. * 0.65);
    play(&mut d, &mut b, 1, Command::default(), 40);
    assert_eq!(d.players[0].roster.a.hp, 215.25);
    assert_eq!(d.players[1].roster.a.hp, before);
    assert_eq!(d.control(1).net, 0.);
}

#[test]
fn parrying_the_fruit_does_not_plant_a_mark_for_a_later_flicker() {
    let (mut d, mut b) = game([Elder, Kumbaba], false, [[-95., 0.], [95., 0.]]);
    let [me, them] = d.players.each_ref().map(|p| p.position);
    let mut keys = Keys::default();
    keys.hero.attack_held = true;
    let basic = Command::free_point(&keys, them);
    let mut keys = Keys::default();
    keys.hero.guard_held = true;
    keys.skills[2] = true;
    let guard = Command::free_point(&keys, me);
    for frame in 0..105 {
        let shoot = if frame < 86 {
            basic
        } else {
            Command::default()
        };
        let block = match frame {
            0..63 => Command::default(),
            63 => guard,
            _ => guard.hold(),
        };
        d.step(&mut b, art(), [shoot, block]);
    }
    assert_eq!(d.players[1].roster.a.hp, Kumbaba.hp() - 20.);
    assert_eq!(d.players[0].roster.a.hp, Elder.hp() - 16. * 0.65);
    d.switch_hero(1, StarBoy);
    let hp = d.players[1].roster.a.hp;
    let mut blink = at(SHIFT, add(them, [180., 0.]));
    blink.mv = [127, 0];
    play(&mut d, &mut b, 1, blink, 9);
    play(&mut d, &mut b, 1, Command::default(), 29);
    assert_eq!(d.players[1].roster.a.hp, hp);
    assert_eq!(d.control(1).net, 0.);
}

#[test]
fn thornbound_cannot_escape_a_confirmed_vine_or_buffer_through_the_stun() {
    let (mut d, mut b) = game([Elder; 2], false, [[-58., 0.], [58., 0.]]);
    let them = d.players[1].position;
    let vine = at(E, them);
    let leap = at(SHIFT, add(them, [60., 0.]));
    play(&mut d, &mut b, 0, vine, 33);
    assert!(d.captured(1));
    for frame in 0..55 {
        d.step(
            &mut b,
            art(),
            [if frame == 0 { vine } else { vine.hold() }, leap],
        );
        assert_eq!(d.players[1].roster.a.z, 0.);
        assert_eq!(d.players[1].roster.a.uses[SHIFT], 0);
    }
    assert!(!d.captured(1));
    assert_eq!(d.players[1].roster.a.hp, Elder.hp() - 3. - 20.);
    assert!(d.control(1).stun > 0.);
    play(&mut d, &mut b, 1, Command::default(), 65);
    assert_eq!(d.players[1].roster.a.uses[SHIFT], 0);
    play(&mut d, &mut b, 1, leap, 1);
    assert!(d.players[1].roster.a.z > 0.);
}

#[test]
fn a_retired_bloom_does_not_change_sky_volley_tracking_through_mirage() {
    for (siege, plant) in [(false, false), (false, true), (true, false), (true, true)] {
        let (mut d, mut b) = game([Bekonto, Elder], siege, [[-210., 0.], [210., 0.]]);
        let base = d.players[0].roster.a.foes.len();
        let [me, them] = d.players.each_ref().map(|p| p.position);
        let prep = if plant {
            at(C, add(them, [0., 130.]))
        } else {
            Command::default()
        };
        play(&mut d, &mut b, 1, prep, 38);
        assert_eq!(d.players[1].roster.grove.pets_alive(), plant);
        d.switch_hero(1, Kumbaba);
        assert!(!d.players[1].roster.grove.pets_alive());
        let mut vanished = false;
        for frame in 0..98 {
            let shot = match frame {
                0 => at(R, them),
                51 => at(L, them),
                _ => Command::default(),
            };
            let mirage = if frame == 44 {
                at(E, me)
            } else {
                Command::default()
            };
            d.step(&mut b, art(), [shot, mirage]);
            if frame == 51 {
                assert_eq!(
                    d.players[0].roster.hunter.salvos,
                    1,
                    "plant={plant} hidden={} z={}",
                    d.players[1].ward.concealed(),
                    d.players[0].roster.a.z
                );
                assert!(!d.players[1].ward.concealed());
            }
            if d.players[1].ward.concealed() && d.players[1].roster.a.hp == Kumbaba.hp() {
                vanished = true;
            }
        }
        assert!(vanished);
        assert_eq!(d.players[0].roster.a.foes.len() > base, plant);
        let taken = Kumbaba.hp() - d.players[1].roster.a.hp;
        let expected = if siege { 0. } else { 15.561 };
        assert!(
            (taken - expected).abs() < 0.001,
            "siege={siege} plant={plant} damage={taken}"
        );
    }
}

#[test]
fn a_parked_vine_catches_a_crossing_hero_before_guidance_ends() {
    let (mut d, mut b) = game([Elder, Bekonto], false, [[-125., 0.], [102., 88.]]);
    let p = add(HOME, [102., 0.]);
    let cast = at(E, p);
    play(&mut d, &mut b, 0, cast, 58);
    assert!(!d.captured(1));
    for _ in 0..25 {
        let walk = Command {
            mv: [0, -127],
            ..Default::default()
        };
        d.step(&mut b, art(), [cast.hold(), walk]);
    }
    assert!(d.captured(1));
}

#[test]
fn three_and_four_way_plants_keep_their_owners_through_a_hero_swap() {
    fn check<const N: usize>(positions: [V; N]) {
        let (mut d, mut b) = game([Elder; N], false, positions);
        let spawn = d
            .players
            .each_ref()
            .map(|p| at(C, mix(HOME, p.position, 0.7)));
        d.step(&mut b, art(), spawn);
        play(&mut d, &mut b, 0, Command::default(), 36);
        for i in 0..N {
            for j in 0..N {
                if i == j {
                    continue;
                }
                let target = 3 + ((i ^ j) - 1) * elder::PETS;
                let t = d.players[i].roster.a.foes[target];
                assert_eq!(t.p, d.players[j].roster.grove.pet(0).unwrap().0);
                assert!(!d.players[i].roster.a.hero_target(target));
            }
        }
        let last = N - 1;
        d.switch_hero(0, Scorch);
        play(&mut d, &mut b, 0, Command::default(), 1);
        let retired = 3 + (last - 1) * elder::PETS;
        assert!(d.players[last].roster.a.foes[retired].hidden);
        let active = 3 + ((last ^ 1) - 1) * elder::PETS;
        d.players[last].roster.a.hit(active, 50., SUN);
        play(&mut d, &mut b, 0, Command::default(), 1);
        assert!(d.players[1].roster.grove.pet(0).is_none());
        assert!(d.players[last].roster.grove.pet(0).is_some());
        d.switch_hero(0, Elder);
        assert_eq!(d.players[0].roster.grove.spent, 1);
        assert!(d.players[0].roster.grove.refill > 9.);
        assert!(!d.players[0].roster.grove.pets_alive());
    }
    check([[-285., 120.], [285., 120.], [0., -224.]]);
    check([[-265., 160.], [265., 160.], [-265., -160.], [265., -160.]]);
}
#[test]
fn facing_parry_denies_an_opening_vine_without_killing_the_next_cast() {
    let (mut d, mut b) = game([Elder, Kumbaba], false, [[-82., 0.], [82., 0.]]);
    let [me, them] = d.players.each_ref().map(|p| p.position);
    let vine = at(E, them);
    let mut keys = Keys::default();
    keys.hero.guard_held = true;
    keys.skills[2] = true;
    let guard = Command::free_point(&keys, me);
    for t in 0..110 {
        d.step(
            &mut b,
            art(),
            [
                if t == 0 { vine } else { vine.hold() },
                if t < 26 {
                    Command::default()
                } else if t == 26 {
                    guard
                } else {
                    guard.hold()
                },
            ],
        );
        assert!(!d.captured(1));
    }
    assert_eq!(d.players[1].roster.a.hp, Kumbaba.hp());
    assert_eq!(d.players[0].roster.grove.dives, 0);
    play(&mut d, &mut b, 0, Command::default(), 258);
    play(&mut d, &mut b, 0, vine, 39);
    assert!(d.captured(1));
}

#[test]
fn the_confirmed_signature_includes_a_bloom_cast_before_it_sprouts() {
    let (mut d, mut b) = game([Elder, StarBoy], false, [[-210., 0.], [210., 0.]]);
    let mut other = d.clone();
    play(&mut d, &mut b, 0, at(C, HOME), 4);
    play(&mut other, &mut b, 0, at(C, add(HOME, [70., 0.])), 4);
    assert_eq!(d.players[0].roster.a.yaw, other.players[0].roster.a.yaw);
    assert!(!d.players[0].roster.grove.pets_alive());
    assert_ne!(d.signature(), other.signature());
}

// Let Q cool down naturally. The original Treant is still alive and in
// range when Bekonto releases two separate marks (hero and summon).
fn volley_at_sapling(poison: bool) -> (Duel, Stages<2>, V) {
    let (mut d, mut b) = game([Bekonto, Elder], false, [[-173., 0.], [173., 0.]]);
    let owner = d.players[1].position;
    let old = add(owner, [0., -92.]);
    play(&mut d, &mut b, 1, at(Q, old), 556);
    let mut rise = at(R, owner);
    if poison {
        rise.number = 1;
    }
    play(&mut d, &mut b, 0, rise, 50);
    play(&mut d, &mut b, 0, at(L, old), 1);
    assert_eq!(d.players[0].roster.hunter.shots, 1 + elder::SAPLINGS);
    assert_eq!(d.players[1].roster.grove.pet(elder::SAPLING).unwrap().1, 1.);
    assert_eq!(d.players[1].roster.a.cd[Q], 0.);
    (d, b, add(old, [0., 272.]))
}

#[test]
fn recast_sapling_does_not_intercept_the_previous_sky_volley_mark() {
    let (mut d, mut b, replacement) = volley_at_sapling(false);
    play(&mut d, &mut b, 1, at(Q, replacement), 48);
    let owner = &d.players[1].roster;
    assert_eq!(owner.grove.sapling_id, 2);
    assert!((Elder.hp() - owner.a.hp - 15.561).abs() < 0.001);
    for slot in elder::SAPLING..elder::PETS {
        assert_eq!(owner.grove.pet(slot).unwrap().1 * 65., 65.);
    }

    // The next salvo must still be able to acquire the new body.
    play(&mut d, &mut b, 0, at(L, replacement), 38);
    for slot in elder::SAPLING..elder::PETS {
        let remaining = d.players[1].roster.grove.pet(slot).unwrap().1 * 65.;
        assert!(
            (remaining - (65. - 15.561)).abs() < 0.001,
            "slot {slot} hp {remaining}"
        );
    }
}

#[test]
fn recast_sapling_does_not_inherit_the_previous_treants_venom() {
    let (mut d, mut b, replacement) = volley_at_sapling(true);
    play(&mut d, &mut b, 0, Command::default(), 32);
    let hp = |d: &Duel| d.players[1].roster.grove.pet(elder::SAPLING).unwrap().1 * 65.;
    assert!((hp(&d) - (65. - 12.285)).abs() < 0.001);
    play(&mut d, &mut b, 1, at(Q, replacement), 15);
    assert_eq!(d.players[1].roster.grove.sapling_id, 2);
    play(&mut d, &mut b, 0, Command::default(), 100);
    assert!(Elder.hp() - d.players[1].roster.a.hp > 12.285 + 3. * 1.2285);
    assert_eq!(hp(&d), 65.);
    assert_eq!(
        d.players[1].roster.grove.pet(elder::SAPLING + 1).unwrap().1,
        1.
    );
}

#[test]
fn forest_boundary_includes_the_extra_ten_percent_without_extending_beyond_it() {
    // Offsetting the center keeps the exact 369.6-unit edge representable.
    let (mut d, mut b) = game(
        [Elder, Saya, Scorch],
        false,
        [[-120., 0.], [-489.6, 0.], [250., 0.]],
    );
    let center = d.players[0].position;
    assert_eq!(dist(center, d.players[1].position), 369.6);
    play(&mut d, &mut b, 0, at(R, center), 30);
    assert_eq!(d.control(1).net, 1.33);
    assert_eq!(d.control(2).net, 0.);
    play(&mut d, &mut b, 0, Command::default(), 6);
    assert_eq!(d.control(1).slow, 0.2);
    assert_eq!(d.control(2).slow, 0.);

    // A late entrant still gets the persistent slow, never the opening root.
    let enter = Command {
        mv: [-127, 0],
        ..Default::default()
    };
    play(&mut d, &mut b, 2, enter, 8);
    assert!(dist(center, d.players[2].position) < 369.6);
    assert_eq!(d.control(2).slow, 0.2);
    assert_eq!(d.control(2).net, 0.);
}

#[test]
fn both_sapling_swings_can_be_reflected_independently_on_the_same_tick() {
    for facing_right in [false, true] {
        let (mut d, mut b) = game([Elder, Kumbaba], false, [[-290., 0.], [0., 0.]]);
        play(&mut d, &mut b, 0, at(Q, add(HOME, [70., 0.])), 20);
        let mut keys = Keys::default();
        keys.hero.guard_held = true;
        keys.skills[2] = true;
        let flanks = [add(HOME, [-81., 0.]), add(HOME, [81., 0.])];
        let guarded = usize::from(facing_right);
        play(
            &mut d,
            &mut b,
            1,
            Command::free_point(&keys, flanks[guarded]),
            10,
        );
        d.players[0].roster.a.sapling_hit = flanks.map(|p| Some((0, p, 9.)));
        d.substep(&mut b, true);
        assert_eq!(d.players[1].roster.a.hp, Kumbaba.hp() - 9.);
        assert_eq!(d.players[0].roster.a.hp, Elder.hp());
        for index in 0..elder::SAPLINGS {
            let hp = d.players[0]
                .roster
                .grove
                .pet(elder::SAPLING + index)
                .unwrap()
                .1
                * 65.;
            let expected = if index == guarded {
                65. - 9. * 0.65
            } else {
                65.
            };
            assert!((hp - expected).abs() < 0.001, "index {index} hp {hp}");
        }
    }
}

#[test]
fn late_fourth_player_replays_both_treants_and_mirage_rush_on_all_peers() {
    let heroes = [Kumbaba, Elder, Colossus, Elder];
    // A synthetic stress case with two allied Elders. Real match lineups
    // enforce unique team picks before creating a simulation.
    let positions = [[-325., -115.], [245., -145.], [-325., 115.], [245., 145.]];
    let mut peers = [0, 1, 2, 3].map(|seat| {
        let (initial, boards) = game(heroes, true, positions);
        Box::new(sync::Simulation::from_contest(initial, boards, seat))
    });
    let starts = peers[0].confirmed.players.each_ref().map(|p| p.position);
    let target = |seat: usize| add(starts[seat], [-159., 0.]);
    let mut delayed = [vec![], vec![], vec![], vec![]];
    for frame in 0..176 {
        let packets = peers.each_mut().map(|peer| {
            let seat = peer.local;
            let cmd = match (seat, frame) {
                (1 | 3, 0) => at(Q, target(seat)),
                (1 | 3, 38) => at(R, target(seat)),
                (0, 60) => at(E, starts[1]),
                (0, 105) => at(SHIFT, starts[1]),
                (2, 130) => at(L, target(3)),
                _ => Command::default(),
            };
            peer.submit(cmd).unwrap()
        });
        for (i, peer) in peers.iter_mut().enumerate() {
            for (sender, packet) in packets.into_iter().enumerate() {
                if sender == i {
                    continue;
                }
                if sender == 3 {
                    delayed[i].push(packet);
                    if frame % 11 == 10 {
                        for data in delayed[i].drain(..) {
                            peer.receive(sender, data).unwrap();
                        }
                    }
                } else {
                    peer.receive(sender, packet).unwrap();
                }
            }
            peer.reconcile(art()).unwrap();
        }
        // Every burst ends with the same state as the peer with no delay.
        if frame % 11 == 10 {
            let expected = peers[3].confirmed.signature();
            for peer in &peers {
                assert_eq!(peer.view.signature(), expected);
                assert_eq!(peer.confirmed.signature(), expected);
            }
        }
        if frame == 109 {
            let d = &peers[3].confirmed;
            assert!(d.players[0].ward.rushing() && d.players[0].ward.concealed());
            for i in [1, 3] {
                for j in elder::SAPLING..elder::PETS {
                    assert!(d.players[i].roster.grove.pet(j).is_some());
                }
            }
            assert_eq!(
                d.players[0].roster.a.foes.len(),
                siege::Battlefield::<4>::SLOTS + 2 * elder::PETS
            );
        }
    }
}
