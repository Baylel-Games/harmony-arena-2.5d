//! Exercise the real two-substep resolver. Player slots, defensive checks and
//! release edges here run on exactly the same path as live and replay inputs.
use super::*;
use crate::roster::duel::kit_tests::{at, game, play};

fn near(got: f32, expected: f32) {
    assert!((got - expected).abs() < 0.02, "{got} vs {expected}");
}

#[test]
fn varek_releases_recover_and_the_next_click_can_rejoin_the_chain() {
    let (mut d, mut b) = game([Varek, Scorch], false, [[-129., 0.], O]);
    play(&mut d,&mut b,0,at(L, HOME),32);
    assert_eq!(d.players[0].roster.a.current().id, "varek-swing");
    play(&mut d,&mut b,0,Command::default(),1);
    assert_eq!(d.players[0].roster.a.current().id, "varek-rest1");
    play(&mut d,&mut b,0,Command::default(),24);
    assert_eq!(d.players[0].roster.a.current().id, "varek-idle");
    play(&mut d,&mut b,0,at(L, HOME),1);
    assert_eq!(d.players[0].roster.a.current().id, "varek-lead2");
    play(&mut d,&mut b,0,Command::default(),26);
    assert_eq!(d.players[0].roster.a.current().id, "varek-rest2");
    play(&mut d,&mut b,0,Command::default(),28);
    assert_eq!(d.players[0].roster.a.current().id, "varek-idle");
    play(&mut d,&mut b,0,at(L, HOME),1);
    assert_eq!(d.players[0].roster.a.current().id, "varek-lead3");
    play(&mut d,&mut b,0,Command::default(),24);
    assert_eq!(d.players[0].roster.a.uses[L],3);
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 54.);
}

#[test]
fn varek_held_chain_does_not_flash_an_idle_pose_between_swings() {
    let (mut d, mut b) = game([Varek, Scorch], false, [[-126., 0.], O]);
    let mut keys = Keys::default();
    keys.hero.attack_held = true;
    let held = Command::free_point(&keys, HOME);
    for frame in 1..126 {
        play(&mut d,&mut b,0,held,1);
        assert_eq!(d.players[0].roster.a.current().id,"varek-swing","frame {frame}");
    }
}

fn pillar(f: &mut Field, center: V) {
    let mut walls = f.roster.a.walls.colliders.clone();
    walls.push(Collider::new(Solid::Round(21.), center, 0., 1., HEIGHT, 42));
    f.roster.a.walls = World::new(walls);
}

#[test]
fn varek_held_whip_keeps_the_three_contacts_on_one_clock() {
    let (mut d, mut b) = game([Varek, Scorch, Saya], false, [[-110., 0.], O, [28., 9.]]);
    let mut keys = Keys::default();
    keys.hero.attack_held = true;
    let held = Command::free_point(&keys, HOME);
    for (frames, damage, collateral) in [
        (24, 0., 0.),
        (1, 14., 0.),
        (24, 14., 0.),
        (1, 30., 0.),
        (29, 30., 0.),
        (1, 54., 24.),
    ] {
        play(&mut d, &mut b, 0, held, frames);
        assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - damage);
        assert_eq!(d.players[2].roster.a.hp, Saya.hp() - collateral);
    }
    let mut restart = d.clone();
    play(&mut restart, &mut b, 0, held, 46);
    assert_eq!(restart.players[0].roster.a.uses[L], 3);
    play(&mut restart, &mut b, 0, held, 1);
    assert_eq!(restart.players[0].roster.a.uses[L], 4);
    play(&mut d, &mut b, 0, Command::default(), 30);
    assert_eq!(d.players[0].roster.varek.cast.unwrap().f, 110.);
    play(&mut d, &mut b, 0, at(Q, HOME), 1);
    assert_eq!(d.players[0].roster.a.uses[Q], 1);
    assert!(!d.players[0].roster.a.ready(L));
    assert_eq!(d.players[0].roster.a.uses[L], 3);
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 54.);
}

