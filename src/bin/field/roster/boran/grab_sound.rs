//! Primal Grab foley follows the hand, the throw and the victim's collision.
//! Keep the hold silent so either a quick recast or a long aim sounds natural.
use std::{f32::consts::TAU, sync::OnceLock};
use crate::roster::StormSink;
use susuki::sound::{Clip, Filter, Noise, RATE};
#[cfg(test)]
use susuki::sound::Sound;

const HZ: f32 = RATE as f32;
const WINDUP: usize = 14;

#[derive(Clone, Copy)]
enum Cue {
    Reach,
    Catch,
    Windup,
    Release,
    Miss,
    Impact,
}
use Cue::*;

// Several simulation ticks can land in one audio callback. Preserve a throw
// and its close-range impact, but don't play a skipped windup over its hit.
#[derive(Clone, Default)]
pub(super) struct GrabSound {
    pending: [bool; 6],
}

impl GrabSound {
    pub(super) fn start(&mut self) {
        self.pending[Reach as usize] = true;
    }

    pub(super) fn catch(&mut self) {
        self.pending[Reach as usize] = false;
        self.pending[Catch as usize] = true;
    }

    pub(super) fn windup(&mut self) {
        self.pending[Windup as usize] = true;
    }

    pub(super) fn release(&mut self) {
        self.pending[Windup as usize] = false;
        self.pending[Release as usize] = true;
    }

    pub(super) fn miss(&mut self) {
        self.pending[Reach as usize] = false;
        self.pending[Miss as usize] = true;
    }

    pub(super) fn impact(&mut self) {
        self.pending[Impact as usize] = true;
    }

