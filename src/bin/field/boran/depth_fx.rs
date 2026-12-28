//! Translucent geometry in the same camera and depth buffer as the slabs.
//! The lighting pass owns the floor reflections. Only the raised surfaces,
//! sparks and their emissive edges are drawn here, before the HUD.
use super::{
    depth_pass::Vertex,
    fists_fx::{Point, Projection},
    motion::ease,
};
use std::f32::consts::{PI, TAU};
use susuki::render::{Globals, DEPTH_RANGE};

#[path = "frost_wave.rs"]
pub(super) mod frost_wave;
#[path = "brace_fx.rs"]
pub(super) mod brace_fx;
#[path = "cry_fx.rs"]
pub(super) mod cry_fx;
#[path = "punch_fx.rs"]
mod punch_fx;
#[path = "rampage_fx.rs"]
pub(super) mod rampage_fx;

type Ink = [f32; 4];
type Section<const N: usize> = [Vertex; N];
const CLEAR: Ink = [0.; 4];
const GLOW: Ink = [0.29, 0.056, 0.98, 0.];
const CORE: Ink = [0.94, 0.72, 1., 0.];
const EDGE: Ink = [0.51, 0.225, 1., 0.];
const INK: Ink = [0.073, 0.017, 0.22, 0.76];

fn tint(c: Ink, energy: f32) -> Ink {
    c.map(|v| v * energy)
}
fn mix<const N: usize>(a: [f32; N], b: [f32; N], t: f32) -> [f32; N] {
    std::array::from_fn(|i| a[i] + t * (b[i] - a[i]))
}
fn polar(angle: f32, radius: f32, height: f32) -> Point {
    let (s, c) = angle.sin_cos();
    [s * radius, c * radius, height]
}

struct Mesh<'a> {
    out: &'a mut Vec<Vertex>,
    origin: [f32; 2],
    scale: f32,
    clip: [f32; 2],
    camera: Projection,
    charged: f32,
}

enum Impact {
    Leap,
    Storm,
}

impl<'a> Mesh<'a> {
    fn new(
        g: &Globals,
        out: &'a mut Vec<Vertex>,
        origin: [f32; 4],
        axis: [f32; 4],
        charged: f32,
    ) -> Self {
        Self {
            out,
            origin: [origin[0], origin[1]],
            scale: origin[2].recip(),
            clip: [2. / g.view[0], -2. / g.view[1]],
            camera: Projection {
                cos: axis[0],
                sin: axis[1],
                squash: g.view[2],
                rise: (1. - g.view[2].powi(2)).max(0.).sqrt(),
            },
            charged,
        }
    }

    fn project(&self, p: Point) -> Point {
        let [x, y] = self.camera.project(p);
        [x, y, p[2] * self.camera.rise]
    }
    fn vertex(&self, [x, y, z]: Point, [r, g, b, a]: Ink) -> Vertex {
        // Susuki's slab depth is the vertical displacement on screen plus
        // one pixel. Bias equal-depth fragments slightly behind a solid.
        let depth = ((z * self.scale + 0.97) / DEPTH_RANGE).clamp(0., 1.);
        [
            (self.origin[0] + x * self.scale) * self.clip[0] - 1.,
            (self.origin[1] + y * self.scale) * self.clip[1] + 1.,
            depth,
            0.,
            r,
            g,
            b,
            a,
        ]
    }
    fn at(&self, p: Point, color: Ink) -> Vertex {
        self.vertex(self.project(p), color)
    }

    fn join<const N: usize>(&mut self, a: &Section<N>, b: &Section<N>) {
        for j in 1..N {
            self.out
                .extend_from_slice(&[a[j - 1], b[j - 1], a[j], a[j], b[j - 1], b[j]]);
        }
    }

    // A continuous bevel around an electrical spine. Width is in local
    // units, with a pixel floor so a distant filament stays legible.
    fn strand(&mut self, steps: usize, mut sample: impl FnMut(f32) -> (Point, f32, f32)) {
        let mut a = sample(0.);
        let mut prev = self.project(a.0);
        let mut last = [[0.; 8]; 7];
        let hot = mix(CORE, [1., 0.94, 1., 0.], self.charged);
        for i in 0..=steps {
            let b = sample(((i + 1).min(steps)) as f32 / steps as f32);
            let p = self.project(a.0);
            let next = self.project(b.0);
            let dx = next[0] - prev[0];
            let dy = next[1] - prev[1];
            let k = a.1.max(0.61 / self.scale) / dx.hypot(dy).max(0.001);
            let v = |d: f32, ink: Ink| {
                self.vertex([p[0] - dy * k * d, p[1] + dx * k * d, p[2]], tint(ink, a.2))
            };
            let row = [
                v(-6.8, CLEAR),
                v(-1.65, tint(GLOW, 0.43)),
                v(-0.65, EDGE),
                v(0., hot),
                v(0.65, EDGE),
                v(1.65, tint(GLOW, 0.43)),
                v(6.8, CLEAR),
            ];
            if i != 0 {
                self.join(&last, &row);
            }
            last = row;
            prev = p;
            a = b;
        }
    }

