//! One-shot cues shared by the live stance change and the recorded orbit.
use super::Form;
use std::{f32::consts::TAU, sync::OnceLock};
use crate::roster::StormSink;
use susuki::sound::{Clip, RATE};

const START: [f32; 3] = [0., super::storm::STRIKE, super::blast::IMPACT];

#[derive(Default, Clone)]
pub(crate) struct StormSound {
    next: usize,
}

impl StormSound {
    // Follow the animation, including a delayed start after braking. Crossing
    // a marker between renders must neither lose it nor play it twice.
    fn cues(&mut self, form: Form) -> std::ops::Range<usize> {
        let Form::Awaken(t) = form else {
            self.next = 0;
            return 0..0;
        };
        let first = self.next;
        while self.next < START.len() && t + 0.00001 >= START[self.next] {
            self.next += 1;
        }
        first..self.next
    }

    pub(crate) fn update(&mut self, form: Form, sound: &impl StormSink) {
        static BANK: [OnceLock<Clip>; 3] = [const { OnceLock::new() }; 3];
        for i in self.cues(form) {
            let clip = BANK[i].get_or_init(|| render(i));
            sound.play(clip, 0.85, 0., 1.);
        }
    }
}

fn render(cue: usize) -> Clip {
    let len = [31, 21, 48][cue] * RATE as usize / 60;
    let mut seed = 0x3f82_713du32 ^ cue as u32;
    let (mut air, mut low) = (0., 0.);
    (0..len)
        .map(|i| {
            let t = i as f32 / RATE as f32;
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let noise = seed as i32 as f32 / i32::MAX as f32;
            air += 0.19 * (noise - air);
            low += 0.018 * (air - low);
            let edge = noise - air;
            let x = match cue {
                0 => {
                    // Accelerating static under a rising, unstable whine.
                    let u = i as f32 / len as f32;
                    let spark = (TAU * t * (8. + 33. * t)).sin().max(0.).powi(10);
                    let coil = TAU * t * (116. + 780. * t * t) + 2. * low;
                    (0.12 + u * u) * (0.21 * coil.sin() + 0.65 * air + spark * edge)
                }
                1 => {
                    // A dry forked crack followed by a short reflected snap.
                    let arc = |delay: f32| (-115. * (t - delay).abs()).exp();
                    let snap = arc(0.) + 0.72 * arc(0.018) + 0.39 * arc(0.059);
                    let zap = TAU * (208. * t + 8. * (1. - (-225. * t).exp()));
                    1.5 * edge * snap + (0.48 * zap.sin() + 1.9 * air) * (-17. * t).exp()
                }
                _ => {
                    // The pressure front dives from 153 Hz to a low rumble.
                    let phase = TAU * (45. * t + 3.6 * (1. - (-30. * t).exp()));
                    let thump = (phase + low).sin() + 0.23 * (2.03 * phase).sin();
                    (thump + 2.8 * low) * (-4.6 * t).exp() + air * (-20. * t).exp()
                }
            };
            let attack = (i as f32 / [320., 18., 75.][cue]).min(1.);
            let tail = ((len - 1 - i) as f32 / 950.).min(1.);
            0.86 * x.tanh() * attack * tail
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_charge_strike_and_impact_per_orbit() {
        let mut sound = StormSound::default();
        let mut hits = Vec::new();
        for frame in 0..1200 {
            let form = Form::film(frame as f32 / 60.).0;
            hits.extend(sound.cues(form).map(|cue| (frame, cue)));
            assert!(sound.cues(form).is_empty());
        }
        assert_eq!(hits, [(54, 0), (86, 1), (94, 2)]);
        assert_eq!(sound.cues(Form::Awaken(0.7)), 0..3);
    }

    #[test]
    fn clips_are_audible_and_cut_at_zero() {
        for i in 0..3 {
            let samples = render(i);
            assert_eq!(samples[0], 0.);
            assert_eq!(samples[samples.len() - 1], 0.);
            assert!(samples.iter().all(|x| x.is_finite() && x.abs() < 0.87));
            assert!(samples.iter().any(|x| x.abs() > 0.2));
        }
    }
}