#[test]
fn varek_aims_until_the_last_eight_frames_and_walks_between_lashes() {
    let (mut d, mut b) = game([Varek, Scorch], false, [[-148., 0.], O]);
    let mut keys = Keys::default();
    keys.hero.attack_held = true;
    let start = d.players[0].position;
    let off_axis = Command::free_point(&keys, add(start, [0., 130.]));
    let on_axis = Command::free_point(&keys, HOME);
    play(&mut d, &mut b, 0, off_axis, 5);
    play(&mut d, &mut b, 0, on_axis, 12);
    play(&mut d, &mut b, 0, off_axis, 9);
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 14.);
    keys.mv = [1., 0.];
    let walking = Command::free_point(&keys, HOME);
    play(&mut d, &mut b, 0, walking, 6);
    let moved = d.players[0].position;
    assert!(moved[0] > start[0] + 5.);
    play(&mut d, &mut b, 0, off_axis, 2);
    play(&mut d, &mut b, 0, on_axis, 8);
    near(
        dist(d.players[0].roster.varek.cast.unwrap().start, moved),
        0.,
    );
    play(&mut d, &mut b, 0, off_axis, 9);
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 30.);
    play(&mut d, &mut b, 0, walking, 7);
    assert!(d.players[0].position[0] > moved[0] + 5.);
    play(&mut d, &mut b, 0, on_axis, 22);
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 54.);
}

#[test]
fn varek_judgment_locks_the_point_checks_cover_and_has_no_root() {
    let (mut d, mut b) = game([Varek, Scorch, Elder], false, [[-275., 0.], O, [0., 100.]]);
    play(&mut d, &mut b, 0, at(Q, HOME), 28);
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp());
    let mut blocked = d.clone();
    pillar(&mut blocked.players[0], add(HOME, [-150., 0.]));
    let away = at(Q, add(HOME, [-300., 110.]));
    play(&mut blocked, &mut b, 0, away, 2);
    assert_eq!(blocked.players[1].roster.a.hp, Scorch.hp());
    play(&mut d, &mut b, 0, away, 1);
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 40.);
    assert_eq!(d.players[2].roster.a.hp, Elder.hp() - 26.);
    assert!(!d.control(1).held() && !d.control(2).held());
    assert_eq!(d.players[0].roster.a.total[Q], 6.5);
    assert_eq!(d.players[0].roster.a.uses[Q], 1);
}

#[test]
fn varek_whip_moves_at_forty_five_percent_including_all_three_recoveries() {
    let (mut d, mut b) = game([Varek, Scorch], false, [[-85., 0.], O]);
    let start = d.players[0].position;
    let mut keys = Keys::default();
    keys.hero.attack_held = true;
    keys.mv = [-1., 0.];
    let retreat = Command::free_point(&keys, HOME);
    for frame in 1..=126 {
        play(&mut d, &mut b, 0, retreat, 1);
        let actor = &d.players[0];
        near(dist(start, actor.position), 252. * 0.45 * frame as f32 / 60.);
        if frame < 126 {
            let c = actor.roster.varek.cast.unwrap();
            near(c.f, frame as f32);
            near(dist(c.start, actor.position), 0.);
            assert!(c.axis[0] > 0.99);
        }
        let damage = match frame {
            1..=24 => 0.,
            25..=49 => 14.,
            50..=79 => 30.,
            _ => 54.,
        };
        assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - damage);
    }
    assert_eq!(d.players[0].roster.a.uses[L], 3);
}

#[test]
fn varek_strafes_through_a_released_lash_but_cannot_walk_through_cover() {
    let (mut d, mut b) = game([Varek, Scorch], false, [[-196., 0.], O]);
    let start = d.players[0].position;
    let mut keys = Keys::default();
    keys.primary = true;
    keys.mv = [0., 1.];
    let strafe = Command::free_point(&keys, HOME);
    play(&mut d, &mut b, 0, strafe, 10);
    let movement = sub(d.players[0].position, start);
    near(movement[0], 0.);
    near(len(movement), 18.9);
    pillar(&mut d.players[0], offset(start, dir(movement), 105.));
    play(&mut d, &mut b, 0, strafe.hold(), 42);
    let f = &d.players[0];
    assert_eq!(f.roster.varek.cast.unwrap().f, 52.);
    assert_eq!(f.roster.a.uses[L], 1);
    assert!((55. ..84.).contains(&dist(start, f.position)));
    assert!(f.roster.a.free(f.position, RADIUS));
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 14.);
}

