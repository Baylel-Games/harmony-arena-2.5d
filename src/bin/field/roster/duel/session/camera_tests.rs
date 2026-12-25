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

#[test]
fn edge_pan_stays_put_until_recenter_and_keeps_ground_aim() {
    let (mut g, mut scene) = practice();
    let mut ui = Ui::default();
    let step = |g: &mut Game, scene: &mut Scene, angle| {
        g.update(scene, art(), &Keys::default(), angle, 1. / 60.);
    };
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
    assert_eq!(g.solo.court_zoom, 0.85);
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
            recenter: true,
            ..Default::default()
        },
    );
    step(&mut g, &mut scene, 0.);
    assert!(dist(g.focus(), add(start, [115., 0.])) < 2.);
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
        for p in [[400., 225.], [340., 245.]] {
            g.free_camera.input = UiInput {
                pan_held: true,
                ..mouse(p)
            };
            g.draw_match(&mut m, &mut scene, art(), angle);
        }
        let squash = g.camera.tilt.to_radians().sin();
        let delta = screen_to_world([60. / 0.85, -20. / (0.85 * squash)], angle);
        assert!(dist(g.camera.center, add(initial, delta)) < 0.1);
        assert_eq!(m.view.signature(), before);
        let panned = g.camera.center;
        m.view.players[m.local].roster.a.hp = 0.;
        g.draw_match(&mut m, &mut scene, art(), angle);
        assert_eq!(g.camera.center, panned);
        m.view.players[m.local].roster.a.hp = 100.;
        g.draw_match(&mut m, &mut scene, art(), angle);
        assert_eq!(g.camera.center, initial);
        assert_eq!(g.camera.zoom, 0.85);
        g.size = [1600., 900.];
        m.view.players[m.local].roster.a.z = 240.;
        g.draw_match(&mut m, &mut scene, art(), angle);
        assert_eq!(g.camera.center, initial);
        assert_eq!(g.camera.zoom, 1.7);
    }
}