    // Small airborne chips catch the light on one face only.
    fn spark(&mut self, tail: Point, tip: Point, w: f32, energy: f32) {
        let a = self.project(tail);
        let b = self.project(tip);
        let dx = b[0] - a[0];
        let dy = b[1] - a[1];
        let k = w / dx.hypot(dy).max(0.01);
        let [x, y, z] = mix(a, b, 0.69);
        let l = self.vertex([x - dy * k, y + dx * k, z], tint(GLOW, energy));
        let r = self.vertex([x + dy * k, y - dx * k, z], tint(EDGE, energy));
        let t = self.vertex(b, tint(CORE, energy));
        let h = self.vertex(a, CLEAR);
        self.out.extend_from_slice(&[h, l, r, l, r, t]);
    }

    // Roll the crest back over a hollow face. The wave's foot follows the
    // actual cone, while the top lags behind and breaks into fingers of light.
    fn clap(&mut self, age: f32, travel: f32, r: f32, half: f32) {
        if age <= 0. || age >= travel + 7. {
            return;
        }
        let swell = ease(age, 0., 6.7) * (1. - ease(age, travel - 1., travel + 6.));
        let phase = age * 0.36;
        let section = |u: f32| {
            let a = half * (2. * u - 1.);
            let arch = (4. * u * (1. - u)).max(0.).sqrt();
            let billow = 0.54 * (u * 24. - phase).sin()
                + 0.31 * (u * 53. + phase).sin()
                + 0.15 * (u * 91. - phase).cos();
            let h = (63. + 16. * billow + 10. * (u * 8. + phase).cos())
                * swell
                * arch
                * (r / 261.).min(1.);
            let curl = (0.12 * r).min(35.) * arch * swell;
            let point = move |v: f32| {
                let tuck = v * (2.08 - 1.42 * v);
                polar(a, r - curl * tuck, h * v)
            };
            (point, arch * swell * (0.79 + 0.18 * billow))
        };
        let mut last = [[0.; 8]; 7];
        for i in 0..=84 {
            let u = i as f32 / 84.;
            let (at, k) = section(u);
            let ripple = (u * 46. + phase).sin() * 0.039;
            let row = [
                self.at(at(0.), tint(EDGE, 0.62 * k)),
                self.at(at(0.14), tint(GLOW, 0.41 * k)),
                self.at(at(0.37 + ripple), tint(INK, 1.06 * k)),
                self.at(at(0.63 + ripple), tint([0.17, 0.04, 0.49, 0.37], k)),
                self.at(at(0.85 + ripple), tint(GLOW, 0.77 * k)),
                self.at(at(0.98), tint(EDGE, 0.69 * k)),
                self.at(at(1.08), CLEAR),
            ];
            if i > 0 {
                self.join(&last, &row);
            }
            last = row;
        }
        self.strand(84, |u| {
            let (at, k) = section(u);
            (at(1.), 1.37 + 1.45 * k, k * 1.06)
        });
        // Fine forked arcs spill down the curved front, never a uniform grid.
        let beat = (age * 0.55).floor();
        for i in 0..12 {
            let n = i as f32;
            let seed = (n * 0.75488 + 0.19).fract();
            let t = (n + 0.32 + 0.37 * seed) / 12.;
            let dir = if t < 0.5 { -1. } else { 1. };
            let size = 0.44 + 0.56 * seed;
            self.strand(10, |u| {
                let zig = (u * 22. + beat * 2.7 + n * 24.).sin() * u * (1. - u);
                let s = (t + dir * (u * 0.052 + zig * 0.052)).clamp(0., 1.);
                let (at, k) = section(s);
                (
                    at(1. - size * u + zig * 0.31),
                    0.64 + 1.24 * (1. - u),
                    k * (1. - u * u) * (0.48 + 0.71 * seed),
                )
            });
        }
        for i in 0..38 {
            let n = i as f32 + 0.48;
            let t = (n * 0.618).fract();
            let life = (n * 0.387 + age * 0.098).fract();
            let (at, k) = section(t);
            let p = at(1.);
            let pos = |x: f32| {
                polar(
                    (2. * t - 1.) * half,
                    (p[0].hypot(p[1]) - x * 64. * swell).max(1.),
                    p[2] + swell * x * (59. + (n * 8.6).sin() * 37. - 87. * x),
                )
            };
            self.spark(
                pos(life + 0.18),
                pos(life),
                1.3 + (n * 0.79).fract(),
                k * (1. - life) * 1.48,
            );
        }
    }

