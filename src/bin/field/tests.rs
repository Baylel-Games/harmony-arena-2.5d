use super::*;
use std::path::Path;
use std::sync::OnceLock;

pub(super) fn art() -> &'static Assets {
    static ART: OnceLock<Assets> = OnceLock::new();
    ART.get_or_init(|| {
        files::mount_static(test_pack()).unwrap();
        susuki::assets::load_packs(&DIRS.iter().map(Path::new).collect::<Vec<_>>(), None).unwrap()
    })
}

pub(super) fn start() -> (Scene, Field) {
    let args = app::parse_with(DIRS, std::iter::empty(), HELP).unwrap();
    setup(art(), &args).unwrap()
}

fn in_meadow() -> (Scene, Field) {
    let args = app::parse_with(
        DIRS,
        ["--scene".to_string(), "tour".to_string()].into_iter(),
        HELP,
    )
    .unwrap();
    setup(art(), &args).unwrap()
}

fn press(field: &mut Field, scene: &mut Scene, mv: V, run: bool, frames: usize, hz: f32) {
    let keys = Keys {
        mv,
        sprint: !run && mv != [0.; 2],
        ..Default::default()
    };
    for _ in 0..frames {
        field.update(scene, art(), &keys, field.angle, 1.0 / hz);
    }
}

#[test]
fn hero_sheet_follows_the_entire_font_including_turkish_glyphs() {
    let mut ui = susuki::ui::Ui::default();
    let portrait = [3., 12., 16., 16.];
    for (extra, expected_y) in [(false, 20.), (true, 28.)] {
        if extra {
            for (letter, rows) in susuki::ui::TURKISH_GLYPHS {
                ui.font.insert(letter, rows).unwrap();
            }
        }
        ui.clear([640., 360.]);
        ui.image([0., 0., 16., 16.], portrait, [255; 4]);
        assert_eq!(ui.quads[0].uv, [3., expected_y, 16., 16.]);
    }
}

// Preserve the original ten-hero upload budget alongside the full roster check.
const ROSTER_MIB: usize = 192;
#[test]
fn original_ten_hero_atlas_budget() {
    files::mount_static(test_pack()).unwrap();
    let dirs = DIRS.iter().filter(|&&d| d != "assets/wind" && !d.starts_with("assets/boran")).map(Path::new).collect::<Vec<_>>();
    let a = susuki::assets::load_packs(&dirs, None).unwrap();
    println!("Standard roster atlas {} rows", a.atlas_h);
    assert!(a.atlas.len() <= ROSTER_MIB * 1024 * 1024, "atlas needs {} rows", a.atlas_h);
}

// The shared roster fits one page. Desktop animation packs use only
// the additional pages needed at the same per-layer budget.
pub(super) fn check_atlas_budget(a: &Assets) {
    assert_eq!(a.atlas.len(), (a.atlas_h * susuki::assets::ATLAS_W * 4) as usize);
    let layers = a.atlas_layers();
    assert_eq!(layers, (a.atlas.len() as u32).div_ceil(192 * 1024 * 1024));
    assert!(layers <= if a.def("boran-idle").is_some() { 3 } else { 2 });
    assert!(a.atlas_h <= 16384);
    assert_eq!(a.atlas_h % layers, 0);
    assert!(a.atlas.len() / layers as usize <= 192 * 1024 * 1024, "atlas needs {} rows", a.atlas_h);
    assert!(a.atlas_h / layers <= susuki::assets::ATLAS_W);
}

#[test]
fn atlas_and_state_changes() {
    let (mut scene, mut f) = start();
    println!("Atlas {} x {}", susuki::assets::ATLAS_W, art().atlas_h);
    check_atlas_budget(art());
    for (n, i) in f.clips.iter().enumerate() {
        let clip = &art().defs[*i];
        let count = [24, 20, 16][n];
        assert_eq!(clip.paints[0].frames.len(), count);
        for frame in &clip.paints[0].frames {
            assert!(frame.slices.iter().filter(|s| s.w > 0).count() > 42);
        }
    }
    press(&mut f, &mut scene, [0., 0.], true, 15, 60.);
    assert_eq!(f.gait, Gait::Idle);
    press(&mut f, &mut scene, [1., 0.], false, 60, 60.);
    assert_eq!(scene.objects[f.hero].def, f.clips[1]);
    let first = f.distance;
    assert!((first - 61.).abs() < 1.);
    press(&mut f, &mut scene, [1., 0.], true, 60, 60.);
    assert_eq!(scene.objects[f.hero].def, f.clips[2]);
    assert!(f.distance - first > 150.);
    press(&mut f, &mut scene, [1., 0.], false, 10, 60.);
    assert_eq!(f.gait, Gait::Walk);
    press(&mut f, &mut scene, [0., 0.], false, 10, 60.);
    assert_eq!(f.gait, Gait::Idle);
    let at = f.position;
    press(&mut f, &mut scene, [0., 0.], false, 15, 60.);
    assert_eq!(at, f.position);
}

