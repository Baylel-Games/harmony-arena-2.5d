//! Frost Pulse applies on the cast and every second through second six.
//! Exposure uses the 120 Hz clock. Only the falling powder
//! follows the viewer-facing scale of the pixel models.
use super::*;

const LAST: f32 = 6.;
const TAIL: f32 = 1.35;

#[derive(Clone, Default)]
pub(super) struct Blizzard {
    ticks: u16,
    pub(super) pulses: u32,
}
impl Blizzard {
    pub(super) fn live(&self) -> bool {
        (self.ticks as f32) * STEP < LAST
    }
    pub(super) fn strength(&self) -> f32 {
        let age = self.ticks as f32 * STEP;
        (0.24 + 0.76 * smooth(age / 0.26)) * (1. - smooth((age - LAST) / 0.48))
    }
    fn pulse(a: &mut Arena, n: u32) {
        for i in 0..a.foes.len() {
            let at = a.foes[i].p;
            if a.foes[i].structure || dist(a.p, at).hypot(a.z) > STORM_RADIUS || !a.clear(a.p, at) {
                continue;
            }
            let f = &mut a.foes[i];
            f.slow = if f.chill <= 0. {
                0.20
            } else {
                (f.slow + 0.1).min(0.60)
            };
            f.chill = TAIL;
            f.tag("CHILL", TAIL);
            a.fx.shock(at, 32., SNOW, 0.28);
            a.fx.debris("shard", pt(at, 3.), 4, ICE, 69.);
        }
        // Each fracture stays where this beat landed when the hero runs on.
        let yaw = n as f32 * 2.39996;
        let mark = a.fx.obj("rime", pt(a.p, 1.9), 1.44, yaw, WHITE, 0.97);
        a.fx.fade(mark, 1.24, [0.; 3], 0., 0., 1.26);
        for j in 0..6 {
            let theta = yaw + j as f32 * TAU / 6.;
            let p = offset(a.p, polar(theta), 47. + 11. * (theta * 4.).sin());
            let shard = a.fx.obj("shard", pt(p, 1.2), 0.38, theta, SNOW, 0.85);
            a.fx.fade(
                shard,
                0.04,
                [theta.cos() * 36., theta.sin() * 36., 56.],
                165.,
                theta,
                0.72,
            );
        }
    }
    pub(super) fn step(&mut self, a: &mut Arena) -> bool {
        let age = self.ticks as f32 * STEP;
        let beat = age.round();
        if beat <= LAST && cross_at(age, beat) {
            Self::pulse(a, beat as u32);
            self.pulses += 1;
        }
        let alpha = self.strength();
        self.ticks += 1;
        if alpha <= 0.001 {
            return age < LAST + TAIL;
        }
        let r = STORM_RADIUS * smooth(age / 0.19);
        let phase = age.fract();
        let clock = age * 1.41 + 0.16 * (age * 3.4).sin();
        a.fx.ring(a.p, r, ICE, 0.76 * alpha);
        if age < LAST + 0.48 && phase < 0.44 {
            let u = phase / 0.44;
            a.fx.ring(a.p, r * u, SNOW, 0.64 * alpha * (1. - u * u));
        }
        // Overlapping banks at the perimeter and low cross-winds near
        // the eye. Local tangents carry each curved piece into the next.
        for j in 0..7 {
            let outer = j < 4;
            let seed = j as f32 * 2.39996;
            let theta = seed + clock * if outer { 1. + 0.10 * seed.sin() } else { 1.46 };
            for k in 0..5 {
                let t = k as f32 / 4.;
                let angle = theta + t * if outer { 0.29 } else { 0.44 };
                let rad = if outer {
                    0.91 - 0.09 * t * t + 0.034 * seed.cos()
                } else {
                    0.49 - 0.11 * t + 0.16 * seed.sin()
                };
                let p = offset(a.p, polar(angle), r * rad);
                let lift = if outer {
                    62. * t * t + 10. * (clock + seed).sin().abs()
                } else {
                    7. * t
                };
                let size = if outer {
                    1.19 + 0.36 * t
                } else {
                    0.84 + 0.27 * t
                };
                let mut bank = a.fx.obj(
                    "spindrift",
                    pt(p, 2. + lift),
                    size,
                    angle + 0.5 * PI + 0.32 * t,
                    if outer { SNOW } else { ICE },
                    alpha * (0.59 - 0.33 * t) * if outer { 1. } else { 0.69 },
                );
                bank.pitch = if outer { -0.12 - 0.34 * t } else { -0.07 };
                bank.roll = 0.28 * (angle * 2.1).sin();
                a.fx.still.push(bank);
            }
        }
        for i in 0..96 {
            let seed = i as f32 * 2.39996;
            let radius = r * (0.17 + 0.83 * (seed * 11.83).fract());
            let angle = seed + clock * (1.12 + 0.33 * seed.cos());
            let fall = (seed * 0.57 - age * (0.74 + 0.31 * seed.sin())).rem_euclid(1.);
            let p = pt(offset(a.p, polar(angle), radius), 4. + fall * 99.);
            let bright = alpha * sat(fall * 5.) * sat((1. - fall) * 5.);
            let size = 0.53 + 0.38 * seed.sin().abs();
            if i % 6 == 0 {
                a.fx.piece("snow", p, size * 0.87, angle, SNOW, bright * 0.88);
            } else if i % 4 == 0 {
                let q = pt(offset(xy(p), side(polar(angle)), 14. * size), p[2] + 5.);
                a.fx.streak(q, p, 1.4, SNOW, bright * 0.86);
            } else {
                a.fx.piece("mote", p, size, angle, SNOW, bright * 0.91);
            }
        }
        true
    }
}