#[test]
fn varek_water_centres_on_the_cursor_from_underfoot_to_maximum_in_both_maps() {
    for siege in [false, true] {
        for offset_to_cursor in [O, [2., 0.], [75., 100.], [486., 0.], [487., 0.], [520., 0.]] {
            let (mut d, mut b) = game([Varek, Scorch], siege, [[-190., 0.], [260., 0.]]);
            let start = d.players[0].position;
            let mut keys = Keys::default();
            keys.skills[1] = true;
            // The projected chest heading differs from the cursor's ground point.
            let cursor = add(start, offset_to_cursor);
            let command = Command::from_keys(&keys, 0., Some([0., -1.]), Some(cursor), false);
            play(&mut d, &mut b, 0, command, 1);
            let w = d.players[0].roster.varek.water.unwrap();
            let gap = len(offset_to_cursor).min(486.72);
            let middle = limited(start, cursor, 486.72);
            near(dist(w.centres[1], middle), 0.);
            near(len(w.axis), 1.);
            for (i, lateral) in [(0, -130.), (2, 130.)] {
                let delta = sub(w.centres[i], start);
                near(dot(delta, side(w.axis)), lateral);
                near(dot(delta, w.axis), (gap - 6.).max(0.));
            }
            play(&mut d, &mut b, 0, at(E, add(start, [-185., 0.])).hold(), 65);
            assert_eq!(d.players[0].roster.varek.water.unwrap().centres, w.centres);
        }
    }
}

#[test]
fn varek_buffered_water_remembers_the_ground_pressed_during_lash_recovery() {
    let (mut d, mut b) = game([Varek, Scorch], false, [[-205., 0.], O]);
    let start = d.players[0].position;
    let cursor = add(start, [0., -160.]);
    play(&mut d, &mut b, 0, at(L, HOME), 20);
    play(&mut d, &mut b, 0, at(E, cursor), 1);
    assert_eq!(d.players[0].roster.a.uses[E], 0);
    play(&mut d, &mut b, 0, at(E, HOME).hold(), 6);
    let actor = &d.players[0].roster;
    assert_eq!(actor.a.uses[E], 1);
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 14.);
    near(dist(actor.varek.water.unwrap().centres[1], cursor), 0.);
}

#[test]
fn varek_water_snapshots_a_locked_body_and_lands_at_its_original_feet() {
    for siege in [false, true] {
        let (mut d, mut b) = game([Varek, Scorch], siege, [[-164., 0.], O]);
        let [start, victim] = d.players.each_ref().map(|p| p.position);
        let mut keys = Keys::default();
        keys.skills[1] = true;
        let floor = add(victim, [0., 66.]);
        let lock = Command::from_keys(&keys, 0., Some([0., 1.]), Some(floor), true);
        play(&mut d, &mut b, 0, lock, 1);
        d.stage([start, add(victim, [110., 0.])]);
        play(&mut d, &mut b, 0, lock.hold(), 65);
        let w = d.players[0].roster.varek.water.unwrap();
        near(dist(w.centres[1], victim), 0.);
        assert_eq!(d.players[1].roster.a.hp, Scorch.hp());
        d.stage([start, victim]);
        play(&mut d, &mut b, 0, Command::default(), 1);
        assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 9.);
        near(d.control(1).slow, 0.4);
    }
}

#[test]
fn varek_water_checks_late_cover_per_flask_and_keeps_the_other_two_landings() {
    let (mut d, mut b) = game([Varek, Scorch], false, [[-200., 0.], O]);
    let start = d.players[0].position;
    play(&mut d, &mut b, 0, at(E, HOME), 43);
    let expected = d.players[0].roster.varek.water.unwrap().centres;
    pillar(&mut d.players[0], add(start, [100., 0.]));
    play(&mut d, &mut b, 0, Command::default(), 23);
    let actual = d.players[0].roster.varek.water.unwrap().centres;
    assert!(dist(start, actual[1]) < 79.);
    assert_eq!(actual[0], expected[0]);
    assert_eq!(actual[2], expected[2]);
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp());
    d.stage([start, actual[2]]);
    play(&mut d, &mut b, 0, Command::default(), 1);
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 9.);
}

