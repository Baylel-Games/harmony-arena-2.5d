//! Use the same command packets and two combat substeps as a real lobby.
use super::*;
use crate::tests::art;

fn game<const N: usize>(heroes: [Hero; N], siege: bool, pos: [V; N]) -> (Contest<N>, Stages<N>) {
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
fn at(slot: usize, p: V) -> Command {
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
fn play<const N: usize>(d: &mut Contest<N>, b: &mut Stages<N>, id: usize, c: Command, n: usize) {
    for frame in 0..n {
        let mut cmds = [Command::default(); N];
        cmds[id] = if frame == 0 { c } else { c.hold() };
        d.step(b, art(), cmds);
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
        assert_eq!(f.roster.a.foes.len(), MAX_TARGETS);
        assert_eq!(f.ward.hero_targets, 1 | (1 << (base - 1)));
        for owner in [1, 3] {
            for k in 0..elder::PETS {
                let t = f.roster.a.foes[base + owner / 2 * elder::PETS + k];
                let (p, _, _) = d.players[owner]
                    .roster
                    .grove
                    .pet(k)
                    .unwrap_or_else(|| panic!("missing pet {k} on {owner}"));
                // Contacts use the opening snapshot. Only the two Treants can
                // walk between that snapshot and the end of the substep.
                if k >= 5 {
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
    d.players[0].roster.a.hit(base + elder::PETS + 2, 100., SUN);
    d.step(&mut b, art(), Default::default());
    assert!(d.players[3].roster.grove.pet(2).is_none());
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
    play(&mut d, &mut b, 3, at(SHIFT, far), 51);
    assert!(!d.captured(3));
    assert!(d.players[3].roster.a.hp < StarBoy.hp());
    assert!(d.control(3).stun > 0.);
    assert!(dist(d.players[0].position, first) < 42.);
}

#[test]
fn forest_only_grounds_a_jumping_hero_after_the_warning() {
    let (mut d, mut b) = game([Elder, StarBoy], false, [[-154., 0.], [131., 0.]]);
    let [me, them] = d.players.each_ref().map(|p| p.position);
    play(&mut d, &mut b, 0, at(R, me), 80);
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
            Kumbaba.hp() - if face_treant { 0. } else { 9. }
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
        a.sapling_hit = Some((0, site, 9.));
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
fn a_leaf_spring_under_a_vine_capture_cannot_skip_the_burst_or_stun() {
    let (mut d, mut b) = game([Elder; 2], false, [[-45., 0.], [45., 0.]]);
    let them = d.players[1].position;
    let vine = at(E, them);
    let leaf = at(SHIFT, add(them, [60., 0.]));
    let mut caught = false;
    let mut highest = 0_f32;
    for frame in 0..95 {
        let mut step = if frame == 0 { leaf } else { leaf.hold() };
        if frame < 5 {
            step.mv = [127, 0];
        }
        d.step(
            &mut b,
            art(),
            [if frame == 0 { vine } else { vine.hold() }, step],
        );
        if d.captured(1) {
            caught = true;
            highest = highest.max(d.players[1].roster.a.z);
        } else if caught {
            break;
        }
    }
    assert!(
        caught && !d.captured(1),
        "caught={caught}, hp={}, height={}",
        d.players[1].roster.a.hp,
        d.players[1].roster.a.z
    );
    assert_eq!(d.players[1].roster.a.uses[SHIFT], 1);
    assert_eq!(highest, 0.);
    assert_eq!(d.players[1].roster.a.hp, Elder.hp() - 3. - 20.);
    assert!(d.control(1).stun >= 1. - STEP * 2.);
}

#[test]
fn a_retired_bloom_does_not_change_sky_volley_tracking_through_mirage() {
    for (siege, plant) in [(false, false), (false, true), (true, false), (true, true)] {
        let (mut d, mut b) = game([Bekonto, Elder], siege, [[-310., 0.], [310., 0.]]);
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
    let (mut d, mut b) = game([Bekonto, Elder], false, [[-256., 0.], [256., 0.]]);
    let owner = d.players[1].position;
    let old = add(owner, [0., -92.]);
    play(&mut d, &mut b, 1, at(Q, old), 556);
    let mut rise = at(R, owner);
    if poison {
        rise.number = 1;
    }
    play(&mut d, &mut b, 0, rise, 50);
    play(&mut d, &mut b, 0, at(L, old), 1);
    assert_eq!(d.players[0].roster.hunter.shots, 2);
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
    assert_eq!(owner.grove.pet(elder::SAPLING).unwrap().1 * 65., 65.);

    // The next salvo must still be able to acquire the new body.
    play(&mut d, &mut b, 0, at(L, replacement), 38);
    let remaining = d.players[1].roster.grove.pet(elder::SAPLING).unwrap().1 * 65.;
    assert!((remaining - (65. - 15.561)).abs() < 0.001);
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
}
