//! Local cast starts follow the first visible frame. Hits, enemy casts and
//! round results are confirmation-only. The cursor survives replay.
use super::*;
use std::sync::OnceLock;
use susuki::sound::{Clip, Sound};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(usize)]
enum Fx {
    Slice,
    Orb,
    Boom,
    Crack,
    Rush,
    Void,
    Arrow,
    Flurry,
    Punch,
    Cut,
    Beam,
    Brand,
    Blaze,
    Metal,
    Light,
    Ice,
}
use Fx::*;

fn clip(id: Fx) -> &'static Clip {
    // Length-prefixed mono PCM, 44.1 kHz. Cuts of the trailer's original
    // effect stems, trimmed to start just before each transient.
    static BANK: OnceLock<[Clip; 16]> = OnceLock::new();
    &BANK.get_or_init(|| {
        let mut bytes: &[u8] = include_bytes!("../../../../../assets/trailer/duel.pcm");
        let clips = std::array::from_fn(|_| {
            let n = u32::from_le_bytes(bytes[..4].try_into().unwrap()) as usize;
            let (raw, next) = bytes[4..].split_at(n);
            bytes = next;
            let (samples, tail) = raw.as_chunks::<2>();
            assert!(tail.is_empty());
            samples
                .iter()
                .map(|p| i16::from_le_bytes(*p) as f32 / 32768.)
                .collect()
        });
        assert!(bytes.is_empty());
        clips
    })[id as usize]
}

pub(super) fn counts(f: &Field) -> [u32; 8] {
    match f.roster.hero() {
        Scorch => {
            let [q, e, r, b, c, dash, jump] = f.combat.skills.casts.map(|n| n as u32);
            [f.combat.counts.iter().sum(), b, c, q, e, r, dash, jump]
        }
        Kumbaba => f.ward.action_counts(),
        _ => f.roster.a.uses,
    }
}