    // The impact pushes up a broken skirt of plasma along the same radial
    // seams as the floor shader. Each bolt has its own lift, fork and decay.
    fn rupture(&mut self, radius: f32, age: f32, impact: Impact) {
        // Sector counts match the floor fissures in the lighting shaders.
        let (sectors, duration, size) = match impact {
            Impact::Storm => (12, 24., 0.84),
            Impact::Leap => (14, 18., 1.),
        };
        if !(0.0..duration).contains(&age) {
            return;
        }
        let beat = (age * 0.49).floor();
        let t = age / duration;
        for i in 0..sectors {
            let n = i as f32;
            let seed = (n * 0.618 + 0.21).fract();
            let lane = TAU / sectors as f32;
            let angle = PI * 0.5 - lane * n;
            let sign = if i % 3 == 0 { 1. } else { -1. };
            let delay = (n * 0.383 + 0.12).fract();
            let local = ((t - 0.25 * delay) / (0.72 + 0.22 * seed)).clamp(0., 1.);
            let fade = 1. - ease(local, 0.22 + 0.26 * seed, 1.);
            let energy = ease(local, 0., 0.13) * fade * (0.24 + 0.85 * ease(seed, 0.12, 0.69));
            if energy <= 0. {
                continue;
            }
            let lift = ease(local, 0., 0.32) * (1. - ease(local, 0.42, 1.));
            let h = size * lift * (21. + 106. * seed.powi(2)) * (1. + 0.12 * self.charged);
            let root = radius * (0.29 + (0.36 + 0.19 * delay) * (1. - (1. - local).powi(3)));
            let reach = (radius - root) * (0.58 + 0.42 * seed);
            let tip = angle + sign * lane * (0.11 + 0.76 * delay + 0.36 * local);
            let shape = |u: f32| {
                let rough = 4. * u * (1. - u);
                let spike = rough * (u * 27. + n * 9.7 + beat * 2.7).sin();
                let a = angle + (tip - angle) * u + lane * 0.16 * spike;
                let r = root + reach * u + rough * size * 8. * (u * 19. + n * 23. - beat).cos();
                let z = h * (u + spike * 0.105 - (1. - seed) * 0.46 * ease(u, 0.55, 1.));
                (a, r, z)
            };
            let spine = |u: f32| {
                let (a, r, z) = shape(u);
                polar(a, r, z)
            };
            // Translucent, torn fins hug the base of each bolt.
            let mut last = [[0.; 8]; 4];
            for j in 0..=10 {
                let u = j as f32 / 10.;
                let (a, r, z) = shape(u);
                let span = lane * sign * (1. - u) * (0.37 + 0.31 * seed);
                let k = energy * (1. - u) * size;
                let row = [
                    self.at(polar(a - span, r * 0.9, z * 0.39), CLEAR),
                    self.at(
                        polar(a - span * 0.36, r * 0.94, z * 0.74),
                        tint(INK, 0.65 * k),
                    ),
                    self.at(polar(a, r, z), tint(GLOW, 0.83 * k)),
                    self.at(polar(a + span * 0.32, r, z * 0.53), CLEAR),
                ];
                if j > 0 {
                    self.join(&last, &row);
                }
                last = row;
            }
            self.strand(10, |u| {
                (
                    spine(u),
                    size * (2.76 - 2.31 * u),
                    energy * (1.46 - 0.98 * u),
                )
            });
            let start = spine(0.4);
            let end = polar(angle - sign * lane * 0.41, radius * 0.97, h * 0.76);
            self.strand(5, |u| {
                let mut p = mix(start, end, u);
                p[0] += size * 17. * (u * 23. + beat).sin() * u * (1. - u);
                p[2] += size * 31. * (u * 21. + n).cos() * u * (1. - u);
                (p, 1.13 - 0.78 * u, energy * (1. - u))
            });
            for j in 0..4 {
                let s = (n * 0.42 + j as f32 * 0.374).fract();
                let pos = |x: f32| {
                    polar(
                        angle + lane * (s - 0.5),
                        radius * (0.29 + x * 0.73),
                        size * 4. * x * (1. - x) * (32. + 55. * s),
                    )
                };
                self.spark(
                    pos(local * 0.83),
                    pos(local),
                    size * (1. + s),
                    energy * (0.79 + s),
                );
            }
        }
    }
}

