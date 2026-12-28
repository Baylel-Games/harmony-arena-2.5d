//! Silver Stake uses the same fixed-step contact resolver as a live game.
use super::*;
use crate::roster::duel::kit_tests::{at, game, play};

fn near(got: f32, expected: f32) {
    assert!((got - expected).abs() < 0.03, "{got} vs {expected}");
}

#[test]
fn varek_stake_push_is_one_eased_50_unit_shove_along_the_cast_not_the_victim() {
    for siege in [false, true] {
        let (mut d, mut b) = game([Varek, Scorch], siege, [[-246., 0.], [0., 34.]]);
        let [start, victim] = d.players.each_ref().map(|p| p.position);
        play(&mut d, &mut b, 0, at(C, add(start, [250., 0.])), 22);
        let hunter = d.players[0].position;
        assert_eq!(d.players[1].position, victim);
        assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 34.);
        assert_eq!(d.control(1).net, 0.);
        near(d.control(1).stun, 0.8);
        near(d.players[0].roster.a.total_shield(), 45.);
        let mut replay = d.clone();
        for state in [&mut d, &mut replay] {
            for (ticks, travel) in [(2, 21.875), (2, 37.5), (4, 50.), (19, 50.)] {
                play(state, &mut b, 0, Command::default(), ticks);
                near(state.players[1].position[0], victim[0] + travel);
                near(state.players[1].position[1], victim[1]);
                assert_eq!(state.players[1].roster.a.z, 0.);
                assert_eq!(state.players[1].roster.a.hp, Scorch.hp() - 34.);
            }
            near(state.control(1).stun, 0.35);
            near(state.players[0].roster.a.z, 74.);
            assert!(!state.players[0].roster.a.immune);
            play(state, &mut b, 0, Command::default(), 19);
            near(state.players[0].position[0], hunter[0] - 160.);
            assert!(state.control(1).stun > 0.);
            play(state, &mut b, 0, Command::default(), 2);
            assert_eq!(state.control(1).stun, 0.);
        }
        assert_eq!(d.signature(), replay.signature());
    }
}

#[test]
fn varek_stake_evades_from_the_first_forward_substep_through_impact_only() {
    let (mut d, mut b) = game([Varek, Abaraku], false, [[-246., 0.], O]);
    play(&mut d, &mut b, 0, at(C, HOME), 9);
    d.substep(&mut b, true);
    // At frame 10 the wind-up is still vulnerable. Keep this hit on
    // a separate timeline so its reaction cannot alter the lunge.
    let mut windup = d.clone();
    let strike = Strike::touch([-1., 0.]);
    windup.players[1].roster.a.dealt.add(7., strike);
    windup.substep(&mut b, true);
    assert!(!windup.players[0].roster.a.immune);
    near(windup.players[0].roster.a.hp, Varek.hp() - 7.);

    d.substep(&mut b, true);
    for step in 21..=44 {
        d.players[1].roster.a.dealt.add(7., strike);
        d.substep(&mut b, true);
        let a = &d.players[0].roster.a;
        assert!(a.immune, "substep {step}");
        near(a.hp, Varek.hp());
        near(a.total_shield(), if step == 44 { 45. } else { 0. });
    }
    // From frame 22.5 onward hits spend shield, including at the apex.
    for step in 45..=98 {
        if step == 45 || step == 98 {
            d.players[1].roster.a.dealt.add(7., strike);
        }
        d.substep(&mut b, true);
        let a = &d.players[0].roster.a;
        assert!(!a.immune, "substep {step}");
        near(a.total_shield(), if step == 98 { 31. } else { 38. });
        near(a.hp, Varek.hp());
    }
    near(d.players[0].roster.a.z, 74.);
}

#[test]
fn varek_stake_stun_mutes_attacks_for_48_frames_in_both_modes() {
    for siege in [false, true] {
        let (mut d, mut b) = game([Varek, Abaraku], siege, [[-246., 0.], O]);
        let target = d.players[1].position;
        play(&mut d, &mut b, 0, at(C, target), 22);
        for _ in 0..48 {
            let hunter = d.players[0].position;
            assert!(d.control(1).stun > 0.);
            assert_eq!(d.control(1).net, 0.);
            play(&mut d, &mut b, 1, at(L, hunter), 1);
            assert_eq!(d.players[1].roster.a.uses[L], 0);
        }
        assert_eq!(d.control(1).stun, 0.);
        let hunter = d.players[0].position;
        play(&mut d, &mut b, 1, at(L, hunter), 1);
        assert_eq!(d.players[1].roster.a.uses[L], 1);
    }
}

