//! Three cuts from the same claw. Sample the outgoing part of the baked hand
//! path. The return through the chest is recovery and must never draw a hit.
use super::*;

type Knot = [f32; 3];

const SWING: f32 = 0.64;
const IGNITE: f32 = 0.166;
const RELEASE: f32 = 0.386;
const LIFE: f32 = 0.154;

fn ease(value: f32) -> f32 {
    let v = value.clamp(0., 1.);
    v * v * (3. - 2. * v)
}

// Midpoint of a Catmull–Rom segment. Preserve each authored socket and
// interpolate only on the fast, outward part of the cut.
fn midpoint([a, b, c, d]: [Knot; 4]) -> Knot {
    std::array::from_fn(|i| (9. * (b[i] + c[i]) - a[i] - d[i]) / 16.)
}

// The two beam stacks in art/roster_fx.mjs span 100 units along local +Y.
// Pitch about the lit core, as in roster/effects.rs, so the slash rotates,
// occludes and picks up perspective from the same camera as the arm.
pub(super) fn filament(
    sc: &mut Scene,
    a: &Assets,
    from: Knot,
    to: Knot,
    fine: bool,
    tint: [u8; 3],
    alpha: f32,
) {
    let delta = [to[0] - from[0], to[1] - from[1]];
    let rise = to[2] - from[2];
    let span = len(delta);
    let scale = span.hypot(rise) * 0.011;
    if scale < 0.025 || alpha < 0.035 {
        return;
    }
    let (name, pivot) = if fine {
        ("fx-ray", 1.)
    } else {
        ("fx-laser", 4.)
    };
    let mid = [0.5 * (from[0] + to[0]), 0.5 * (from[1] + to[1])];
    let z = 0.5 * (from[2] + to[2]) - pivot * susuki::scene::SLICE_THICK * scale;
    let index = sc.objects.len();
    particle(sc, a, name, mid, z, facing(delta), scale, tint, alpha);
    if let Some(beam) = sc.objects.get_mut(index) {
        beam.tilt_at = pivot;
        beam.pitch = -rise.atan2(span);
        beam.roll = 0.0001;
    }
}

impl Visuals<'_> {
    pub(super) fn rake(&self, sc: &mut Scene, a: &Assets) {
        let t = self.elapsed;
        if !(IGNITE..RELEASE + LIFE).contains(&t) {
            return;
        }
        let (clip, finger) = match self.action {
            1 => ("gh-left", 2),
            2 => ("gh-right", 1),
            _ => return,
        };
        let last = (a.defs[a.def(clip).unwrap()].paints[0].frames.len() - 1) as f32;
        let dt = SWING / last;
        let first = ((t - LIFE).max(IGNITE) / dt).round() as usize;
        let front = (t.min(RELEASE) / dt).round() as usize;
        let intensity = ease((t - IGNITE) / 0.059) * ease((RELEASE + LIFE - t) / 0.113);
        let mut previous = [[0.; 3]; 3];
        let mut shadows = [[0.; 3]; 3];
        for sample in 2 * first..=2 * front {
            let frame = sample / 2;
            let half = sample % 2 == 1;
            if half && !(10..14).contains(&frame) {
                continue;
            }
            let when = sample as f32 * dt * 0.5;
            let mark = |index| {
                let at = |f: usize| {
                    self.socket
                        .joint(clip, f as f32 / last, false, index, self.pos, self.pose.3, self.yaw)
                };
                if half {
                    midpoint([frame - 1, frame, frame + 1, frame + 2].map(at))
                } else {
                    at(frame)
                }
            };
            let tip = mark(finger);
            let palm = mark(finger + 2);
            let at = [tip[0], tip[1]];
            let radial = unit(sub(at, self.pos));
            let outward = unit(sub(at, [palm[0], palm[1]]));
            let age = ((t - when) / LIFE).clamp(0., 1.);
            let power = ease((when - IGNITE) / 0.069);
            let alpha = intensity * (1. - ease((age - 0.29) / 0.71)) * (0.32 + 0.68 * power);
            // The leading points stay welded to the fingers. Released light
            // flies out to the combat edge and opens into a three-prong fan.
            let bloom = ease(age * 2.62);
            let room = (108. - len(sub(at, self.pos))).clamp(0., 39.);
            let reach = room * bloom * power;
            let fan = (0.56 + 0.44 * power) * (1. + 0.42 * bloom);
            let crest = (age * std::f32::consts::PI).sin();
            for blade in 0..3 {
                let tooth = blade as f32 - 1.;
                let spread = tooth * fan;
                let step = add(
                    mul(radial, reach - 3.8 * spread),
                    mul(outward, 1.8 * spread),
                );
                let xy = add(at, step);
                let z = tip[2] + 8.3 * spread + 3.3 * crest - 8. * age * age;
                let knot = [xy[0], xy[1], z];
                let edge = add(xy, mul(radial, -1.4 - 2.7 * crest));
                let echo = [edge[0], edge[1], z - 1.9 - 0.54 * crest];
                let strength = alpha * if blade == 1 { 1. } else { 0.89 };
                if sample > 2 * first {
                    let old = shadows[blade];
                    filament(sc, a, old, echo, false, [99, 72, 254], strength * 0.69);
                    let heat = 1. - ease(age);
                    let icy = [(36. + 165. * heat) as u8, (156. + 99. * heat) as u8, 245];
                    filament(sc, a, previous[blade], knot, age > 0.79, icy, strength);
                    // Short broken glints on the outside edge, staggered across
                    // the blades rather than one parallel copy of every stroke.
                    if (frame + blade) % 3 != 1 && age < 0.67 {
                        let shift =
                            |v: Knot| [v[0] + radial[0] * 2.9, v[1] + radial[1] * 2.9, v[2] + 1.5];
                        filament(
                            sc,
                            a,
                            shift(previous[blade]),
                            shift(knot),
                            true,
                            [198, 255, 247],
                            strength * 0.88,
                        );
                    }
                }
                previous[blade] = knot;
                shadows[blade] = echo;
                if frame == front && t < RELEASE {
                    let radius = if blade == 1 { 0.81 } else { 0.56 };
                    particle(
                        sc,
                        a,
                        "fx-mote",
                        xy,
                        z - radius * 3.,
                        self.yaw,
                        radius,
                        [217, 255, 246],
                        strength,
                    );
                }
            }
            // Embers are indexed by the baked pose, never by the render frame.
            if !half && frame % 2 == 0 && age > 0.09 && alpha > 0.08 {
                let side = if frame % 4 == 0 { 1. } else { -1. };
                let xy = add(at, mul(radial, reach + 9. * age));
                let z = tip[2] + side * (11. + 16. * age) - age * age * 10.;
                let size = 0.57 * (1. - age);
                particle(
                    sc,
                    a,
                    "fx-mote",
                    xy,
                    z,
                    self.yaw,
                    size,
                    [94, 247, 234],
                    alpha,
                );
            }
        }
    }
}
