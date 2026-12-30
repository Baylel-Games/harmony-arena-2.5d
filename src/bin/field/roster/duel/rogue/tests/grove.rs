//! The archived environments are a second paint pass on the same campaign.
use super::super::road::*;
use super::*;

fn launch(name: &str) -> (Run, Scene) {
    let (mut scene, f) = start();
    let args = app::parse_with(
        DIRS,
        ["--scene", name].into_iter().map(str::to_string),
        HELP,
    )
    .unwrap();
    let run = Run::new(&args, art(), &mut scene, f).unwrap();
    (run, scene)
}

#[test]
fn shortcuts_keep_their_art_direction_through_room_and_hero_changes() {
    for (name, look, first) in [
        ("echo-first-whistle", Environment::Grove, WHISTLE),
        ("echo-archive", Environment::Archive, WHISTLE),
        ("echo-archive-violet-shadow", Environment::Archive, MARSH),
        ("echo-violet-shadow", Environment::Grove, MARSH),
    ] {
        let (mut g, mut s) = launch(name);
        assert_eq!(
            (g.environment, g.state, g.stage),
            (look, Screen::Landing, first)
        );
        assert!(g.monsters.is_empty() && !g.scripted && !g.pending_bell);
        assert!(
            road::shader(look).starts_with(if look == Environment::Grove {
                "const weeping_grove = true;"
            } else {
                "const weeping_grove = false;"
            })
        );
        g.act(Action::Visit(CLOISTER), &mut s, art());
        g.act(Action::Menu, &mut s, art());
        g.roster_idx = 1;
        g.act(Action::Begin, &mut s, art());
        assert_eq!(
            (g.state, g.stage, g.environment, g.hero()),
            (Screen::Fight, CLOISTER, look, Scorch)
        );
        g.offer();
        g.act(Action::Take(1), &mut s, art());
        assert_eq!((g.stage, g.environment), (BASTION, look));
        g.act(Action::Begin, &mut s, art());
        assert_eq!((g.stage, g.environment), (CLOISTER, look));
    }
    assert_eq!(
        Environment::scene("echo-archive-map8-Varek"),
        (Environment::Archive, "echo-map8-Varek".to_owned())
    );
    assert_eq!(Environment::scene("echo-archiveish").0, Environment::Grove);
}

fn visible(s: &Scene, id: &str) -> bool {
    let id = art().def(id).unwrap();
    s.objects
        .iter()
        .any(|o| o.scale > 0. && o.opacity > 0. && o.def == id)
}

#[test]
fn all_ten_rooms_retain_the_original_art_and_share_the_same_combat() {
    let (mut grove, mut g) = launch("echo-first-whistle");
    let (mut archive, mut a) = launch("echo-archive");
    let mut places = std::collections::HashSet::new();
    for (stage, (new, original)) in [
        ("echo-grove-ginkgo", "echo-mill"),
        ("echo-grove-rail", "tg-crook"),
        ("echo-grove-door", "echo-vault-gate"),
        ("echo-grove-ram", "echo-iron-gate"),
        ("echo-maple", "echo-maple"),
        ("echo-grove-float", "echo-reed-gate"),
        ("echo-grove-door", "echo-silk-gate"),
        ("echo-grove-altar", "echo-cloister-gate"),
        ("echo-grove-bell", "echo-press-gate"),
        ("echo-grove-bell", "echo-carillon"),
    ]
    .into_iter()
    .enumerate()
    {
        let map = road::get(stage).unwrap();
        assert_eq!(archive.environment.place(map), map.place);
        assert!(places.insert(grove.environment.place(map)));
        assert_eq!(grove.environment.place(map) == map.place, stage == DANCER);
        for (r, scene) in [(&mut grove, &mut g), (&mut archive, &mut a)] {
            r.seed = 2724;
            r.act(Action::Visit(stage), scene, art());
            r.begin(scene, art());
            assert_eq!(r.f.position, map.entry);
            let seed = r.rng.0;
            r.paint(scene, art());
            assert_eq!(seed, r.rng.0);
            let count = scene.objects.len();
            assert!(scene.lights.len() <= 8);
            r.paint(scene, art());
            assert_eq!(scene.objects.len(), count);
        }
        assert!(visible(&g, new), "Missing {new} in room {}", stage + 1);
        assert!(
            visible(&a, original),
            "Missing {original} in room {}",
            stage + 1
        );
        assert_eq!(visible(&g, "echo-grove-gate"), has_gate(stage));
        assert!(!visible(&a, "echo-grove-gate"));
        if stage != DANCER {
            assert!(!visible(&a, new));
            assert!(!visible(&g, original));
        }
        for _ in 0..180 {
            grove.tick(&mut g, art(), &Keys::default());
            archive.tick(&mut a, art(), &Keys::default());
        }
        let trace = |r: &Run| {
            r.monsters
                .iter()
                .map(|m| (m.kind, m.hp, m.body(), m.elite))
                .collect::<Vec<_>>()
        };
        assert_eq!(trace(&grove), trace(&archive));
        assert_eq!(grove.f.position, archive.f.position);
        assert_eq!(grove.rng.0, archive.rng.0);
    }
}

