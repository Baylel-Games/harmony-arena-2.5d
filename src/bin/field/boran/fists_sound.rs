//! Swings follow the animation clock. A second, much shorter sound confirms
//! contact with a target. The last swing also hits the floor on a miss.
use std::{f32::consts::TAU, sync::OnceLock};
use crate::roster::StormSink;
use susuki::sound::{Clip, Filter, Noise, RATE};
#[cfg(test)]
use susuki::sound::Sound;

const HZ: f32 = RATE as f32;
const FLOOR: f32 = 15. / 60.;

#[derive(Default, Clone)]
pub(crate) struct FistSound {
    // At most one of each gesture and contact between audio callbacks.
    // Even a long silent benchmark cannot build an unbounded queue.
    pending: [Option<bool>; 6],
    alternate: [bool; 6],
}

impl FistSound {
    pub(crate) fn swing(&mut self, step: usize, charged: bool) {
        self.pending[step] = Some(charged);
    }

    pub(crate) fn hit(&mut self, step: usize, charged: bool) {
        self.pending[3 + step] = Some(charged);
    }

    pub(crate) fn play(&mut self, sound: &impl StormSink) {
        static BANK: [OnceLock<Clip>; 24] = [const { OnceLock::new() }; 24];
        for (i, pending) in self.pending.iter_mut().enumerate() {
            let Some(charged) = pending.take() else {
                continue;
            };
            let step = i % 3;
            let take = self.alternate[i];
            self.alternate[i] = !take;
            let slot = i * 4 + usize::from(charged) * 2 + usize::from(take);
            let clip = BANK[slot].get_or_init(|| render(step, i >= 3, charged, take));
            let gain = [0.48, 0.46, 0.74, 0.78, 0.74, 0.53][i];
            let pan = [-0.14, 0.14, 0., -0.05, 0.05, 0.][i];
            // Vary the performance itself. Playback rate stays locked to
            // the fists so neither take shifts the floor contact.
            sound.play(clip, gain, pan, 1.);
        }
    }
}

fn layer(out: &mut [f32], at: f32, span: f32, mut sample: impl FnMut(f32) -> f32) {
    let start = (at * HZ).round() as usize;
    let len = (span * HZ).round() as usize;
    for (i, v) in out.iter_mut().skip(start).take(len).enumerate() {
        *v += sample(i as f32 / HZ);
    }
}

// A noise impulse through a resonant cavity. Correct for bandwidth so a
// heavy stone can be as audible as a short, bright metal contact.
fn burst(out: &mut [f32], rng: &mut Noise, at: f32, hz: f32, decay: f32, gain: f32) {
    let mut filter = Filter::default();
    let amp = gain * (HZ / (hz * TAU)).sqrt();
    layer(out, at, decay * 5., |t| {
        let body = filter.step(rng.next(), hz, 0.84)[1];
        amp * body * (t * 2100.).min(1.) * (-t / decay).exp()
    });
}

fn chain(out: &mut [f32], rng: &mut Noise, at: f32, gain: f32) {
    // Loose links catch one after another. Their inharmonic modes decay
    // rapidly, leaving a gap before the next change of direction.
    for (delay, weight) in [(0., 1.), (0.017, 0.69), (0.046, 0.43)] {
        let pitch = 1040. + 237. * rng.next();
        let start = at + delay + 0.003 * rng.next();
        burst(out, rng, start, 3380., 0.004, gain * weight);
        layer(out, start, 0.092, |t| {
            let a = TAU * pitch * t;
            let ring = a.sin() + 0.51 * (1.71 * a).sin() + 0.28 * (2.86 * a).sin();
            gain * weight * ring * (t * 4300.).min(1.) * (-61. * t).exp()
        });
    }
}

fn arc(out: &mut [f32], rng: &mut Noise, at: f32, gain: f32) {
    // A short forked discharge. Leave space between the hot tip and the
    // trailing sparks instead of sustaining a hiss throughout the attack.
    burst(out, rng, at, 970., 0.019, gain);
    for delay in [0., 0.004, 0.017, 0.042, 0.067, 0.079] {
        let hz = 3400. + 1450. * rng.next();
        burst(out, rng, at + delay, hz, 0.0036, gain * (1.5 - delay * 14.));
    }
}

fn sweep(out: &mut [f32], rng: &mut Noise, step: usize, scale: f32) {
    let peak = [0.132, 0.138, 0.219][step];
    let width = [0.042, 0.049, 0.044][step];
    let mut chest = Filter::default();
    let mut air = Filter::default();
    let mut fur = Filter::default();
    layer(out, 0., 0.37, |t| {
        let x = (t - peak) / width;
        let lift = (-x * x).exp();
        let rush = rng.next();
        let hz = scale * (215. + 390. * lift - 75. * x.clamp(-1., 1.));
        let low = chest.step(rush, 115. * scale, 1.12)[1];
        let mid = air.step(rush, hz, 1.23)[1];
        let high = fur.step(rush, hz * 2.4, 1.4)[1];
        lift * (3.2 * low + 0.91 * mid + 0.22 * high)
    });
    chain(out, rng, 0.027, 0.061);
    chain(out, rng, peak + 0.068, 0.102);
}