// The chain runs in court coordinates. Only its origin follows the camera
// transform of the fighter, never the yaw or size of the next swing.
pub(super) fn chain(
    out: &mut Vec<Vertex>,
    g: &Globals,
    model: [f32; 2],
    body: [f32; 2],
    (from, to, age): (Point, Point, f32),
) {
    if !(0.0..0.18).contains(&age) {
        return;
    }
    let zoom = g.view[3];
    let origin = std::array::from_fn(|i| model[i] + (from[i] - body[i]) * zoom);
    let ([x, y], view) = super::fists_fx::project_actor(g, origin, 0.);
    let mut mesh = Mesh::new(
        g,
        out,
        [x, y, 1. / zoom, 0.],
        [view.cos, view.sin, 0., 0.],
        1.,
    );
    let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
    let distance = dx.hypot(dy);
    let normal = [-dy / distance.max(1.), dx / distance.max(1.)];
    let energy = 1. - ease(age, 0.04, 0.18);
    let beat = (age * 30.).floor();
    let amplitude = (distance * 0.105).min(18.);
    let steps = ((distance / 12.).ceil() as usize).clamp(8, 24);
    let spine = |u: f32, fork: f32| {
        let arc = 4. * u * (1. - u) * amplitude;
        let n = u * steps as f32 + 3. * fork;
        let offset = arc * ((n * 2.67 - beat * 2.4).sin() * 0.62 + fork);
        let lift = arc * (1.1 + (n * 5.41 + beat * 1.7).cos() * 0.82 - 1.45 * fork);
        [
            dx * u + normal[0] * offset,
            dy * u + normal[1] * offset,
            (from[2] + u * (to[2] - from[2]) + lift).max(0.5),
        ]
    };
    mesh.strand(steps, |u| (spine(u, 0.), 2.2 - u * 0.7, energy * 1.28));
    // Branch and reconnect on actual joints of the main bolt.
    let a = steps / 4;
    let b = steps - a;
    mesh.strand(b - a, |v| {
        let u = (a as f32 + (b - a) as f32 * v) / steps as f32;
        let split = 4. * v * (1. - v);
        (spine(u, split), 1.06, energy * split * 0.84)
    });
    for u in [0., 1.] {
        let [x, y, z] = spine(u, 0.);
        for n in 0..7 {
            let a = n as f32 * 2.4 + u;
            let extent = 9. + 14. * (a * 1.7).cos().abs() + 85. * age;
            let at = |r: f32| [x + a.sin() * r, y + a.cos() * r, z + (a * 3.).sin() * r];
            mesh.spark(at(extent * 0.36), at(extent), 2.1, energy * energy * 1.65);
        }
    }
}

