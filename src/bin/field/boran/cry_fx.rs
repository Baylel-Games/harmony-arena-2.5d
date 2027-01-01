//! Chest impacts follow the baked knuckle marks. Pressure waves are in
//! court units. The shield travels with the model, including during a leap.
use super::super::{
    cry,
    fists_fx::{project_actor, sample, MARKS},
    Form, Visual,
};
use super::*;

const ICE: Ink = [0.35, 0.82, 1., 0.];
const BLUE: Ink = [0.15, 0.29, 0.92, 0.];
const WHITE: Ink = [0.91, 0.95, 1., 0.];

impl Mesh<'_> {
    fn beat(&mut self, f: f32, index: usize) {
        let age = f - cry::BEATS[index];
        if !(-3. ..5.).contains(&age) {
            return;
        }
        let track = &MARKS[if self.charged > 0. {
            "boran-storm-cry"
        } else {
            "boran-cry"
        }];
        let hand = index % 2;
        let side = if hand == 0 { -1. } else { 1. };
        let power = 0.81 + 0.12 * index as f32;
        // The two filaments peel off the cuff as the fist hooks inward.
        let charge = ease(age, -3., 0.) * (1. - ease(age, 0., 3.));
        if charge > 0. {
            for sign in [-1., 1.] {
                self.strand(11, |u| {
                    let [x, y, z] = sample(track, hand, f - u * 2.35);
                    let tremor = (u * 19. + f).sin() * 1.7;
                    (
                        [
                            x + side * u * 2.1,
                            y + 5. + tremor,
                            z + sign * (4. + tremor),
                        ],
                        1.1 * (1. - u),
                        power * charge * (1. - u),
                    )
                });
            }
        }
        if age < 0. {
            return;
        }
        let [x, y, z] = sample(track, hand, cry::BEATS[index]);
        let kick = power * (1. - ease(age, 0., 5.));
        let halo = |a: f32, r: f32| {
            let (s, c) = a.sin_cos();
            [
                x + c * r,
                y + 7. + age * 1.41 + side * c * r * 0.17,
                z + s * r * 0.86 - age * 1.67,
            ]
        };
        let mut last = [[0.; 8]; 4];
        for i in 0..=32 {
            let a = TAU * i as f32 / 32.;
            let q = (i % 2) as f32;
            let r = 5. + age * 3.1;
            let row = [
                self.at(halo(a, 0.), tint(WHITE, kick * 1.7)),
                self.at(halo(a, 4.), tint(EDGE, kick)),
                self.at(halo(a, r), tint(ICE, kick * 0.58)),
                self.at(halo(a, r + 3. + q * 10.), CLEAR),
            ];
            if i > 0 {
                self.join(&last, &row);
            }
            last = row;
        }
        for i in 0..14 {
            let n = i as f32;
            let a = n * 2.39996 + index as f32;
            let l = 2. + (n * 0.786).fract() * 3.;
            let head = halo(a, 7. + l * age);
            self.spark(halo(a, 2. + l * age * 0.45), head, 1.3, kick * 1.6);
        }
    }

    // Sound rolls out from the ribs in separate compression fronts.
    // Hollow, ragged sheets climb off the paving and roll back at the lip.
    fn pressure(&mut self, age: f32, echo: bool, radius: f32) {
        if !(0. ..24.).contains(&age) {
            return;
        }
        let t = (age / 17.).min(1.);
        let r = radius * (1. - (1. - t).powf(1.48));
        let k = ease(age, 0., 3.) * (1. - ease(age, 12., 24.)) * if echo { 0.43 } else { 1. };
        let spin = age * 0.045;
        let ripple = |a: f32| {
            0.6 * (a * 6. - spin * 2.).sin()
                + 0.26 * (a * 11. + spin * 5.).sin()
                + 0.14 * (a * 23. - spin * 4.).cos()
        };
        // Start at the sternum as a thin ribbon. Its underside reaches
        // the court only after clearing the arms.
        let spread = ease(age, 1., 8.);
        let belly = (1. - spread) * 51.;
        let lift = (if echo { 19. } else { 35. }) * (0.21 + 0.79 * spread);
        let mut last = [[0.; 8]; 7];
        for i in 0..=128 {
            let a = i as f32 * TAU / 128.;
            let ridge = ripple(a);
            let h = lift * (1. + 0.47 * ridge);
            let w = (0.26 * r).min(32.);
            let amp = k * (0.58 + 0.39 * ridge);
            let v =
                |d: f32, z: f32, c: Ink| self.at(polar(a, r - w * d, belly + h * z), tint(c, amp));
            let row = [
                v(1.45, 0., CLEAR),
                v(0.52, 0., INK),
                v(0., 0., EDGE),
                v(0.17, 0.24, BLUE),
                v(0.27, 0.78, [0.13, 0.045, 0.49, 0.24]),
                v(0.18, 0.97, [0.52, 0.34, 1., 0.]),
                v(0.06, 1.12, CLEAR),
            ];
            if i > 0 {
                self.join(&last, &row);
            }
            last = row;
        }
        // Wind ribbons curl up on the sides, leaving gaps across the face.
        for i in 0..8 {
            let n = i as f32;
            let phase = n * TAU / 8. + spin;
            self.strand(19, |u| {
                let a = phase + u * 0.64;
                let curl = (PI * u).sin().max(0.);
                let h = lift * (1. + 0.47 * ripple(a));
                let pt = polar(a, r * (0.86 + 0.128 * u), belly + h * (0.37 + 0.76 * curl));
                (pt, 1.94 * curl, k * curl * (0.98 + 0.27 * (n * 3.71).sin()))
            });
        }
        if echo {
            return;
        }
        for i in 0..54 {
            let n = i as f32;
            let s = (0.32 + n * 0.683).fract();
            let a = n * 2.39996;
            let d = age / 24.;
            let z = 4. * d * (1. - d) * (12. + s * 60.);
            let point = |u: f32| {
                polar(
                    a + 0.17 * d - 0.05 * u,
                    r * (0.63 + 0.37 * s - 0.08 * u),
                    belly + z * (1. - 0.3 * u),
                )
            };
            self.spark(point(1.), point(0.), 0.86 + 1.12 * s, k * (0.6 + s));
        }
    }

    // View-dependent rim on a three-dimensional shell. Keep the centre
    // nearly clear so the face and the motion of the hands read through it.
    fn shield(&mut self, time: f32, left: f32, level: f32, altitude: f32, crouch: f32) {
        let age = (cry::DURATION - left) * 60.;
        // The rim is visible from the first protected tick. Let it expand
        // briefly while the independent chest-beat and roar effects play.
        let appear = 0.78 + 0.22 * ease(age, 0., 5.);
        let flash = 1. - ease(age, 1., 16.);
        let power = appear * ease(left, 0., 0.35) * (0.57 + 0.29 * level + flash * 0.52);
        let swell = 0.93 + 0.19 * flash + 0.034 * (time * 5.4).sin();
        let size = (0.45 + 0.55 * appear) * swell;
        let radius = 63. * size;
        // The bounding volume settles with the torso on all fours.
        let height = (57. - 13. * crouch) * size;
        let center = altitude + 46. - 13. * crouch;
        let point = |a: f32, b: f32| {
            let (s, c) = b.sin_cos();
            polar(a, radius * c, center + height * s)
        };
        let mut last = [[0.; 8]; 23];
        let axis = &self.camera;
        let (rise, squash, sin, cos) = (axis.rise, axis.squash, axis.sin, axis.cos);
        for i in 0..=56 {
            let a = TAU * i as f32 / 56.;
            let (s, c) = a.sin_cos();
            let facing = (s * sin + c * cos) * rise;
            let caustic = (a * 3. + time * 3.6).cos();
            let row = std::array::from_fn(|j| {
                let b = PI * (j as f32 / 22. - 0.5);
                let (sb, cb) = b.sin_cos();
                let nz = sb * radius / height;
                let incidence = ((facing * cb + squash * nz) / cb.hypot(nz)).clamp(-1., 1.);
                let rim = (1. - incidence.abs()).powi(5);
                let shell = (0.025 + rim * 0.78) * (0.84 + 0.16 * caustic);
                let mut color = tint(mix(BLUE, ICE, 0.42 + 0.49 * sb), shell * power);
                color[3] = 0.22 * power * rim;
                let p = point(a, b);
                self.at(p, tint(color, ease(p[2] - altitude, 0., 11.)))
            });
            if i > 0 {
                self.join(&last, &row);
            }
            last = row;
        }
        // Counter-rotating slivers ride the curvature. Their ends skim the
        // rear of the body and are occluded by the same depth as the model.
        for i in 0..5 {
            let n = i as f32;
            let sign = if i % 2 == 0 { 1. } else { -1. };
            let a = n * 2.4 + sign * time * (0.94 + 0.09 * n);
            let latitude = (n - 2.) * 0.39;
            let mut last = [[0.; 8]; 4];
            for j in 0..=26 {
                let u = j as f32 / 26.;
                let t = a + sign * (u - 0.5) * 1.6;
                let b = latitude + 0.22 * (t * 2. + time * 1.6 + n).sin();
                let w = 4. * u * (1. - u);
                let shine = w * power * (0.58 + 0.19 * flash);
                let row = [
                    self.at(point(t, b - 0.21 * w), CLEAR),
                    self.at(point(t, b - 0.035 * w), tint(BLUE, shine * 0.63)),
                    self.at(point(t, b), tint(ICE, shine)),
                    self.at(point(t, b + 0.035 * w), CLEAR),
                ];
                if j > 0 {
                    self.join(&last, &row);
                }
                last = row;
            }
        }
    }
}

