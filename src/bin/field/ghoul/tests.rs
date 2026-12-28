//! Practice input and combat at the same 120 Hz step used by the game.
use super::*;

// One button edge, followed by any number of simulation ticks. Keep edges
// separate from movement so a held direction never repeats an action.
fn press(game: &mut Practice, button: impl FnOnce(&mut Keys)) {
    let mut keys = Keys::default();
    button(&mut keys);
    game.control(&keys);
}

fn wait(game: &mut Practice, ticks: usize) {
    for _ in 0..ticks {
        game.step(&Keys::default(), STEP);
    }
}

#[test]
fn double_jump_preserves_height_then_lands_and_restores_both_jumps() {
    let mut game = Practice::new(false);
    let jump = |k: &mut Keys| k.hero.jump = true;
    press(&mut game, jump);
    wait(&mut game, 45);
    let first = game.height();
    assert!((65.0..66.0).contains(&first));
    assert_eq!(game.jumps, 1);
    press(&mut game, jump);
    assert_eq!(game.jumps, 2);
    assert_eq!(game.height(), first);
    wait(&mut game, 36);
    let second = game.height();
    assert!(second > first + 30.);
    press(&mut game, jump);
    wait(&mut game, 12);
    assert_eq!(game.jumps, 2);
    assert!(game.height() < second);
    wait(&mut game, 36);
    assert_eq!(game.height(), 0.);
    wait(&mut game, 12);
    assert_eq!((game.action, game.jumps), (0, 0));
    press(&mut game, jump);
    wait(&mut game, 24);
    assert_eq!(game.jumps, 1);
    assert!(game.height() > 0.);
}

#[test]
fn shadow_protects_and_accelerates_only_while_submerged() {
    let mut game = Practice::new(false);
    let right = Keys {
        mv: [1., 0.],
        ..Keys::default()
    };
    let start = game.pos;
    for _ in 0..60 {
        game.step(&right, STEP);
    }
    let walk = len(sub(game.pos, start));
    assert!((walk - 120.).abs() < 0.01);
    press(&mut game, |k| k.hero.dash = true);
    wait(&mut game, 12);
    game.struck(false);
    assert_eq!(game.hp, 220.);
    wait(&mut game, 18);
    let start = game.pos;
    for _ in 0..60 {
        assert_eq!(game.shadow(), 1.);
        game.struck(false);
        game.step(&right, STEP);
    }
    assert_eq!(game.hp, 220.);
    assert!((len(sub(game.pos, start)) - 1.25 * walk).abs() < 0.01);
    wait(&mut game, 56);
    game.struck(false);
    assert_eq!(game.hp, 220.);
    wait(&mut game, 10);
    game.struck(false);
    assert_eq!(game.hp, 205.);
}

#[test]
fn hunt_commits_the_target_on_press_even_when_buffered() {
    let mut game = Practice::new(false);
    game.pos = HOME;
    game.cd[2] = 0.1;
    game.aim = PADS[0];
    press(&mut game, |k| k.hero.giant = true);
    game.aim = PADS[1];
    wait(&mut game, 40);
    assert_eq!(game.mark, None);
    assert!((game.yaw - facing(sub(PADS[0], HOME))).abs() < 0.001);
    wait(&mut game, 6);
    assert_eq!(game.mark, Some(0));
    wait(&mut game, 44);
    for hp in [228., 211.] {
        press(&mut game, |k| k.primary = true);
        wait(&mut game, 80);
        assert_eq!(game.foes[0].hp, hp);
    }
}

#[test]
fn hunt_never_retargets_if_the_victim_dies_during_windup() {
    let mut game = Practice::new(false);
    game.aim = PADS[0];
    press(&mut game, |k| k.hero.giant = true);
    wait(&mut game, 20);
    game.damage(0, 250.);
    game.aim = PADS[1];
    wait(&mut game, 20);
    assert_eq!((game.mark, game.hunt, game.bonus), (None, 0., false));
}

#[test]
fn hunt_and_unused_bonus_end_on_death_before_respawn() {
    let mut game = Practice::new(false);
    game.pos = HOME;
    game.aim = PADS[0];
    game.foes[0].hp = 15.;
    press(&mut game, |k| k.hero.giant = true);
    wait(&mut game, 73);
    assert_eq!(game.mark, Some(0));
    press(&mut game, |k| k.skills[0] = true);
    wait(&mut game, 60);
    assert_eq!(game.foes[0].hp, 0.);
    assert_eq!((game.mark, game.hunt, game.bonus), (None, 0., false));
    wait(&mut game, 335);
    press(&mut game, |k| k.primary = true);
    wait(&mut game, 25);
    assert_eq!(game.foes[0].hp, 250.);
    wait(&mut game, 12);
    assert_eq!(game.foes[0].hp, 233.);
}

