//! Fire the pressure wave on the hand contact marker, even on a miss.
use std::{f32::consts::TAU, sync::OnceLock};
use crate::roster::StormSink;
use susuki::sound::{Clip, Filter, Noise, RATE};
#[cfg(test)]
use susuki::sound::Sound;

const HZ: f32 = RATE as f32;
const WINDUP: usize = 19;

#[derive(Clone, Copy)]
enum Cue {
    Open,
    Clap,
}

#[derive(Default, Clone)]
pub(crate) struct ClapSound {
    pending: Option<Cue>,
    charged: bool,
}

impl ClapSound {
    pub(crate) fn start(&mut self, charged: bool) {
        self.charged = charged;
        self.pending = Some(Cue::Open);
    }

    pub(crate) fn impact(&mut self) {
        // A frame spanning the whole windup should only play the clap.
        self.pending = Some(Cue::Clap);
    }

    pub(crate) fn play(&mut self, audio: &impl StormSink) {
        static BANK: [OnceLock<[Clip; 2]>; 4] = [const { OnceLock::new() }; 4];
        let Some(cue) = self.pending.take() else {
            return;
        };
        let slot = cue as usize + 2 * usize::from(self.charged);
        let pair = BANK[slot].get_or_init(|| render(cue, self.charged));
        let gain = match cue {
            Cue::Open => 0.43,
            Cue::Clap => 0.68,
        };
        audio.play(&pair[0], gain, -1., 1.);
        audio.play(&pair[1], gain, 1., 1.);
    }
}

// Equalize the energy of narrow bass and broad high-frequency noise bands.
fn band(filter: &mut Filter, x: f32, hz: f32) -> f32 {
    filter.step(x, hz, 1.)[1] * (HZ / (hz * TAU)).sqrt()
}

fn render(cue: Cue, charged: bool) -> [Clip; 2] {
    let frames = match cue {
        Cue::Open => WINDUP,
        Cue::Clap => 63,
    };
    let len = frames * RATE as usize / 60;
    let scale = if charged { 0.84 } else { 1. };
    // Both ears get the same palm contact and low end. The swishing arms,
    // travelling wave and reflections spread out independently.
    let mut core = Noise(0xc15a_94e3);
    let mut sides = [Noise(0x467c_a1f2), Noise(0x8946_bd7c)];
    let mut chest = Filter::default();
    let mut skin = Filter::default();
    let mut air = [Filter::default(); 2];
    let mut roll = [Filter::default(); 2];
    let mut pair = [Vec::with_capacity(len), Vec::with_capacity(len)];
    for i in 0..len {
        let t = i as f32 / HZ;
        let u = i as f32 / len as f32;
        let noise = core.next();
        let fade = (i as f32 / 12.).min(1.) * ((len - 1 - i) as f32 / 870.).min(1.);
        let samples: [f32; 2] = match cue {
            Cue::Open => {
                // Open the arms, pause, then rush inward and leave a brief
                // pocket of silence just before the palms meet.
                let swell = |center: f32, width: f32| (-((u - center) / width).powi(2)).exp();
                let open = swell(0.28, 0.17);
                let close = swell(0.86, 0.10);
                let low = band(&mut chest, noise, scale * (106. + 126. * close));
                let hiss = band(&mut skin, noise, 1800. + 2500. * u * u);
                std::array::from_fn(|s| {
                    let hz = scale * (650. - 320. * open + 790. * close);
                    let wind = band(&mut air[s], sides[s].next(), hz);
                    (0.46 * open + close) * (low + 0.64 * wind) + (0.13 + 0.18 * u) * hiss * close
                })
            }
            Cue::Clap => {
                // The heels of the palms seal first, then the fingers slap.
                let snap = |at: f32| (-(t - at).abs() * 340.).exp();
                let skin = band(&mut skin, noise, 1320. * scale);
                let slap = (1.45 * skin + 0.72 * noise)
                    * (snap(0.) + 0.81 * snap(0.006) + 0.58 * snap(0.014));
                let phase = TAU * scale * (49. * t + 2.92 * (1. - (-53. * t).exp()));
                let pressure = (phase.sin() + 0.31 * (2.1 * phase).sin()) * (-9. * t).exp();
                let body = band(&mut chest, noise, 179. * scale) * (-17. * t).exp();
                let front = (t / 0.3).min(1.);
                std::array::from_fn(|s| {
                    let x = sides[s].next();
                    let delay = [0.048, 0.067][s];
                    let crack = snap(delay)
                        + 0.64 * snap(delay + 0.013)
                        + if charged {
                            snap(0.14 - delay * 0.5)
                        } else {
                            0.
                        };
                    let rush = band(&mut air[s], x, 240. + 1550. * (1. - front).powi(2));
                    let thunder = band(&mut roll[s], x, scale * (88. - 28. * front));
                    let tail = (t * 21.).min(1.) * (-4.2 * t).exp();
                    slap + pressure
                        + body
                        + 0.54 * crack * x
                        + (thunder + rush * (1. - front)) * tail
                })
            }
        };
        for (channel, sample) in pair.iter_mut().zip(samples) {
            channel.push(sample.tanh() * fade * 0.86);
        }
    }
    pair.map(Clip::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clap_overrides_a_skipped_windup_and_plays_once() {
        let mut sound = ClapSound::default();
        sound.start(true);
        sound.impact();
        assert!(matches!(sound.pending, Some(Cue::Clap)));
        assert!(sound.charged);
        sound.play(&mut Sound::default());
        assert!(sound.pending.is_none());
    }

    #[test]
    fn each_form_has_a_clean_attack_and_wide_thunder_tail() {
        let frame = RATE as usize / 60;
        for charged in [false, true] {
            for cue in [Cue::Open, Cue::Clap] {
                let pair = render(cue, charged);
                for clip in &pair {
                    assert_eq!((clip[0], clip[clip.len() - 1]), (0., 0.));
                    assert!(clip.iter().all(|v| v.is_finite() && v.abs() <= 0.86));
                    match cue {
                        Cue::Open => assert_eq!(clip.len(), WINDUP * frame),
                        Cue::Clap => assert!(clip[..frame].iter().any(|v| v.abs() > 0.6)),
                    }
                }
                let start = if matches!(cue, Cue::Clap) {
                    18 * frame
                } else {
                    0
                };
                assert!(pair[0][start..]
                    .iter()
                    .zip(&pair[1][start..])
                    .any(|(l, r)| (l - r).abs() > 0.04));
            }
        }
    }
}