pub(in super::super) fn draw(demo: &mut Visual, g: &Globals, pos: [f32; 2]) {
    let f = demo.cry.frame();
    let left = demo.cry.remaining();
    if f.is_none() && left <= 0. {
        return;
    }
    let ([x, y], v) = project_actor(g, pos, demo.body.yaw);
    let form = demo.storm.form;
    let size = form.scale();
    let mut mesh = Mesh::new(
        g,
        &mut demo.volume,
        [x, y, 1. / demo.zoom, 0.],
        [v.cos, v.sin, 0., 0.],
        (form == Form::Charged) as u8 as f32,
    );
    if let Some(frame) = f {
        let radius = cry::radius(form);
        mesh.pressure(frame - cry::ROAR, false, radius);
        mesh.pressure(frame - cry::ROAR - 6., true, radius);
    }
    mesh.scale *= size;
    if let Some(frame) = demo.cry.planted_frame() {
        for i in 0..3 {
            mesh.beat(frame, i);
        }
    }
    if left > 0. {
        mesh.shield(
            demo.time,
            left,
            (demo.cry.shield() / (cry::BASE + 2. * cry::PER_HERO)).min(1.),
            demo.spring_height.unwrap_or_else(|| demo.leap.height()) / size,
            demo.low,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bytemuck::Zeroable;

    #[test]
    fn impacts_and_shield_stay_finite_across_views_and_expire() {
        let mut g = Globals::zeroed();
        let mut out = Vec::new();
        for squash in [0.2, 0.68, 1.] {
            g.view = [960., 540., squash, 1.];
            for power in [0., 1.] {
                let mut m = Mesh::new(
                    &g,
                    &mut out,
                    [480., 270., 0.5, 0.],
                    [0.8, 0.6, 0., 0.],
                    power,
                );
                for (i, f) in cry::BEATS.into_iter().enumerate() {
                    m.beat(f, i);
                }
                let radius = cry::radius(if power > 0. { Form::Charged } else { Form::Base });
                m.pressure(2., false, radius);
                m.pressure(12., true, radius);
                m.shield(1.2, 3.8, 1., 0., 1.);
                assert!(m.out.iter().any(|v| v[6] > 0.4));
                assert!(m.out.iter().flatten().all(|v| v.is_finite()));
                assert_eq!(m.out.len() % 3, 0);
                m.out.clear();
                m.pressure(24., false, radius);
                m.beat(cry::ROAR, 2);
                assert!(m.out.is_empty());
                m.shield(1., 2., 0.7, 0., 0.);
                let floor = m.out.clone();
                m.out.clear();
                m.shield(1., 2., 0.7, 80., 0.);
                assert_eq!(m.out.len(), floor.len());
                for (b, a) in m.out.iter().zip(floor) {
                    assert!((a[0] - b[0]).abs() < 0.0001);
                    let lift = 160. * m.camera.rise;
                    assert!(((b[1] - a[1]) * 270. - lift).abs() < 0.001);
                    assert!(((b[2] - a[2]) * DEPTH_RANGE - lift).abs() < 0.001 || a[2] == 0.);
                }
                m.out.clear();
            }
        }
    }
}