    pub(super) fn play(&mut self, audio: &impl StormSink) {
        static BANK: [OnceLock<Clip>; 6] = [const { OnceLock::new() }; 6];
        for cue in [Reach, Catch, Windup, Release, Miss, Impact] {
            let i = cue as usize;
            if !std::mem::take(&mut self.pending[i]) {
                continue;
            }
            let gain = [0.48, 0.74, 0.55, 0.67, 0.37, 0.77][i];
            let pan = [-0.12, -0.07, -0.16, 0.12, 0.2, 0.][i];
            audio.play(BANK[i].get_or_init(|| render(cue)), gain, pan, 1.);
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

fn band(filter: &mut Filter, x: f32, hz: f32) -> f32 {
    filter.step(x, hz, 0.9)[1] * (HZ / (hz * TAU)).sqrt()
}

// Loose shackles close in quick succession, then one last link swings back.
fn links(out: &mut [f32], rng: &mut Noise, at: f32, gain: f32) {
    for (delay, level) in [(0., 0.74), (0.014, 1.), (0.024, 0.66), (0.079, 0.38)] {
        let hz = 952. + 206. * rng.next();
        layer(out, at + delay, 0.085, |t| {
            let p = TAU * hz * t;
            let brass = p.sin() + 0.54 * (1.73 * p).sin() + 0.38 * (3.17 * p).sin();
            gain * level
                * (t * 4400.).min(1.)
                * (brass * (-58. * t).exp() + rng.next() * (-309. * t).exp())
        });
    }
}

// An uneven throat pulse excites two moving resonances. Let the breath
// break up as the jaw opens, then drop in pitch when the arm lets go.
fn grunt(out: &mut [f32], rng: &mut Noise, at: f32, span: f32, gain: f32) {
    let (mut chest, mut jaw) = (Filter::default(), Filter::default());
    let (mut phase, mut drift) = (0_f32, 0_f32);
    layer(out, at, span, |t| {
        let u = t / span;
        let air = rng.next();
        drift += (air - drift) * 0.009;
        let open = (TAU * 0.5 * u.sqrt()).sin();
        phase += TAU * (68. + 32. * open - 21. * u + 145. * drift) / HZ;
        let pulse = (phase.sin().max(0.)).powi(5);
        let throat = pulse * (0.72 + 0.31 * (phase * 0.49).sin()) + 0.32 * air;
        let low = chest.step(throat, 256. + 142. * open, 0.38)[1];
        let rasp = jaw.step(throat, 714. + 287. * open, 0.30)[1];
        gain * open * (1.36 * low + 0.67 * rasp)
    });
}

fn rush(out: &mut [f32], rng: &mut Noise, peak: f32, width: f32, gain: f32) {
    let (mut air, mut fur) = (Filter::default(), Filter::default());
    layer(out, 0., peak + width * 3., |t| {
        let u = (t - peak) / width;
        let level = gain * (-u * u).exp();
        let hz = 445. - 175. * u.clamp(-1., 1.);
        let x = rng.next();
        level * (band(&mut air, x, hz) + 0.38 * band(&mut fur, x, hz * 3.2))
    });
}

fn thump(out: &mut [f32], rng: &mut Noise, hz: f32, tail: f32) {
    let (mut palm, mut body) = (Filter::default(), Filter::default());
    layer(out, 0., tail * 6., |t| {
        let x = rng.next();
        let snap = |at: f32| (-(t - at).abs() * 358.).exp();
        let slap = band(&mut palm, x, 1610.) * (snap(0.) + 0.84 * snap(0.007) + 0.53 * snap(0.017));
        let pressure = TAU * (hz * t + 2.12 * (1. - (-68. * t).exp()));
        let cavity = band(&mut body, x, hz * 2.34);
        1.72 * slap + (pressure.sin() + cavity) * (-t / tail).exp()
    });
}

fn render(cue: Cue) -> Clip {
    let frames = [WINDUP, 24, WINDUP, 26, 19, 39][cue as usize];
    let mut out = vec![0.; frames * RATE as usize / 60];
    let mut rng = Noise(0x5ca7_602f ^ cue as u32);
    match cue {
        Reach => {
            links(&mut out, &mut rng, 0.012, 0.19);
            grunt(&mut out, &mut rng, 0., 0.19, 0.76);
            rush(&mut out, &mut rng, 0.186, 0.044, 1.24);
        }
        Catch => {
            thump(&mut out, &mut rng, 91., 0.049);
            links(&mut out, &mut rng, 0.042, 0.24);
            grunt(&mut out, &mut rng, 0.057, 0.233, 1.03);
        }
        Windup => {
            rush(&mut out, &mut rng, 0.046, 0.046, 0.76);
            links(&mut out, &mut rng, 0.072, 0.22);
            grunt(&mut out, &mut rng, 0.068, 0.18, 1.25);
        }
        Release => {
            rush(&mut out, &mut rng, 0.032, 0.084, 1.75);
            links(&mut out, &mut rng, 0.022, 0.32);
            grunt(&mut out, &mut rng, 0., 0.30, 0.95);
        }
        Miss => {
            rush(&mut out, &mut rng, 0.013, 0.057, 1.);
            links(&mut out, &mut rng, 0.104, 0.15);
        }
        Impact => {
            thump(&mut out, &mut rng, 48., 0.113);
            for i in 0..8 {
                let at = 0.019 + 0.026 * i as f32 + 0.009 * rng.next();
                let hz = 1020. + 632. * rng.next();
                let mut grit = Filter::default();
                layer(&mut out, at, 0.08, |t| {
                    band(&mut grit, rng.next(), hz) * (-68. * t - 7. * at).exp()
                });
            }
        }
    }
    let last = out.len() - 1;
    for (i, v) in out.iter_mut().enumerate() {
        let fade = (i as f32 / 12.).min(1.) * ((last - i) as f32 / 800.).min(1.);
        *v = 0.82 * v.tanh() * fade;
    }
    out.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn close_hits_keep_the_throw_but_drain_once() {
        let mut s = GrabSound::default();
        s.start();
        s.catch();
        s.windup();
        s.release();
        s.impact();
        s.impact();
        assert_eq!(s.pending, [false, true, false, true, false, true]);
        s.play(&mut Sound::default());
        assert_eq!(s.pending, [false; 6]);
        s.start();
        s.miss();
        assert_eq!(s.pending, [false, false, false, false, true, false]);
    }

    #[test]
    fn foley_is_bounded_and_windups_leave_space_for_contact() {
        for cue in [Reach, Catch, Windup, Release, Miss, Impact] {
            let clip = render(cue);
            assert_eq!((clip[0], clip[clip.len() - 1]), (0., 0.));
            assert!(clip.iter().all(|v| v.is_finite() && v.abs() <= 0.82));
            assert!(clip.iter().any(|v| v.abs() > 0.22));
            if matches!(cue, Reach | Windup) {
                assert_eq!(clip.len(), WINDUP * RATE as usize / 60);
            }
        }
    }
}