#[test]
fn varek_cutting_a_short_toss_keeps_the_full_wave_and_leaves_no_pool() {
    for siege in [false, true] {
        let (mut d, mut b) = game([Varek, Scorch], siege, [[-210., 0.], [252., 0.]]);
        let start = d.players[0].position;
        play(&mut d, &mut b, 0, at(E, add(start, [12., 0.])), 39);
        play(&mut d, &mut b, 0, at(L, add(start, [0., 120.])), 33);
        assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 36.);
        d.stage([start, add(start, [50., 0.])]);
        play(&mut d, &mut b, 0, Command::default(), 30);
        assert!(d.players[0].roster.varek.water.is_none());
        assert_eq!(d.control(1).slow, 0.);
        assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 36.);
    }
}

#[test]
fn varek_water_is_one_field_and_requires_a_new_attack_for_the_wave() {
    // At y=65 both the middle and a side flask cover the same target.
    let (mut d, mut b) = game([Varek, Scorch], false, [[-338., 0.], [0., 65.]]);
    let mut keys = Keys::default();
    keys.skills[1] = true;
    keys.hero.attack_held = true;
    let cast = Command::free_point(&keys, HOME);
    play(&mut d, &mut b, 0, cast, 22);
    let mut cut = d.clone();
    // No repeat attack edge, even though LMB is still held.
    play(&mut d, &mut b, 0, cast.hold(), 20);
    assert!(!d.players[0].roster.varek.water.unwrap().cut);
    play(&mut d, &mut b, 0, Command::default(), 23);
    assert_eq!(d.control(1).slow, 0.);
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp());
    play(&mut d, &mut b, 0, Command::default(), 1);
    assert_eq!(d.control(1).slow, 0.4);
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 9.);
    for pulse in 0..9 {
        let total = 9. + 4.5 * pulse as f32;
        play(&mut d, &mut b, 0, Command::default(), 19);
        assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - total);
        play(&mut d, &mut b, 0, Command::default(), 1);
    }
    assert_eq!(d.control(1).slow, 0.);
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 45.);
    assert!(d.players[0].roster.varek.water.is_none());
    play(&mut cut, &mut b, 0, at(L, HOME), 45);
    assert_eq!(cut.players[1].roster.a.hp, Scorch.hp() - 36.);
    play(&mut cut, &mut b, 0, Command::default(), 185);
    assert_eq!(cut.players[1].roster.a.hp, Scorch.hp() - 36.);
    assert_eq!(cut.players[0].roster.a.uses[L], 1);
    assert_eq!(cut.control(1).slow, 0.);
}

#[test]
fn varek_water_hits_late_arrivals_immediately_without_exceeding_forty_five() {
    let (initial, mut b) = game([Varek, Scorch], false, [[-338., 0.], [100., 0.]]);
    let start = initial.players[0].position;
    for (enter, total) in [(67, 45.), (126, 31.5), (227, 9.)] {
        let mut d = initial.clone();
        play(&mut d, &mut b, 0, at(E, HOME), enter);
        assert_eq!(d.players[1].roster.a.hp, Scorch.hp());
        d.stage([start, HOME]);
        play(&mut d, &mut b, 0, Command::default(), 1);
        assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 9.);
        assert_eq!(d.control(1).slow, 0.4);
        play(&mut d, &mut b, 0, Command::default(), 246 - enter);
        assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - total);
        assert_eq!(d.control(1).slow, 0.);
    }
}

#[test]
fn varek_stake_stops_a_roll_in_startup_but_respects_an_active_evade() {
    for siege in [false, true] {
        for early in [false, true] {
            let (mut d, mut b) = game([Varek, Bekonto], siege, [[-246., 0.], O]);
            let [hunter, victim] = d.players.each_ref().map(|p| p.position);
            let lead = if early { 8 } else { 1 };
            play(&mut d, &mut b, 0, at(C, victim), 22 - lead);
            play(&mut d, &mut b, 1, at(SHIFT, hunter), lead);
            assert_eq!(d.players[1].roster.a.uses[SHIFT], 1);
            if early {
                assert!(d.players[1].roster.a.immune);
                assert_eq!(d.players[1].roster.a.hp, Bekonto.hp());
                assert_eq!(d.control(1).stun, 0.);
                continue;
            }
            near(d.control(1).stun, 0.8);
            assert_eq!(d.players[1].roster.a.hp, Bekonto.hp() - 34.);
            play(&mut d, &mut b, 0, Command::default(), 10);
            assert!(d.control(1).stun > 0.);
            assert!(!d.players[1].roster.a.immune, "roll entered evade during stun");
        }
    }
}

