//! Boran's private light pass. No sprite sheets, new bindings or game-wide
//! uniforms. The standalone court leaves all six player effect slots free.
use super::{blast, motion::ease, Form};
use susuki::render::Globals;

type Point = [f32; 2];
type Slot = [[f32; 4]; 7];

// Each channel carries a bounding box and six knots. Taper the width and
// current independently, so a fork thins before its tip goes dark.
fn channel(slot: &mut Slot, path: [Point; 6], width: f32, current: f32, taper: f32) {
    let mut bounds = [path[0][0], path[0][1], path[0][0], path[0][1]];
    for (i, [x, y]) in path.into_iter().enumerate() {
        bounds[0] = bounds[0].min(x);
        bounds[1] = bounds[1].min(y);
        bounds[2] = bounds[2].max(x);
        bounds[3] = bounds[3].max(y);
        let k = 1. - i as f32 * 0.2 * taper;
        slot[i + 1] = [x, y, width * k, current * k.sqrt()];
    }
    slot[0] = bounds;
}

fn fade(t: f32, end: f32) -> f32 {
    (1. - t / end).clamp(0., 1.)
}

pub(super) fn draw(g: &mut Globals, center: Point, zoom: f32, time: f32, form: Form, idle: bool) {
    let power = form.power();
    let casting = if let Form::Awaken(t) = form {
        Some(t)
    } else {
        None
    };
    let fx = &mut g.player_fx;
    fx[0][0] = [0.; 4];
    if zoom <= 0. || (casting.is_none() && power <= 0.) {
        return;
    }
    let dx = center[0] - g.cam[0].round();
    let dy = center[1] - g.cam[1].round();
    let x = g.view[0] * 0.5 + g.shake[0] + dx * g.cam[2] - dy * g.cam[3];
    let y = g.view[1] * 0.5 + g.shake[1] + (dy * g.cam[2] + dx * g.cam[3]) * g.view[2];
    let up = (1. - g.view[2].powi(2)).max(0.).sqrt();
    let shoulder = (61. + 18. * power) * up;
    fx[0][0] = [x, y, 1. / zoom, shoulder];
    let strike = form.burst().unwrap_or(2.);
    let age = casting.map_or(2., |t| t - blast::IMPACT);
    let load = casting.map_or(0., |t| ease(t, 0., 0.46) * (1. - ease(t, 0.54, 0.78)));
    let impact = if age >= -0.00001 {
        fade(age.max(0.), 0.32).powi(2)
    } else {
        0.
    };
    let flash = (0.82 * fade(strike, 0.21).powi(2) + impact).min(1.2);
    let mut count = 0;
    if strike < 0.44 {
        let alpha = fade(strike, 0.44).sqrt();
        let core = alpha * (0.68 + 0.69 * flash);
        let h = shoulder;
        let top = (y / zoom + 10.).max(h + 100.);
        let joint = [-9., h + 47.];
        // White-hot central leader and two narrower forks. The negative
        // space directly behind the actor keeps his face and arms readable.
        channel(
            &mut fx[1],
            [
                [-40., top],
                [-30., h + 88.],
                [-35., h + 85.],
                [-17., h + 66.],
                [-23., h + 65.],
                joint,
            ],
            2.45,
            core,
            0.22,
        );
        channel(
            &mut fx[2],
            [
                joint,
                [4., h + 41.],
                [-5., h + 30.],
                [3., h + 28.],
                [-7., h + 13.],
                [1., h - 11.],
            ],
            2.7,
            core,
            0.25,
        );
        channel(
            &mut fx[3],
            [
                [-23., h + 65.],
                [-46., h + 48.],
                [-44., h + 40.],
                [-61., h + 32.],
                [-68., h + 17.],
                [-85., h + 10.],
            ],
            1.37,
            core,
            0.84,
        );
        channel(
            &mut fx[4],
            [
                [4., h + 41.],
                [24., h + 53.],
                [36., h + 47.],
                [43., h + 50.],
                [61., h + 35.],
                [88., h + 25.],
            ],
            1.26,
            core,
            0.84,
        );
        channel(
            &mut fx[5],
            [
                [43., h + 50.],
                [51., h + 64.],
                [45., h + 69.],
                [64., h + 79.],
                [61., h + 86.],
                [82., top],
            ],
            0.88,
            core,
            0.79,
        );
        count = 5;
    } else if power > 0. && idle {
        let beat = time.rem_euclid(2.4);
        for (start, side, height) in [(0.11, -1., 38.), (0.95, 1., 52.), (1.34, 1., 24.)] {
            let f = (beat - start) / 0.16;
            if !(0.0..1.0).contains(&f) {
                continue;
            }
            let k = (std::f32::consts::PI * f).sin();
            let path = [
                [28., 8.],
                [36., 4.],
                [38., -1.],
                [40., 1.],
                [43., -6.],
                [40., -11.],
            ]
            .map(|[a, b]| [side * (a + 3. * k), height * up + b + 4. * f]);
            channel(&mut fx[1], path, 0.61, k * power, 0.66);
            count = 1;
            break;
        }
    }
    fx[0][1] = [
        flash,
        impact,
        power * (0.91 + 0.09 * (3.4 * time).sin()),
        count as f32,
    ];
    fx[0][2] = [age, load, blast::RADIUS, strike];
    // High blink slots are unused by the Boran and practice-target sheets.
    // Carry a compact cloud of ballistic shards as screen-space segments.
    if (-0.00001..0.76).contains(&age) {
        for i in 0..28 {
            let frac = |n: f32| ((i as f32 + 0.37) * n).fract();
            let f = age - 0.09 * frac(0.319);
            let theta = i as f32 * 2.39996;
            let (s, c) = theta.sin_cos();
            let lift = 105. + frac(0.287) * 210.;
            let speed = 121. + frac(0.771) * 244.;
            let at = |dt: f32| {
                let r = 17. + speed * dt;
                let z = (lift - 477. * dt) * dt;
                [c * r, z * up - s * r * g.view[2]]
            };
            let a = at((f - 0.028).max(0.));
            let b = at(f);
            g.blink[64 + i] = if f > 0. && f < lift / 477. && b[0].abs() < blast::RADIUS + 7. {
                [a[0], a[1], b[0], b[1]]
            } else {
                [0.; 4]
            };
        }
    }
}

pub(super) const SHADE: &str = include_str!("storm.wgsl");
