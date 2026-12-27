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
        near(d.control(1).net, 0.6);
        let mut replay = d.clone();
        for state in [&mut d, &mut replay] {
            for (ticks, travel) in [(2, 21.875), (2, 37.5), (4, 50.), (19, 50.)] {
                play(state, &mut b, 0, Command::default(), ticks);
                near(state.players[1].position[0], victim[0] + travel);
                near(state.players[1].position[1], victim[1]);
                assert_eq!(state.players[1].roster.a.z, 0.);
                assert_eq!(state.players[1].roster.a.hp, Scorch.hp() - 34.);
            }
            near(state.control(1).net, 0.15);
            near(state.players[0].roster.a.z, 74.);
            play(state, &mut b, 0, Command::default(), 19);
            near(state.players[0].position[0], hunter[0] - 160.);
            assert_eq!(state.control(1).net, 0.);
        }
        assert_eq!(d.signature(), replay.signature());
    }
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
        assert!(d.control(1).net > 0.);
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
        play(&mut d, &mut b, 0, Command::default(), 8);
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
        near(t.p[0] - target[0], if live { 50. } else { 0. });
        near(t.p[1], target[1]);
    }
}
