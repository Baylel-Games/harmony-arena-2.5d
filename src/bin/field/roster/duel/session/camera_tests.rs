use super::*;
use crate::tests::{art, start};

fn practice() -> (Game, Scene) {
    let args = app::parse_with(DIRS, std::iter::empty(), HELP).unwrap();
    let (mut scene, mut f) = start();
    f.roster.picking = false;
    let game = Game::new(f, art(), &args, &mut scene).unwrap();
    (game, scene)
}

fn mouse(pointer: V) -> UiInput {
    UiInput {
        pointer: Some(pointer),
        moved: true,
        dt: 1. / 60.,
        ..Default::default()
    }
}

fn project(camera: &View, point: V, height: f32) -> V {
    let mut ui = Ui::default();
    ui.clear(camera.viewport);
    ui.view.center = app::whole(camera.center);
    ui.view.angle = camera.angle;
    ui.view.squash = camera.tilt.to_radians().sin();
    ui.view.rise = camera.tilt.to_radians().cos() * susuki::scene::SLICE_THICK;
    ui.zoom = camera.zoom;
    ui.over(point, height / susuki::scene::SLICE_THICK)
}

#[test]
fn rotated_arena_corners_are_reachable_by_drag_and_follow_even_in_the_air() {
    let (mut g, mut scene) = practice();
    let mut m = sync::Simulation::on_map(art(), [Abaraku, Bekonto, Colossus], 0, false).unwrap();
    m.view
        .stage([HOME, add(HOME, [75., 0.]), add(HOME, [0., 75.])]);
    m.view.phase = Phase::Live(LIMIT);
    g.size = [800., 450.];
    g.camera.tilt = 33.;
    let angle = std::f32::consts::FRAC_PI_4;
    g.prepare(&mut scene, art(), &mut m);
    let corner = add(HOME, [750., -750.]);
    m.view.players[0].position = corner;
    for (toggle_follow, x) in [(true, 799.), (false, 1.)] {
        g.free_camera.input = UiInput {
            toggle_follow,
            pan_held: true,
            ..mouse([x, 225.])
        };
        g.draw_match(&mut m, &mut scene, art(), angle);
    }
    let [x, y] = project(&g.camera, corner, 0.);
    assert!(
        (400. ..750.).contains(&x) && (50. ..400.).contains(&y),
        "{x}, {y}"
    );

    g.free_camera.input.toggle_follow = true;
    for (offset, height) in [
        ([750., -750.], 0.),
        ([-750., 750.], 0.),
        ([-750., -750.], 250.),
        ([750., 750.], 250.),
    ] {
        let p = add(HOME, offset);
        m.view.players[0].position = p;
        m.view.players[0].roster.a.z = height;
        g.draw_match(&mut m, &mut scene, art(), angle);
        let at = project(&g.camera, p, height + 35.);
        assert!(dist(at, [400., 225.]) < 2., "{at:?}");
        let centered = g.camera.center;
        g.draw_match(&mut m, &mut scene, art(), angle);
        assert_eq!(g.camera.center, centered);
    }
}

#[test]
fn twin_gates_shows_the_core_burst_through_results_then_returns_to_play() {
    fn finish<const N: usize>(heroes: [Hero; N], local: usize, lost: usize, draw: bool) {
        let (mut g, mut scene) = practice();
        g.twin = true;
        g.size = [800., 450.];
        let mut m = sync::Simulation::on_map(art(), heroes, local, true).unwrap();
        m.view.players[local].position = HOME;
        g.prepare(&mut scene, art(), &mut m);
        let map = m.view.siege.as_mut().unwrap();
        let victim = lost * siege::PER_SIDE + siege::CORE;
        map.posts[victim].hp = 0.;
        let core = map.posts[victim].p;
        if draw {
            map.posts[(1 - lost) * siege::PER_SIDE + siege::CORE].hp = 0.;
        }
        let winner = map.winner().unwrap();
        for phase in [
            Phase::Finish(FINISH, winner),
            Phase::Finish(1, winner),
            Phase::Won(winner),
        ] {
            m.view.phase = phase;
            let before = m.view.signature();
            g.draw_match(&mut m, &mut scene, art(), 0.7);
            assert_eq!(m.view.signature(), before);
            assert!(dist(project(&g.camera, core, 50.), [400., 225.]) < 2.);
        }
        m.view.reset_round();
        g.draw_match(&mut m, &mut scene, art(), 0.7);
        let hero = m.view.players[local].position;
        assert!(dist(project(&g.camera, hero, 35.), [400., 225.]) < 2.);
    }
    finish([Abaraku, Bekonto], 0, 1, false);
    finish([Kumbaba, Scorch, StarBoy, Colossus], 3, 0, false);
    finish([Kumbaba, Scorch, StarBoy, Colossus], 3, 1, true);
}

