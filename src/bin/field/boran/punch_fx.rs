//! Lightning gathers on the animated knuckles. Only flecks, contact
//! sparks and the ground fracture stay behind as the arm recoils.
use super::*;

const DUST: Ink = [0.18, 0.13, 0.28, 0.72];
const FACE: Ink = [0.77, 0.64, 0.98, 0.12];
const IVORY: Ink = [1., 0.93, 0.82, 0.];

impl Mesh<'_> {
    // The white-violet charge is a small volume around the moving
    // knuckles, including the wind-up. Its near side transmits the
    // fist silhouette. Raised contours and lightning share slab depth.
    pub(super) fn charge(&mut self, hand: Point, f: f32, left: bool, slam: bool) {
        let age = f - if slam { 15. } else { 9. };
        let build = ease(age, if slam { -11. } else { -8. }, -2.);
        let release = 1. - ease(age, 1., if slam { 4. } else { 7. });
        let k = build * release;
        if k <= 0. {
            return;
        }
        let pinch = ease(age, -1.6, 0.) * (1. - ease(age, 0., 2.4));
        let size = if slam { 20.5 } else { 26. };
        let r = size * (0.50 + 0.50 * k) * (1. - 0.13 * pinch);
        let flash = (1. - ease(age.abs(), 0., 2.4)) * 0.22;
        let energy = k * (1. + flash + 0.12 * self.charged);
        let sign = if left { -1. } else { 1. };
        let (s, c) = (self.camera.sin, self.camera.cos);
        let (h, v) = (self.camera.squash, self.camera.rise);
        // Right, up and towards the viewer in the actor's local space.
        let surface = |angle: f32, span: f32, front: f32| {
            let (sa, ca) = angle.sin_cos();
            let x = ca * span;
            let y = -h * sa * span + v * front;
            [
                hand[0] + r * (c * x + s * y),
                hand[1] + r * (-s * x + c * y),
                (hand[2] + r * (v * sa * span + h * front)).max(0.7),
            ]
        };
        let pearl = [0.79, 0.74, 1., 0.46];
        let lilac = [0.46, 0.32, 0.96, 0.27];
        let plasma = [0.27, 0.038, 0.81, 0.12];
        let mut last = [[0.; 8]; 9];
        for i in 0..=48 {
            let a = TAU * i as f32 / 48.;
            let w = 0.80 + 0.16 * (a * 3. + f * 0.49 * sign).cos();
            let strength = w * energy;
            let row = [
                self.at(surface(a, 0., 1.), tint(pearl, 0.52 * energy)),
                self.at(surface(a, 0.43, 0.90), tint(pearl, 0.64 * energy)),
                self.at(surface(a, 0.72, 0.69), tint(lilac, 0.88 * strength)),
                self.at(surface(a, 0.92, 0.39), tint(plasma, 0.98 * strength)),
                self.at(surface(a, 0.975, 0.22), tint(CORE, 0.89 * strength)),
                self.at(surface(a, 1., 0.08), tint(lilac, 0.92 * strength)),
                self.at(surface(a, 1.08, 0.), tint(GLOW, 0.48 * strength)),
                self.at(surface(a, 1.29, 0.), tint(GLOW, 0.15 * strength)),
                self.at(surface(a, 1.65, 0.), CLEAR),
            ];
            if i > 0 {
                self.join(&last, &row);
            }
            last = row;
        }
        // Thin strokes catch on the underside as the fist packs the air.
        for j in 0..3 {
            let n = j as f32;
            let start = -PI * 0.5 + 0.3 * sign + 0.13 * (0.62 * f + n).sin();
            let span = 1.40 - 0.21 * n;
            self.strand(20, |u| {
                let arc = (u * 2. - 1.) * span;
                let rho = 0.93 - 0.096 * n + 0.024 * (arc * 3. + f * 0.34).cos();
                (
                    surface(start + arc, rho, (1. - rho * rho).sqrt()),
                    0.79,
                    energy * 0.54 * (PI * u).sin(),
                )
            });
        }
        // Short forks skip across the sphere, then break free on impact.
        // Never join the current hand to its previous position.
        let beat = (age * 0.52).floor();
        for j in 0..4 {
            let n = j as f32;
            let a = n * 1.5707964 + sign * (f * 0.095 + 0.42 * (n * 7.).sin());
            let length = 1.27 + 0.36 * (n * 0.618).fract() + 0.58 * pinch;
            let bolt = |u: f32| {
                let kink = (u * 22.2 + beat * 2.35 + n * 13.).sin();
                let theta = a + sign * (0.55 * (1. - u) + 0.15 * kink);
                let dist = 0.69 + u * (length - 0.69) + 0.055 * kink;
                surface(theta, dist, 0.74 - 0.67 * u)
            };
            let strength = energy * (0.9 + 0.18 * (n * 2.4 + age * 0.59).sin());
            self.strand(7, |u| (bolt(u), 1.83 - 1.42 * u, strength * (1. - u * u)));
            let elbow = bolt(3. / 7.);
            let tip = surface(a + sign * 0.67, length * 0.92, 0.27);
            self.strand(4, |u| {
                let mut p = mix(elbow, tip, u);
                p[2] = (p[2] + r * 0.10 * (u * 11. + n).sin() * (PI * u).sin()).max(0.7);
                (p, 0.88, strength * (1. - u))
            });
        }
    }

    // A rough clump with a shaded base, a bevel and a pale upper facet.
    // The footprint, not just its centre, is projected into the slab depth.
    fn clump(&mut self, p: Point, size: f32, spin: f32, k: f32, heat: f32) {
        if k <= 0. || size <= 0. {
            return;
        }
        let lit = mix(FACE, IVORY, self.charged * 0.44 + heat * 0.5);
        let shade = mix(DUST, GLOW, heat * 0.56);
        let at = |angle: f32, r: f32, h: f32| {
            let (s, c) = angle.sin_cos();
            [
                p[0] + c * r * size,
                p[1] + s * r * size,
                (p[2] + h * size).max(0.1),
            ]
        };
        let crown = self.at(at(spin, 0.12, 0.97), tint(lit, k * (0.6 + 0.6 * heat)));
        let mut last = [[0.; 8]; 3];
        for i in 0..=7 {
            let angle = spin + TAU * i as f32 / 7.;
            let r = 1. + 0.14 * (angle * 3. + spin).cos();
            let illumination = 0.5 + 0.42 * (angle + 1.6).cos();
            let row = [
                self.at(at(angle, r * 1.35, -0.23), CLEAR),
                self.at(at(angle, r, 0.), tint(shade, k)),
                self.at(
                    at(angle, r * 0.71, 0.61),
                    tint(mix(shade, lit, illumination * 0.8), k),
                ),
            ];
            if i > 0 {
                self.join(&last, &row);
                self.out.extend_from_slice(&[crown, last[2], row[2]]);
            }
            last = row;
        }
    }

    pub(super) fn punch(
        &mut self,
        age: f32,
        backhand: bool,
        [reach, half]: [f32; 2],
        contact: Ink,
        hit: Ink,
    ) {
        if !(0.0..13.).contains(&age) {
            return;
        }
        // The moving charge stays with the hand. Only a few compressed
        // flecks shear off into the world at the original point of impact.
        if age < 7. {
            let t = age / 7.;
            let sign = if backhand { 1. } else { -1. };
            for i in 0..9 {
                let n = i as f32;
                let a = TAU * n / 9.;
                let r = 15. + t * (18. + 17. * (n * 0.618).fract());
                let p = [
                    contact[0] + a.cos() * r,
                    contact[1] + t * 20.,
                    (contact[2] + a.sin() * r + sign * 10. * t).max(0.7),
                ];
                self.clump(p, 3.8 - 2. * t, a + t * 3., (1. - t) * 0.82, 1. - t);
            }
        }
        // Separate low air pockets carry the cleave width out to its real
        // boundary. No connected stroke joins the sides of the attack.
        for i in 0..15 {
            let n = i as f32;
            let seed = (n * 0.618 + 0.31).fract();
            let a = half * ((n + (seed - 0.5) * 0.76) / 7. - 1.).clamp(-1., 1.);
            let u = ((age - 1.6 * seed) / 9.).clamp(0., 1.);
            let k = ease(u, 0., 0.22) * (1. - ease(u, 0.39, 1.));
            let r = reach * (1. - (0.24 + seed * 0.26) * (1. - u).powi(2));
            let lift = (5. + seed * 20.) * 4. * u * (1. - u);
            let p = polar(a, r, lift + 2.);
            self.clump(p, 2. + seed * 4., a + u * 3., k * 0.55, 0.14);
            self.spark(
                p,
                polar(a, r + 4., lift + 6. + seed * 6.),
                1.3 + seed * 1.7,
                k,
            );
        }
        // A real hit has a second, smaller burst at the opponent. This
        // also covers a target entering the cleave on the last active tick.
        let [hx, hy, hz, since] = hit;
        if (0.0..6.).contains(&since) {
            let u = since / 6.;
            for i in 0..9 {
                let n = i as f32;
                let a = TAU * n / 9.;
                let r = 9. + u * (28. + (n * 0.71).fract() * 20.);
                let point = |d: f32| {
                    [
                        hx + a.cos() * d,
                        hy + 0.47 * (a * 2.).cos() * d,
                        hz + d * a.sin(),
                    ]
                };
                self.spark(point(r - 8.), point(r + 3.), (1. - u) * 4., 1.7 * (1. - u));
            }
        }
    }

    pub(super) fn ground_pound(&mut self, radius: f32, age: f32) {
        if !(0.0..16.).contains(&age) {
            return;
        }
        // Debris from each fist has its own mass and parabolic flight.
        for i in 0..29 {
            let n = i as f32;
            let seed = (n * 0.423 + 0.13).fract();
            let a = 2.399963 * n;
            let u = ((age - seed * 1.9) / (10. + 4. * seed)).clamp(0., 1.);
            let k = ease(u, 0., 0.11) * (1. - ease(u, 0.41, 1.));
            let h = (7. + seed * seed * 27.) * 4. * u * (1. - u);
            let extent = radius * (0.48 + 0.51 * (n * 0.337).fract());
            let mut p = polar(a, extent * (1. - (1. - u).powi(3)), h);
            p[0] += 17. * a.sin().signum() * (1. - u).powi(3);
            self.clump(
                p,
                (3.5 + seed * 6.) * (1. - 0.56 * u),
                a + u * 4.,
                k * 0.85,
                0.52 * (1. - u),
            );
            self.clump(
                polar(a, extent * 0.94 * ease(u, 0., 0.56), 2.),
                5. + seed * 7.,
                a,
                k * 0.41,
                0.,
            );
        }
    }
}