#[test]
fn varek_stake_blocks_dash_and_skill_inputs_until_the_stun_ends() {
    for siege in [false, true] {
        for (hero, skill) in [(Scorch, Q), (Kumbaba, E), (StarBoy, E), (Saya, Q)] {
            let (mut d, mut b) = game([Varek, hero], siege, [[-246., 0.], O]);
            let target = d.players[1].position;
            play(&mut d, &mut b, 0, at(C, target), 22);
            near(d.players[1].roster.a.hp, hero.hp() - 34.);
            let before = d.players[1].action_counts();
            for frame in 1..=48 {
                // Hold a strafe and alternate taps, including a final
                // dodge on the very last frame of the stun.
                let mut keys = Keys::default();
                keys.mv = [0., 1.];
                keys.hero.dash = frame % 12 == 1 || frame == 48;
                keys.skills[skill - Q] = frame % 12 == 7;
                let cmd = Command::free_point(&keys, d.players[0].position);
                assert!(d.control(1).stun > 0., "{hero:?} siege={siege} frame={frame}");
                play(&mut d, &mut b, 1, cmd, 1);
                let victim = &d.players[1];
                assert_eq!(
                    victim.action_counts(), before,
                    "{hero:?} siege={siege} frame={frame}"
                );
                near(victim.position[1], target[1]);
                if frame >= 8 {
                    near(victim.position[0], target[0] + 50.);
                }
            }
            assert_eq!(d.control(1).stun, 0.);
            // Stunned taps expire. On a fresh press both actions are
            // usable immediately, with no cooldown spent by the attempts.
            let mut idle = d.clone();
            play(&mut idle, &mut b, 1, Command::default(), 2);
            assert_eq!(idle.players[1].action_counts(), before);
            for slot in [SHIFT, skill] {
                let mut free = d.clone();
                let cmd = at(slot, d.players[0].position);
                play(&mut free, &mut b, 1, cmd, 1);
                assert_eq!(
                    free.players[1].action_counts()[slot], before[slot] + 1,
                    "{hero:?} siege={siege} slot={slot}"
                );
            }
        }
    }
}

#[test]
fn varek_stake_is_evaded_by_sandwhirl_on_startup_and_in_motion() {
    fn check<const N: usize>(siege: bool, hunter: usize, victim: usize) {
        let mut heroes = [Scorch; N];
        let mut positions = std::array::from_fn(|i| [100. * i as f32, 160.]);
        heroes[hunter] = Varek;
        heroes[victim] = Kumbaba;
        positions[hunter] = [-246., 0.];
        positions[victim] = O;
        let (initial, mut b) = game(heroes, siege, positions);
        let target = initial.players[victim].position;
        // Start on the impact frame, move into the stab on that frame,
        // or already be advancing when the frame begins.
        for lead in [1, 10, 11] {
            let mut d = initial.clone();
            play(&mut d, &mut b, hunter, at(C, target), 22 - lead);
            let whirl = at(C, d.players[hunter].position);
            if lead == 1 {
                // Both the new immunity and the stab resolve on frame 22.
                play(&mut d, &mut b, victim, whirl, 1);
            } else {
                play(&mut d, &mut b, victim, whirl, lead - 1);
                let p = &d.players[victim];
                assert!(p.ward.whirling() && p.roster.a.immune);
                if lead == 11 {
                    assert!(p.position[0] < target[0]);
                }
                play(&mut d, &mut b, victim, Command::default(), 1);
            }
            let p = &d.players[victim];
            assert_eq!(p.action_counts()[C], 1);
            assert!(p.ward.whirling() && p.roster.a.immune);
            if lead > 1 {
                assert!(p.position[0] < target[0]);
            }
            assert_eq!(
                p.roster.a.hp,
                Kumbaba.hp(),
                "N={N} siege={siege} hunter={hunter} lead={lead}"
            );
            // Both players can evade on this frame. Check Kumbaba's label
            // to distinguish a defended contact from a missed stab.
            assert_eq!(d.labels[victim].hint, "EVADE");
            assert_eq!(d.labels[victim].at, d.frame);
            assert_eq!(d.players[hunter].roster.a.total_shield(), 0.);
            assert_eq!(d.control(victim).stun, 0.);
            let impact = p.position;
            play(&mut d, &mut b, hunter, Command::default(), 8);
            assert!(d.players[victim].position[0] <= impact[0] + 0.03);
            assert_eq!(d.players[victim].roster.a.hp, Kumbaba.hp());
            assert_eq!(d.players[hunter].roster.a.total_shield(), 0.);
            assert_eq!(d.control(victim).stun, 0.);
        }
    }

    for siege in [false, true] {
        check::<2>(siege, 0, 1);
        check::<2>(siege, 1, 0);
    }
    // Cross the usual seat pairs to exercise the other Twin Gates hero slot.
    check::<4>(true, 0, 3);
    check::<4>(true, 3, 0);
}

