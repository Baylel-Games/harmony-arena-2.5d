use std::f32::consts::TAU;
use susuki::{
    assets::{Assets, Solid},
    collide::{Collider, World},
    scene::{vnoise, Light, Object, Rng, Scene, Wind},
};

pub type V = [f32; 2];
pub const HOME: V = [1000.0, 1000.0];
pub const LIMIT: f32 = 786.0;
pub const GATE: f32 = -137.0;
pub const TARGETS: [V; 2] = [
    [HOME[0] - 180., HOME[1] - 26.],
    [HOME[0] + 180., HOME[1] - 26.],
];

pub fn river(x: f32) -> f32 {
    238.0 + 26.0 * (x * 0.012).sin()
}

fn offset(x: f32, y: f32) -> V {
    [HOME[0] + x, HOME[1] + y]
}

pub struct Meadow {
    pub scene: Scene,
    pub world: World,
    pub screens: Vec<(usize, f32, f32)>,
}

pub fn build(assets: &Assets) -> Result<Meadow, String> {
    let mut list = Vec::new();
    let mut screens = Vec::new();
    let mut lights = Vec::new();
    let mut rng = Rng(0xbe11_57ac_0433);
    let mut reserved: Vec<V> = Vec::new();
    let mut add = |name: &str, x: f32, y: f32, paint: usize, turn: f32| -> Result<(), String> {
        let def = assets
            .def(name)
            .ok_or_else(|| format!("Missing scenery: {name}"))?;
        let model = &assets.defs[def];
        let pos = offset(x, y);
        if model.top > 32 {
            screens.push((list.len(), model.w as f32 * 0.5, model.top as f32 * 1.51));
        }
        if name.starts_with("lantern") {
            lights.push(Light {
                pos,
                radius: 79.0,
                colour: [1.32, 0.94, 0.60],
                strength: 1.75,
            });
        }
        list.push(Object {
            def,
            paint,
            turn,
            pos,
            phase: (x * 0.03 + y * 0.07).abs(),
            ..Object::default()
        });
        Ok(())
    };

    // A red gate to the shrine, with open lanes on all four sides of the court.
    add("torii@2", 0., GATE, 0, 0.)?;
    add("shrine@2", 0., -556., 0, 0.)?;
    for s in [-1., 1.] {
        for j in 0..4 {
            add("fence@1.5", s * (65. + 48. * j as f32), -510., 1, 0.)?;
        }
        for (x, y) in [
            (56., -120.),
            (115., -65.),
            (77., 100.),
            (48., -467.),
            (50., -332.),
            (48., 175.),
            (48., 302.),
            (216., 47.),
            (315., -43.),
            (466., 48.),
        ] {
            add("lantern@1.5", s * x, y, 0, 0.)?;
        }
        for (x, y) in [
            (85., -129.),
            (282., -49.),
            (456., -49.),
            (75., -475.),
            (77., 317.),
        ] {
            add("banner@1.5", s * x, y, 2, -s * 0.22)?;
        }
        for (i, (x, y)) in [
            (140., -108.),
            (231., -94.),
            (247., 107.),
            (155., 183.),
            (130., -236.),
            (81., -365.),
            (201., -341.),
            (119., 337.),
            (185., 360.),
            (254., -116.),
            (184., -248.),
        ]
        .into_iter()
        .enumerate()
        {
            let paint = if (i % 2 == 0) == (s > 0.) { 0 } else { 1 };
            let tree = if i == 1 || i == 10 {
                "pine@2.2"
            } else {
                "maple@2.2"
            };
            let yy = y + if s > 0. { 0. } else { 20. };
            add(tree, s * x, yy, paint, rng.f() * TAU)?;
            reserved.push([s * x, yy]);
            if i % 2 == 0 {
                add("rock@2", s * (x - 13.), yy + 13., 1, rng.f() * TAU)?;
            }
        }
        for (x, y) in [
            (153., 83.),
            (207., -145.),
            (248., -39.),
            (68., 220.),
            (147., 237.),
            (356., 52.),
            (114., -307.),
            (457., -104.),
        ] {
            let y = if y == 220. || y == 237. {
                river(x * s) + if s > 0. { 27. } else { -27. }
            } else {
                y
            };
            add("rock@2.5", s * x, y, 1, rng.f() * TAU)?;
            add("rock@1.4", s * (x + 18.), y + 10., 0, rng.f() * TAU)?;
        }
    }

    // Meandering clearings with denser cover toward the boundary.
    for _ in 0..950 {
        let x = (rng.f() - 0.5) * 1560.0;
        let y = (rng.f() - 0.5) * 1560.0;
        if x.abs() < 52.
            || y.abs() < 48.
            || (x.abs() < 310. && y.abs() < 400.)
            || (y - river(x)).abs() < 34.
            || reserved.iter().any(|a| (x - a[0]).hypot(y - a[1]) < 58.)
        {
            continue;
        }
        let name = match rng.below(7) {
            0 | 1 => "maple@2.2",
            2 | 3 => "pine@2.2",
            4 => "pine@1.8",
            5 => "rock@2.5",
            _ => "rock@2",
        };
        add(name, x, y, rng.below(2), rng.f() * TAU)?;
        reserved.push([x, y]);
    }
    for s in [-1., 1.] {
        for row in 0..5 {
            for j in -28..=28 {
                let t = j as f32 * 36. + rng.f() * 13.;
                let d = s * (LIMIT + 26. + row as f32 * 42. + rng.f() * 13.);
                for (x, y) in [(t, d), (d, t)] {
                    let name = if rng.f() < 0.38 {
                        "maple@2.2"
                    } else {
                        "pine@2.2"
                    };
                    add(name, x, y, rng.below(2), rng.f() * TAU)?;
                }
            }
        }
    }
    // Grass and wildflowers follow the same road, water and stone masks as the shader.
    for j in -115..=115 {
        for i in -115..=115 {
            let x = (i as f32 + rng.f()) * 7.5;
            let y = (j as f32 + rng.f()) * 7.5;
            let bank = (y - river(x)).abs();
            let road = x.abs().min(y.abs());
            if bank < 23. || x.hypot(y) < 109. || road < 31. {
                continue;
            }
            let patches = vnoise([x + 1000., y + 1000.], 67.);
            if rng.f() > 0.04 + patches * 0.69 {
                continue;
            }
            let pick = rng.f();
            let (id, paint) = if pick < 0.062 {
                ("blossom", rng.below(3))
            } else if pick < 0.104 || bank < 30. {
                ("pampas", if patches > 0.58 { 1 } else { 0 })
            } else {
                (
                    if pick < 0.28 { "grass@1.3" } else { "grass" },
                    if patches > 0.86 {
                        1
                    } else if patches < 0.60 {
                        2
                    } else {
                        0
                    },
                )
            };
            add(id, x, y, paint, rng.f() * TAU)?;
        }
    }
    let mut scene = Scene::new(list, [2000., 2000.], None, Default::default());
    scene.day = Some(0.795);
    scene.wind = Wind {
        dir: [0.92, 0.28],
        strength: 0.53,
        gust_len: 230.,
        gust_speed: 88.,
    };
    scene.shadow_edge = 1.;
    lights.push(Light {
        pos: HOME,
        radius: 123.,
        colour: [1.16, 0.96, 0.78],
        strength: 2.4,
    });
    scene.lights = lights;
    let mut solids = World::from_scene(assets, &scene, 1.3).colliders;
    for s in [-1., 1.] {
        solids.push(Collider::new(
            Solid::Round(5.),
            offset(s * 29., GATE),
            0.,
            1.,
            [0., 89.],
            usize::MAX,
        ));
    }
    Ok(Meadow {
        scene,
        world: court_bounds(solids, TARGETS),
        screens,
    })
}

