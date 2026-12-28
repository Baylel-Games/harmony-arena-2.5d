//! War Cry follows the pose clock, including the running entry. The roar
//! opens after the third beat and its reflections outlive the recovery pose.
use super::cry::{BEATS, END, ROAR};
use std::{f32::consts::TAU, sync::OnceLock};
use crate::roster::StormSink;
use susuki::sound::{Clip, Filter, Noise, RATE};

const HZ: f32 = RATE as f32;
const MARKS: [f32; 5] = [0., BEATS[0], BEATS[1], BEATS[2], ROAR];
// Dry gorilla vocal, mono signed 16-bit LE at the mixer rate. The low
// register underneath and the court reflections are produced at runtime.
const VOCAL: &[u8] = include_bytes!("../../../../assets/boran_fists/war-cry.pcm");

fn vocal(i: usize, charged: bool) -> f32 {
    let at = i as f32 * if charged { 0.9 } else { 1. };
    let whole = at as usize;
    let read = |j| {
        let Some([a, b]) = VOCAL.get(2 * j..2 * j + 2) else {
            return 0.;
        };
        i16::from_le_bytes([*a, *b]) as f32 / 32768.
    };
    let a = read(whole);
    a + at.fract() * (read(whole + 1) - a)
}

#[derive(Default, Clone)]
pub(crate) struct CrySound {
    last: Option<usize>,
}

impl CrySound {
    fn cue(&mut self, frame: Option<f32>) -> Option<usize> {
        // A held frame stays silent. After a hitch take the latest gesture
        // only, so missed fist contacts cannot stack on the next downbeat.
        let current = frame.and_then(|f| MARKS.iter().rposition(|&at| f + 0.0001 >= at));
        let previous = std::mem::replace(&mut self.last, current);
        current.filter(|_| current != previous)
    }

    pub(crate) fn update(&mut self, frame: Option<f32>, charged: bool, audio: &impl StormSink) {
        static BANK: [OnceLock<[Clip; 2]>; 10] = [const { OnceLock::new() }; 10];
        let Some(cue) = self.cue(frame) else {
            return;
        };
        let slot = cue + MARKS.len() * usize::from(charged);
        let pair = BANK[slot].get_or_init(|| render(cue, charged));
        let gain = [0.47, 0.64, 0.65, 0.72, 0.76][cue];
        audio.play(&pair[0], gain, -1., 1.);
        audio.play(&pair[1], gain, 1., 1.);
    }
}

fn band(filter: &mut Filter, x: f32, hz: f32) -> f32 {
    filter.step(x, hz, 0.83)[1] * (HZ / (hz * TAU)).sqrt()
}

#[derive(Default)]
struct Voice {
    phase: f32,
    fold: f32,
    jitter: Filter,
    air: Filter,
    tract: [Filter; 3],
}

impl Voice {
    fn roar(&mut self, t: f32, x: f32, scale: f32) -> f32 {
        let release = (END - ROAR) / 60.;
        let jaw = (t / 0.11).min(1.) * (1. - ((t - 0.20) / (release - 0.20)).clamp(0., 1.));
        let jitter = band(&mut self.jitter, x, 28.);
        let air = band(&mut self.air, x, 345.);
        // The slower fold drifts in and out of sync with the main vibration.
        // The asymmetric closure breaks the sound into irregular pulses.
        let hz = scale * (55. + 83. * jaw + 12. * (30. * t).sin() + 10. * jitter);
        self.phase += hz * TAU / HZ;
        self.fold += hz * TAU * (0.41 + 0.09 * (37. * t).sin()) / HZ;
        let low = self.fold.sin();
        let rasp = (self.phase + 0.54 * low + 0.08 * air).sin();
        let pulse = (4.5 * (rasp + 0.4 * low + 0.3 * jitter - 0.48)).tanh();
        let source = pulse + 0.09 * x + 0.19 * air;
        let [chest, throat, mouth] = &mut self.tract;
        let formants = 0.61
            * chest.step(source, scale * (277. + 280. * jaw + 44. * jitter), 0.27)[1]
            + 0.66 * throat.step(source, scale * (850. + 201. * jaw + 48. * jitter), 0.21)[1]
            + 0.32 * mouth.step(source, scale * (1746. + 241. * jaw), 0.34)[1];
        let envelope = (t * 21.).min(1.) * (1. - ((t - release + 0.22) / 0.32).clamp(0., 1.));
        let strain = 0.86 + 0.19 * jitter - 0.15 * (0.4 * self.fold).sin();
        (0.65 * formants + 0.44 * rasp + 0.25 * low + 0.28 * pulse) * strain * envelope
    }
}