#[test]
fn sandwhirl_evades_both_bell_and_stake_on_the_same_tick() {
    for siege in [false, true] {
        let (mut d, mut b) = game([Varek, Kumbaba], siege, [[-246., 0.], O]);
        let target = d.players[1].position;
        let delay = varek::BELL_STRIKE as usize - 22;
        play(&mut d, &mut b, 0, at(R, target), delay);
        play(&mut d, &mut b, 0, at(C, target), 21);
        let hp = Kumbaba.hp() - 20.;
        near(d.players[1].roster.a.hp, hp);

        // Verify both hits land together without the last-frame defense.
        let mut exposed = d.clone();
        play(&mut exposed, &mut b, 1, Command::default(), 1);
        near(exposed.players[1].roster.a.hp, hp - 55. - 34.);

        let whirl = at(C, d.players[0].position);
        play(&mut d, &mut b, 1, whirl, 1);
        assert!(d.players[1].ward.whirling() && d.players[1].roster.a.immune);
        near(d.players[1].roster.a.hp, hp);
        assert_eq!(d.labels[1].hint, "EVADE");
        assert_eq!(d.labels[1].at, d.frame);
        assert_eq!(d.control(1).stun, 0.);
        assert_eq!(d.players[0].roster.a.total_shield(), 0.);
    }
}

#[test]
fn varek_stake_still_respects_flurry_phasing_on_the_impact_frame() {
    for siege in [false, true] {
        let (mut d, mut b) = game([Varek, Kumbaba], siege, [[-246., 0.], O]);
        let target = d.players[1].position;
        play(&mut d, &mut b, 0, at(C, target), 13);
        // Flurry enters its phase after nine frames. The stab still sees
        // the visible body from the start of this same physics substep.
        let hunter = d.players[0].position;
        play(&mut d, &mut b, 1, at(R, hunter), 9);
        assert!(d.players[1].ward.phasing());
        assert_eq!(d.players[1].roster.a.hp, Kumbaba.hp());
        assert_eq!(d.control(1).stun, 0.);
        assert_eq!(d.players[0].roster.a.total_shield(), 0.);
    }
}

#[test]
fn varek_stake_discards_a_dash_or_skill_buffered_just_before_contact() {
    for siege in [false, true] {
        // Inferno locks the first 41 frames and Eruption locks just over
        // 23. The queued tap should become usable shortly after the stab.
        for (hero, opener, lead, queued) in [
            (Scorch, R, 14, SHIFT),
            (Kumbaba, Q, 1, SHIFT),
            (Kumbaba, Q, 1, E),
        ] {
            let (mut initial, mut b) = game([Varek, hero], siege, [[-246., 0.], O]);
            let target = initial.players[1].position;
            let away = add(target, [200., 0.]);
            play(&mut initial, &mut b, 1, at(opener, away), lead);
            assert_eq!(initial.players[1].action_counts()[opener], 1);
            for hit in [false, true] {
                let mut d = initial.clone();
                let cast = if hit { at(C, target) } else { Command::default() };
                play(&mut d, &mut b, 0, cast, 20);
                play(&mut d, &mut b, 1, at(queued, away), 2);
                assert_eq!(d.players[1].action_counts()[queued], 0);
                near(d.control(1).stun, if hit { 0.8 } else { 0. });
                // Without C, the exact same edge is accepted on recovery.
                play(&mut d, &mut b, 1, Command::default(), 12);
                assert_eq!(
                    d.players[1].action_counts()[queued], (!hit) as u32,
                    "{hero:?} siege={siege} slot={queued} hit={hit}"
                );
            }
        }
    }
}