#[test]
fn frostbone_can_reach_a_mark_directly_behind_the_other_foe() {
    for (x, target) in [(820., 1), (1180., 0)] {
        let mut game = Practice::new(false);
        game.pos = [x, 1090.];
        game.aim = [x, if target == 1 { 1190. } else { 990. }];
        press(&mut game, |k| k.skills[2] = true);
        wait(&mut game, 96);
        game.aim = PADS[target];
        press(&mut game, |k| k.hero.giant = true);
        wait(&mut game, 480);
        assert_eq!(game.mark, Some(target));
        assert!(game.foes[target].hp < 250.);
        assert_eq!(game.foes[1 - target].hp, 250.);
    }
}

#[test]
fn homecoming_grazes_both_silhouettes_and_explodes_on_the_damage_tick() {
    let assets = practice_assets();
    let nova = assets.def("fx-nova").unwrap();
    let mut scene = meadow::arena().scene;
    // The north runner clips a shoulder. The adjacent spokes miss this foe.
    for (i, offset) in [(0, -42.), (1, 37.)] {
        let mut game = Practice::new(false);
        game.pos = add(PADS[i], [offset, -180.]);
        game.aim = add(game.pos, [0., 100.]);
        press(&mut game, |k| k.skills[1] = true);
        for _ in 0..210 {
            wait(&mut game, 1);
            if game.foes[i].hp < 250. {
                break;
            }
        }
        assert_eq!(game.foes[i].hp, 238.);
        let blast = game
            .fx
            .iter()
            .find(|e| e.kind == Kind::Blast && e.age == 0. && len(sub(e.pos, PADS[i])) < 60.)
            .expect("missing explosion on contact")
            .pos;
        game.draw(&mut scene, &assets);
        let center = game.focus().map(f32::round);
        let at = add(center, mul(sub(blast, center), game.zoom));
        assert!(scene.objects.iter().any(|o| {
            o.def == nova && o.opacity > 0. && o.scale > 0. && len(sub(o.pos, at)) < 0.01
        }));
        wait(&mut game, 120);
        assert_eq!(game.foes[i].hp, 238.);
        assert!(game.imps.is_empty());
    }
}

#[test]
fn grasp_erupts_at_the_committed_point_then_releases_after_one_point_one_seconds() {
    let mut game = Practice::new(false);
    game.aim = PADS[0];
    press(&mut game, |k| k.skills[0] = true);
    wait(&mut game, 53);
    assert_eq!(game.foes[0].hp, 250.);
    assert_eq!(game.foes[0].root, 0.);
    game.aim = PADS[1];
    wait(&mut game, 2);
    assert_eq!(game.foes[0].hp, 235.);
    assert!((game.foes[0].root - 1.1).abs() < 0.01);
    assert_eq!((game.foes[1].hp, game.foes[1].root), (250., 0.));
    wait(&mut game, 129);
    assert!(game.foes[0].root > 0.);
    wait(&mut game, 4);
    assert_eq!((game.foes[0].hp, game.foes[0].root), (235., 0.));
}

#[test]
fn wail_holds_both_targets_continuously_for_four_pulses_then_releases() {
    let mut game = Practice::new(false);
    game.pos = HOME;
    let right = Keys {
        mv: [1., 0.],
        ..Keys::default()
    };
    press(&mut game, |k| k.secondary = true);
    let mut pulses = Vec::new();
    for tick in 1..=310 {
        let before = game.foes[0].hp;
        game.step(&right, STEP);
        assert_eq!(game.pos, HOME);
        assert_eq!(game.foes[0].hp, game.foes[1].hp);
        if game.foes[0].hp != before {
            assert_eq!(before - game.foes[0].hp, 4.);
            pulses.push(tick as f32 * STEP);
        }
        for foe in game.foes {
            match tick {
                1..=71 | 272.. => assert_eq!(foe.stun, 0.),
                74..=269 => assert!(foe.stun > 0., "stun dropped on tick {tick}"),
                _ => {}
            }
        }
    }
    assert_eq!(pulses.len(), 4);
    for (time, expected) in pulses.iter().zip([0.60, 1.0125, 1.425, 1.8375]) {
        assert!((time - expected).abs() < STEP + 0.0001);
    }
    assert_eq!(game.foes[0].hp, 234.);
}