#[test]
fn varek_stake_discards_a_buffered_roll_or_spell_on_the_contact_tick() {
    for (victim, slot) in [(Bekonto, SHIFT), (Abaraku, Q)] {
        let (mut d, mut b) = game([victim, Varek], false, [O, [-246., 0.]]);
        play(&mut d, &mut b, 1, at(C, HOME), 21);
        let hunter = d.players[1].position;
        d.players[0].roster.a.cd[slot] = 0.10;
        play(&mut d, &mut b, 0, at(slot, hunter), 1);
        near(d.control(0).stun, 0.8);
        play(&mut d, &mut b, 0, Command::default(), 15);
        assert!(d.players[0].roster.a.ready(slot), "{victim:?} cast during stun");
        assert_eq!(d.players[0].roster.a.uses[slot], 0);
        play(&mut d, &mut b, 0, Command::default(), 33);
        assert_eq!(d.control(0).stun, 0.);
        play(&mut d, &mut b, 0, at(slot, hunter), 1);
        assert_eq!(d.players[0].roster.a.uses[slot], 1);
    }
}

#[test]
fn varek_stake_stun_survives_the_casters_switch_to_kumbaba() {
    let (mut d, mut b) = game([Varek, Bekonto], false, [[-246., 0.], O]);
    play(&mut d, &mut b, 0, at(C, HOME), 22);
    d.switch_hero(0, Kumbaba);
    assert_eq!(d.players[0].roster.hero(), Kumbaba);
    play(&mut d, &mut b, 0, Command::default(), 24);
    near(d.control(1).stun, 0.4);
    let hunter = d.players[0].position;
    play(&mut d, &mut b, 1, at(SHIFT, hunter), 24);
    assert_eq!(d.players[1].roster.a.uses[SHIFT], 0);
    assert_eq!(d.control(1).stun, 0.);
}

#[test]
fn varek_stake_contact_stun_shield_and_flip_in_arena_and_gates() {
    for siege in [false, true] {
        let (mut d, mut b) = game([Varek, Scorch], siege, [[-396., 0.], O]);
        let [start, enemy] = d.players.each_ref().map(|f| f.position);
        play(&mut d, &mut b, 0, at(C, enemy), 10);
        near(dist(start, d.players[0].position), 0.);
        play(&mut d, &mut b, 0, Command::default(), 6);
        near(d.players[0].position[0], start[0] + 167.);
        play(&mut d, &mut b, 0, Command::default(), 5);
        assert_eq!(d.players[1].roster.a.hp, Scorch.hp());
        play(&mut d, &mut b, 0, Command::default(), 1);
        assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 34.);
        near(d.control(1).stun, 0.8);
        assert_eq!(d.players[0].roster.a.shield, 45.);
        near(d.players[0].position[0], start[0] + 334.);
        near(dist(d.players[0].position, enemy), 62.);
        assert_eq!(d.players[0].roster.a.total[C], 6.);
        play(&mut d, &mut b, 0, Command::default(), 27);
        near(d.players[0].roster.a.z, 74.);
        near(d.players[0].position[0], start[0] + 334. - 80.);
        play(&mut d, &mut b, 0, at(JUMP, enemy), 19);
        near(d.players[0].roster.a.z, 0.);
        near(d.players[0].position[0], start[0] + 334. - 160.);
        near(d.control(1).stun, 2. / 60.);
        play(&mut d, &mut b, 0, Command::default(), 2);
        assert_eq!(d.control(1).stun, 0.);
        assert_eq!(d.players[0].roster.a.uses[JUMP], 0);
    }
}

