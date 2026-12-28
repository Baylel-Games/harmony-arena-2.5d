//! Check the rendered unit and its sockets on the same timeline as combat.
//! These are regression tolerances for the human-sized Harmony cast.
use super::*;

#[test]
fn human_rigs_share_the_roster_ruler() {
    let (_, f) = practice(Saya);
    let a = &f.roster.a;
    for id in ["saya-idle", "hunt-idle", "star-idle", "elder-idle"] {
        let obj = a.fx.pose(id, 0., a.feet(), 0., 1.);
        let def = &art().defs[obj.def];
        let frames = &def.paints[0].frames;
        for (i, frame) in frames.iter().enumerate() {
            let top = frame.slices.iter().rposition(|slice| slice.w > 0).unwrap();
            let height = top as f32 * susuki::scene::SLICE_THICK;
            assert!((82.0..=96.5).contains(&height), "{id} height {height}");
            let phase = i as f32 / frames.len() as f32;
            let head = a.fx.socket(id, phase, [0.; 3], 0., 1., 4);
            assert!((70.0..=82.0).contains(&head[2]), "{id} {i} {head:?}");
        }
    }
}

#[test]
fn new_cycles_close_on_the_exact_same_pose_and_sockets() {
    let (_, f) = practice(Saya);
    let a = &f.roster.a;
    for id in ["saya-run", "saya-idle", "saya-walk"] {
        let socket = |phase, slot| a.fx.socket(id, phase, [0.; 3], 0., 1., slot);
        for slot in 0..7 {
            assert_eq!(socket(0., slot), socket(1., slot), "{id} slot {slot}");
        }
        let obj = |phase| a.fx.pose(id, phase, [0.; 3], 0., 1.);
        assert_eq!(obj(0.).phase, obj(1.).phase, "{id}");
        let frames = art().defs[obj(0.).def].paints[0].frames.len();
        let n = frames as f32;
        if id.ends_with("-run") {
            // While the front sole is planted, its backward motion cancels
            // the controller's forward travel. Check over multiple samples.
            let phase = (n * 0.2).round() / n;
            let slide = socket(phase, 3)[1] - socket(0., 3)[1] + phase * 164.;
            assert!(slide.abs() < 2.3, "{id}: sliding by {slide}");
        } else if id.ends_with("-walk") {
            // Ctrl walking has a 56-unit cycle. Each foot supports one half.
            for (slot, start) in [(3, 0.), (2, 0.5)] {
                let origin = socket(start, slot);
                for i in 0..frames / 2 {
                    let phase = i as f32 / n;
                    let foot = socket(start + phase, slot);
                    let slide = foot[1] - origin[1] + phase * 56.;
                    assert!(slide.abs() < 0.5, "{id} slot {slot} slide {slide}");
                    assert!((0.0..=3.2).contains(&foot[2]), "{id} {foot:?}");
                }
            }
        }
    }
}

#[test]
fn striking_foot_is_extended_at_the_gameplay_notify() {
    let (_, f) = practice(Saya);
    let fx = &f.roster.a.fx;
    let foot = |id: &str, u, slot| fx.socket(id, u, [0.; 3], 0., 1., slot);
    for (kick, u, slot, z0, z1) in [
        ("saya-jab", 0.12 / 0.32, 3, 33., 44.),
        ("saya-stepjab", 0.12 / 0.32, 3, 38., 50.),
        ("saya-cross", 0.17 / 0.41, 2, 52., 68.),
        ("saya-stepcross", 0.17 / 0.41, 2, 59., 74.),
        ("saya-sweep", 0.25 / 0.42, 2, 0., 10.),
        ("saya-wheel", 0.57, 2, 44., 69.),
    ] {
        let p = foot(kick, u, slot);
        assert!(
            p[1] > 40. && p[0].abs() < 9. && (z0..z1).contains(&p[2]),
            "{kick}: {p:?}"
        );
    }
    for i in 0..=16 {
        let foot = foot("saya-jab", i as f32 / 16., 2);
        assert!(
            foot[2] < 3. && (foot[1] + 7.75).abs() < 0.7,
            "rear foot {foot:?}"
        );
    }
}

#[test]
fn movement_uses_a_brief_transition_then_a_full_gait() {
    let (mut scene, mut f) = practice(Saya);
    let mut keys = Keys {
        mv: [0.0, 1.],
        ..Default::default()
    };
    repeat(&mut scene, &mut f, keys, 5);
    assert!(f.roster.a.current().id.ends_with("-stride"));
    repeat(&mut scene, &mut f, keys, 18);
    assert!(f.roster.a.current().id.ends_with("-run"));
    idle(&mut scene, &mut f, 5);
    assert!(f.roster.a.current().id.ends_with("-stride"));
    idle(&mut scene, &mut f, 16);
    assert!(f.roster.a.current().id.ends_with("-idle"));
    keys.sprint = true;
    f.update(&mut scene, art(), &keys, 0., STEP);
    assert!(f.roster.a.current().id.ends_with("-walk"));
}

#[test]
fn chained_air_actions_preserve_all_attachment_points() {
    let (_, f) = practice(Saya);
    let fx = &f.roster.a.fx;
    for (a, u, b, v) in [
        ("saya-flip", 1., "saya-jump", 0.27 / 0.85),
        ("saya-glide", 1., "saya-drift", 0.),
        ("saya-dive", 1., "saya-miss", 0.),
        ("saya-guard", 1., "saya-recover", 0.),
        ("saya-guard", 1., "saya-counter", 0.),
        ("saya-jump", 1., "saya-land", 0.),
        ("saya-drift", 1., "saya-land", 0.),
    ] {
        for socket in 0..7 {
            let x = fx.socket(a, u, [0.; 3], 0., 1., socket);
            let y = fx.socket(b, v, [0.; 3], 0., 1., socket);
            let error = dist(xy(x), xy(y)).hypot(x[2] - y[2]);
            assert!(error < 2.1, "{a} to {b} socket {socket}: {error}");
        }
    }
}

#[test]
fn active_roster_matches_the_picker_and_packed_rigs() {
    let order = [
        Kumbaba, Scorch, Abaraku, Colossus, Bekonto, StarBoy, Elder, Saya, Varek, Ghoul,
        Boran, WindDancer,
    ];
    assert_eq!(HEROES, order);
    for (i, h) in order.into_iter().enumerate() {
        assert_eq!(h as usize, i);
        assert_eq!(
            h.shortcut(),
            ["F1", "F2", "F3", "F4", "F5", "F6", "7", "8", "9", "N", "B", "L"][i]
        );
    }
    for old in ["nayra", "sirma"] {
        assert_eq!(Hero::from_scene(old), Scorch);
        assert!(art().defs.iter().all(|d| !d.id.contains(old)));
    }
}