#[test]
fn rake_alternates_and_hits_each_target_once_at_contact() {
    let mut game = Practice::new(false);
    game.pos = HOME;
    for (expected_action, hp) in [(1, 250.), (2, 233.), (1, 216.)] {
        press(&mut game, |k| k.primary = true);
        wait(&mut game, 34);
        assert_eq!(game.action, expected_action);
        assert_eq!(game.foes.map(|f| f.hp), [hp; 2]);
        wait(&mut game, 1);
        assert_eq!(game.foes.map(|f| f.hp), [hp - 17.; 2]);
        wait(&mut game, 44);
        assert_eq!(game.foes.map(|f| f.hp), [hp - 17.; 2]);
        assert_eq!(game.action, 0);
    }
}

#[test]
fn recall_keeps_damage_and_only_death_starts_the_twelve_second_cooldown() {
    let mut game = Practice::new(false);
    let call = |k: &mut Keys| k.skills[2] = true;
    press(&mut game, call);
    wait(&mut game, 96);
    let original = game.pet.unwrap().pos;
    game.struck(true);
    assert_eq!(game.pet.unwrap().hp, 185.);
    game.aim = [1000., 800.];
    press(&mut game, call);
    wait(&mut game, 96);
    let recalled = game.pet.unwrap();
    assert!(len(sub(recalled.pos, original)) > 120.);
    assert_eq!(recalled.hp, 185.);
    assert_eq!(game.cd[1], 0.);
    for _ in 0..13 {
        game.struck(true);
    }
    assert!(game.pet.is_none());
    assert_eq!(game.cd[1], 12.);
    press(&mut game, call);
    wait(&mut game, 1400);
    assert!(game.pet.is_none());
    assert!(game.cd[1] > 0.);
    wait(&mut game, 42);
    assert_eq!(game.cd[1], 0.);
    press(&mut game, call);
    wait(&mut game, 40);
    assert_eq!(game.pet.unwrap().hp, 200.);
}

fn practice_assets() -> Assets {
    files::mount_static(test_pack()).unwrap();
    susuki::assets::load_packs(
        &super::DIRS
            .iter()
            .map(std::path::Path::new)
            .collect::<Vec<_>>(),
        None,
    )
    .unwrap()
}

#[test]
fn practice_pack_fits_the_same_atlas_budget_and_all_clips_have_sockets() {
    let assets = practice_assets();
    assert!(
        assets.atlas_h <= 4096,
        "practice atlas needs {} rows",
        assets.atlas_h
    );
    let mut scene = meadow::arena().scene;
    let mut game = Practice::new(true);
    for (name, track) in &game.tracks {
        let def = &assets.defs[assets.def(name).unwrap()];
        assert_eq!(track.len(), def.paints[0].frames.len());
        assert!(track.iter().flatten().flatten().all(|v| v.is_finite()));
    }
    let mut actions = [false; 10];
    let mut largest_wave = 0;
    while !game.done() {
        game.auto(&mut scene, &assets, 0., 1. / 60.);
        actions[game.action] = true;
        largest_wave = largest_wave.max(game.imps.len());
        assert!(scene
            .objects
            .iter()
            .all(|o| o.alt.is_finite() && o.scale > 0. && o.pos.iter().all(|v| v.is_finite())));
    }
    assert!(actions.into_iter().all(|seen| seen));
    assert_eq!(largest_wave, 10);
    assert!(game.pet.is_some() && game.imps.is_empty());
}

#[test]
fn locomotion_tracks_transfer_weight_and_keep_each_planted_foot_still() {
    let game = Practice::new(false);
    for (name, stride, stance) in [("gh-walk", 66., 0.542), ("gh-run", 108., 0.314)] {
        let frames = &game.tracks[name];
        let count = frames.len();
        for (start, socket) in [(0, 7), (count / 2, 8)] {
            let contact = frames[start][socket];
            for i in 1..=(stance * count as f32) as usize {
                let [x, y, z] = frames[(start + i) % count][socket];
                assert!((x - contact[0]).abs() < 0.02);
                assert!((z - contact[2]).abs() < 0.02);
                let world_y = y + stride * i as f32 / count as f32;
                assert!((world_y - contact[1]).abs() < 0.02);
            }
        }
        // The crest rides above the shoulders. Confirm a change in both
        // width and elevation, not just swinging the arms beneath a fixed torso.
        for axis in [0, 2] {
            let range = frames.iter().map(|frame| frame[6][axis]);
            let low = range.clone().fold(f32::INFINITY, f32::min);
            let high = range.fold(f32::NEG_INFINITY, f32::max);
            assert!(
                high - low > 5.,
                "{name} crest axis {axis} only moved {}",
                high - low
            );
        }
    }
}

