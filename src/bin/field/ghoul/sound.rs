//! Ghoul practice effects. Simulation cues drain through Play::sound, which
//! Susuki calls both for the device and for the --bench --wav recorder.
use std::sync::OnceLock;
use susuki::sound::{Clip, Sound};

/// Keep in the same order as art/ghoul/sound.mjs.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(usize)]
pub(super) enum Cue {
    SwipeLeft,
    SwipeRight,
    Impact,
    Summon,
    Recall,
    Command,
    Punch,
    Root,
    Swarm,
    Blast,
    ShadowIn,
    ShadowOut,
    Jump,
    Land,
    Scream,
    Idle,
    Step,
    Stomp,
    Aura,
}

const COUNT: usize = Cue::Aura as usize + 1;
fn bank() -> &'static [Clip; COUNT] {
    static BANK: OnceLock<[Clip; COUNT]> = OnceLock::new();
    BANK.get_or_init(|| {
        let mut bytes: &[u8] = include_bytes!("../../../../assets/ghoul/sound.pcm");
        let clips = std::array::from_fn(|_| {
            let size = u32::from_le_bytes(bytes[..4].try_into().unwrap()) as usize;
            let (raw, next) = bytes[4..].split_at(size);
            bytes = next;
            let (samples, tail) = raw.as_chunks::<2>();
            assert!(tail.is_empty() && !samples.is_empty());
            samples
                .iter()
                .map(|pair| i16::from_le_bytes(*pair) as f32 / 32768.)
                .collect()
        });
        assert!(bytes.is_empty());
        clips
    })
}

#[derive(Default)]
pub(super) struct Sounds {
    // At most one of each cue per rendered frame. Cleaving a group or
    // detonating ten imps together cannot consume all 24 Susuki voices.
    pending: [Option<f32>; COUNT],
    takes: [usize; COUNT],
}

impl Sounds {
    pub(super) fn play(&mut self, cue: Cue) {
        let pan = match cue {
            Cue::SwipeLeft => -0.19,
            Cue::SwipeRight => 0.19,
            Cue::Punch | Cue::Stomp => 0.16,
            _ => 0.,
        };
        self.pan(cue, pan);
    }

    pub(super) fn pan(&mut self, cue: Cue, pan: f32) {
        let slot = &mut self.pending[cue as usize];
        let pan = pan.clamp(-1., 1.);
        *slot = Some(slot.map_or(pan, |prev| (prev + pan) * 0.5));
    }

    pub(super) fn flush(&mut self, audio: &Sound) {
        for (i, pending) in self.pending.iter_mut().enumerate() {
            let Some(pan) = pending.take() else { continue };
            // Pitch variation only for point events. Casts with a delayed
            // eruption or a held scream must stay locked to animation time.
            let speed = if [
                Cue::Impact,
                Cue::Punch,
                Cue::Blast,
                Cue::Jump,
                Cue::Step,
                Cue::Stomp,
                Cue::Land,
                Cue::Idle,
            ]
            .iter()
            .any(|c| *c as usize == i)
            {
                let speed = [1., 0.926, 1.042, 0.961][self.takes[i]];
                self.takes[i] = (self.takes[i] + 1) % 4;
                speed
            } else {
                1.
            };
            audio.play(&bank()[i], 0.87, pan, speed);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ghoul_effects_have_safe_levels_and_quiet_cuts() {
        for clip in bank() {
            assert!(clip.iter().all(|v| v.is_finite() && v.abs() < 0.87));
            assert!(clip.iter().any(|v| v.abs() > 0.02));
            assert_eq!(clip[0], 0.);
            assert_eq!(clip[clip.len() - 1], 0.);
        }
        assert_eq!(bank()[Cue::Scream as usize].len(), 44_100 * 265 / 100);
    }

    #[test]
    fn simultaneous_imp_hits_share_one_voice() {
        let mut s = Sounds::default();
        for _ in 0..10 {
            s.play(Cue::Blast);
        }
        s.play(Cue::Impact);
        assert_eq!(s.pending.iter().flatten().count(), 2);
        s.flush(&Sound::default());
        assert!(s.pending.iter().all(Option::is_none));
    }
}
