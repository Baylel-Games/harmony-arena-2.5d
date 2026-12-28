//! Rampage foley. The charge animation calls step at each planted knuckle.
//! The one-shots overlap, so a wall stop never leaves a looping rush behind.
use std::{f32::consts::TAU, sync::OnceLock};
use crate::roster::StormSink;
use susuki::sound::{Clip, Filter, Noise, RATE};
#[cfg(test)]
use susuki::sound::Sound;

const HZ: f32 = RATE as f32;

#[derive(Clone, Copy, PartialEq)]
enum Cue {
    Drive,
    Left,
    Right,
    Shoulder,
    Brake,
}
use Cue::*;
const CUES: [Cue; 5] = [Drive, Left, Right, Shoulder, Brake];

#[derive(Clone, Default)]
pub(super) struct RampageSound {
    pending: [bool; CUES.len()],
}

impl RampageSound {
    pub(super) fn preload() {
        for cue in CUES {
            clip(cue);
        }
    }

    pub(super) fn start(&mut self) {
        self.pending[Drive as usize] = true;
    }

    pub(super) fn step(&mut self, left: bool) {
        self.pending[Left as usize] = left;
        self.pending[Right as usize] = !left;
    }

    pub(super) fn hit(&mut self) {
        // Two enemies caught by the same shoulder give one solid contact.
        self.pending[Shoulder as usize] = true;
    }

    pub(super) fn brake(&mut self) {
        self.pending[Left as usize] = false;
        self.pending[Right as usize] = false;
        self.pending[Brake as usize] = true;
    }

    pub(super) fn play(&mut self, sound: &impl StormSink) {
        for cue in CUES {
            let i = cue as usize;
            if std::mem::take(&mut self.pending[i]) {
                let gain = [0.61, 0.46, 0.46, 0.69, 0.54][i];
                let pan = [0., -0.22, 0.22, 0., 0.06][i];
                sound.play(clip(cue), gain, pan, 1.);
            }
        }
    }
}

fn clip(cue: Cue) -> &'static Clip {
    static BANK: [OnceLock<Clip>; CUES.len()] = [const { OnceLock::new() }; CUES.len()];
    BANK[cue as usize].get_or_init(|| render(cue))
}

fn band(filter: &mut Filter, x: f32, hz: f32) -> f32 {
    filter.step(x, hz, 0.85)[1] * (HZ / (hz * TAU)).sqrt()
}

// A blunt contact starts with a bright skin slap, followed by a much
// lower chest or stone resonance as the weight comes down on the joint.
fn weight(t: f32, x: f32, hz: f32, decay: f32, cavity: &mut Filter) -> f32 {
    let phase = TAU * (hz * t + 1.94 * (1. - (-84. * t).exp()));
    let rumble = band(cavity, x, 2.45 * hz);
    (phase.sin() + 0.37 * (2.12 * phase).sin() + 0.86 * rumble) * (-decay * t).exp()
}

fn render(cue: Cue) -> Clip {
    let frames = [24, 11, 11, 21, 24][cue as usize];
    let len = frames * RATE as usize / 60;
    let mut out = Vec::with_capacity(len);
    let mut rng = Noise(0xced3_7a50 ^ (cue as u32 * 0x10b9_f30b));
    let [mut low, mut mid, mut high, mut air] = [Filter::default(); 4];
    let (mut phase, mut drift) = (0_f32, 0_f32);
    for i in 0..len {
        let t = i as f32 / HZ;
        let u = i as f32 / len as f32;
        let x = rng.next();
        let snap = |at: f32| (-(t - at).abs() * 310.).exp();
        let sample = match cue {
            Drive => {
                // A short double grunt. Alternate strong and weak throat
                // pulses through two jaw resonances as the mouth opens.
                let swell = |at: f32, span: f32| (-((t - at) / span).powi(2)).exp();
                let open = 0.81 * swell(0.048, 0.046) + swell(0.189, 0.079);
                drift += (x - drift) * 0.012;
                phase += TAU * (69. + 38. * open - 21. * u + 145. * drift) / HZ;
                let pulse = phase.sin().max(0.).powi(6) * (1. + 0.43 * (phase * 0.51).sin());
                let throat = pulse + 0.34 * x;
                let chest = mid.step(throat, 214. + 155. * open, 0.36)[1];
                let jaw = high.step(throat, 649. + 270. * open, 0.32)[1];
                let wind = band(&mut air, rng.next(), 127. + 670. * u);
                0.61 * weight(t, x, 69., 27., &mut low)
                    + open * (1.74 * chest + 0.79 * jaw)
                    + 0.68 * swell(0.236, 0.092) * wind
            }
            Left | Right => {
                let hz = if cue == Left { 72. } else { 83. };
                let pad = band(&mut mid, x, hz * 9.) * (snap(0.) + 0.8 * snap(0.012));
                let wind = band(&mut air, rng.next(), 680. - 485. * u);
                let rush = (t * 64.).min(1.) * (1. - u);
                weight(t, x, hz, 27., &mut low) + 1.4 * pad + 0.77 * rush * wind
            }
            Shoulder => {
                let skin = band(&mut high, x, 1520.);
                let slap = (1.63 * skin + 0.36 * x) * (snap(0.002) + 0.79 * snap(0.010));
                let body = band(&mut mid, x, 376.) * (-33. * t).exp();
                1.25 * weight(t, x, 53., 14., &mut low) + slap + body
            }
            Brake => {
                // A pair of dragging knuckles. The scrape loses treble as
                // the body stops, then the last loose stones settle.
                let grit = band(&mut high, x, 640. + 3110. * (1. - u).powi(3));
                let drag = band(&mut mid, x, 460. - 296. * u);
                let scrape = (0.92 * drag + 0.51 * grit) * (1. - t * 4.7).max(0.);
                let chips = grit * (snap(0.042) + 0.66 * snap(0.138) + 0.43 * snap(0.254));
                let stop = if t >= 0.127 {
                    0.82 * weight(t - 0.127, x, 61., 19., &mut low)
                } else {
                    0.
                };
                scrape + chips + stop
            }
        };
        let fade = (i as f32 / 12.).min(1.) * ((len - 1 - i) as f32 / 780.).min(1.);
        out.push(sample.tanh() * 0.82 * fade);
    }
    out.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn brake_replaces_a_late_step_but_keeps_the_shoulder_contact() {
        let mut s = RampageSound::default();
        let mut audio = Sound::default();
        s.start();
        s.step(true);
        assert_eq!(s.pending, [true, true, false, false, false]);
        s.play(&mut audio);
        s.step(false);
        assert!(s.pending[Right as usize]);
        s.hit();
        s.hit();
        s.brake();
        assert_eq!(s.pending, [false, false, false, true, true]);
        s.play(&mut audio);
        assert_eq!(s.pending, [false; CUES.len()]);
    }

    #[test]
    fn each_cue_attacks_in_the_first_frame_and_fades_without_clipping() {
        RampageSound::preload();
        for cue in CUES {
            let samples = clip(cue);
            assert_eq!((samples[0], samples[samples.len() - 1]), (0., 0.));
            assert!(samples.iter().all(|s| s.is_finite() && s.abs() <= 0.82));
            assert!(samples[..RATE as usize / 60].iter().any(|s| s.abs() > 0.25));
            assert!(std::ptr::eq(samples, clip(cue)));
        }
        assert_ne!(clip(Left), clip(Right));
    }
}