#[test]
fn starting_and_settling_preserve_control_and_do_not_slide() {
    for (walk, clip, blend) in [
        (true, "gh-walk", "gh-walk-ease"),
        (false, "gh-run", "gh-run-ease"),
    ] {
        let mut game = Practice::new(false);
        let keys = Keys {
            mv: [1., 0.],
            sprint: walk,
            ..Keys::default()
        };
        for _ in 0..4 {
            game.step(&keys, STEP)
        }
        assert_eq!(game.pose().0, blend);
        for _ in 0..24 {
            game.step(&keys, STEP)
        }
        assert_eq!(game.pose().0, clip);
        let pos = game.pos;
        let phase = game.stride;
        wait(&mut game, 6);
        assert_eq!(game.pose().0, blend);
        assert_eq!(game.pos, pos);
        assert_eq!(game.stride, phase);
        press(&mut game, |k| k.primary = true);
        wait(&mut game, 1);
        assert_eq!(game.pose().0, "gh-left");
        assert_eq!(game.stride_weight, 0.);
        wait(&mut game, 90);
        assert_eq!(game.pose().0, "gh-idle");
    }
}

#[test]
fn rakes_and_grasp_carry_the_body_through_contact() {
    let game = Practice::new(false);
    let pose = |action: usize, time: f32| {
        let frames = &game.tracks[CLIPS[action]];
        &frames[sample(frames.len(), time / LENGTH[action], false)]
    };
    // Each rake crosses the aim line as the head follows the striking arm.
    for (action, claw, side) in [(1, 2usize, 1.), (2, 1, -1.)] {
        let [x, y, _] = pose(action, 0.29)[claw];
        assert!(x.abs() < 20. && y > 65.);
        let follow = pose(action, 0.38);
        assert!(side * (pose(action, 0.18)[claw][0] - follow[claw][0]) > 75.);
        assert!(side * (pose(action, 0.12)[0][0] - follow[0][0]) > 12.);
    }
    let (lift, slam) = (pose(5, 0.25), pose(5, 0.45));
    assert!(lift[0][2] - slam[0][2] > 16.);
    for claw in [1usize, 2] {
        assert!(lift[claw][2] > 35. && slam[claw][2].abs() < 10.);
    }
}

#[test]
fn sustained_casts_move_independently_of_world_spin_and_altitude() {
    let game = Practice::new(false);
    // Inspect the middle third, excluding wind-up and recovery.
    for (clip, socket) in [("gh-swarm", 1usize), ("gh-scream", 5)] {
        let frames = &game.tracks[clip];
        let sustain = &frames[frames.len() / 3..2 * frames.len() / 3];
        let heights = sustain.iter().map(|f| f[socket][2]);
        let low = heights.clone().fold(f32::INFINITY, f32::min);
        let high = heights.fold(f32::NEG_INFINITY, f32::max);
        assert!(high - low > 5., "{clip} held a static pose");
    }
}

#[test]
fn minion_feet_cancel_forward_travel_but_only_imps_bound() {
    let game = Practice::new(false);
    for (name, stride, foot, half_stance) in
        [("be-run", 110., 2usize, 0.20), ("imp-run", 64., 1, 0.085)]
    {
        let frames = &game.tracks[name];
        let n = frames.len();
        // Contacts are centered on phases 0 and 0.5, so the first wraps.
        let radius = (half_stance * n as f32) as isize;
        for (center, sole) in [(0, foot), (n / 2, foot + 1)] {
            let [x, y, _] = frames[center][sole];
            for step in -radius..=radius {
                let i = (center as isize + step).rem_euclid(n as isize) as usize;
                let [sx, sy, sz] = frames[i][sole];
                let world_y = sy + stride * step as f32 / n as f32;
                assert!(
                    sz.abs() < 0.1 && len([sx - x, world_y - y]) < 0.1,
                    "{name} slipped at {i}"
                );
            }
        }
        let airborne = frames
            .iter()
            .filter(|f| f[foot][2].min(f[foot + 1][2]) > 1.)
            .count();
        if name == "imp-run" {
            assert!(airborne > n / 3);
        } else {
            assert_eq!(airborne, 0);
        }
    }
}

#[test]
fn frostbone_punch_reaches_the_target_at_half_a_second() {
    let game = Practice::new(false);
    let fist = |t: f32| game.joint("be-punch", t / 0.94, false, 1, [0.; 2], 0., 0.);
    let [x, y, z] = fist(0.50);
    assert!(len([x, y - 75.]) < 8. && z > 32.);
    assert!(y - fist(0.26)[1] > 60.);
}