fn stone(out: &mut [f32], rng: &mut Noise, scale: f32) {
    burst(out, rng, FLOOR, 570., 0.033, 0.74);
    burst(out, rng, FLOOR, 135., 0.074, 1.04);
    burst(out, rng, FLOOR + 0.007, 57. * scale, 0.132, 0.95);
    layer(out, FLOOR, 0.38, |t| {
        let pressure = TAU * (46. * scale * t + 1.53 * (1. - (-48. * t).exp()));
        0.58 * pressure.sin() * (-10. * t).exp()
    });
    for i in 0..10 {
        let delay = 0.019 + 0.19 * rng.next().abs();
        let hz = 1410. + rng.next() * 960.;
        let gain = 0.19 - i as f32 * 0.012;
        burst(out, rng, FLOOR + delay, hz, 0.009, gain);
    }
}

fn render(step: usize, hit: bool, charged: bool, alternate: bool) -> Clip {
    let frames = if hit { 17 } else { [23, 24, 40][step] };
    let mut out = vec![0.; frames * RATE as usize / 60];
    let scale = [1., 1.16, 0.91][step]
        * if charged { 0.84 } else { 1. }
        * if alternate { 0.963 } else { 1. };
    let mut rng = Noise(0xc413_274d ^ step as u32 ^ (u32::from(alternate) << 19));
    if hit {
        // The pad compresses just after the dry knuckle slap. Keep the
        // third impact higher than the floor's bass so both read together.
        let hz = [82., 102., 141.][step] * scale;
        burst(&mut out, &mut rng, 0., 1580. * scale, 0.012, 0.85);
        burst(&mut out, &mut rng, 0.002, 346. * scale, 0.031, 0.94);
        burst(&mut out, &mut rng, 0.004, hz, 0.060, 0.98);
        layer(&mut out, 0., 0.241, |t| {
            let p = TAU * (hz * t + 0.85 * (1. - (-76. * t).exp()));
            0.93 * p.sin() * (-19. * t).exp()
        });
        if charged {
            arc(&mut out, &mut rng, 0.005, 0.62);
        }
    } else {
        sweep(&mut out, &mut rng, step, scale);
        if step == 2 {
            stone(&mut out, &mut rng, scale);
        }
        if charged {
            arc(&mut out, &mut rng, [0.12, 0.108, FLOOR][step], 0.46);
        }
    }
    let last = out.len() - 1;
    for (i, sample) in out.iter_mut().enumerate() {
        let fade = (i as f32 / 18.).min(1.) * ((last - i) as f32 / 900.).min(1.);
        *sample = 0.81 * sample.tanh() * fade;
    }
    out.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contacts_survive_substeps_and_drain_once_per_render() {
        let mut fists = FistSound::default();
        let sound = Sound::default();
        fists.swing(0, true);
        fists.hit(0, true);
        fists.hit(0, true);
        fists.play(&sound);
        assert_eq!(fists.alternate, [true, false, false, true, false, false]);
        fists.play(&sound);
        assert!(fists.alternate[0] && fists.alternate[3]);
        fists.swing(2, false);
        fists.play(&sound);
        assert!(fists.alternate[2] && !fists.alternate[5]);
    }

    #[test]
    fn the_floor_is_in_the_swing_even_on_a_miss() {
        for charged in [false, true] {
            for take in [false, true] {
                let clip = render(2, false, charged, take);
                let frame = RATE as usize / 60;
                let mut ground = vec![0.; clip.len()];
                stone(&mut ground, &mut Noise(7), 1.);
                assert!(ground[..15 * frame].iter().all(|&x| x == 0.));
                assert!(ground[15 * frame..16 * frame].iter().any(|x| x.abs() > 0.4));
                assert!(clip[15 * frame..17 * frame].iter().any(|x| x.abs() > 0.4));
            }
        }
    }

    #[test]
    fn all_takes_are_bounded_and_fade_cleanly() {
        for step in 0..3 {
            for hit in [false, true] {
                for charged in [false, true] {
                    for take in [false, true] {
                        let clip = render(step, hit, charged, take);
                        assert_eq!((clip[0], clip[clip.len() - 1]), (0., 0.));
                        assert!(clip.iter().all(|x| x.is_finite() && x.abs() <= 0.81));
                        assert!(clip.iter().any(|x| x.abs() > 0.21));
                    }
                }
            }
        }
    }
}