#[test]
fn varek_stake_partial_absorption_refreshes_the_shield_without_stacking() {
    let (mut d, mut b) = game([Varek, Scorch], false, [[-215., 0.], O]);
    d.players[0].roster.a.shield = 12.;
    d.players[1].roster.a.shield = 33.;
    play(&mut d, &mut b, 0, at(C, HOME), 21);
    near(d.players[0].roster.a.total_shield(), 12.);
    play(&mut d, &mut b, 0, Command::default(), 1);
    near(d.players[1].roster.a.hp, Scorch.hp() - 1.);
    near(d.control(1).stun, 0.8);
    near(d.players[0].roster.a.total_shield(), 45.);
}

#[test]
fn varek_stake_miss_does_not_grant_shield_or_extend_invulnerability() {
    let (mut d, mut b) = game([Varek, Scorch], false, [[-397., 0.], O]);
    play(&mut d, &mut b, 0, at(C, HOME), 23);
    let a = &d.players[0].roster.a;
    assert!(!a.immune);
    assert_eq!(a.total_shield(), 0.);
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp());
    assert!(!d.control(1).held());
}

#[test]
fn varek_stake_push_stops_at_solid_cover_and_the_arena_edge() {
    for edge in [false, true] {
        let x = if edge { crate::meadow::LIMIT - 32. } else { 0. };
        let (mut d, mut b) = game([Varek, Scorch], false, [[x - 146., 0.], [x, 0.]]);
        let victim = d.players[1].position;
        play(&mut d, &mut b, 0, at(C, victim), 22);
        assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 34.);
        if !edge {
            // Cover raised after the hit must still shorten the shove.
            for f in &mut d.players {
                let mut walls = f.roster.a.walls.colliders.clone();
                walls.push(Collider::new(
                    Solid::Round(12.),
                    add(victim, [44., 0.]),
                    0.,
                    1.,
                    HEIGHT,
                    42,
                ));
                f.roster.a.walls = World::new(walls);
            }
        }
        play(&mut d, &mut b, 0, Command::default(), 10);
        let end = d.players[1].position;
        near(end[0] - victim[0], 32. - RADIUS);
        near(end[1], victim[1]);
        assert!(d.players[1].roster.a.free(end, RADIUS));
        assert!(d.control(1).stun > 0.);
        assert_eq!(d.control(1).net, 0.);
    }
}

#[test]
fn varek_stake_push_cannot_drive_elder_through_a_friendly_branch() {
    let (mut d, mut b) = game([Elder, Varek], false, [[-130., 0.], [130., 0.]]);
    let hunter = d.players[1].position;
    play(&mut d, &mut b, 0, at(B, hunter), 74);
    let trunk = d.players[0].roster.grove.obstacles().next().unwrap().pos;
    let victim = add(trunk, [42., 0.]);
    d.stage([victim, add(trunk, [177., 0.])]);
    play(&mut d, &mut b, 1, at(C, victim), 30);
    assert_eq!(d.players[0].roster.a.hp, Elder.hp() - 34.);
    let end = d.players[0].position;
    assert!(end[0] < victim[0] && end[0] > trunk[0] + RADIUS);
    assert!(d.players[1].roster.a.free(end, RADIUS));
}