#[test]
fn wasd_diagonal_and_rotated_camera() {
    for dir in [[1., 0.], [-1., 0.], [0., -1.], [0., 1.], [1., 1.]] {
        let (mut scene, mut f) = start();
        press(&mut f, &mut scene, dir, false, 60, 60.);
        let len = dir[0].hypot(dir[1]);
        for i in 0..2 {
            assert!((f.position[i] - HOME[i] - 61. * dir[i] / len).abs() < 0.5);
        }
    }
    let (mut scene, mut f) = start();
    f.angle = PI * 0.5;
    press(&mut f, &mut scene, [0., -1.], false, 60, 60.);
    assert!(f.position[0] < HOME[0] - 60.);
    assert!((f.position[1] - HOME[1]).abs() < 0.01);
}

#[test]
fn frame_rate_does_not_change_travel_or_foot_phase() {
    let mut reference = None;
    for hz in [30, 60, 120, 144] {
        let (mut scene, mut f) = start();
        press(&mut f, &mut scene, [0., 1.], true, hz, hz as f32);
        assert!(f.distance > 149.);
        assert_eq!(
            *reference.get_or_insert((f.position, f.phase)),
            (f.position, f.phase)
        );
    }
}

#[test]
fn gate_post_stops_run_and_centre_is_passable() {
    let (mut scene, mut f) = in_meadow();
    f.position[0] += 29.;
    press(&mut f, &mut scene, [0., -1.], true, 120, 60.);
    assert!((f.position[1] - (HOME[1] + meadow::GATE + 15.)).abs() < 0.1);
    assert_eq!(f.gait, Gait::Idle);
    assert!(f.world.depth(f.position, RADIUS, HEIGHT) < 0.005);
    f.position = HOME;
    press(&mut f, &mut scene, [0., -1.], true, 120, 60.);
    assert!(f.position[1] < HOME[1] - 265.);
}

#[test]
fn tour_reaches_shrine_then_crosses_bridge_and_stops() {
    let (mut scene, mut f) = in_meadow();
    let mut north = HOME[1];
    while !f.done() {
        f.auto(&mut scene, art(), 0., 1. / 60.);
        north = north.min(f.position[1]);
        assert!(f.world.depth(f.position, RADIUS, HEIGHT) < 0.01);
    }
    assert!(north < HOME[1] - 400.);
    assert!(f.report(false));
}

fn combo(f: &mut Field, s: &mut Scene, hz: usize, hold: bool) {
    for frame in 0..hz * 2 {
        f.combat.held = hold && frame < hz * 3 / 2;
        let tap = frame == 0 || (!hold && [hz / 3, hz * 9 / 10].contains(&frame));
        f.update(
            s,
            art(),
            &Keys {
                primary: tap,
                ..Default::default()
            },
            f.angle,
            1. / hz as f32,
        );
        assert!(f.world.depth(f.position, RADIUS, HEIGHT) < 0.01);
    }
    press(f, s, [0.; 2], false, hz, hz as f32);
}

#[test]
fn three_shots_by_holding_or_tapping() {
    for hz in [30, 60, 120, 144] {
        for held in [true, false] {
            let (mut s, mut f) = start();
            f.combat.target = Some(1);
            combo(&mut f, &mut s, hz, held);
            assert_eq!(f.combat.counts, [1, 1, 1]);
            assert_eq!(f.combat.hits, [0, 3]);
            assert!(f.combat.pose().is_none());
            assert_eq!(s.objects[f.hero].def, f.clips[0]);
        }
    }
}