#[test]
fn a_single_toll_approaches_the_player_without_leaking_into_the_archive() {
    let (mut g, mut s) = game();
    let mut level = 0.;
    let bell = demo::temple_bell();
    assert!(bell.len() > 4 * 44100);
    assert!(bell.iter().all(|v| v.is_finite() && v.abs() <= 1.));
    assert!(bell.iter().any(|v| v.abs() > 0.1));
    for stage in WHISTLE..=KNELL {
        g.act(Action::Visit(stage), &mut s, art());
        assert!(g.take_bell().is_none());
        g.begin(&mut s, art());
        assert!(g.take_bell().is_none());
        g.round_time = 0.28;
        g.pause = true;
        assert!(g.take_bell().is_none());
        g.pause = false;
        g.tab = true;
        assert!(g.take_bell().is_none());
        g.tab = false;
        let (gain, pitch) = g.take_bell().unwrap();
        assert!(gain > level && gain <= 0.35 && (0.8..1.).contains(&pitch));
        level = gain;
        g.round_time = 10.;
        assert!(g.take_bell().is_none());
    }
    g.environment = Environment::Archive;
    g.begin(&mut s, art());
    g.round_time = 1.;
    assert!(g.take_bell().is_none());
}

#[test]
fn the_floating_lanterns_never_drift_onto_the_bridges() {
    let (mut g, mut s) = launch("echo-violet-shadow");
    let map = road::get(MARSH).unwrap();
    let lantern = art().def("echo-grove-float").unwrap();
    for frame in 0..64 {
        g.clock = frame as f32 * 0.21;
        g.paint(&mut s, art());
        let lights = s
            .objects
            .iter()
            .filter(|o| o.def == lantern && o.scale > 0.);
        assert_eq!(lights.clone().count(), LANTERNS.len());
        for o in lights {
            // Run::paint scales around the rounded camera centre at the
            // very end. Compare the original footprint with the water.
            let p = mix(app::whole(g.center), o.pos, g.zoom.recip());
            assert!(map.within_rim(p));
            assert!(!map.land(p));
            for i in 0..8 {
                let edge = offset(p, polar(i as f32 * TAU / 8.), 16. * o.scale / g.zoom);
                assert!(!map.land(edge), "Lantern on path at {:?}", plan(edge));
            }
        }
    }
}

#[test]
fn the_bronze_bells_pivot_at_the_chain_and_the_footings_are_visible() {
    let (mut g, mut s) = launch("echo-third-bell");
    let bell = art().def("echo-grove-bell").unwrap();
    let cliff = art().def("echo-grove-cliff").unwrap();
    let ribbon = art().def("echo-grove-vow").unwrap();
    let mut angles = Vec::new();
    for frame in 0..22 {
        g.clock = frame as f32 * 0.097;
        g.paint(&mut s, art());
        let bells = s.objects.iter().filter(|o| o.def == bell && o.scale > 0.);
        assert_eq!(bells.clone().count(), 5);
        for o in bells {
            assert!((o.tilt_at * susuki::scene::SLICE_THICK - 85.).abs() < 0.1);
            if o.scale > g.zoom {
                angles.push(o.roll);
            }
        }
        let ledges = s.objects.iter().filter(|o| o.def == cliff && o.scale > 0.);
        assert!(ledges.clone().count() >= 6);
        assert!(ledges.into_iter().all(|o| o.alt >= 0.));
        for o in s.objects.iter().filter(|o| o.def == ribbon && o.scale > 0.) {
            assert!((o.tilt_at * susuki::scene::SLICE_THICK - 95.).abs() < 0.1);
        }
    }
    assert_eq!(angles.len(), 22);
    assert!(angles.iter().any(|&a| a < -0.07) && angles.iter().any(|&a| a > 0.07));
}