#[cfg(test)]
pub(super) fn build(g: &Globals, out: &mut Vec<Vertex>) {
    out.clear();
    append(g, out);
}
pub(super) fn append(g: &Globals, out: &mut Vec<Vertex>) {
    let b = &g.blink;
    let world = [g.cam[2], g.cam[3], 0., 0.];
    let storm = g.player_fx[0];
    if storm[0][2] > 0. {
        Mesh::new(g, out, storm[0], world, 1.).rupture(
            storm[2][2],
            storm[2][0] * 60.,
            Impact::Storm,
        );
    }
    if b[20][2] > 0. {
        Mesh::new(g, out, b[20], b[21], b[20][3]).clap(b[21][2], b[21][3], b[22][2], b[22][3]);
    } else if b[21][2] > 0. {
        Mesh::new(g, out, b[21], world, b[21][3]).rupture(b[23][0], b[22][3], Impact::Leap);
    }
    if b[94][3] > 0. {
        let mut mesh = Mesh::new(g, out, b[94], b[95], b[95][3]);
        // Grow the whole effect in 3D. Anchors and gameplay distances
        // already arrive in model units, so convert them once on entry.
        let size = b[93][2];
        mesh.scale *= size;
        let local = |[x, y, z, t]: Ink| [x / size, y / size, z / size, t];
        let f = b[95][2];
        let slam = b[94][3] > 2.5;
        let [x, y, u, v] = b[97].map(|n| n / size);
        let [reach, width, z, w] = b[96];
        mesh.charge([x, y, z / size], f, !slam && b[94][3] > 1.5, slam);
        if slam {
            mesh.charge([u, v, w / size], f, true, true);
            let [x, y] = mesh.camera.project([0., width / size, 0.]);
            mesh.origin[0] += x * mesh.scale;
            mesh.origin[1] += y * mesh.scale;
            mesh.ground_pound(reach / size, f - 15.);
        } else {
            mesh.punch(
                f - 9.,
                b[94][3] > 1.5,
                [reach / size, width],
                local(b[98]),
                local(b[99]),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{blast, clap, clap_fx, fists_fx, leap_fx, primal, storm_fx, Form};
    use super::*;
    use bytemuck::Zeroable;

    fn view(squash: f32, angle: f32) -> Globals {
        let mut g = Globals::zeroed();
        g.cam = [0., 0., angle.cos(), angle.sin()];
        g.view = [960., 540., squash, 1.];
        g
    }

    #[test]
    fn chain_projects_both_world_anchors_and_fades_without_following_the_swing() {
        let mut g = view(0.63, 0.71);
        g.view[3] = 1.4;
        let from = [1050., 1080., 41.];
        let to = [1180., 990., 68.];
        let mut out = vec![];
        chain(&mut out, &g, [0.; 2], [1000.; 2], (from, to, 0.));
        assert!(out.iter().flatten().all(|v| v.is_finite()));
        for [x, y, z] in [from, to] {
            let pos = [(x - 1000.) * g.view[3], (y - 1000.) * g.view[3]];
            let ([sx, sy], v) = fists_fx::project_actor(&g, pos, 0.);
            let height = z * v.rise * g.view[3];
            assert!(out.iter().any(|pt| {
                ((pt[0] + 1.) * 480. - sx).abs() < 0.001
                    && ((1. - pt[1]) * 270. - sy + height).abs() < 0.001
                    && (pt[2] * DEPTH_RANGE - height - 0.97).abs() < 0.001
            }));
        }
        let first = std::mem::take(&mut out);
        chain(&mut out, &g, [28., 14.], [1020., 1010.], (from, to, 0.));
        assert_eq!(out, first);
        out.clear();
        chain(&mut out, &g, [0.; 2], [1000.; 2], (from, to, 0.18));
        assert!(out.is_empty());
    }

    #[test]
    fn height_changes_projection_and_depth_together() {
        let mut verts = Vec::new();
        for tilt in [0.26, 0.7, 1.] {
            let g = view(tilt, 0.);
            let mut mesh = Mesh::new(&g, &mut verts, [480., 270., 0.5, 0.], [1., 0., 0., 0.], 0.);
            let floor = mesh.at([30., 20., 0.], CORE);
            let crest = mesh.at([30., 20., 78.], CORE);
            let lift = 156. * (1. - tilt * tilt).sqrt();
            assert!((floor[0] - crest[0]).abs() < 0.00001);
            assert!(((crest[1] - floor[1]) * 270. - lift).abs() < 0.001);
            assert!(((crest[2] - floor[2]) * DEPTH_RANGE - lift).abs() < 0.001);
            mesh.camera.cos = -1.;
            let opposite = mesh.at([30., 20., 78.], CORE);
            assert!((opposite[0] + crest[0]).abs() < 0.00001);
            assert_eq!(opposite[2], crest[2]);
        }
    }

    #[test]
    fn thunderclap_foot_tracks_both_edges_of_the_damage_cone() {
        let mut verts = Vec::new();
        for form in [Form::Base, Form::Charged] {
            for age in [2., 9., clap::TRAVEL] {
                let mut g = view(1., 0.);
                clap_fx::draw(
                    &mut g,
                    [0., 0.],
                    1.,
                    0.,
                    form.scale(),
                    clap::CONTACT + age,
                    form == Form::Charged,
                );
                build(&g, &mut verts);
                let radius = clap::RANGE * form.scale() * age / clap::TRAVEL;
                for a in [-clap::HALF_ANGLE, 0., clap::HALF_ANGLE] {
                    let [x, y, _] = polar(a, radius, 0.);
                    assert!(verts.iter().any(
                        |v| (480. * v[0] - x).abs() < 0.001 && (-270. * v[1] - y).abs() < 0.001
                    ));
                }
            }
        }
    }

    #[test]
    fn larger_charge_stays_centred_on_each_animated_hand() {
        let mut vertices = Vec::new();
        for form in [Form::Base, Form::Charged] {
            for step in 0..3 {
                let mut g = view(0.66, 0.39);
                let pos = [29., -37.];
                let zoom = 0.83;
                let yaw = 1.4;
                let scale = form.scale() * zoom;
                let frame = if step == 2 { 13. } else { 7. };
                let radius = if step == 2 { 24.6 } else { 31.2 };
                fists_fx::draw(
                    &mut g,
                    pos,
                    zoom,
                    yaw,
                    form.scale(),
                    step,
                    step,
                    frame,
                    form == Form::Charged,
                );
                build(&g, &mut vertices);
                let (origin, camera) = fists_fx::project_actor(&g, pos, yaw);
                for hand in 0..=usize::from(step == 2) {
                    let [x, y] = camera.project([
                        g.blink[97][2 * hand],
                        g.blink[97][2 * hand + 1],
                        g.blink[96][2 + hand],
                    ]);
                    for dx in [0., radius, -radius] {
                        let cx = origin[0] + (x + dx) * scale;
                        let cy = origin[1] + y * scale;
                        assert!(vertices.iter().any(|v| {
                            ((1. + v[0]) * 480. - cx).abs() < 0.001
                                && ((1. - v[1]) * 270. - cy).abs() < 0.001
                        }));
                    }
                }
            }
        }
    }

    #[test]
    fn charge_precedes_the_punch_and_late_contact_clears_before_the_next_attack() {
        let mut vertices = Vec::new();
        for side in 0..2 {
            for form in [Form::Base, Form::Charged] {
                let mut g = view(0.66, 0.39);
                let mut frame = |f: f32, hit: bool| {
                    fists_fx::draw(
                        &mut g,
                        [0.; 2],
                        1.,
                        1.4,
                        form.scale(),
                        side,
                        side,
                        f,
                        form == Form::Charged,
                    );
                    if hit {
                        g.blink[99] = [5., 62., 42., f - 16.];
                    }
                    build(&g, &mut vertices);
                    vertices.iter().map(|v| v[6]).sum::<f32>()
                };
                assert_eq!(frame(0., false), 0.);
                assert!(frame(8.5, false) > 0.);
                assert!(frame(16., true) > frame(16., false));
                assert!(frame(21., true) > 0.);
                assert_eq!(frame(21., false), 0.);
                assert_eq!(frame(23., true), 0.);
            }
        }
    }

    #[test]
    fn all_impacts_have_finite_depth_and_clear_between_attacks() {
        let mut verts = Vec::new();
        for (squash, angle) in [(0.23, 1.5), (0.67, -0.5), (1., 2.)] {
            for form in [Form::Base, Form::Charged] {
                let charged = form == Form::Charged;
                for action in 0..6 {
                    let mut g = view(squash, angle);
                    let pos = [0.; 2];
                    let scale = form.scale();
                    match action {
                        0..=2 => fists_fx::draw(
                            &mut g,
                            pos,
                            1.,
                            1.4,
                            scale,
                            action,
                            action,
                            if action == 2 { 21. } else { 11. },
                            charged,
                        ),
                        3 => {
                            clap_fx::draw(&mut g, pos, 1., 1.4, scale, clap::CONTACT + 10., charged)
                        }
                        4 => leap_fx::draw(&mut g, [12., 9.], pos, 1., primal::LAND + 7., charged),
                        _ => storm_fx::draw(
                            &mut g,
                            pos,
                            1.,
                            1.,
                            Form::Awaken(blast::IMPACT + 0.14),
                            false,
                        ),
                    }
                    build(&g, &mut verts);
                    assert!(!verts.is_empty());
                    assert_eq!(verts.len() % 3, 0);
                    assert!(verts.iter().flatten().all(|n| n.is_finite()));
                    assert!(verts.iter().all(|v| (0.0..=1.0).contains(&v[2])));
                    if squash < 1. {
                        let top = verts.iter().map(|v| v[2]).fold(0., f32::max);
                        let low = verts.iter().map(|v| v[2]).fold(1., f32::min);
                        assert!((top - low) * DEPTH_RANGE > 12.);
                    }
                    build(&view(squash, angle), &mut verts);
                    assert!(verts.is_empty());
                }
            }
        }
    }
}