#[test]
fn single_click_at_high_fps_and_rotated_view() {
    use susuki::ui::{Ui, UiInput};
    let (mut s, mut f) = start();
    for initial in [0., 1.24, 2.4] {
        let mut ui = Ui::default();
        ui.clear([514., 290.]);
        f.angle = initial;
        ui.view.angle = f.angle;
        ui.view.center = f.focus();
        (ui.view.squash, ui.view.rise) = app::tilted(f.tilt);
        let cursor = ui.over(meadow::TARGETS[0], 42. / susuki::scene::SLICE_THICK);
        f.ui(
            &mut ui,
            &UiInput {
                pointer: Some(cursor),
                moved: true,
                ..Default::default()
            },
        );
        assert_eq!(f.combat.target, Some(0));
    }
    f.update(
        &mut s,
        art(),
        &Keys {
            primary: true,
            ..Default::default()
        },
        f.angle,
        0.001,
    );
    press(&mut f, &mut s, [0.; 2], false, 125, 60.);
    assert_eq!(f.combat.counts, [1, 0, 0]);
    assert_eq!(f.combat.hits, [1, 0]);
    assert!(f.combat.pose().is_none());
}

#[test]
fn attacks_at_point_blank_stop_at_target() {
    for side in 0..2 {
        let (mut s, mut f) = start();
        f.position = meadow::TARGETS[side];
        f.position[0] += if side == 1 { -25.1 } else { 25.1 };
        f.combat.target = Some(side);
        combo(&mut f, &mut s, 60, true);
        assert_eq!(f.combat.hits[side], 3);
    }
}

#[test]
fn cover_stops_fire_and_movement_returns_after_a_swing() {
    let (mut s, mut f) = start();
    f.combat.target = Some(1);
    let mut walls = f.world.colliders;
    walls.push(susuki::collide::Collider::new(
        susuki::assets::Solid::Box([4., 100.]),
        [HOME[0] + 58., HOME[1]],
        0.,
        1.,
        [0., 100.],
        usize::MAX,
    ));
    f.world = World::new(walls);
    f.update(
        &mut s,
        art(),
        &Keys {
            primary: true,
            ..Default::default()
        },
        0.,
        1. / 60.,
    );
    press(&mut f, &mut s, [-1., 0.], true, 90, 60.);
    assert_eq!(f.combat.counts, [1, 0, 0]);
    assert_eq!(f.combat.hits, [0, 0]);
    assert_eq!(f.gait, Gait::Run);
    assert!(f.position[0] < HOME[0] - 75.);
}

#[test]
fn replay_both_directions() {
    let (mut scene, mut f) = start();
    f.demo = "combat".into();
    while !f.done() {
        f.auto(&mut scene, art(), 0., 1. / 60.);
    }
    assert!(f.report(false));
}

#[test]
fn continuous_hold_can_repeat_and_release_cleanly() {
    let (mut s, mut f) = start();
    f.combat.target = Some(1);
    f.combat.held = true;
    press(&mut f, &mut s, [0.; 2], false, 200, 60.);
    f.combat.held = false;
    press(&mut f, &mut s, [0.; 2], false, 180, 60.);
    assert_eq!(f.combat.counts, [2, 2, 2]);
    assert_eq!(f.combat.hits, [0, 6]);
    assert!(f.combat.pose().is_none());
    assert!(f.world.depth(f.position, RADIUS, HEIGHT) < 0.01);
}

#[test]
fn wide_profile() {
    use susuki::scene::{Camera, Options};
    let (mut scene, mut f) = in_meadow();
    f.tilt = 22.;
    scene.update(STEP);
    f.update(&mut scene, art(), &Keys::default(), 0., STEP);
    let (squash, spacing) = app::tilted(f.tilt);
    let camera = Camera {
        center: f.focus().map(f32::round),
        angle: 0.,
        view: [1600., 900.],
        squash,
        shake: [0.; 2],
    };
    let opts = Options {
        spacing,
        top_first: true,
    };
    // Measure the legacy path for a single frame, then account for it by
    // family. Include only environment objects, without Scorch or VFX.
    scene.objects.truncate(f.hero);
    scene.share_scenery = false;
    let mut list = Vec::new();
    let mut extra = susuki::render::Extras::default();
    let expected = scene.emit_with(art(), &camera, &opts, &mut list, &mut extra);
    let expected_layers = list.len() + extra.slices();
    let mut total = (0, 0);
    let props = scene.objects;
    let mut groups: [Vec<Object>; 3] = Default::default();
    for prop in props {
        let id = art().defs[prop.def].id.split('@').next().unwrap();
        let kind = match id {
            "pine" | "maple" => 0,
            "grass" | "pampas" | "blossom" => 1,
            _ => 2,
        };
        groups[kind].push(prop);
    }
    for (name, objects) in ["trees", "ground cover", "other props"]
        .into_iter()
        .zip(groups)
    {
        let s = Scene::new(objects, [2000.; 2], None, Default::default());
        let mut v = vec![];
        let mut extras = susuki::render::Extras::default();
        let n = s.emit_with(art(), &camera, &opts, &mut v, &mut extras);
        total.0 += n;
        total.1 += v.len() + extras.slices();
        println!(
            "{}: {}/{} objects, {} layers",
            name,
            n,
            s.objects.len(),
            v.len() + extras.slices()
        );
    }
    assert_eq!(total, (expected, expected_layers));
}

