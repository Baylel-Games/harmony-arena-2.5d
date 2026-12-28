//! A short pressure cone rolls off the leading knuckles. The moving lip
//! and its two flanks are world-space surfaces, shaded through slab depth.
use super::super::fists_fx::project_actor;
use super::*;
use crate::roster::brawler;

const FROST: Ink = [0.18, 0.64, 1., 0.];
const WHITE: Ink = [0.79, 0.97, 1., 0.];
const BLUE: Ink = [0.038, 0.165, 0.30, 0.36];

pub(in super::super) fn draw(
    out: &mut Vec<Vertex>,
    g: &Globals,
    (origin, yaw, hand, t): ([f32; 2], f32, usize, f32),
) {
    if !(0. ..0.23).contains(&t) {
        return;
    }
    let zoom = g.view[3];
    let pos = std::array::from_fn(|i| {
        let c = g.cam[i].round();
        c + (origin[i] - c) * zoom
    });
    let ([x, y], view) = project_actor(g, pos, yaw);
    let mut m = Mesh::new(
        g,
        out,
        [x, y, 1. / zoom, 0.],
        [view.cos, view.sin, 0., 0.],
        0.,
    );
    let u = (t / 0.23).min(1.);
    let flight = 1. - (1. - u).powi(2);
    let fade = 1. - ease(u, 0.31, 1.);
    let reach = brawler::REACH[hand];
    let half = 0.5 * brawler::ARC[hand].to_radians();
    // Two sections of a barrel of compressed air. Canted to keep the
    // opening visible even in profile. The back dissolves into spray.
    for layer in 0..2 {
        let a = layer as f32;
        let life = fade * (1. - 0.45 * a);
        let width = (12. + 45. * flight) * (1. - a * 0.25);
        let depth = 46. + (reach - 48.) * flight * (0.78 - a * 0.39);
        let mut last = [[0.; 8]; 7];
        for i in 0..=48 {
            let angle = TAU * i as f32 / 48.;
            let (s, c) = angle.sin_cos();
            let shard = (angle * 9. + a + 0.45).cos().max(0.).powi(4);
            let k = life * (0.72 + 0.28 * (angle * 3. + u * 2.).cos());
            let v = |r: f32, back: f32, col| {
                let lateral = s * r * width;
                let rise = c * r * width * 0.80;
                let p = [
                    lateral,
                    depth - rise * 0.53 - back - 0.2 * lateral.abs(),
                    (43. + rise - flight * 5.).max(1.5),
                ];
                m.at(p, tint(col, k))
            };
            let row = [
                v(0.13, 18., CLEAR),
                v(0.63, 10., tint(FROST, 0.11)),
                v(0.84, 2., BLUE),
                v(0.94, 1., FROST),
                v(1., 0., WHITE),
                v(1.06, 2., tint(FROST, 0.45)),
                v(1.19 + 0.12 * shard, 9., CLEAR),
            ];
            if i > 0 {
                m.join(&last, &row);
            }
            last = row;
        }
    }
    // A broad low wave traces the actual arc, below the vertical impact.
    let radius = 30. + (reach - 30.) * flight;
    let mut last = [[0.; 8]; 5];
    for i in 0..=56 {
        let s = i as f32 / 28. - 1.;
        let angle = half * s;
        let k = (1. - s * s) * fade;
        let lift = 7. + 9. * (s * 27.).cos().powi(4);
        let v = |d, z, col| m.at(polar(angle, radius + d, z), tint(col, k));
        let row = [
            v(-29., 2., CLEAR),
            v(-10., 4., tint(FROST, 0.2)),
            v(-4., lift, FROST),
            v(0., lift * 0.82, WHITE),
            v(5., 1., CLEAR),
        ];
        if i > 0 {
            m.join(&last, &row);
        }
        last = row;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bytemuck::Zeroable;
    #[test]
    fn both_punches_have_depth_and_disappear_after_impact() {
        let mut g = Globals::zeroed();
        g.view = [960., 540., 0.55, 0.85];
        g.cam[2] = 1.;
        for hand in 0..=1 {
            let mut out = vec![];
            draw(&mut out, &g, ([0.; 2], 1.3, hand, 0.075));
            assert!(out.iter().flatten().all(|n| n.is_finite()));
            assert!(out.iter().any(|v| v[2] > out[0][2]));
            out.clear();
            draw(&mut out, &g, ([0.; 2], 1.3, hand, 0.23));
            assert!(out.is_empty());
        }
    }
}