// A bare court has no props to render, occlude the hero or block a dash.
// Keep just the two target colliders and the outer edge.
pub fn arena() -> Meadow {
    let mut scene = Scene::new(Vec::new(), [2000., 2000.], None, Default::default());
    scene.day = Some(0.795);
    scene.shadow_edge = 1.;
    scene.lights = vec![Light {
        pos: HOME,
        radius: 118.,
        colour: [1.08, 0.98, 0.84],
        strength: 1.75,
    }];
    Meadow {
        scene,
        world: court_bounds(Vec::new(), TARGETS),
        screens: Vec::new(),
    }
}

pub(super) const TARGET_RADIUS: f32 = 15.;

pub(super) fn court_bounds(
    solids: Vec<Collider>,
    targets: impl IntoIterator<Item = V>,
) -> World {
    court_bounds_at(solids, targets, LIMIT)
}

pub(super) fn court_bounds_at(
    mut solids: Vec<Collider>,
    targets: impl IntoIterator<Item = V>,
    edge: f32,
) -> World {
    for pos in targets {
        solids.push(Collider::new(
            Solid::Round(TARGET_RADIUS),
            pos,
            0.,
            1.,
            [0., 65.],
            usize::MAX,
        ));
    }
    for s in [-1., 1.] {
        for axis in 0..2 {
            let mut half = [1200., 1200.];
            let mut pos = HOME;
            half[axis] = 80.;
            pos[axis] += s * (edge + 80.);
            solids.push(Collider::new(
                Solid::Box(half),
                pos,
                0.,
                1.,
                [0., 180.],
                usize::MAX,
            ));
        }
    }
    World::new(solids)
}