#[test]
fn shared_scenery_preserves_layer_counts_and_reduces_upload() {
    use susuki::{
        render::{Extras, Instance},
        scene::{Camera, Options},
    };
    let (mut scene, mut f) = in_meadow();
    let mut regular = Vec::new();
    let mut shared = Vec::new();
    let mut reference = Extras::default();
    let mut batch = Extras::default();
    // Reuse the same buffers as the window changes size, moves, rotates,
    // hides trees in front of Scorch and plays a kick.
    f.demo = "combat".into();
    for _ in 0..87 {
        scene.update(1. / 60.);
        f.auto(&mut scene, art(), 0., 1. / 60.);
    }
    for (tilt, angle, width, top_first) in [
        (22., 0., 1600., true),
        (33., 0.72, 533., true),
        (22., -2.7, 800., false),
        (33., 1.4, 3200., true),
    ] {
        let (squash, spacing) = app::tilted(tilt);
        let camera = Camera {
            center: f.focus(),
            angle,
            view: [width, width * 0.5625],
            squash,
            shake: [0.; 2],
        };
        let options = Options { spacing, top_first };
        scene.share_scenery = false;
        let seen = scene.emit_with(art(), &camera, &options, &mut regular, &mut reference);
        scene.share_scenery = true;
        assert_eq!(
            seen,
            scene.emit_with(art(), &camera, &options, &mut shared, &mut batch)
        );
        let (slices, bytes) = batch.shared();
        assert_eq!(regular.len(), shared.len() + slices);
        assert_eq!(reference.slices() + slices, batch.slices());
        assert!(bytes * 10 < slices * std::mem::size_of::<Instance>());
        if width == 1600. {
            assert!(slices > 350_000);
        }
    }
    // Disabling instancing must fall back to per-object slices without
    // leaving a stale shared draw queued from the previous frame.
    scene.share_scenery = false;
    let camera = Camera {
        center: f.focus(),
        angle: 0.,
        view: [533., 300.],
        squash: 0.5,
        shake: [0.; 2],
    };
    scene.emit_with(
        art(),
        &camera,
        &Options {
            spacing: 1.,
            top_first: true,
        },
        &mut shared,
        &mut batch,
    );
    assert_eq!(batch.shared(), (0, 0));
}

fn cast_once(keys: Keys, target: usize, seconds: f32) -> Field {
    let (mut scene, mut f) = start();
    f.combat.target = Some(target);
    f.update(&mut scene, art(), &keys, 0., STEP);
    press(
        &mut f,
        &mut scene,
        [0.; 2],
        false,
        (seconds * 60.) as usize,
        60.,
    );
    f
}

#[test]
fn bombardment_hits_just_inside_the_larger_meteor_radius() {
    let [x, y] = meadow::TARGETS[1];
    let edge = 81. + 15.; // Meteor radius plus target body.
    for (offset, hits) in [(edge - 0.2, 4), (edge + 0.2, 0)] {
        let (mut scene, mut f) = start();
        f.combat.target = None;
        f.combat.skills.ground = Some([x, y + offset]);
        let mut keys = Keys::default();
        keys.skills[0] = true;
        f.update(&mut scene, art(), &keys, 0., STEP);
        press(&mut f, &mut scene, [0.; 2], false, 120, 60.);
        assert_eq!(f.combat.skills.landed, 4);
        assert_eq!(f.combat.hits, [0, hits]);
    }
}

