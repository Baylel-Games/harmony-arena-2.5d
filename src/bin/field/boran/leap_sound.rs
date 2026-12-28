//! Ground contact and release are animation events, including on an empty landing.
use super::primal::{LAND, LAUNCH};
use std::{f32::consts::TAU, sync::OnceLock};
use crate::roster::StormSink;
use susuki::sound::{Clip, Filter, Noise, RATE};

#[derive(Clone, Copy)]
enum Cue {
    Brace,
    Flight,
    Ground,
}

#[derive(Default, Clone)]
pub(crate) struct LeapSound {
    pending: Option<Cue>,
    charged: bool,
}

impl LeapSound {
    pub(crate) fn start(&mut self, charged: bool) {
        self.charged = charged;
        self.pending = Some(Cue::Brace);
    }

    pub(crate) fn launch(&mut self) {
        self.pending = Some(Cue::Flight);
    }

    pub(crate) fn land(&mut self) {
        self.pending = Some(Cue::Ground);
    }

    pub(crate) fn play(&mut self, audio: &impl StormSink) {
        static BANK: [OnceLock<[Clip; 2]>; 6] = [const { OnceLock::new() }; 6];
        let Some(cue) = self.pending.take() else {
            return;
        };
        let index = cue as usize + 3 * usize::from(self.charged);
        let clips = BANK[index].get_or_init(|| render(cue, self.charged));
        let gain = [0.42, 0.49, 0.74][cue as usize];
        audio.play(&clips[0], gain, -1., 1.);
        audio.play(&clips[1], gain, 1., 1.);
    }
}

fn render(cue: Cue, charged: bool) -> [Clip; 2] {
    let frames = match cue {
        Cue::Brace => LAUNCH,
        Cue::Flight => LAND - LAUNCH,
        Cue::Ground => 65.,
    };
    let hz = RATE as f32;
    let n = (frames * hz / 60.).round() as usize;
    let scale = if charged { 0.83 } else { 1. };
    let mut core = Noise(0xc8cd_451b);
    let mut sides = [Noise(0x921b_cb38), Noise(0x8c74_9d62)];
    let mut chest = Filter::default();
    let mut wind = [Filter::default(); 2];
    let mut grit = [Filter::default(); 2];
    let mut pair = [Vec::with_capacity(n), Vec::with_capacity(n)];
    for i in 0..n {
        let t = i as f32 / hz;
        let u = i as f32 / n as f32;
        let fade = (i as f32 / 10.).min(1.) * ((n - 1 - i) as f32 / 640.).min(1.);
        let pulse = |at: f32, rate: f32| (-rate * (t - at).abs()).exp();
        let band = |f: &mut Filter, x: f32, freq: f32| {
            f.step(x, freq, 0.88)[1] * (hz / (freq * TAU)).sqrt()
        };
        let bass = band(
            &mut chest,
            core.next(),
            scale * (78. + 102. * (-23. * t).exp()),
        );
        for s in 0..2 {
            let noise = sides[s].next();
            let offset = 0.013 * s as f32;
            let grain = band(&mut grit[s], noise, 2150. * scale);
            let air = &mut wind[s];
            let sample = match cue {
                Cue::Brace => {
                    // Stagger the knuckle plants and drag grit into the push.
                    let grip = pulse(0.081 + offset, 103.);
                    let strain = band(air, noise, 225. + 205. * u);
                    (1.45 * bass + 0.52 * grain) * grip
                        + (0.66 * strain + 0.13 * grain) * pulse(0.152, 15.)
                }
                Cue::Flight => {
                    // The air falls quiet at the apex, then rises towards the dive.
                    let push = (-11. * t).exp();
                    let dive = u.powi(5);
                    let rush = band(air, noise, scale * (215. + 660. * push + 1040. * dive));
                    (1.4 * push + 0.81 * dive) * (rush + 0.62 * bass)
                        + grain * (0.48 * pulse(0.018 + offset, 69.) + 0.13 * dive)
                }
                Cue::Ground => {
                    // A shared downward pressure sweep under the stereo stone
                    // fractures. Let the falling fragments outlive the crack.
                    let phase = TAU * scale * (48. * t + 3.6 * (1. - (-41. * t).exp()));
                    let thump = (phase.sin() + 0.37 * (2.16 * phase).sin()) * (-9. * t).exp();
                    let roll = band(air, noise, scale * (126. + 530. * (-26. * t).exp()));
                    let split = pulse(0., 150.) + 0.73 * pulse(0.027 + offset, 87.);
                    let spark = pulse(0.068 + offset, 327.) + pulse(0.091 - offset, 212.);
                    let chips = pulse(0.17 + offset, 81.) + 0.58 * pulse(0.31 - offset, 95.);
                    1.32 * thump
                        + (1.38 * bass + 0.75 * roll) * (-4.65 * t).exp()
                        + (grain + 0.42 * noise) * split
                        + 0.31 * grain * chips
                        + noise * spark * if charged { 1.1 } else { 0.52 }
                }
            };
            pair[s].push(0.84 * fade * sample.tanh());
        }
    }
    pair.map(Clip::from)
}

#[test]
fn flight_tracks_the_pose_clock_and_both_impacts_start_immediately() {
    let frame = RATE as usize / 60;
    for charged in [false, true] {
        for cue in [Cue::Brace, Cue::Flight, Cue::Ground] {
            for clip in render(cue, charged) {
                assert_eq!((clip[0], clip[clip.len() - 1]), (0., 0.));
                assert!(clip.iter().all(|v| v.is_finite() && v.abs() <= 0.84));
                match cue {
                    Cue::Brace => assert_eq!(clip.len(), frame * LAUNCH as usize),
                    Cue::Flight => assert_eq!(clip.len(), frame * (LAND - LAUNCH) as usize),
                    Cue::Ground => assert!(clip[..frame].iter().any(|v| v.abs() > 0.65)),
                }
            }
        }
    }
}
