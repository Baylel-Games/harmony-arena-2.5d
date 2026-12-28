//! Silver Storm plays foley at pose markers. For the picker, run the same
//! events into a cached stereo clip without starting a fight or a device.
use super::{brace_sound::BraceSound, grab_sound::GrabSound, rampage_sound::RampageSound};
use crate::boran::{
    clap, clap_sound::ClapSound, cry, cry_sound::CrySound, fists_sound::FistSound,
    leap_sound::LeapSound, primal, storm_sound::StormSound, Form,
};
use crate::roster::{B, C, E, JUMP, L, Q, R, SHIFT};
use std::{cell::RefCell, f32::consts::FRAC_PI_4, sync::OnceLock};
use susuki::sound::{Clip, Sound, RATE};

pub(crate) trait StormSink {
    fn play(&self, clip: &Clip, gain: f32, pan: f32, rate: f32);
}
impl StormSink for Sound {
    fn play(&self, clip: &Clip, gain: f32, pan: f32, rate: f32) {
        Sound::play(self, clip, gain, pan, rate);
    }
}

#[derive(Default)]
struct Preview {
    offset: usize,
    stereo: RefCell<[Vec<f32>; 2]>,
}

impl Preview {
    fn at(&mut self, frame: f32) -> &Self {
        self.offset = (frame * RATE as f32 / 60.).round() as usize;
        self
    }
}
impl StormSink for Preview {
    fn play(&self, clip: &Clip, gain: f32, pan: f32, rate: f32) {
        // All of this rig's gestures are locked to their original pose rate.
        debug_assert_eq!(rate, 1.);
        let (right, left) = ((pan + 1.) * FRAC_PI_4).sin_cos();
        for (samples, weight) in self.stereo.borrow_mut().iter_mut().zip([left, right]) {
            samples.resize(samples.len().max(self.offset + clip.len()), 0.);
            for (dst, src) in samples[self.offset..].iter_mut().zip(clip.iter()) {
                *dst += weight * gain * src;
            }
        }
    }
}

fn render(slot: usize) -> [Clip; 2] {
    let mut p = Preview::default();
    match slot {
        L => {
            let mut cue = FistSound::default();
            cue.swing(0, false);
            cue.play(&p);
            cue.hit(0, false);
            cue.play(p.at(9.));
        }
        B => {
            let mut cue = ClapSound::default();
            cue.start(false);
            cue.play(&p);
            cue.impact();
            cue.play(p.at(clap::CONTACT));
        }
        C => {
            let mut cue = LeapSound::default();
            cue.start(false);
            cue.play(&p);
            cue.launch();
            cue.play(p.at(primal::LAUNCH));
            cue.land();
            cue.play(p.at(primal::LAND));
        }
        Q => {
            let mut cue = CrySound::default();
            for frame in [0., cry::BEATS[0], cry::BEATS[1], cry::BEATS[2], cry::ROAR] {
                cue.update(Some(frame), false, p.at(frame));
            }
        }
        E => {
            let mut cue = GrabSound::default();
            cue.start();
            cue.play(&p);
            cue.catch();
            cue.play(p.at(14.));
            cue.windup();
            cue.play(p.at(32.));
            cue.release();
            cue.play(p.at(46.));
            cue.impact();
            cue.play(p.at(64.));
        }
        R => {
            let mut cue = StormSound::default();
            for t in [0., crate::boran::storm::STRIKE, crate::boran::blast::IMPACT] {
                cue.update(Form::Awaken(t), p.at(t * 60.));
            }
        }
        SHIFT => {
            let mut cue = RampageSound::default();
            cue.start();
            cue.play(&p);
            for f in [10., 23., 36.] {
                cue.step(true);
                cue.play(p.at(f));
                cue.step(false);
                cue.play(p.at(f + 6.5));
            }
            cue.brake();
            cue.play(p.at(49.));
        }
        JUMP => {
            let mut cue = BraceSound::default();
            cue.jump();
            cue.play(&p);
            cue.vault();
            cue.play(p.at(16.));
            cue.land(true);
            cue.play(p.at(46.));
        }
        _ => unreachable!("only bound abilities have auditions"),
    }
    let channels = p.stereo.into_inner();
    let peak = channels.iter().flatten().map(|s| s.abs()).fold(0., f32::max);
    let scale = (0.72 / peak.max(0.001)).min(1.5);
    channels.map(|mut samples| {
        samples.iter_mut().for_each(|s| *s *= scale);
        Clip::from(samples)
    })
}

pub(in crate::roster) fn play(sound: &Sound, slot: usize) {
    static BANK: [OnceLock<[Clip; 2]>; 8] = [const { OnceLock::new() }; 8];
    let pair = BANK[slot].get_or_init(|| render(slot));
    // The pair is already peak-normalized. Match the in-game gesture level.
    sound.play(&pair[0], 0.30, -1., 1.);
    sound.play(&pair[1], 0.30, 1., 1.);
}

#[test]
fn silver_storm_picker_plays_all_eight_gestures_with_audible_contact_and_finite_tails() {
    let mut signatures = Vec::new();
    for slot in 0..8 {
        let pair = render(slot);
        assert_eq!(pair[0].len(), pair[1].len());
        assert!(pair[0].len() <= RATE as usize * 2);
        let mut signature = 0.;
        for channel in pair {
            assert!(channel.iter().all(|s| s.is_finite() && s.abs() <= 0.721));
            let energy = |slice: &[f32]| slice.iter().map(|s| s * s).sum::<f32>();
            assert!(energy(&channel[..RATE as usize / 5]) > 0.001);
            assert!(energy(&channel[channel.len() / 2..]) > 0.001);
            signature += energy(&channel);
        }
        assert!(!signatures.contains(&signature));
        signatures.push(signature);
    }
}