#[test]
fn targeted_skills_land_and_restore_control() {
    for (keys, target, expected) in [
        (
            Keys {
                skills: [true, false, false],
                ..Default::default()
            },
            1,
            4,
        ),
        (
            Keys {
                skills: [false, true, false],
                ..Default::default()
            },
            0,
            1,
        ),
        (
            Keys {
                skills: [false, false, true],
                ..Default::default()
            },
            1,
            3,
        ),
        (
            Keys {
                hero: app::HeroKeys {
                    giant: true,
                    ..Default::default()
                },
                ..Default::default()
            },
            0,
            1,
        ),
    ] {
        let f = cast_once(keys, target, 2.);
        assert_eq!(
            f.combat.hits[target], expected,
            "{:?}",
            f.combat.skills.casts
        );
        assert!(f.combat.pose().is_none());
        assert_eq!(f.combat.counts, [0; 3]);
    }
}
#[test]
fn inferno_fist_commits_at_frame_41_and_locks_its_final_aim() {
    let (mut scene, mut f) = start();
    let r = Keys {
        secondary: true,
        ..Default::default()
    };
    f.combat.target = Some(0);
    f.update(&mut scene, art(), &r, 0., STEP);
    press(&mut f, &mut scene, [0.; 2], false, 40, 60.);
    assert_eq!(f.combat.skills.fists, 0);
    f.combat.target = Some(1);
    f.update(&mut scene, art(), &Keys::default(), 0., STEP);
    assert_eq!(f.combat.skills.fists, 1);
    f.combat.target = Some(0);
    f.update(&mut scene, art(), &r, 0., STEP);
    assert!(f.combat.pose().is_some());
    press(&mut f, &mut scene, [0.; 2], false, 120, 60.);
    f.update(&mut scene, art(), &r, 0., STEP);
    assert_eq!((f.combat.skills.fists, f.combat.skills.landed), (1, 0));
    assert_eq!(f.combat.hits, [0, 1]);
    assert!(f.combat.skills.cooldown[2] > 17.);
}
#[test]
fn rockets_need_second_press_and_reset_on_landing() {
    let (mut scene, mut f) = start();
    let space = |jump, space_held| Keys {
        hero: app::HeroKeys {
            jump,
            space_held,
            ..Default::default()
        },
        ..Default::default()
    };
    for i in 0..25 {
        f.update(&mut scene, art(), &space(i == 0, true), 0., 1. / 60.)
    }
    assert_eq!(f.combat.skills.ignitions, 0);
    for expected in [1, 1] {
        f.update(&mut scene, art(), &space(false, false), 0., 1. / 60.);
        for i in 0..18 {
            f.update(&mut scene, art(), &space(i == 0, true), 0., 1. / 60.)
        }
        assert_eq!(f.combat.skills.ignitions, expected);
    }
    press(&mut f, &mut scene, [0.; 2], false, 90, 60.);
    assert_eq!(f.combat.skills.height, 0.);
    assert_eq!(scene.objects[f.hero].alt, 0.);
    assert!(f.combat.pose().is_none());
}
#[test]
fn skill_timing_is_independent_of_display_rate() {
    for hz in [30usize, 60, 144] {
        let (mut scene, mut f) = start();
        for i in 0..5 * hz {
            f.update(
                &mut scene,
                art(),
                &Keys {
                    secondary: i == 0,
                    ..Default::default()
                },
                0.,
                1. / hz as f32,
            );
        }
        assert_eq!((f.combat.skills.fists, f.combat.skills.landed), (1, 0));
        assert!(f.combat.pose().is_none());
    }
}
#[test]
fn dash_uses_world_collision_and_obeys_its_own_timer() {
    let (mut scene, mut f) = start();
    let dash = Keys {
        mv: [1., 0.],
        hero: app::HeroKeys {
            dash: true,
            ..Default::default()
        },
        ..Default::default()
    };
    f.position = [HOME[0] + 66., meadow::TARGETS[1][1]];
    f.update(&mut scene, art(), &dash, 0., STEP);
    press(&mut f, &mut scene, [0.; 2], false, 28, 60.);
    assert!((f.position[0] - (meadow::TARGETS[1][0] - 25.)).abs() < 0.1);
    f.update(&mut scene, art(), &dash, 0., STEP);
    assert_eq!(f.combat.skills.casts[5], 1);
}