#[test]
fn edge_pan_stays_put_until_follow_and_keeps_ground_aim() {
    let (mut g, mut scene) = practice();
    let mut ui = Ui::default();
    let step = |g: &mut Game, scene: &mut Scene, angle| {
        g.update(scene, art(), &Keys::default(), angle, 1. / 60.);
    };
    g.free_camera.input.toggle_follow = true;
    step(&mut g, &mut scene, 0.);
    let start = g.focus();
    for (p, axis, sign) in [
        ([799., 225.], 0, 1.),
        ([1., 225.], 0, -1.),
        ([400., 1.], 1, -1.),
        ([400., 449.], 1, 1.),
    ] {
        let before = g.focus();
        ui.clear([800., 450.]);
        g.ui(&mut ui, &mouse(p));
        step(&mut g, &mut scene, 0.);
        assert!((g.focus()[axis] - before[axis]) * sign > 1.);
    }
    let angle = 1.2;
    let old = g.focus();
    g.solo.position[0] += 115.;
    step(&mut g, &mut scene, angle);
    assert_eq!(g.focus(), old);
    assert_eq!(g.solo.court_zoom, 0.85 / 1.15);
    ui.clear([800., 450.]);
    ui.view.center = app::whole(g.focus());
    ui.view.angle = angle;
    ui.view.squash = g.camera.tilt.to_radians().sin();
    ui.view.rise = g.camera.tilt.to_radians().cos() * susuki::scene::SLICE_THICK;
    ui.zoom = g.solo.court_zoom;
    let target = add(old, [50., 46.]);
    let cursor = ui.over(target, 0.);
    ui.zoom = 1.;
    g.ui(&mut ui, &mouse(cursor));
    assert!(dist(g.solo.combat.skills.ground.unwrap(), target) < 3.);
    g.ui(
        &mut ui,
        &UiInput {
            toggle_follow: true,
            ..Default::default()
        },
    );
    step(&mut g, &mut scene, 0.);
    assert!(dist(g.focus(), add(start, [115., 0.])) < 2.);
}

#[test]
fn follow_starts_on_and_stays_on_until_f_allows_panning() {
    for twin in [false, true] {
        let (mut g, mut scene) = practice();
        g.twin = twin;
        g.size = [800., 450.];
        let mut m = sync::Simulation::on_map(art(), [Scorch, Kumbaba], 1, twin).unwrap();
        m.view.players[1].position = HOME;
        g.prepare(&mut scene, art(), &mut m);
        g.draw_match(&mut m, &mut scene, art(), 0.);
        let start = g.camera.center;
        for (x, drag) in [(799., false), (400., true), (340., true)] {
            m.view.players[1].position[0] += 30.;
            let before = m.view.signature();
            g.free_camera.input = UiInput {
                pan_held: drag,
                ..mouse([x, 225.])
            };
            g.draw_match(&mut m, &mut scene, art(), 0.);
            assert_eq!(m.view.signature(), before);
            assert_eq!(
                g.camera.center,
                add(start, [m.view.players[1].position[0] - HOME[0], 0.])
            );
        }
        let last = g.camera.center;
        g.free_camera.input.toggle_follow = true;
        g.draw_match(&mut m, &mut scene, art(), 0.);
        m.view.players[1].position = HOME;
        g.draw_match(&mut m, &mut scene, art(), 0.);
        assert_eq!(g.camera.center, last);
        g.free_camera.input = mouse([1., 225.]);
        g.draw_match(&mut m, &mut scene, art(), 0.);
        assert!(g.camera.center[0] < last[0]);
    }
}

