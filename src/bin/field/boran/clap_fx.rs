//! Thunderclap's airborne discharge. The floor wave is reconstructed by
//! the shader from the same origin, aperture and clock as the hit test.
use super::{
    clap::{CONTACT, HALF_ANGLE, RANGE, TRAVEL},
    fists_fx::{project_actor, sample, Point, Projection, MARKS},
    motion::ease,
};
use susuki::render::Globals;

pub(super) const SHADE: &str = include_str!("clap.wgsl");

// The practice sheets reserve no blinking colours here. Leave the slot
// ranges used by the storm (64..92) and by punches (94..128) intact.
pub(super) fn clear(g: &mut Globals) {
    g.blink[20] = [0.; 4];
}

// A band has twelve control points and a screen-space culling rectangle.
// Width and brightness are interpolated separately by discharge().
fn band(slots: &mut [[f32; 4]], view: &Projection, mut knot: impl FnMut(f32) -> (Point, f32, f32)) {
    let mut bounds = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
    for (i, dst) in slots[1..].iter_mut().enumerate() {
        let (point, width, energy) = knot(i as f32 / 11.);
        let [x, y] = view.project(point);
        bounds[0] = bounds[0].min(x);
        bounds[1] = bounds[1].min(y);
        bounds[2] = bounds[2].max(x);
        bounds[3] = bounds[3].max(y);
        *dst = [x, y, width, energy];
    }
    slots[0] = bounds;
}

pub(super) fn draw(
    g: &mut Globals,
    pos: [f32; 2],
    zoom: f32,
    yaw: f32,
    scale: f32,
    f: f32,
    charged: bool,
) {
    clear(g);
    let age = f - CONTACT;
    if zoom <= 0. || scale <= 0. || f < 7. || age >= TRAVEL + 15. {
        return;
    }
    let name = if charged {
        "boran-storm-clap"
    } else {
        "boran-clap"
    };
    let track = &MARKS[name];
    let ([x, y], view) = project_actor(g, pos, yaw);
    let hit = track[CONTACT as usize];
    let palm: Point = std::array::from_fn(|i| (hit[0][i] + hit[1][i]) * 0.5);
    let [u, v] = view.project(palm);
    let r = RANGE * (age / TRAVEL).clamp(0., 1.);
    let slots = &mut g.blink;
    slots[20] = [x, y, 1. / (scale * zoom), if charged { 1. } else { 0. }];
    slots[21] = [view.cos, view.sin, age, TRAVEL];
    slots[22] = [u, v, r, HALF_ANGLE];
    let palms = [sample(track, 0, f), sample(track, 1, f)];
    let [a, b] = view.project(palms[0]);
    let [c, d] = view.project(palms[1]);
    slots[23] = [a, b, c, d];
    let beat = (f * 0.61).floor();
    let fade = 1. - ease(age, TRAVEL - 2., TRAVEL + 5.);
    let count = if age < 0. || fade > 0. { 2 } else { 0 };
    slots[24] = [count as f32, 0., 0., 0.];
    for i in 0..count {
        let lane = &mut slots[25 + i * 13..38 + i * 13];
        let side = if i == 0 { -1. } else { 1. };
        let seed = 4.7 * beat + i as f32 * 2.45;
        if age < 3. {
            // Spark around each open hand, then pull the arc tight into
            // its actual path as the palms accelerate towards each other.
            let snap = ease(age, -5., -1.);
            let charge = ease(f, 7., 13.) * (1. - ease(age, 0., 3.));
            band(lane, &view, |t| {
                let mut p = sample(track, i, (f.min(CONTACT) - t * (1.4 + snap * 2.)).max(8.));
                let swing = 4. * t * (1. - t);
                let ring = 6. * t + side * f * 0.27;
                let arc = (9. + 2.8 * (t * 29. + seed).sin()) * (1. - snap);
                p[0] += side * (arc * ring.cos() + swing * (t * 21. + seed).cos() * 3.);
                p[1] += arc * ring.sin();
                p[2] += arc * ring.sin() + swing * (t * 24. - seed).sin() * 4.;
                (p, 0.8 + snap * (1. - t) * 2., charge * (1. - 0.8 * t))
            });
        } else {
            // Two forks split away from the clap. Their roots detach
            // during recovery while their tips still ride the shock front.
            let detach = ease(age, 6., TRAVEL + 5.) * 0.84;
            let width = HALF_ANGLE * (0.64 + 0.08 * (age * 0.47 + side).sin());
            let (s, c) = (side * width).sin_cos();
            let sweep = ease(age, 3., 9.);
            let root = sample(track, i, f.min(CONTACT + 8.));
            band(lane, &view, |t| {
                let k = detach + t * (1. - detach);
                let j = 4. * t * (1. - t);
                let jag = j * (t * 24. + seed).sin();
                let p = [
                    root[0] * (1. - k) + r * k * s + 11. * jag,
                    root[1] * (1. - k) + r * k * c + 8. * (t * 16. - seed).cos() * j,
                    root[2] * (1. - k) + j * 9. + 12. * (t * 27. + seed).cos() * j,
                ];
                (
                    p,
                    0.55 + 0.77 * j,
                    fade * (0.72 + 0.38 * j) * (1. - detach * (1. - t)) * (0.62 + 0.38 * sweep),
                )
            });
        }
    }
}