#[test]
fn powered_attacks_use_separate_cooldowns_and_allow_strafing() {
    let (mut scene, mut f) = start();
    f.combat.target = Some(1);
    let volley = Keys {
        skills: [false, false, true],
        ..Default::default()
    };
    f.update(&mut scene, art(), &volley, 0., STEP);
    press(&mut f, &mut scene, [0., 1.], false, 24, 60.);
    assert!(f.position[1] > HOME[1] + 13.);
    press(&mut f, &mut scene, [0.; 2], false, 54, 60.);
    f.update(&mut scene, art(), &volley, 0., STEP);
    assert!(f.combat.pose().is_none());
    let giant = Keys {
        hero: app::HeroKeys {
            giant: true,
            ..Default::default()
        },
        ..Default::default()
    };
    f.update(&mut scene, art(), &giant, 0., STEP);
    assert!(f.combat.pose().is_some());
    assert_eq!(f.combat.skills.casts, [0, 0, 0, 1, 1, 0, 0]);
}
#[test]
fn skills_replay_on_the_courtyard() {
    let (mut scene, mut field) = start();
    field.demo = "skills".into();
    while !field.done() {
        scene.update(1. / 60.);
        field.auto(&mut scene, art(), 0., 1. / 60.);
    }
    assert!(field.report(false));
}

#[test]
fn arena_is_clear_and_both_fighters_run_by_default() {
    for (sand, run, walk) in [(false, RUN, WALK), (true, 252., 66.15)] {
        let (mut scene, mut f) = start();
        if sand {
            f.select(&mut scene, art(), Hero::Kumbaba, false);
        }
        assert!(f.screens.is_empty());
        assert_eq!(f.hero, 0);
        assert_eq!(f.world.colliders.len(), meadow::TARGETS.len() + 4);
        // Cross the spot where the old gatepost used to stand.
        f.position[0] += 29.;
        let mut keys = Keys {
            mv: [0., -1.],
            ..Default::default()
        };
        for _ in 0..120 {
            f.update(&mut scene, art(), &keys, 0., STEP);
        }
        assert_eq!(f.gait, Gait::Run);
        assert!((f.pace - run).abs() < 0.01);
        assert!(f.position[1] < HOME[1] + meadow::GATE);
        keys.sprint = true;
        for _ in 0..30 {
            f.update(&mut scene, art(), &keys, 0., STEP);
        }
        assert_eq!(f.gait, Gait::Walk);
        assert!((f.pace - walk).abs() < 0.01);
        keys.sprint = false;
        for _ in 0..600 {
            f.update(&mut scene, art(), &keys, 0., STEP);
        }
        assert!((f.position[1] - (HOME[1] - meadow::LIMIT + RADIUS)).abs() < 0.1);
    }
}

#[test]
fn kumbaba_keeps_his_speed_on_diagonals_jumps_and_guard() {
    for (jump, guard, speed) in [
        (false, false, 252.),
        (true, false, 252.),
        (false, true, 189.),
    ] {
        let (mut scene, mut f) = start();
        f.select(&mut scene, art(), Hero::Kumbaba, true);
        let mut keys = Keys {
            mv: [-1., -1.],
            ..Default::default()
        };
        keys.hero.jump = jump;
        keys.hero.guard_held = guard;
        keys.skills[2] = guard;
        for _ in 0..24 {
            f.update(&mut scene, art(), &keys, 0.4, STEP);
            keys.hero.jump = false;
            keys.skills[2] = false;
        }
        let [x, y] = f.position;
        for _ in 0..12 {
            f.update(&mut scene, art(), &keys, 0.4, STEP);
        }
        let distance = (f.position[0] - x).hypot(f.position[1] - y);
        assert!((distance - speed * 12. * STEP).abs() < 0.01);
    }
}

