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
