//! Storm Vault. Project the live knuckle positions through the second arc.
use super::super::{
    fists_fx::{project_actor, sample, MARKS},
    Form,
};
use super::*;

const CONTACT: f32 = 30.;
const HOLD: f32 = 14.;

impl Mesh<'_> {
    // The palms move through a different pose for each jump entry. Follow
    // the actual knuckles until contact, then pin the effect to the court.
    fn dive(&mut self, hand: Point, side: f32, f: f32) {
        let k = ease(f, -CONTACT, -25.) * (1. - ease(f, 0., 3.));
        let descent = ease(f, -12., 0.);
        if k <= 0. {
            return;
        }
        let length = 24. + 38. * ease(f, -25., -18.);
        for sign in [-1., 1.] {
            self.strand(11, |u| {
                let curl = u * 3.1 + f * 0.34;
                let kink = (u * 28. + f.floor() * 1.7 + side).sin();
                let spread = 8. + 3. * kink;
                let [x, y, z] = hand;
                let p = [
                    x + side * (6. + sign * spread * curl.cos() + u * 8.),
                    y + sign * spread * curl.sin() - (1. - 0.82 * descent) * length * u,
                    z + (descent * 1.24 - 0.24) * length * u,
                ];
                (p, 1.74 - u, k * (1. - u) * (0.76 + 0.32 * sign))
            });
        }
    }

    fn plant(&mut self, [x, y, _]: Point, side: f32, f: f32) {
        let spark = 1. - ease(f, 0., 5.);
        if spark > 0. {
            // Compress the flare against the floor and roll the lip up.
            let mut last = [[0.; 8]; 5];
            for i in 0..=24 {
                let a = TAU * i as f32 / 24.;
                let (s, c) = a.sin_cos();
                let ridge = 0.5 + 0.5 * (a * 9. + side).cos();
                let r = 11. + 3.8 * f + 6. * ridge;
                let at =
                    |d: f32, z, ink| self.at([x + c * d * r, y + s * d * r, z], tint(ink, spark));
                let row = [
                    at(0., 1., CORE),
                    at(0.64, 1., EDGE),
                    at(0.76, 4., CORE),
                    at(0.92, 3. + ridge * 6., tint(GLOW, 0.69)),
                    at(1.34, 3. + ridge * 16., CLEAR),
                ];
                if i > 0 {
                    self.join(&last, &row);
                }
                last = row;
            }
        }
        if f >= 15. {
            return;
        }
        // At each knuckle a few hot chips fly out over the paving.
        for i in 0..11 {
            let n = i as f32;
            let seed = (0.63 * n + 0.51 + 0.18 * side).fract();
            let a = 2.4 * n + side;
            let t = (f / (8. + 7. * seed)).min(1.);
            let point = |t: f32| {
                let r = 8. + t * (19. + 31. * (n * 0.43).fract());
                [
                    x + r * (a.sin() + side * 0.31),
                    y + r * a.cos(),
                    1. + 4. * t * (1. - t) * (10. + 29. * seed),
                ]
            };
            self.spark(
                point((t - 0.18).max(0.)),
                point(t),
                1.5 + seed,
                1.6 * (1. - t),
            );
        }
    }

    fn cracks(&mut self, [x, y, _]: Point, side: f32, f: f32) {
        let fire = 1. - ease(f, 3., 12.);
        let k = (0.25 + 0.91 * fire) * (1. - ease(f, 9., HOLD));
        for (i, (angle, distance)) in [(-0.45, 37.), (0.69, 49.), (1.91, 56.)]
            .into_iter()
            .enumerate()
        {
            let seed = i as f32 * 2.4 + side;
            let (s, c) = (angle * side).sin_cos();
            let point = |u: f32| {
                // Stationary bends. Only the leading edge and its light
                // travel, so branches stay attached as the arc charges.
                let kink = (u * 23. + seed).sin() * 4. * u * (1. - u);
                let d = distance * u;
                [x + d * s + 5.2 * c * kink, y + d * c - 5.2 * s * kink, 1.5]
            };
            let front = 0.2 + 0.8 * ease(f, 0., 4. + i as f32);
            self.strand(10, |u| {
                let lit = 1. - ease(u, front - 0.24, front);
                (point(u), 1.4 - u, k * lit * (1. - u * 0.44))
            });
            if front > 0.5 {
                let base = point(0.5);
                self.strand(4, |u| {
                    let d = 19. * u;
                    let shift = 7. * u + 2.1 * (u * 9.).sin();
                    let p = [
                        base[0] + c * d + s * shift,
                        base[1] - s * d + c * shift,
                        1.5,
                    ];
                    (p, 0.83, k * (1. - u) * ease(front, 0.5, 0.97))
                });
            }
        }
    }
}

pub(in super::super) fn draw(
    out: &mut Vec<Vertex>,
    g: &Globals,
    pos: [f32; 2],
    yaw: f32,
    form: Form,
    clip: &str,
    (f, height): (f32, f32),
) {
    if !(-CONTACT..HOLD).contains(&f) {
        return;
    }
    let storm = form == Form::Charged;
    let ([x, y], view) = project_actor(g, pos, yaw);
    let mut mesh = Mesh::new(
        g,
        out,
        [x, y, 1. / (g.view[3] * form.scale()), 0.],
        [view.cos, view.sin, 0., 0.],
        storm as u8 as f32,
    );
    let main = &MARKS[if storm {
        "boran-storm-brace"
    } else {
        "boran-brace"
    }];
    let track = MARKS.get(clip).unwrap_or(main);
    for (i, side) in [-1., 1.].into_iter().enumerate() {
        let mut hand = if f < 0. {
            sample(track, i, f + CONTACT)
        } else {
            main[CONTACT as usize][i]
        };
        hand[2] += height / form.scale();
        mesh.dive(hand, side, f);
        if f >= 0. {
            mesh.cracks(hand, side, f);
            mesh.plant(hand, side, f);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use bytemuck::Zeroable;
    #[test]
    fn vault_tracks_both_sets_of_hands_from_liftoff_to_impact() {
        let mut g = Globals::zeroed();
        g.cam[2] = 1.;
        g.view = [1280., 720., 0.6, 1.];
        let mut out = vec![];
        for (form, prefix) in [
            (Form::Base, "boran-brace"),
            (Form::Charged, "boran-storm-brace"),
        ] {
            for i in 0..8 {
                let name = format!("{prefix}-{i}");
                let path = |h| {
                    let mut v = Vec::new();
                    draw(&mut v, &g, [0.; 2], 0.4, form, &name, (-27., h));
                    v
                };
                let (a, b) = (path(0.), path(30.));
                assert!(!a.is_empty() && a.len() == b.len());
                for (p, q) in a.iter().zip(&b) {
                    assert!(((q[1] - p[1]) * 360. - 24.).abs() < 0.002);
                }
            }
            for frame in [-14., -1., 0., 4., 11., 14.] {
                out.clear();
                draw(&mut out, &g, [0.; 2], -0.8, form, prefix, (frame, 0.));
                assert_eq!(out.is_empty(), frame == 14.);
                assert!(out.iter().flatten().all(|v| v.is_finite()));
            }
        }
    }
}