#[test]
fn scorch_can_steer_the_entire_combo_at_sixty_five_percent() {
    for (mv, angle, walk) in [
        ([0., -1.], 0., false),
        ([-1., 0.], 0., false),
        ([-1., -1.], 0.35, false),
        ([1., 0.], -0.5, true),
    ] {
        let (mut scene, mut f) = start();
        f.combat.target = Some(1);
        let mut keys = Keys {
            mv,
            sprint: walk,
            ..Default::default()
        };
        keys.hero.attack_held = true;
        let dir = screen_to_world(mv, angle);
        let per_tick = (if walk { WALK } else { RUN }) * 0.65 * STEP;
        let delta = dir.map(|x| x * per_tick / dir[0].hypot(dir[1]));
        let mut plants = [false; 3];
        let mut kicks = [false; 3];
        for i in 1..=200 {
            f.update(&mut scene, art(), &keys, angle, STEP);
            for axis in 0..2 {
                let expected = HOME[axis] + delta[axis] * i as f32;
                assert!(
                    (f.position[axis] - expected).abs() < 0.02,
                    "step {i}, {mv:?}, {:?}",
                    f.position
                );
            }
            let (ds, _, grounded) = f.combat.ground_step().unwrap();
            assert!((ds - per_tick).abs() < 0.001);
            let legs = &scene.objects[f.hero + POOL];
            assert_eq!(legs.opacity > 0., grounded);
            if grounded {
                plants[f.combat.combo_step()] = true;
                // Both the ground light and the feet follow the projected
                // position after camera zoom, even while the torso leans.
                assert_eq!(legs.pos, scene.lights.last().unwrap().pos);
                assert_eq!(f.gait, Gait::Walk);
            } else {
                kicks[f.combat.combo_step()] = true;
            }
        }
        assert_eq!(f.combat.counts, [1; 3]);
        assert_eq!(plants, [true; 3]);
        assert_eq!(kicks, [false, true, true]);
    }
}

#[test]
fn scorch_plants_both_feet_at_a_wall_while_firing() {
    let (mut scene, mut f) = start();
    let wall = HOME[1] - meadow::LIMIT + RADIUS;
    f.position = [HOME[0], wall + 8.];
    let mut keys = Keys {
        mv: [0., -1.],
        ..Default::default()
    };
    keys.hero.attack_held = true;
    for _ in 0..40 {
        f.update(&mut scene, art(), &keys, 0., STEP);
    }
    assert!((f.position[1] - wall).abs() < 0.1);
    assert_eq!(f.combat.counts, [1, 0, 0]);
    assert!(f.pace < 1.);
    assert_eq!(f.gait, Gait::Idle);
    let phase = scene.objects[f.hero + POOL].phase;
    assert!(phase == 0. || phase == 0.5);
    f.update(&mut scene, art(), &keys, 0., STEP);
    assert_eq!(scene.objects[f.hero + POOL].phase, phase);
}

#[test]
fn faster_dash_and_sandwhirl_keep_their_ranges() {
    for (sand, seconds, range) in [
        (false, 0.368, tempo::court(805.)),
        (true, 0.17 * 0.91 * 1.3 + 3250. / 4020., tempo::court(3250.)),
    ] {
        let (mut s, mut f) = start();
        if sand {
            f.select(&mut s, art(), Hero::Kumbaba, false);
        }
        f.combat.aim = Some([0., 1.]);
        let mut k = Keys::default();
        k.hero.dash = !sand;
        k.hero.giant = sand;
        let ticks = (seconds / (STEP * MOBILITY)).ceil() as usize;
        for i in 0..ticks {
            f.update(&mut s, art(), &k, 0., STEP);
            if i + 2 == ticks {
                assert!(f.position[1] < HOME[1] + range);
            }
            k = Keys::default();
        }
        assert!((f.position[1] - HOME[1] - range).abs() < 0.03);
        assert!(ticks as f32 * STEP < seconds * 0.8);
        for _ in 0..30 {
            f.update(&mut s, art(), &k, 0., STEP);
        }
        assert!((f.position[1] - HOME[1] - range).abs() < 0.03);
    }
}

#[test]
fn rush_and_flight_use_accelerated_travel() {
    for sand in [true, false] {
        let (mut s, mut f) = start();
        if sand {
            f.select(&mut s, art(), Hero::Kumbaba, false);
        }
        let mut k = Keys {
            mv: [0., 1.],
            ..Default::default()
        };
        for i in 0..90 {
            k.hero.dash = sand && i == 0;
            k.hero.jump = !sand && (i == 0 || i == 22);
            k.hero.space_held = !sand && i >= 22;
            let prev = f.position[1];
            f.update(&mut s, art(), &k, 0., STEP);
            let expected = if sand {
                tempo::court(6000.) / 2.8 * MOBILITY
            } else if i < 22 {
                RUN
            } else {
                tempo::court(1450.) * MOBILITY
            };
            if i == 10 || i == 65 {
                assert!(((f.position[1] - prev) / STEP - expected).abs() < 0.1)
            }
        }
    }
}