#[test]
fn varek_stake_miss_or_parry_never_launches_the_flip() {
    for parry in [false, true] {
        let range = if parry { 115. } else { 397. };
        let (mut d, mut b) = game([Varek, Saya], false, [[-range, 0.], O]);
        let me = d.players[0].position;
        play(&mut d, &mut b, 0, at(C, HOME), 15);
        let guard = if parry { at(E, me) } else { Command::default() };
        play(&mut d, &mut b, 1, guard, 7);
        assert_eq!(d.players[1].roster.a.hp, Saya.hp());
        assert_eq!(d.control(1).stun, 0.);
        assert_eq!(d.players[0].roster.a.shield, 0.);
        assert!(!d.players[0].roster.varek.cast.unwrap().hit);
        play(&mut d, &mut b, 0, Command::default(), 12);
        assert_eq!(d.players[0].roster.a.z, 0.);
        if parry {
            assert_eq!(d.players[1].roster.swallow.parries, 1);
        } else {
            near(d.players[0].position[0], me[0] + 334.);
        }
    }
}

#[test]
fn varek_stake_stops_short_of_near_targets_and_keeps_the_cast_heading() {
    for (range, lateral, travel, damage) in [
        (45., 0., 0., 34.),
        (120., 0., 58., 34.),
        (240., 41., 178., 34.),
        (240., 75., 178., 34.),
        (240., 76., 334., 0.),
        // The wider corridor still ends at a radial distance of 396.
        (388., -75., 326., 34.),
        (389., -75., 334., 0.),
    ] {
        let (mut d, mut b) = game([Varek, Scorch], false, [[-range, 0.], [0., lateral]]);
        let start = d.players[0].position;
        play(&mut d, &mut b, 0, at(C, HOME), 5);
        let turn = at(C, add(start, [0., 200.])).hold();
        play(&mut d, &mut b, 0, turn, 17);
        near(d.players[0].position[0], start[0] + travel);
        near(d.players[0].position[1], start[1]);
        assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - damage);
    }
}

#[test]
fn varek_stake_grazes_one_foe_in_the_wider_corridor_but_cannot_pierce_cover() {
    let (mut d, mut b) = game(
        [Varek, Scorch, Saya],
        false,
        [[-240., 0.], [0., 48.], [18., 0.]],
    );
    let mut blocked = d.clone();
    pillar(&mut blocked.players[0], add(HOME, [-120., 0.]));
    for (state, damage) in [(&mut d, 34.), (&mut blocked, 0.)] {
        play(state, &mut b, 0, at(C, HOME), 22);
        assert_eq!(state.players[1].roster.a.hp, Scorch.hp() - damage);
        assert_eq!(state.control(1).stun > 0., damage > 0.);
        assert_eq!(state.players[2].roster.a.hp, Saya.hp());
        assert_eq!(state.control(2).stun, 0.);
        assert_eq!(state.players[0].roster.a.shield > 0., damage > 0.);
    }
}

#[test]
fn varek_stake_refreshes_the_gap_at_takeoff_and_cannot_pass_a_closing_enemy() {
    let (mut d, mut b) = game([Varek, Scorch], false, [[-200., 0.], O]);
    let start = d.players[0].position;
    play(&mut d, &mut b, 0, at(C, HOME), 9);
    d.stage([start, add(start, [300., 0.])]);
    play(&mut d, &mut b, 0, Command::default(), 7);
    near(d.players[0].position[0], start[0] + 119.);
    d.stage([d.players[0].position, add(start, [190., 0.])]);
    play(&mut d, &mut b, 0, Command::default(), 6);
    near(d.players[0].position[0], start[0] + 128.);
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 34.);
}

#[test]
fn varek_cover_screens_whip_stake_bottles_and_fire() {
    for (slot, reach) in [(L, 335.), (C, 396.), (E, 405.)] {
        let (mut d, mut b) = game([Varek, Scorch], false, [[-reach, 0.], O]);
        pillar(&mut d.players[0], add(HOME, [-reach * 0.5, 0.]));
        play(&mut d, &mut b, 0, at(slot, HOME), 24);
        if slot == C {
            assert!(d.players[0].position[0] < HOME[0] - 198. - 21.);
            assert!(!d.players[0].roster.varek.cast.unwrap().hit);
        }
        if slot == E {
            let mut cut = d.clone();
            play(&mut cut, &mut b, 0, at(L, HOME), 90);
            assert_eq!(cut.players[1].roster.a.hp, Scorch.hp());
        }
        play(&mut d, &mut b, 0, Command::default(), 94);
        assert_eq!(d.players[1].roster.a.hp, Scorch.hp(), "slot {slot}");
        assert!(!d.control(1).held());
        assert_eq!(d.control(1).slow, 0.);
    }
}