#[test]
fn arena_knockout_still_routes_camera_motion_until_the_next_round() {
    let (mut g, mut scene) = practice();
    let mut ui = Ui::default();
    g.size = [800., 450.];
    g.twin = false;
    g.enter_offline(&mut scene, art(), Kumbaba, Scorch).unwrap();
    let m = g.battle.as_mut().unwrap();
    m.view.players[m.local].roster.a.hp = 0.;
    m.view.phase = Phase::Finish(FINISH, 1);
    let start = g.camera.center;
    ui.clear(g.size);
    g.ui(&mut ui, &mouse([799., 225.]));
    let mut m = g.battle.take().unwrap();
    g.draw_match(&mut m, &mut scene, art(), 0.);
    assert!(g.camera.center[0] > start[0]);
    m.view.phase = Phase::Won(1);
    g.battle = Some(m);
    ui.clear(g.size);
    g.ui(&mut ui, &mouse([799., 225.]));
    assert!(g.free_camera.input.pointer.is_none());
}

#[test]
fn death_frees_edge_pan_and_drag_until_follow_resumes_at_spawn() {
    let (mut g, mut scene) = practice();
    g.twin = true;
    g.size = [800., 450.];
    let mut m = sync::Simulation::on_map(art(), [Kumbaba, Scorch], 1, true).unwrap();
    m.view.phase = Phase::Live(LIMIT);
    m.view.players[1].position = HOME;
    g.prepare(&mut scene, art(), &mut m);
    let start = g.camera.center;
    m.view.players[1].roster.a.hp = 0.;
    m.view.siege.as_mut().unwrap().respawn[1] = 90;
    let before = m.view.signature();
    g.free_camera.input = mouse([799., 225.]);
    g.draw_match(&mut m, &mut scene, art(), 0.);
    let panned = g.camera.center;
    assert!(panned[0] > start[0]);
    for x in [400., 340.] {
        g.free_camera.input = UiInput {
            pan_held: true,
            ..mouse([x, 225.])
        };
        g.draw_match(&mut m, &mut scene, art(), 0.);
    }
    assert!(g.camera.center[0] > panned[0] + 50.);
    assert_eq!(m.view.signature(), before);

    m.view.siege.as_mut().unwrap().respawn[1] = 0;
    m.view.players[1].roster.a.hp = 100.;
    for dx in [-300., -275.] {
        m.view.players[1].position = add(HOME, [dx, 0.]);
        g.free_camera.input = mouse([799., 225.]);
        g.draw_match(&mut m, &mut scene, art(), 0.);
        assert_eq!(g.camera.center, add(start, [dx, 0.]));
    }
}

#[test]
fn rotated_drag_and_respawn_work_in_arena_and_twin_gates_without_changing_simulation() {
    for siege in [false, true] {
        let (mut g, mut scene) = practice();
        g.twin = siege;
        let mut m = sync::Simulation::on_map(art(), [Kumbaba, Scorch, StarBoy, Colossus], 2, siege)
            .unwrap();
        m.view.players[m.local].position = HOME;
        let angle = 1.2;
        g.camera.angle = angle;
        g.prepare(&mut scene, art(), &mut m);
        let before = m.view.signature();
        let initial = g.camera.center;
        for (i, p) in [[400., 225.], [340., 245.]].into_iter().enumerate() {
            g.free_camera.input = UiInput {
                toggle_follow: i == 0,
                pan_held: true,
                ..mouse(p)
            };
            g.draw_match(&mut m, &mut scene, art(), angle);
        }
        let squash = g.camera.tilt.to_radians().sin();
        let zoom = g.camera.zoom;
        let delta = screen_to_world([60. / zoom, -20. / (zoom * squash)], angle);
        assert!(dist(g.camera.center, add(initial, delta)) < 0.1);
        assert_eq!(m.view.signature(), before);
        let panned = g.camera.center;
        m.view.players[m.local].roster.a.hp = 0.;
        g.draw_match(&mut m, &mut scene, art(), angle);
        assert_eq!(g.camera.center, panned);
        m.view.players[m.local].roster.a.hp = 100.;
        g.draw_match(&mut m, &mut scene, art(), angle);
        assert_eq!(g.camera.center, initial);
        assert_eq!(g.camera.zoom, 0.85 / 1.15);
        g.size = [1600., 900.];
        m.view.players[m.local].roster.a.z = 240.;
        g.draw_match(&mut m, &mut scene, art(), angle);
        assert_eq!(g.camera.center, initial);
        assert_eq!(g.camera.zoom, 1.7 / 1.15);
    }
}