fn action(hero: Hero, i: usize) -> Fx {
    let bank = match hero {
        Kumbaba => [Slice, Metal, Flurry, Boom, Rush, Flurry, Cut, Slice],
        Scorch => [Orb, Blaze, Blaze, Crack, Blaze, Rush, Cut, Blaze],
        Abaraku => [Orb, Void, Void, Light, Rush, Beam, Void, Cut],
        Colossus => [Cut, Ice, Crack, Ice, Rush, Ice, Crack, Rush],
        Bekonto => [Arrow, Arrow, Flurry, Slice, Cut, Rush, Slice, Cut],
        StarBoy => [Light, Orb, Beam, Light, Slice, Beam, Rush, Light],
    };
    bank[i]
}
fn contact(hero: Hero, heavy: bool) -> Fx {
    match hero {
        Scorch if heavy => Boom,
        Colossus => Crack,
        Abaraku if heavy => Void,
        StarBoy if heavy => Light,
        Kumbaba if !heavy => Cut,
        _ => Punch,
    }
}
#[derive(Default)]
pub(super) struct Bus {
    actions: [[u32; 8]; 2],
    predicted_until: [u32; 8],
    practice_hits: [u32; 2],
    last_hit: [u32; 2],
    round: u16,
    frame: u32,
    result: bool,
    started: bool,
    hero: Option<Hero>,
}
fn casts(
    counts: &mut [u32; 8],
    player: &Field,
    current: [u32; 8],
    mut play: impl FnMut(Fx, f32, f32),
) {
    for (i, &n) in current.iter().enumerate() {
        if n > counts[i] {
            let (gain, base) = match i {
                L => (0.38, 1.22),
                R => (0.68, 0.93),
                JUMP | SHIFT => (0.29, 1.6),
                _ => (0.50, 1.12),
            };
            play(
                action(player.roster.hero(), i),
                gain,
                base + (n % 3) as f32 * 0.045,
            );
        }
    }
    *counts = current;
}
impl Bus {
    pub fn duel(&mut self, duel: &Duel, local: Option<(&Duel, usize)>, angle: f32, sound: &Sound) {
        self.read(duel, local, angle, |fx, level, pan, rate| {
            sound.play(clip(fx), level, pan, rate)
        });
    }
    fn read(
        &mut self,
        d: &Duel,
        local: Option<(&Duel, usize)>,
        angle: f32,
        mut play: impl FnMut(Fx, f32, f32, f32),
    ) {
        if self.frame > d.frame || (local.is_none() && self.frame == d.frame) {
            return;
        }
        if self.round != d.round {
            *self = Self {
                round: d.round,
                ..Default::default()
            };
        }
        self.frame = d.frame;
        if !self.started && matches!(d.phase, Phase::Live(_)) {
            self.started = true;
            play(Slice, 0.38, 0., 0.92);
        }
        let (s, c) = angle.sin_cos();
        let delta = sub(d.players[0].position, d.players[1].position);
        let x = ((delta[0] * c - delta[1] * s) / 620.).clamp(-0.55, 0.55);
        for (i, p) in d.players.iter().enumerate() {
            let pan = if i == 0 { x } else { -x };
            let mut current = counts(p);
            if let Some((view, _)) = local.filter(|(v, id)| *id == i && v.round == d.round) {
                let shown = counts(&view.players[i]);
                for (j, n) in current.iter_mut().enumerate() {
                    // A correction can retract a predicted action. Keep its
                    // sound consumed until its tick is actually confirmed,
                    // then free the slot if the action never happened.
                    if self.predicted_until[j] > d.frame {
                        *n = (*n).max(self.actions[i][j]);
                    } else {
                        self.actions[i][j] = self.actions[i][j].min(*n);
                    }
                    if shown[j] > *n {
                        *n = shown[j];
                        self.predicted_until[j] = view.frame;
                    }
                }
            }
            casts(&mut self.actions[i], p, current, |fx, gain, rate| {
                play(fx, gain, pan, rate)
            });
            let hit = d.labels[i];
            if hit.at > self.last_hit[i]
                && (self.last_hit[i] == 0 || hit.at - self.last_hit[i] >= 4)
            {
                self.last_hit[i] = hit.at;
                let heavy = hit.hp >= 37.;
                let fx = if hit.hint == "EVADE" {
                    Slice
                } else if hit.hint == "ICE BLOCK" {
                    Ice
                } else if hit.hp == 0. {
                    Metal
                } else {
                    contact(d.players[1 - i].roster.hero(), heavy)
                };
                play(
                    fx,
                    if heavy { 0.72 } else { 0.44 },
                    pan,
                    if heavy {
                        0.92
                    } else {
                        1.22 + (hit.at % 6) as f32 * 0.04
                    },
                );
            }
        }
        if !self.result && matches!(d.phase, Phase::Finish(..) | Phase::Won(_)) {
            self.result = true;
            play(Brand, 0.5, 0., 1.16);
        }
    }
    pub fn practice(&mut self, player: &Field, sound: &Sound) {
        let hero = player.roster.hero();
        if self.hero != Some(hero) {
            *self = Self {
                hero: Some(hero),
                ..Default::default()
            };
        }
        casts(
            &mut self.actions[0],
            player,
            counts(player),
            |fx, gain, rate| sound.play(clip(fx), gain, 0., rate),
        );
        for (i, &n) in player.combat.hits.iter().enumerate() {
            if n > self.practice_hits[i] {
                let enemy = &player.roster.a.foes[i];
                let fx = contact(hero, enemy.latest >= 37.);
                let x = sub(enemy.p, player.position);
                let (s, c) = player.angle.sin_cos();
                let pan = ((x[0] * c - x[1] * s) / 400.).clamp(-0.6, 0.6);
                sound.play(clip(fx), 0.46, pan, 1.14 + (n % 4) as f32 * 0.05);
            }
        }
        self.practice_hits = player.combat.hits;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::art;
    #[test]
    fn a_local_cast_follows_the_visual_but_never_anticipates_a_hit() {
        for owner in 0..2 {
            let mut bus = Bus::default();
            let (mut d, _) = Duel::new(art(), [Scorch, Scorch]).unwrap();
            d.frame = 210;
            d.phase = Phase::Live(4440);
            bus.read(&d, None, 0., |_, _, _, _| {});
            let mut ahead = d.clone();
            ahead.frame += 6;
            ahead.players[owner].combat.skills.casts[2] = 1;
            ahead.players[1 - owner].combat.skills.casts[0] = 1;
            ahead.labels[1 - owner].strike(216, 64., 0.);
            let mut heard = vec![];
            let mut sample = |d: &Duel, v: &Duel| {
                heard.clear();
                bus.read(d, Some((v, owner)), 0., |fx, _, _, _| heard.push(fx));
                heard.clone()
            };
            assert_eq!(sample(&d, &ahead), [Rush]);
            assert!(sample(&d, &d).is_empty());
            assert!(sample(&d, &ahead).is_empty());
            assert_eq!(sample(&ahead, &ahead), [Crack, Boom]);
            assert!(sample(&ahead, &ahead).is_empty());
            // A retracted action must not silence the next real cast.
            let mut next = ahead.clone();
            next.frame += 6;
            next.players[owner].combat.skills.casts[2] += 1;
            assert_eq!(sample(&ahead, &next), [Rush]);
            ahead.frame = next.frame;
            assert!(sample(&ahead, &ahead).is_empty());
            next.frame += 3;
            assert_eq!(sample(&ahead, &next), [Rush]);
        }
    }

    #[test]
    fn replaying_a_confirmed_frame_is_silent() {
        let mut bus = Bus::default();
        let (mut d, _) = Duel::new(art(), [Scorch, Colossus]).unwrap();
        d.frame = 282;
        d.phase = Phase::Live(4100);
        d.labels[1].strike(282, 64., 0.);
        d.players[0].combat.skills.casts[2] = 1;
        let mut heard = vec![];
        for n in [282, 282, 281, 282, 283, 284] {
            d.frame = n;
            bus.read(&d, None, 0., |fx, _, _, _| heard.push(fx));
        }
        assert_eq!(heard, [Slice, Rush, Boom]);
        let mut s = Sound::default();
        s.record();
        for fx in [
            Slice, Orb, Boom, Crack, Rush, Void, Arrow, Flurry, Punch, Cut, Beam, Brand, Blaze,
            Metal, Light, Ice,
        ] {
            assert!(clip(fx).len() > 8000);
            assert!(clip(fx).iter().any(|a| a.abs() > 0.05));
            s.play(clip(fx), 0.4, 0., 1.);
            s.advance(1. / 60.);
        }
    }
}