#[test]
fn varek_stake_push_respects_parry_phase_and_a_fully_absorbed_hit() {
    for hero in [Saya, Abaraku, Scorch] {
        let (mut d, mut b) = game([Varek, hero], false, [[-215., 0.], O]);
        let hunter = d.players[0].position;
        play(&mut d, &mut b, 0, at(C, HOME), 10);
        let mut keys = Keys::default();
        keys.skills[1] = hero == Saya;
        keys.hero.jump = hero == Abaraku;
        keys.hero.space_held = hero == Abaraku;
        if hero == Scorch {
            d.players[1].roster.a.shield = 40.;
        }
        play(&mut d, &mut b, 1, Command::free_point(&keys, hunter), 12);
        match hero {
            Saya => assert_eq!(d.players[1].roster.swallow.parries, 1),
            Abaraku => assert!(d.players[1].roster.a.immune),
            Scorch => near(d.players[1].roster.a.shield, 6.),
            _ => unreachable!(),
        }
        assert_eq!(d.players[1].roster.a.hp, hero.hp());
        assert_eq!(d.control(1).net, 0.);
        assert_eq!(d.control(1).stun, 0., "{hero:?}");
        assert_eq!(d.players[0].roster.a.total_shield(), 0., "{hero:?}");
        play(&mut d, &mut b, 0, Command::default(), 8);
        assert_eq!(d.players[0].roster.a.total_shield(), 0., "{hero:?}");
        // Saya may counter toward the attacker, never away from it.
        assert!(d.players[1].position[0] <= HOME[0] + 0.03, "{hero:?}");
    }
}

#[test]
fn varek_stake_push_reaches_a_lane_unit_but_never_moves_a_tower() {
    let (mut d, mut b) = game([Varek, Scorch], true, [[-240., 0.], [355., 0.]]);
    let mut structure = d.clone();
    let id = siege::TROOPS * 2 - 1;
    let p = add(d.players[0].position, [195., 0.]);
    let u = &mut d.siege.as_mut().unwrap().units[id];
    u.team = 1;
    u.p = p;
    u.hp = 80.;
    play(&mut d, &mut b, 0, at(C, p), 22);
    let hit = d.siege.as_ref().unwrap().units[id];
    assert!(hit.hp > 0. && hit.hp < 80.);
    let caster = &d.players[0].roster;
    let lane_slot = caster.varek.cast.unwrap().target.unwrap();
    near(caster.a.foes[lane_slot].stun, 0.8);
    assert_eq!(caster.a.foes[lane_slot].net, 0.);
    near(caster.a.total_shield(), 45.);
    play(&mut d, &mut b, 0, Command::default(), 8);
    let end = d.siege.as_ref().unwrap().units[id];
    near(end.p[0] - hit.p[0], 50.);
    near(end.p[1], hit.p[1]);
    assert_eq!(end.hp, hit.hp);

    let id = siege::PER_SIDE + 1;
    let m = structure.siege.as_mut().unwrap();
    m.posts[siege::PER_SIDE].hp = 0.;
    let tower = m.posts[id];
    structure.stage([add(tower.p, [-112., 0.]), siege::base(1)]);
    play(&mut structure, &mut b, 0, at(C, tower.p), 30);
    let after = structure.siege.as_ref().unwrap().posts[id];
    assert!(after.hp < tower.hp);
    assert_eq!(after.p, tower.p);
    let hunter = &structure.players[0].roster;
    let slot = hunter.varek.cast.unwrap().target.unwrap();
    assert_eq!(hunter.a.foes[slot].p, tower.p);
    assert_eq!(hunter.a.foes[slot].net, 0.);
    assert_eq!(hunter.a.foes[slot].stun, 0.);
    assert_eq!(hunter.a.total_shield(), 0.);
}

#[test]
fn varek_stake_push_moves_the_live_sparring_target_and_leaves_static_practice_in_place() {
    for live in [false, true] {
        let (mut scene, mut f) = crate::tests::start();
        let art = crate::tests::art();
        f.select(&mut scene, art, Varek, true);
        let target = add(f.position, [134., 0.]);
        f.roster.a.foes[0].p = target;
        f.roster.a.foes[1].p = add(f.position, [-200., 0.]);
        f.combat.target = Some(0);
        for frame in 0..31 {
            let mut k = Keys::default();
            k.hero.spar = frame == 0 && live;
            k.hero.giant = frame == 0;
            f.update(&mut scene, art, &k, 0., 1. / 60.);
        }
        let t = f.roster.a.foes[0];
        assert_eq!(t.damage, 34.);
        assert_eq!(t.net, 0.);
        near(t.stun, 0.65);
        assert_eq!(t.tag, "STUNNED");
        near(t.tag_left, t.stun);
        near(f.roster.a.total_shield(), 45.);
        near(t.p[0] - target[0], if live { 50. } else { 0. });
        near(t.p[1], target[1]);
    }
}
