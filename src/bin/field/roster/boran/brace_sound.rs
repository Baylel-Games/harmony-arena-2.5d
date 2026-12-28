//! One-shot foley driven by the two actual contact clocks. A normal landing
//! is soft, the vault landing has a second palm slap and a low electric tail.
use std::{
    f32::consts::{PI, TAU},
    sync::OnceLock,
};
use crate::roster::StormSink;
use susuki::sound::{Clip, Filter, Noise, RATE};
#[cfg(test)]
use susuki::sound::Sound;

const HZ: f32 = RATE as f32;

#[derive(Clone, Copy, PartialEq)]
enum Cue {
    Jump,
    Vault,
    Feet,
    Fists,
}
use Cue::*;
const CUES: [Cue; 4] = [Jump, Vault, Feet, Fists];

#[derive(Default, Clone)]
pub(super) struct BraceSound {
    gesture: Option<Cue>,
}

impl BraceSound {
    pub(super) fn preload() {
        for cue in CUES {
            clip(cue);
        }
    }

    pub(super) fn jump(&mut self) {
        self.gesture = Some(Jump);
    }
    pub(super) fn vault(&mut self) {
        self.gesture = Some(Vault);
    }
    pub(super) fn land(&mut self, braced: bool) {
        self.gesture = Some(if braced { Fists } else { Feet });
    }
    pub(super) fn play(&mut self, sound: &impl StormSink) {
        if let Some(cue) = self.gesture.take() {
            let gain = [0.50, 0.63, 0.46, 0.71][cue as usize];
            sound.play(clip(cue), gain, 0., 1.);
        }
    }
}

fn clip(cue: Cue) -> &'static Clip {
    static BANK: [OnceLock<Clip>; CUES.len()] = [const { OnceLock::new() }; CUES.len()];
    BANK[cue as usize].get_or_init(|| render(cue))
}

fn render(cue: Cue) -> Clip {
    let len = [17, 30, 18, 33][cue as usize] * RATE as usize / 60;
    let mut rng = Noise(0x71af_e6c2 ^ (cue as u32 * 0x0ca9_3bb1));
    let [mut body, mut wind, mut crack] = [Filter::default(); 3];
    let mut out = Vec::with_capacity(len);
    for i in 0..len {
        let t = i as f32 / HZ;
        let u = i as f32 / len as f32;
        let x = rng.next();
        let band =
            |filter: &mut Filter, hz: f32| filter.step(x, hz, 0.78)[1] * (HZ / (hz * TAU)).sqrt();
        let slap = |at: f32| (-(t - at).abs() * 260.).exp();
        let thud = |hz: f32, decay: f32| {
            let p = TAU * (hz * t + 2.45 * (1. - (-83. * t).exp()));
            (p.sin() + 0.31 * (p * 1.94).sin()) * (-t * decay).exp()
        };
        let sample = match cue {
            Jump => {
                let grip = band(&mut body, 337.) * (slap(0.005) + 0.76 * slap(0.038));
                let lift = band(&mut wind, 185. + 730. * u);
                0.95 * thud(74., 31.) + 1.44 * grip + lift * (u * PI).sin().powi(2)
            }
            Vault => {
                let jet = band(&mut wind, 210. + 1300. * (u * PI).sin().powi(2));
                let spark = band(&mut crack, 3650.) * (slap(0.048) + slap(0.101));
                0.9 * thud(93., 22.) + (0.25 + 1.1 * (u * PI).sin()) * jet + 0.97 * spark
            }
            Feet => {
                let grit = band(&mut wind, 917.) * (slap(0.004) + 0.78 * slap(0.031));
                thud(66., 21.) + grit + band(&mut body, 187.) * (-16. * t).exp()
            }
            Fists => {
                let palms = band(&mut wind, 1230.) * (slap(0.002) + 0.94 * slap(0.014));
                let stone = band(&mut body, 143. - 60. * u) * (-7. * t).exp();
                let arcs = band(&mut crack, 3170. - 1640. * u)
                    * (slap(0.026) + 0.86 * slap(0.059) + 0.52 * slap(0.147) + 0.31 * slap(0.273));
                1.42 * thud(49., 12.) + 1.82 * palms + 1.34 * stone + arcs
            }
        };
        let fade = (i as f32 / 12.).min(1.) * ((len - 1 - i) as f32 / 480.).min(1.);
        out.push(sample.tanh() * 0.82 * fade);
    }
    out.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vault_and_ordinary_landings_use_distinct_cues() {
        let mut s = BraceSound::default();
        let mut mixer = Sound::default();
        s.vault();
        assert!(s.gesture == Some(Vault));
        s.play(&mut mixer);
        assert!(s.gesture.is_none());
        s.land(true);
        assert!(s.gesture == Some(Fists));
        s.land(false);
        assert!(s.gesture == Some(Feet));
    }

    #[test]
    fn cached_brace_cues_fade_and_the_vault_ends_on_the_plant() {
        BraceSound::preload();
        assert_eq!(clip(Vault).len(), 30 * RATE as usize / 60);
        for cue in CUES {
            let sound = clip(cue);
            assert!(std::ptr::eq(sound, clip(cue)));
            assert_eq!(sound[0], 0.);
            assert_eq!(sound[sound.len() - 1], 0.);
            assert!(sound.iter().all(|x| x.is_finite() && x.abs() <= 0.82));
            assert!(sound[..RATE as usize / 60].iter().any(|x| x.abs() > 0.25));
        }
    }
}