#[test]
fn e_cast_and_first_hit_at_practice_target() {
    for sand in [false, true] {
        for hz in [120, 30, 60, 144] {
            let (mut scene, mut f) = start();
            if sand {
                f.select(&mut scene, art(), Hero::Kumbaba, false);
            }
            f.combat.target = Some(1);
            let effect = art().def(if sand { "kum-decoy" } else { "magma" }).unwrap();
            let mut release = None;
            let mut hit = None;
            for frame in 1..=hz * 3 {
                let mut keys = Keys::default();
                keys.skills[1] = frame == 1;
                f.update(&mut scene, art(), &keys, 0., 1. / hz as f32);
                let now = frame as f32 / hz as f32;
                if release.is_none() && f.combat.fire.pieces.iter().any(|o| o.def == effect) {
                    release = Some(now);
                }
                if f.combat.hits[1] != 0 {
                    hit.get_or_insert(now);
                }
            }
            let (release, hit) = (release.unwrap(), hit.unwrap());
            let (windup, impact) = if sand {
                let flight = (180_f32.hypot(26.) - tempo::court(110.)) / tempo::court(1820.);
                (0.30, 0.30 + flight)
            } else {
                let flight = (180_f32.hypot(26.) - 15. - tempo::court(200.))
                    / tempo::court(850. * 1.25 * 1.25);
                (0.44615, 0.44615 + flight)
            };
            let tolerance = STEP + 1. / hz as f32;
            assert!((release - windup / E_RATE).abs() <= tolerance);
            assert!((hit - impact / E_RATE).abs() <= tolerance);
            println!(
                "{} Hz {hz}, release {release:.3}, hit {hit:.3}",
                if sand { "Mirage" } else { "Lava" }
            );
            assert_eq!(f.combat.hits, [0, 1]);
        }
    }
}

// Susuki 0.2 resumes sharing across non-shareable objects. The cut between
// the two halves of a flinching hero must survive both sharing modes.
#[test]
fn shared_runs_resume_after_a_split_fighter_without_sharing_his_legs() {
    use susuki::{
        render::Extras,
        scene::{Camera, Options},
    };
    let mut scene = meadow::arena().scene;
    let grass = |dx| Object {
        def: art().def("grass").unwrap(),
        pos: [HOME[0] + dx, HOME[1]],
        ..Object::default()
    };
    let legs = Object {
        def: art().def("scorch-idle").unwrap(),
        pos: HOME,
        motion: Motion::Free,
        layer_range: [0, 19],
        ..Object::default()
    };
    let torso = Object {
        layer_range: [18, u16::MAX],
        pitch: 0.23,
        tilt_at: 18.,
        ..legs.clone()
    };
    scene.objects = vec![grass(-45.), legs, torso, grass(45.)];
    scene.regrid();
    let (squash, spacing) = app::tilted(33.);
    let opts = Options {
        spacing,
        top_first: true,
    };
    let mut slices = Vec::new();
    let mut extra = Extras::default();
    for angle in [0., 1.31, -2.16] {
        let camera = Camera {
            center: HOME,
            angle,
            view: [600., 350.],
            squash,
            shake: [0.; 2],
        };
        for moving in [false, true] {
            scene.share_moving = moving;
            scene.share_scenery = false;
            assert_eq!(
                scene.emit_with(art(), &camera, &opts, &mut slices, &mut extra),
                4
            );
            let legs: Vec<_> = slices
                .iter()
                .filter(|s| s.anchor == HOME)
                .map(|s| (s.rect, s.misc))
                .collect();
            // The renderer fills every pixel at low tilt and draws one
            // footprint in addition to the model's non-empty layers.
            let ceiling = (19. * spacing.max(1.)).ceil() as i16;
            assert_eq!(legs.iter().filter(|(_, m)| m[2] == 0).count(), 1);
            assert!(legs.iter().all(|(_, m)| (0..=ceiling).contains(&m[2])));
            let torso = extra.slices();
            let all = slices.len() + torso;
            assert!(legs.len() > 1 && torso > 0);
            scene.share_scenery = true;
            scene.emit_with(art(), &camera, &opts, &mut slices, &mut extra);
            assert_eq!((extra.shared_runs(), extra.shared_ended()), (2, None));
            assert!(slices.iter().map(|s| (s.rect, s.misc)).eq(legs));
            assert!(slices.iter().all(|s| s.anchor == HOME));
            assert_eq!(extra.slices() - extra.shared().0, torso);
            assert_eq!(slices.len() + extra.slices(), all);
        }
    }
}