#[test]
fn varek_control_interrupts_throw_until_release_and_blocks_new_lunges() {
    for release in [21, 22] {
        let (mut d, mut b) = game([Varek, Scorch], false, [[-338., 0.], O]);
        play(&mut d, &mut b, 0, at(E, HOME), release);
        d.players[1].roster.a.foes[0].stun = 0.1;
        play(&mut d, &mut b, 0, Command::default(), 66 - release);
        assert!(d.players[0].roster.varek.cast.is_none());
        let damage = if release == 22 { 9. } else { 0. };
        assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - damage);
        d.players[1].roster.a.foes[0].net = 0.6;
        play(&mut d, &mut b, 0, at(C, HOME), 26);
        assert!(d.players[0].roster.a.ready(C));
        assert_eq!(d.players[0].roster.a.uses[C], 0);
    }
}

#[test]
fn varek_control_cancels_the_stake_and_an_interrupted_flip_still_lands() {
    let (mut d, mut b) = game([Varek, Colossus], false, [[-116., 0.], O]);
    play(&mut d, &mut b, 0, at(C, HOME), 17);
    let mut frozen = d.clone();
    frozen.players[1].roster.a.foes[0].freeze = 0.25;
    play(&mut frozen, &mut b, 0, Command::default(), 40);
    assert_eq!(frozen.players[1].roster.a.hp, Colossus.hp());
    assert!(frozen.players[0].roster.varek.cast.is_none());
    assert_eq!(frozen.control(1).stun, 0.);
    assert!(!frozen.players[0].roster.a.ready(C));
    play(&mut d, &mut b, 0, Command::default(), 27);
    assert!(d.players[0].roster.a.z > 60.);
    let current = d.players[0].position;
    d.players[1].roster.a.foes[0].net = 0.4;
    play(&mut d, &mut b, 0, Command::default(), 40);
    assert!(d.players[0].roster.varek.cast.is_none());
    near(d.players[0].roster.a.z, 0.);
    assert!(dist(current, d.players[0].position) < 3.);
    assert_eq!(d.players[1].roster.a.hp, Colossus.hp() - 34.);
}

#[test]
fn varek_flip_stops_at_solid_cover_behind_the_hunter() {
    let (mut d, mut b) = game([Varek, Scorch], false, [[-116., 0.], O]);
    let wall = add(HOME, [-170., 0.]);
    pillar(&mut d.players[0], wall);
    play(&mut d, &mut b, 0, at(C, HOME), 68);
    let a = &d.players[0].roster.a;
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 34.);
    near(a.z, 0.);
    assert!(a.p[0] > wall[0] + 20. && a.p[0] < wall[0] + 48.);
    assert!(a.free(a.p, RADIUS));
}

#[test]
fn varek_twin_gates_wave_and_pools_cover_both_enemies_but_spare_the_ally() {
    let (mut d, mut b) = game(
        [Varek, Scorch, Saya, StarBoy],
        true,
        [[-338., 0.], [0., -50.], O, [0., 50.]],
    );
    let center = d.players[2].position;
    play(&mut d, &mut b, 0, at(E, center), 25);
    let mut cut = d.clone();
    play(&mut cut, &mut b, 0, at(L, center), 56);
    play(&mut d, &mut b, 0, Command::default(), 56);
    for (state, damage, slow) in [(&d, 9., 0.4), (&cut, 36., 0.)] {
        assert_eq!(state.players[2].roster.a.hp, Saya.hp());
        assert_eq!(state.control(2).slow, 0.);
        for victim in [1, 3] {
            let a = &state.players[victim].roster.a;
            assert_eq!(a.hp, a.hero.hp() - damage);
            assert_eq!(state.control(victim).slow, slow);
        }
    }
}