fn render(cue: usize, charged: bool) -> [Clip; 2] {
    let frames = match cue {
        0 => BEATS[0],
        1..=3 => 16.,
        _ => END - ROAR + 36.,
    };
    let n = (frames * HZ / 60.).round() as usize;
    let scale = if charged { 0.83 } else { 1. };
    let mut noise = Noise(0x9d37_acf1 ^ (cue as u32 * 0x031a_6521));
    let mut voice = Voice::default();
    let mut filters = [Filter::default(); 4];
    let [wind, grain, bass, shield] = &mut filters;
    let mut pair: [Vec<f32>; 2] = [Vec::with_capacity(n), Vec::with_capacity(n)];
    let mut dc = 0.;
    for i in 0..n {
        let t = i as f32 / HZ;
        let x = noise.next();
        let y = match cue {
            0 => {
                let u = i as f32 / n as f32;
                let breath =
                    band(wind, x, 239. + 318. * u) + 0.48 * band(grain, x, 1440. + 375. * u);
                0.37 * breath * (0.5 * TAU * u).sin().powi(2)
            }
            1..=3 => {
                // Palm slap, then a short hollow resonance. The last strike
                // is deeper and dies away before the mouth fully opens.
                let pitch = [79., 92., 62.][cue - 1] * scale;
                let p = TAU * (pitch * t + 1.53 * (1. - (-68. * t).exp()));
                let body = p.sin() + 0.46 * (2.17 * p).sin() + 0.24 * (3.43 * p).sin();
                let slap = 1.16 * band(wind, x, 982. * scale) + 0.39 * x;
                let knock = band(grain, x, 310. * scale);
                body * (-24. * t).exp()
                    + 1.24 * knock * (-48. * t).exp()
                    + slap * ((-132. * t).exp() + 0.64 * (-310. * (t - 0.008).abs()).exp())
            }
            _ => {
                // Let the shield's diffuse rumble settle under the voice.
                let thunder = band(bass, x, 76. * scale) * (-4. * t).exp();
                let wave = band(wind, x, 300. + 465. * (-14. * t).exp()) * (-9. * t).exp();
                let crack = band(grain, x, 3115.) * (-60. * t).exp();
                let hum = band(shield, x, 124. + 140. * (-3. * t).exp());
                vocal(i, charged) * 1.76
                    + 0.61 * voice.roar(t, x, scale)
                    + 0.36 * thunder
                    + 0.18 * wave
                    + 0.34 * crack
                    + 0.39 * hum * (t * 4.).min(1.) * (-2.44 * t).exp()
            }
        };
        // Remove the bias introduced by vocal fold closure. The initial
        // transient stays central while the two court walls return it late.
        dc += 0.003 * (y - dc);
        let dry = 0.76 * (y - dc).tanh();
        let fade = (i as f32 / 13.).min(1.) * ((n - 1 - i) as f32 / 560.).min(1.);
        for (samples, (a, b)) in pair.iter_mut().zip([(2138, 3950), (2681, 3523)]) {
            let first = if i >= a { samples[i - a] } else { 0. };
            let second = if i >= b { samples[i - b] } else { 0. };
            samples.push((dry + 0.14 * first + 0.085 * second) * fade);
        }
    }
    pair.map(Clip::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn beats_and_roar_fire_once_even_across_fractional_frames() {
        let mut sound = CrySound::default();
        for (i, marker) in MARKS.into_iter().enumerate() {
            assert_eq!(sound.cue(Some(marker + 0.6)), Some(i));
            assert_eq!(sound.cue(Some(marker + 0.6)), None);
        }
        assert_eq!(sound.cue(None), None);
        assert_eq!(sound.cue(Some(0.)), Some(0));
        assert_eq!(sound.cue(Some(ROAR)), Some(4));
    }

    #[test]
    fn contacts_are_audible_and_roar_has_a_stereo_decay() {
        for charged in [false, true] {
            for cue in 0..MARKS.len() {
                let pair = render(cue, charged);
                for clip in &pair {
                    assert_eq!((clip[0], clip[clip.len() - 1]), (0., 0.));
                    assert!(clip.iter().all(|v| v.is_finite() && v.abs() < 1.));
                    assert!(clip.iter().any(|v| v.abs() > 0.17));
                    if (1..=3).contains(&cue) {
                        assert!(clip[..RATE as usize / 60].iter().any(|v| v.abs() > 0.52));
                    }
                }
                if cue == 4 {
                    let tail = ((END - ROAR) * HZ / 60.) as usize;
                    assert!(pair[0][tail..]
                        .iter()
                        .zip(&pair[1][tail..])
                        .any(|(l, r)| (l - r).abs() > 0.015));
                }
            }
        }
    }
}
