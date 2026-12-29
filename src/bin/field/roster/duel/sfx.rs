//! Local cast starts follow the first visible frame. Hits, enemy casts and
//! round results are confirmation-only. The cursor survives replay.
use super::*;
use std::sync::OnceLock;
use susuki::sound::{Clip, Sound};

#[cfg(test)]
mod feedback_tests;
mod patches;
// Generated PCM indices include retired cues to keep the packed offsets stable.
#[allow(dead_code)]
mod stems;
use crate::roster::bekonto::Tip;
pub(super) use patches::Fx;
use patches::Mixer;
use Fx::*;

fn action(hero: Hero, slot: usize) -> Fx {
    let bank = match hero {
        Boran => unreachable!("Boran uses animation events for cast audio"),
        Ghoul => [
            RakeLeft,
            FrostboneCall,
            FrostboneHunt,
            GhoulPounce,
            GraveSwarm,
            DeathWail,
            ShadowIn,
            GhoulJump,
        ],
        Varek => {
            return match slot {
                L => ChainDraw,
                B => WhipUncoil,
                SHIFT => ChainVault,
                C => StakeDraw,
                Q => HolySeal,
                E => WaterFan,
                R => BellDraw,
                JUMP => VaultCast,
                _ => unreachable!("Varek action without a bound input"),
            }
        }
        WindDancer => [
            WandFlick, RoseCrescent, WindLink, WindSphere, Updraft, Tempest, Jete, Pirouette,
        ],
        Kumbaba => [
            Cut, Guard, Sandwhirl, Eruption, MirageStep, Flurry, Rush, Cyclone,
        ],
        Scorch => [Orb, Triple, Giant, Bombard, Wave, Inferno, FlameDash, Lift],
        Abaraku => [
            Ray,
            CollapseOrb,
            Gravity,
            Barrier,
            Mirror,
            Eclipse,
            RiftStep,
            Levitate,
        ],
        Colossus => [Punch, Tackle, Glacier, Block, Blizzard, Fault, Roll, Leap],
        Bekonto => [Bolt, Impale, Hounds, CastNet, ArmTrap, Sky, Dodge, Hop],
        Elder => [
            BriarCast,
            BarkWall,
            PlantBud,
            SaplingRise,
            VineCast,
            ForestCall,
            LeafLaunch,
            RootRush,
        ],
        StarBoy => [
            Twin, Cannon, LightKick, Path, Barrage, Divine, Flicker, StarLeap,
        ],
        Saya => [
            Talon,
            FeatherFan,
            LowSweep,
            Backflip,
            LastSecond,
            BicycleKick,
            Scissors,
            SpreadWings,
        ],
    };
    bank[slot]
}

fn contact(hero: Hero, sound: HitSound) -> Fx {
    if hero == Ghoul {
        match sound {
            HitSound::Hound => return FrostboneHit,
            HitSound::Meteor => return VoidboneBlast,
            _ => {}
        }
    }
    // The lava cue would cover Varek’s timed water transients.
    if hero == Varek {
        match sound {
            HitSound::Lava => return ChainHit,
            HitSound::PoisonTick => return Scald,
            _ => {}
        }
    }
    match sound {
        HitSound::Sand => return DuneHit,
        HitSound::Glass => return ChainHit,
        HitSound::Lava => return LavaHit,
        HitSound::Meteor => return FireRain,
        HitSound::BlastArrow => return BlastTip,
        HitSound::IceArrow => return FrostTip,
        HitSound::Freeze => return FreezeTip,
        HitSound::PoisonArrow => return VenomTip,
        HitSound::PoisonTick => return PoisonTick,
        HitSound::BurnTick => return BurnTick,
        HitSound::Hound => return Bite,
        HitSound::Net => return Snag,
        HitSound::Trap => return Clamp,
        HitSound::Normal | HitSound::Heavy => {}
    }
    (match hero {
        WindDancer => [Glint, Spark],
        Kumbaba => [SteelHit, Cleave],
        Scorch => [Burn, Blast],
        Abaraku => [Spark, Implode],
        Colossus => [FrostHit, Crush],
        Bekonto => [Shaft, Broadhead],
        StarBoy => [Glint, StarStrike],
        Elder => [SeedStrike, RootStrike],
        Saya => [BootHit, VolleyHit],
        Varek => [ChainHit, FlailHit],
        Ghoul => [RakeHit, FrostboneHit],
        Boran => [BootHit, Crush],
    })[sound.heavy() as usize]
}

fn contact_level(fx: Fx, heavy: bool, repeated: bool) -> f32 {
    match fx {
        PoisonTick | BurnTick | Scald => 0.105,
        _ if repeated => 0.24,
        Bite => 0.32,
        VoidboneBlast => 0.31,
        Snag => 0.50,
        FreezeTip => 0.485,
        Blast | LavaHit => 0.52,
        Crush => 0.49,
        FrostHit => 0.38,
        FireRain => 0.39,
        _ if heavy => 0.59,
        Glint => 0.32,
        Burn => 0.405,
        _ => 0.43,
    }
}

/// In a match the listener follows the local hero. For fixed camera
/// recordings, listen where the camera points without either team's alerts.
#[derive(Clone, Copy)]
pub(super) enum Listener<'a, const N: usize = 2> {
    Hero(usize, Option<&'a Contest<N>>),
    Camera(V),
}

impl<const N: usize> Listener<'_, N> {
    fn seat(self, d: &Contest<N>, i: usize, axis: V) -> (f32, f32) {
        let at = d.players[i].position;
        if d.siege.is_some() {
            let ear = match self {
                Self::Hero(id, _) => d.players[id].position,
                Self::Camera(ear) => ear,
            };
            spatial(at, ear, axis)
        } else if N > 2 {
            let (_, pan) = spatial(at, HOME, axis);
            let local = matches!(self, Self::Hero(id, _) if id == i);
            (if local { 1. } else { 0.8 }, pan)
        } else {
            let delta = sub(at, d.players[1 - i].position);
            (1., (dot(delta, axis) / 620.).clamp(-0.55, 0.55))
        }
    }
}

// Silver Storm's synthesized effects include their own close-range impacts.
// Match their short-term level to the other fighters and leave room for the
// confirmed hit, which is mixed separately at the defender's position.
struct StormMix<'a> {
    sound: &'a Sound,
    level: f32,
    pan: f32,
}

impl StormSink for StormMix<'_> {
    fn play(&self, clip: &Clip, gain: f32, pan: f32, rate: f32) {
        // Balance stereo pairs without folding both channels into one ear.
        let gain = gain * 0.32 * self.level;
        if pan.abs() == 1. {
            let balance = 1. + (pan * self.pan).min(0.);
            self.sound.play(clip, gain * balance, pan, rate);
        } else {
            self.sound.play(clip, gain, self.pan + pan, rate);
        }
    }
}

fn storm_cues(player: &mut Field, sound: &Sound, level: f32, pan: f32) {
    // Consume distant and interrupted cues too, so they can't pile up and
    // fire together when the hero comes back into range.
    let level = if player.roster.knocked_out() {
        0.
    } else {
        level
    };
    player.roster.boran.sound(&StormMix { sound, level, pan });
}

#[derive(Default)]
pub(super) struct Bus {
    mixer: Mixer,
    field: WorldAudio,
    boots: [Boots; MAX_PLAYERS],
    actions: [[u32; 8]; MAX_PLAYERS],
    predicted_until: [u32; 8],
    cast_epoch: [u32; MAX_PLAYERS],
    detail_epoch: [u32; MAX_PLAYERS],
    details: [Details; MAX_PLAYERS],
    practice_hits: [u32; 2],
    last_hit: [u32; MAX_PLAYERS],
    last_periodic: [u32; MAX_PLAYERS],
    round: u16,
    frame: u32,
    result: bool,
    started: bool,
    hero: Option<Hero>,
}
fn casts(
    previous: &mut [u32; 8],
    player: &Field,
    current: [u32; 8],
    mut play: impl FnMut(Fx, f32, f32),
) {
    let hero = player.roster.hero();
    if hero == Boran {
        *previous = current;
        return;
    }
    for (i, &n) in current.iter().enumerate() {
        if n <= previous[i] || (hero == Varek && i != JUMP && !hero.supports_slot(i)) {
            continue;
        }
        // An upward Flicker spends one charge but advances two counters.
        if hero == StarBoy && i == SHIFT && current[JUMP] > previous[JUMP] {
            continue;
        }
        let mut fx = action(hero, i);
        let mut gain = match i {
            L => 0.43,
            R => 0.67,
            JUMP | SHIFT => 0.32,
            _ => 0.53,
        };
        let mut rate = 1.;
        let r = &player.roster;
        match (hero, i) {
            (Ghoul, L) if n.is_multiple_of(2) => fx = RakeRight,
            (Ghoul, B) if r.master.pet.is_some() => fx = FrostboneRecall,
            (WindDancer, L) => {
                rate = [1.11, 1.21, 1.32, 0.94][r.wind.beat];
                gain = 0.32;
            }
            (WindDancer, B) => {
                rate = 0.72;
                gain = 0.57;
            }
            (Kumbaba, L) if player.ward.action_detail().0 => {
                fx = AirBlades;
                gain = 0.56;
            }
            (Kumbaba, L) => {
                let step = player.ward.slash_step();
                fx = [Cut, Backslash, SabreEnd][step];
                gain = [0.43, 0.42, 0.52][step];
            }
            (Scorch, L) if player.combat.combo_step() == 2 => {
                fx = OrbEnd;
                gain = 0.47;
            }
            (Bekonto, L) => {
                fx = match r.hunter.arrowhead() {
                    Tip::Frost => FrostBolt,
                    Tip::Poison => VenomBolt,
                    Tip::Blast => Bolt,
                };
            }
            (Colossus, L) if r.a.last == "SKYFALL" => {
                fx = Skyfall;
                gain = 0.57;
            }
            (Colossus, L) => {
                let step = r.ice.punch_step();
                fx = [Punch, IceHook, HammerEnd][step];
                gain = [0.41, 0.415, 0.50][step];
            }
            (StarBoy, L) => {
                // One pitch per hand, tied to the shot rather than the
                // render frame. Leave room for a point-blank flash.
                rate = if r.light.pulses.is_multiple_of(2) {
                    0.94
                } else {
                    1.04
                };
                gain = 0.395;
            }
            (StarBoy, B) => {
                let level = r.light.cannon_level.min(4) as f32;
                gain = 0.40 + level * 0.07;
                rate = 1.13 - level * 0.068;
            }
            (Varek, L) => {
                use crate::roster::varek::Move::*;
                fx = match r.varek.cast.map(|c| c.kind) {
                    Some(Lash2) => ChainReverse,
                    Some(Lash3 | Cut) => ChainArc,
                    _ => ChainDraw,
                };
                gain = 0.34;
            }
            (Varek, JUMP) => {
                // Both Space presses advance the same counter. Only the
                // airborne cast pays out the chain, even in prediction.
                if r.varek.cast.is_some_and(|c| c.kind == varek::Move::Vault) {
                    rate = 1.08;
                } else {
                    fx = DustLeap;
                }
            }
            (Saya, L) => {
                gain = 0.39;
                rate = if r.a.uses[L].is_multiple_of(2) {
                    0.94
                } else {
                    1.07
                };
            }
            (Saya, JUMP) if !r.a.jump_used => gain = 0.23,
            _ => {}
        }
        play(fx, gain, rate);
    }
    *previous = current;
}

// These are releases, charges, landings or contacts. They are sampled from
// committed state, once per rising edge, never from a rollback replay.
#[derive(Default)]
struct Details {
    ghoul_airborne: bool,
    loaded: Tip,
    next_pull: u32,
    surface_count: u32,
    next_surface: u32,
    sustained: [Option<(Fx, u32)>; 2],
    marks: [u32; 16],
    last: [u32; 16],
}
impl Details {
    fn on_ground(&mut self, p: &Field, frame: u32, ear: V, axis: V) -> Option<(Fx, f32, f32)> {
        let hero = p.roster.hero();
        let hit = match hero {
            WindDancer => p.roster.wind.surface,
            Abaraku => return self.pull(p, frame, ear, axis),
            Scorch => p.combat.fire.surface,
            Colossus => p.roster.ice.surface,
            _ => return None,
        };
        // Consume inaudible collisions too. Turning towards the other
        // lane must never replay a fireball that hit the wall there.
        let fresh = hit.count > self.surface_count;
        self.surface_count = hit.count;
        let (near, pan) = spatial(hit.at, ear, axis);
        if !fresh || frame < self.next_surface || near < 0.02 {
            return None;
        }
        self.next_surface = frame + 8;
        let (cue, gain) = match (hero, hit.sound) {
            (WindDancer, _) => (Spark, 0.23),
            (Colossus, _) => (IceBreak, 0.34),
            (_, HitSound::Heavy | HitSound::Lava) => (ScorchedStone, 0.34),
            _ => (Fizzle, 0.27),
        };
        Some((cue, gain * near, pan))
    }

    // The warning belongs to the cast. The vortex belongs to the ground
    // even after a teleport. Mix just the most audible portal per caster.
    fn pull(&mut self, p: &Field, frame: u32, ear: V, axis: V) -> Option<(Fx, f32, f32)> {
        if p.roster.hero() != Abaraku || p.roster.a.hp <= 0. || frame < self.next_pull {
            return None;
        }
        let (level, pan, left) = p
            .roster
            .voids
            .pulls()
            .map(|(pos, size, left)| {
                let (near, pan) = spatial(pos, ear, axis);
                (near * (0.32 + 0.029 * size as f32), pan, left)
            })
            .max_by(|a, b| a.0.total_cmp(&b.0))?;
        if level < 0.004 {
            return None;
        }
        // The last window folds in on itself. Don't queue it in advance:
        // a detonation removes the portal and supplies its own release.
        if left <= (patches::HOP as f32 + 0.5) / 60. {
            self.next_pull = frame + patches::HOP + 1;
            return Some((VortexEnd, level * 0.97, pan));
        }
        self.next_pull = frame + patches::HOP;
        let turn = (left * 7.).sin() * 0.26;
        Some((
            Vortex,
            level * (1.18 - 0.12 * left),
            (pan + turn).clamp(-0.88, 0.88),
        ))
    }

    fn read(&mut self, p: &Field, frame: u32, mut play: impl FnMut(Fx, f32, f32)) {
        let r = &p.roster;
        let a = &r.a;
        let mut wind = [None, None];
        if a.hp > 0. {
            match r.hero() {
                Kumbaba if p.ward.rushing() => wind[0] = Some((GranularWind, 0.19)),
                Scorch if p.combat.skills.jet_active() => wind[0] = Some((SustainedJet, 0.24)),
                Colossus => {
                    if r.ice.rolling() {
                        wind[0] = Some((RollingRock, 0.245));
                    }
                    let level = r.ice.whiteout();
                    if level > 0.01 {
                        wind[1] = Some((SnowWind, 0.138 * level));
                    }
                }
                Bekonto if r.hunter.airborne_volley() => wind[0] = Some((HighWind, 0.117)),
                Abaraku if a.pose.is_some_and(|p| p.id == "shadow-laser") => {
                    wind[0] = Some((RayBody, 0.223))
                }
                StarBoy => {
                    let [held, level, _] = r.light.action_detail();
                    if held > 0 {
                        wind[0] = Some((Lens, 0.125 + 0.014 * level as f32));
                    }
                }
                _ => {}
            }
        }
        // Never replay a backlog of loop frames after a network stall.
        for (next, bed) in self.sustained.iter_mut().zip(wind) {
            if let Some((fx, gain)) = bed {
                if next.is_none_or(|(last, at)| last != fx || frame >= at) {
                    play(fx, gain, 1.);
                    *next = Some((fx, frame + patches::HOP));
                }
            } else {
                *next = None;
            }
        }
        let next_tip = self.marks[4] + 1;
        let mut edge = |i: usize, n: u32, fx: Fx, level: f32, rate: f32, gap: u32| {
            if n > self.marks[i] && (self.last[i] == 0 || frame.saturating_sub(self.last[i]) >= gap)
            {
                play(fx, level, rate);
                self.last[i] = frame;
            }
            self.marks[i] = n;
        };
        match r.hero() {
            Boran => {}
            Ghoul => {
                let rising = a.pose.is_some_and(|pose| pose.id == "gh-rise");
                edge(0, u32::from(rising), ShadowOut, 0.35, 1., 12);
                let airborne = a.z > 3. && a.hp > 0.;
                if self.ghoul_airborne && !airborne && a.hp > 0. {
                    play(GhoulLand, 0.30, 1.);
                }
                self.ghoul_airborne = airborne;
            }
            Varek => {
                use crate::roster::varek::Move::*;
                let c = r.varek.cast;
                let active = |kind, at| u32::from(c.is_some_and(|s| s.kind == kind && s.f >= at));
                let snap =
                    active(Lash1, 21.) | active(Lash2, 46.) | active(Lash3, 74.) | active(Cut, 38.);
                let crack = match c.map(|s| s.kind) {
                    Some(Lash2) => ReverseSnap,
                    Some(Lash3) => ArcSnap,
                    _ => ChainSnap,
                };
                edge(0, snap, crack, 0.48, 1., 6);
                edge(1, active(Judgment, 29.), HolyVerdict, 0.59, 1., 12);
                let burst = r
                    .varek
                    .water
                    .is_some_and(|w| w.f >= if w.cut { 40. } else { 66. });
                let glass = if r.varek.water.is_some_and(|w| w.cut) {
                    HolyWave
                } else {
                    FlaskBreak
                };
                edge(2, u32::from(burst), glass, 0.54, 1., 12);
                edge(3, active(Flip, 22.), StakeDrive, 0.59, 1., 12);
                edge(4, active(Flip, 30.), HunterTurn, 0.38, 1., 12);
                edge(5, active(Flip, 68.), HunterLand, 0.36, 1., 12);
                // Start the sweep just ahead of contact, once per turn.
                let turns = c
                    .filter(|s| s.kind == Whipnado)
                    .map_or(0, |s| (s.f / varek::WHIPNADO_PERIOD + 0.65) as u32);
                edge(7, turns, WhipOrbit, 0.37, 1., 12);
                edge(9, active(Pursuit, 6.), VaultRush, 0.43, 1., 8);
                // A late packet can skip the downswing entirely. Never
                // stack an out-of-date crack on top of the rebound.
                let lash = c.is_some_and(|s| s.kind == Vault && (5. ..8.).contains(&s.f));
                edge(10, u32::from(lash), VaultLash, 0.39, 1., 8);
                let rebound = c.is_some_and(|s| s.kind == Vault && s.hit && s.f >= 8.);
                edge(11, u32::from(rebound), VaultRise, 0.49, 1., 8);
                // Each sound follows the actual swing or seal, even if a
                // new cast replaces the body clip. Expire old beats on a
                // late network packet instead of stacking three attacks.
                let sweep = c.is_some_and(|s| s.kind == Bell && (22. ..varek::BELL_HIT).contains(&s.f));
                edge(12, u32::from(sweep), BellSweep, 0.46, 1., 12);
                let toll = |at| u32::from(r.varek.bell.as_ref().is_some_and(|b| {
                    !b.marks.is_empty() && (at..at + 8.).contains(&b.f)
                }));
                edge(13, toll(varek::BELL_HIT), BellMark, 0.64, 1., 16);
                edge(14, toll(varek::BELL_LOCK), BellLock, 0.71, 1., 16);
                edge(15, toll(varek::BELL_STRIKE), BellJudgment, 0.69, 1., 16);
                // Only sound the rush if the actual dash started. A stun
                // during the draw can still cancel it before takeoff.
                let distance = c.map_or(0., |s| dist(s.start, s.goal));
                edge(
                    6,
                    active(Stake, 10.),
                    StakeRush,
                    0.11 + 0.34 * sat(distance / 260.),
                    1.,
                    12,
                );
            }
            Scorch => {
                let s = &p.combat.skills;
                edge(0, s.fists as u32, Detonate, 0.65, 1., 16);
                edge(2, s.ignitions as u32, Rocket, 0.45, 1., 20);
            }
            Kumbaba => {
                let (_, air, reflected) = p.ward.action_detail();
                edge(0, air as u32, DustLeap, 0.26, 1.08, 13);
                edge(1, reflected, Parried, 0.41, 1., 8);
                // The long gap before the fifth shade is part of the move.
                // Its blade lands 70 ms after it appears. Don't schedule the
                // release up front: interruption cancels the last sweep.
                edge(4, u32::from(p.ward.final_cut()), LastArc, 0.49, 1., 36);
                edge(5, p.ward.flurry_cuts(), ShadeArc, 0.335, 1., 4);
            }
            Colossus => {
                edge(
                    0,
                    r.ice.fault_view().is_some() as u32,
                    FaultRip,
                    0.66,
                    1.,
                    60,
                );
                edge(1, r.ice.landings as u32, IceLand, 0.51, 1.04, 17);
                edge(2, r.ice.launched as u32, Glacier, 0.40, 1.21, 15);
                edge(
                    3,
                    r.ice.landing_preview.is_some() as u32,
                    ChargeIce,
                    0.30,
                    1.,
                    21,
                );
                edge(4, r.ice.shatters, Rime, 0.52, 0.88, 30);
            }
            Bekonto => {
                let [draw, reload, trapped] = r.hunter.action_detail();
                let tip = r.hunter.arrowhead();
                if self.loaded != tip {
                    self.loaded = tip;
                    let click = match tip {
                        Tip::Poison => LoadVenom,
                        Tip::Frost => LoadFrost,
                        Tip::Blast => LoadBlast,
                    };
                    edge(4, next_tip, click, 0.23, 1., 15);
                }
                edge(0, draw, Nock, 0.33, 1., 9);
                edge(1, reload, Reel, 0.38, 1., 28);
                // The spring is audible even if immunity blocks the hit.
                // Only a damaging contact plays Clamp at the victim.
                edge(2, trapped, Snap, 0.35, 1., 12);
                edge(3, r.hunter.salvos as u32, Salvo, 0.49, 1., 8);
            }
            Abaraku => {
                let firing = a.pose.is_some_and(|p| p.id == "shadow-laser");
                edge(0, u32::from(firing), DeathRay, 0.40, 1., 66);
                edge(1, r.voids.echoes as u32, Ray, 0.21, 0.84, 12);
            }
            Elder => {
                let g = &r.grove;
                edge(0, g.bites, BloomBite, 0.32, 1., 9);
                edge(1, g.dives, Burrow, 0.53, 1., 8);
                edge(2, g.spears, SpearCast, 0.38, 1.1, 8);
            }
            Saya => {
                edge(0, r.swallow.rebounds, WingChime, 0.29, 1.1, 7);
                edge(1, r.swallow.parries, WingChime, 0.47, 0.86, 8);
                edge(2, r.swallow.releases, VolleyHit, 0.38, 1.08, 12);
            }
            StarBoy => {
                let [held, level, judgment] = r.light.action_detail();
                edge(0, held, ChargeLight, 0.31, 1., 9);
                edge(
                    1,
                    level,
                    StarReady,
                    0.19 + level as f32 * 0.022,
                    0.72 + level as f32 * 0.108,
                    17,
                );
                edge(2, judgment, Judgment, 0.57, 1., 29);
                // A Twin Pulse is already one L cast. The satellites in
                // Barrage are autonomous and use a separate, lighter voice.
                edge(3, r.light.orbs as u32, Satellite, 0.22, 1.08, 11);
            }
            WindDancer => edge(1, r.wind.guard.count, Parried, 0.42, 1.26, 5),
        }
    }
}

// Suppress the far lane and collapse simultaneous AoE contacts into the
// strongest audible hit per attacker. This state belongs to the listener,
// never to the rollback snapshots.
const WORLD_AUDIO_GROUPS: usize = 12 + MAX_PLAYERS;
#[derive(Default)]
struct WorldAudio {
    through: u32,
    last: [u32; WORLD_AUDIO_GROUPS],
    next_lap: u32,
    next_gust: u32,
}

/// Observe the animation phase. Both locomotion systems plant a foot at
/// 0.0 and 0.5. Never infer a number of steps from a teleport or a replay.
#[derive(Default)]
struct Boots {
    leg: Option<bool>,
    last: u32,
}
impl Boots {
    fn landing(&mut self, f: &Field, now: u32, siege: bool) -> Option<(Fx, f32, f32)> {
        let a = &f.roster.a;
        let h = f.roster.hero();
        // Rampage has its own hand contacts, including takeoff and braking.
        if h == Boran && (f.roster.boran.charging() || f.roster.boran.jumping()) {
            self.leg = None;
            return None;
        }
        if f.gait == Gait::Idle
            || a.z > 3.
            || a.hp <= 0.
            || a.crossing
            || a.tumbling()
            || f.ward.phasing()
            || f.ward.concealed()
            || (h.new_kit() && a.speed < 4.)
        {
            self.leg = None;
            return None;
        }
        let leg = if h.new_kit() { a.cycle } else { f.phase } >= 0.5;
        let old = self.leg.replace(leg);
        if old != Some(!leg) || now.saturating_sub(self.last) < 9 {
            return None;
        }
        self.last = now;
        let v = sub(f.position, HOME);
        let grass = siege
            && v[0].abs() < siege::FORK
            && (v[1].abs() - siege::lane_y(v[0])).abs() > 125.
            && (v[0] - siege::CROSS * (v[0] / siege::CROSS).round()).abs() > siege::BRIDGE;
        let (cue, rate, weight) = match h {
            WindDancer => (LeatherStep, 1.23, 0.066),
            Colossus => (ArmouredStep, 0.89, 0.15),
            Kumbaba => (SandStep, 0.92, 0.093),
            Bekonto => (LeatherStep, 1.08, 0.089),
            Elder => (GroveStep, 0.98, 0.086),
            Saya => (LeatherStep, 1.23, 0.071),
            Varek => (LeatherStep, 0.94, 0.105),
            Ghoul => (GhoulStep, 0.97, 0.112),
            Boran => (EarthStep, 0.79, 0.16),
            StarBoy => (GleamStep, 1.14, 0.074),
            Abaraku => (VoidStep, 0.91, 0.064),
            Scorch => (EmberStep, 1.02, 0.093),
        };
        let level = weight * if f.gait == Gait::Walk { 0.67 } else { 1. };
        Some((
            if grass { EarthStep } else { cue },
            level,
            rate * if leg { 1.027 } else { 0.978 },
        ))
    }
}

fn spatial(at: V, ear: V, axis: V) -> (f32, f32) {
    let v = sub(at, ear);
    let g = 1. - smooth(sat((len(v) - 86.) / 574.));
    (g, (dot(v, axis) / 555.).clamp(-0.74, 0.74))
}

impl WorldAudio {
    fn contact_index(seat: usize) -> usize {
        if seat < 2 {
            4 + seat
        } else {
            12 + seat
        }
    }
    fn events<const N: usize>(
        &mut self,
        map: &siege::Battlefield<N>,
        listener: Option<usize>,
        ear: V,
        axis: V,
        mut play: impl FnMut(Fx, f32, f32, f32),
    ) {
        use siege::EventKind as E;
        if map.time <= self.through {
            return;
        }
        let mut mix = [None; WORLD_AUDIO_GROUPS];
        for e in map.events.iter().filter(|e| e.frame > self.through) {
            let (near, mut pan) = spatial(e.p, ear, axis);
            let (group, gap, cue, gain, rate) = match e.kind {
                E::Capture(_) => (9, 18, Deploy, near * 0.39, 1.21),
                E::Globe => (7, 18, Return, near * 0.31, 1.57),
                E::Drink => (7, 12, FountainSip, near * 0.43, 1.18),
                E::Dry => (12, 12, Quartz, near * 0.43, 0.86),
                E::Sword => (0, 15, Creep, near * 0.14, 0.96),
                E::Arrow => (0, 15, CreepArrow, near * 0.12, 1.1),
                E::Boulder => (2, 11, SiegeHit, near * 0.28, 0.83),
                E::Targeted => {
                    if Some(e.team) != listener {
                        continue;
                    }
                    (11, 90, Sentry, 0.35, 1.)
                }
                E::Tower => (
                    1,
                    15,
                    Turret,
                    near * 0.30,
                    match listener {
                        Some(i) if i & 1 == e.team => 1.12,
                        Some(_) => 0.92,
                        None => 1.,
                    },
                ),
                E::Stone => (2, 11, SiegeHit, near * 0.21, 1.),
                E::Fracture { core } => (
                    12,
                    19,
                    if core { Quartz } else { Masonry },
                    near * if core { 0.34 } else { 0.31 },
                    1.,
                ),
                E::Breach => {
                    // The last tower falls first. The glass layer follows
                    // as the core's protective orbit breaks, also offscreen.
                    pan *= 0.42;
                    let defending = Some(e.team) == listener.map(|i| i & 1);
                    (
                        13,
                        30,
                        SealBreak,
                        if defending { 0.38 } else { 0.29 },
                        if defending { 0.87 } else { 1.09 },
                    )
                }
                E::Guard | E::Parry => (3, 14, Parried, near * 0.32, 0.87),
                E::Impact(h, sound) => (
                    Self::contact_index(e.team),
                    9,
                    contact(h, sound),
                    near * match sound {
                        HitSound::PoisonTick | HitSound::BurnTick => 0.06,
                        _ if sound.heavy() => 0.37,
                        _ => 0.26,
                    },
                    1.05,
                ),
                E::Fall => (6, 12, Down, near * 0.39, 1.),
                E::Revive => (7, 24, Return, near * 0.42, 1.),
                E::Destroy => (
                    8,
                    24,
                    TowerDown,
                    0.18 + 0.34 * near,
                    match listener {
                        Some(i) if i & 1 == e.team => 0.9,
                        Some(_) => 1.08,
                        None => 1.,
                    },
                ),
                E::Shatter => {
                    pan *= 0.42;
                    (8, 0, CoreDown, 0.69, 1.)
                }
                E::Alarm => {
                    // Warn all defenders even on the opposite lane.
                    if Some(e.team) != listener.map(|i| i & 1) {
                        continue;
                    }
                    pan *= 0.45;
                    (10, 240, CoreAlarm, 0.37, 1.)
                }
                E::Wave => {
                    pan = 0.;
                    (9, 60, Deploy, 0.19, 1.)
                }
            };
            let last = self.last[group];
            if gain < 0.009 || (last != 0 && e.frame.saturating_sub(last) < gap) {
                continue;
            }
            if let Some((_, _, loud, _, _)) = mix[group] {
                if loud >= gain {
                    continue;
                }
            }
            mix[group] = Some((e.frame, cue, gain, pan, rate));
        }
        for (i, event) in mix.into_iter().enumerate() {
            if let Some((at, cue, gain, pan, rate)) = event {
                if !matches!(cue, PoisonTick | BurnTick) {
                    self.last[i] = at;
                }
                play(cue, gain, pan, rate);
            }
        }
        self.through = map.time;
    }

    fn ambience<const N: usize>(
        &mut self,
        map: &siege::Battlefield<N>,
        listener: Option<usize>,
        ear: V,
        axis: V,
        mut play: impl FnMut(Fx, f32, f32, f32),
    ) {
        // Water by a bridge, occasional gusts at the base and along
        // the grass banks. Leave the mix clear in a close fight.
        if listener.is_some_and(|id| {
            let last = map.last_damage[id];
            map.down(id) || (last != 0 && map.time.saturating_sub(last) <= 180)
        }) {
            return;
        }
        let v = sub(ear, HOME);
        let edge = (v[1].abs() - siege::lane_y(v[0])).max(v[0].abs() - siege::FORK);
        if map.wave > 0 && map.time >= self.next_gust && edge > 21. {
            let pan = (dot(v, axis) / 2800.).clamp(-0.49, 0.49);
            let near = smooth(sat(edge / 280.));
            play(GrassWind, 0.029 + near * 0.027, pan, 1.);
            self.next_gust = map.time + 352 + (map.time % 143);
        }
        if map.time >= self.next_lap
            && v[0].abs() < siege::FORK + 34.
            && v[1].abs() < siege::BANK + 114.
        {
            let near = 1. - smooth(sat(siege::shore_distance(ear) / 395.));
            play(
                RushingWater,
                0.057 * near,
                (-v[1] * axis[1] / 720.).clamp(-0.4, 0.4),
                1.,
            );
            self.next_lap = map.time + 142 + map.time % 31;
        }
    }
}

impl Bus {
    pub fn preload() {
        patches::preload()
    }
    pub fn duel<const N: usize>(
        &mut self,
        duel: &mut Contest<N>,
        listener: Listener<'_, N>,
        angle: f32,
        sound: &Sound,
    ) {
        let (s, c) = angle.sin_cos();
        for i in 0..N {
            if duel.players[i].roster.hero() == Boran {
                let (level, pan) = listener.seat(duel, i, [c, -s]);
                storm_cues(&mut duel.players[i], sound, level, pan);
            }
        }
        let mut events = Vec::new();
        self.read(duel, listener, angle, |fx, level, pan, rate| {
            events.push((fx, level, pan, rate))
        });
        for (fx, level, pan, rate) in events {
            self.mixer.play(sound, fx, level, pan, rate)
        }
    }

    fn read<const N: usize>(
        &mut self,
        d: &Contest<N>,
        listener: Listener<'_, N>,
        angle: f32,
        mut play: impl FnMut(Fx, f32, f32, f32),
    ) {
        let (owner, ear, local) = match listener {
            Listener::Hero(i, view) => (Some(i), d.players[i].position, view.map(|v| (v, i))),
            Listener::Camera(at) => (None, at, None),
        };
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
            play(Open, 0.4, 0., 1.);
        }
        let (s, c) = angle.sin_cos();
        let axis = [c, -s];
        for (i, p) in d.players.iter().enumerate() {
            let (level, pan) = listener.seat(d, i, axis);
            let mut emit = |fx, gain: f32, rate| {
                if level * gain > 0.004 {
                    play(fx, level * gain, pan, rate)
                }
            };
            // A live roster change restarts counters. Predicted attacks
            // belong to the hero shown, details to the confirmed body.
            let predicted = local.filter(|(v, id)| *id == i && v.round == d.round);
            let cast_view = predicted.map_or(d, |(v, _)| v);
            let epoch = cast_view.switches[i].at;
            if self.cast_epoch[i] != epoch {
                self.cast_epoch[i] = epoch;
                self.actions[i] = [0; 8];
                if predicted.is_some() {
                    self.predicted_until = [0; 8];
                }
                if epoch != 0 && cast_view.players[i].roster.a.hp > 0. {
                    emit(Return, 0.23, 1.24);
                }
            }
            if self.detail_epoch[i] != d.switches[i].at {
                self.detail_epoch[i] = d.switches[i].at;
                self.details[i] = Default::default();
                self.boots[i] = Default::default();
            }
            let mut current = if epoch == d.switches[i].at {
                p.action_counts()
            } else {
                [0; 8]
            };
            if let Some((view, _)) = predicted {
                let shown = view.players[i].action_counts();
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
            let caster = &cast_view.players[i];
            casts(&mut self.actions[i], caster, current, &mut emit);
            if matches!(d.phase, Phase::Live(_)) {
                // Character poses are frozen on the scorecard. No sustain
                // windows should start once the core has gone down.
                self.details[i].read(p, d.frame, &mut emit);
                if let Some((fx, gain, rate)) = self.boots[i].landing(p, d.frame, d.siege.is_some())
                {
                    emit(fx, gain * if owner == Some(i) { 1. } else { 0.66 }, rate);
                }
            }
            let hit = d.labels[i];
            let gap = hit.at.saturating_sub(self.last_hit[i]);
            // Wind Sphere already plays a parry on its reflection counter.
            if hit.hint != "DEFLECT"
                && hit.at > self.last_hit[i].max(self.last_periodic[i])
                && (self.last_hit[i] == 0 || gap >= 8)
            {
                let repeated = self.last_hit[i] != 0 && gap <= 12;
                let sound = hit.sound;
                let attacker = hit
                    .source
                    .unwrap_or(if N == 3 { (i + 1) % N } else { i ^ 1 });
                let fx = match hit.hint {
                    "EVADE" => Evade,
                    "ICE BLOCK" | "BRANCH BLOCK" => Wall,
                    _ if hit.hp == 0. && hit.absorbed > 0. => match p.roster.hero() {
                        Colossus => Wall,
                        _ => Absorb,
                    },
                    _ if hit.hp == 0. => Parried,
                    _ => contact(d.players[attacker].roster.hero(), sound),
                };
                let gain = contact_level(fx, sound.heavy() && hit.hp > 0., repeated);
                // A quiet damage-over-time tick must never consume the
                // following direct projectile's impact window.
                if matches!(fx, PoisonTick | BurnTick) {
                    self.last_periodic[i] = hit.at;
                } else {
                    self.last_hit[i] = hit.at;
                }
                if let Some(map) = &d.siege {
                    // The defender's label and a packed wave can describe
                    // the very same blast. The audible hero hit takes
                    // precedence over nearby contacts by its attacker.
                    if level * gain >= 0.04
                        && hit.hp > 0.
                        && !matches!(fx, Evade | Wall | PoisonTick | BurnTick)
                    {
                        let at = map.time.saturating_sub(d.frame.saturating_sub(hit.at));
                        self.field.last[WorldAudio::contact_index(attacker)] = at;
                    }
                }
                emit(fx, gain, 1.);
            }
            if matches!(d.phase, Phase::Live(_)) {
                if let Some((fx, gain, at)) = self.details[i].on_ground(p, d.frame, ear, axis) {
                    play(fx, gain, at, 1.);
                }
            }
        }
        if let Some(map) = &d.siege {
            self.field.events(map, owner, ear, axis, &mut play);
            if matches!(d.phase, Phase::Live(_)) {
                self.field.ambience(map, owner, ear, axis, &mut play);
            }
        } else if !self.result && matches!(d.phase, Phase::Finish(..) | Phase::Won(_)) {
            self.result = true;
            play(Finish, 0.48, 0., 1.);
        }
    }

    pub(super) fn audition(&mut self, sound: &Sound, hero: Hero, slot: usize) {
        if !hero.supports_slot(slot) {
            return;
        }
        if hero == Boran {
            boran_kit::audition::play(sound, slot);
            return;
        }
        let cue = match (hero, slot) {
            (Kumbaba, R) => FlurryPreview,
            (Abaraku, C) => GravityPreview,
            _ => action(hero, slot),
        };
        self.mixer.play(sound, cue, 0.59, 0., 1.);
    }

    pub(super) fn event(&mut self, sound: &Sound, fx: Fx, gain: f32, pan: f32, rate: f32) {
        self.mixer.play(sound, fx, gain, pan, rate);
    }

    pub fn practice(&mut self, player: &mut Field, sound: &Sound) {
        let hero = player.roster.hero();
        if hero == Boran {
            storm_cues(player, sound, 1., 0.);
        }
        let now = (player.roster.a.time * 60.).round() as u32;
        if self.hero != Some(hero) || now < self.frame {
            *self = Self {
                hero: Some(hero),
                ..Default::default()
            };
        }
        self.frame = now;
        casts(
            &mut self.actions[0],
            player,
            player.action_counts(),
            |fx, gain, rate| self.mixer.play(sound, fx, gain, 0., rate),
        );
        self.details[0].read(player, now, |fx, gain, rate| {
            self.mixer.play(sound, fx, gain, 0., rate)
        });
        let (s, c) = player.angle.sin_cos();
        if let Some((fx, gain, pan)) =
            self.details[0].on_ground(player, now, player.position, [c, -s])
        {
            self.mixer.play(sound, fx, gain, pan, 1.);
        }
        if let Some((fx, gain, rate)) = self.boots[0].landing(player, now, false) {
            self.mixer.play(sound, fx, gain, 0., rate);
        }
        // A spell through two dummies produces one solid impact at the
        // centre, not two copies starting at the exact same sample.
        let mut point = O;
        let mut total = 0.;
        let mut strongest = 0.;
        let mut material = HitSound::Normal;
        for (i, &n) in player.combat.hits.iter().enumerate() {
            if n > self.practice_hits[i] {
                let enemy = &player.roster.a.foes[i];
                if enemy.latest > strongest {
                    strongest = enemy.latest;
                    material = enemy.latest_sound.with_damage(enemy.latest);
                }
                point = add(point, enemy.p);
                total += 1.;
            }
        }
        if total > 0. && (self.last_hit[0] == 0 || now.saturating_sub(self.last_hit[0]) >= 8) {
            let v = sub(mul(point, 1. / total), player.position);
            let pan = ((v[0] * c - v[1] * s) / 400.).clamp(-0.6, 0.6);
            let fx = contact(hero, material);
            let repeated = self.last_hit[0] != 0 && now.saturating_sub(self.last_hit[0]) <= 12;
            self.mixer.play(
                sound,
                fx,
                contact_level(fx, material.heavy(), repeated),
                pan,
                1.,
            );
            if !matches!(fx, PoisonTick | BurnTick) {
                self.last_hit[0] = now.max(1);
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
            bus.read(&d, Listener::Hero(0, None), 0., |_, _, _, _| {});
            let mut ahead = d.clone();
            ahead.frame += 6;
            ahead.players[owner].combat.skills.casts[2] = 1;
            ahead.players[1 - owner].combat.skills.casts[0] = 1;
            ahead.labels[1 - owner].strike(216, 64., 0., HitSound::Normal);
            let mut heard = vec![];
            let mut sample = |d: &Duel, v: &Duel| {
                heard.clear();
                bus.read(d, Listener::Hero(owner, Some(v)), 0., |fx, _, _, _| {
                    heard.push(fx)
                });
                heard.clone()
            };
            assert_eq!(sample(&d, &ahead), [Inferno]);
            assert!(sample(&d, &d).is_empty());
            assert!(sample(&d, &ahead).is_empty());
            assert_eq!(sample(&ahead, &ahead), [Bombard, Blast]);
            assert!(sample(&ahead, &ahead).is_empty());
            // A retracted action must not silence the next real cast.
            let mut next = ahead.clone();
            next.frame += 6;
            next.players[owner].combat.skills.casts[2] += 1;
            assert_eq!(sample(&ahead, &next), [Inferno]);
            ahead.frame = next.frame;
            assert!(sample(&ahead, &ahead).is_empty());
            next.frame += 3;
            assert_eq!(sample(&ahead, &next), [Inferno]);
        }
    }

    #[test]
    fn replaying_a_confirmed_frame_is_silent() {
        let mut bus = Bus::default();
        let (mut d, _) = Duel::new(art(), [Scorch, Colossus]).unwrap();
        d.frame = 282;
        d.phase = Phase::Live(4100);
        d.labels[1].strike(282, 64., 0., HitSound::Normal);
        d.players[0].combat.skills.casts[2] = 1;
        let mut heard = vec![];
        for n in [282, 282, 281, 282, 283, 284] {
            d.frame = n;
            bus.read(&d, Listener::Hero(0, None), 0., |fx, _, _, _| {
                heard.push(fx)
            });
        }
        assert_eq!(heard, [Open, Inferno, Blast]);
    }

    #[test]
    fn one_hit_when_a_fireball_catches_a_hero_and_its_escort() {
        use siege::{Event, EventKind::Impact};
        // The hero label and four unit contacts belong to one blast.
        // On the following tick a final unit enters its radius.
        let (mut d, _) = Duel::new(art(), [Scorch, Scorch]).unwrap();
        d.set_siege();
        d.frame = 900;
        d.phase = Phase::Live(LIMIT);
        let at = siege::at(0., siege::ROAD);
        d.stage([at, add(at, [44., 0.])]);
        d.labels[1].strike(900, 65., 0., HitSound::Normal);
        let m = d.siege.as_mut().unwrap();
        m.time = 750;
        for i in 0..4 {
            m.events.push(Event {
                frame: 750,
                p: add(at, [25. + 10. * i as f32, 0.]),
                kind: Impact(Scorch, HitSound::Heavy),
                team: 0,
                amount: 51.,
            });
        }
        let mut bus = Bus::default();
        let mut heard = vec![];
        for n in [0, 1, 2, 12] {
            d.frame = 900 + n;
            let m = d.siege.as_mut().unwrap();
            m.time = 750 + n;
            if n == 1 || n == 12 {
                m.events.push(Event {
                    frame: m.time,
                    p: at,
                    kind: Impact(
                        Scorch,
                        if n == 1 {
                            HitSound::Heavy
                        } else {
                            HitSound::Normal
                        },
                    ),
                    team: 0,
                    amount: 21.,
                });
            }
            bus.read(&d, Listener::Hero(0, None), 0., |fx, _, _, _| {
                heard.push(fx)
            });
        }
        assert_eq!(heard, [Open, Blast, Burn]);
    }

    #[test]
    fn one_salvo_per_aoe_silent_other_lane_and_local_pan() {
        use siege::{Event, EventKind as E, Siege};
        let ear = [110., 0.];
        let mut m = Siege::default();
        m.time = 80;
        let mut output = WorldAudio::default();
        for n in 0..4 {
            m.events.push(Event {
                frame: 79,
                kind: E::Impact(
                    Bekonto,
                    if n == 3 {
                        HitSound::Heavy
                    } else {
                        HitSound::Normal
                    },
                ),
                team: 0,
                p: [225. + n as f32 * 3., 0.],
                amount: 18.,
            });
        }
        m.events.push(Event {
            frame: 80,
            kind: E::Tower,
            team: 0,
            p: [145., 915.],
            amount: 0.,
        });
        let mut heard = vec![];
        for _ in 0..4 {
            output.events(&m, Some(0), ear, [1., 0.], |fx, _, pan, _| {
                heard.push((fx, pan))
            });
        }
        assert_eq!(heard.len(), 1);
        assert!(heard[0].0 == Broadhead && heard[0].1 > 0.);
        m.events.push(Event {
            frame: 81,
            kind: E::Impact(Bekonto, HitSound::Normal),
            team: 0,
            p: [210., 0.],
            amount: 7.,
        });
        m.events.push(Event {
            frame: 81,
            kind: E::Tower,
            team: 1,
            p: [220., 0.],
            amount: 0.,
        });
        m.time += 1;
        output.events(&m, Some(0), ear, [-1., 0.], |fx, _, pan, _| {
            heard.push((fx, pan))
        });
        assert_eq!(heard.len(), 2);
        assert!(heard[1].0 == Turret && heard[1].1 < 0.);
    }

    #[test]
    fn chips_are_local_and_the_first_breach_carries_to_both_teams() {
        use siege::{Event, EventKind::*, Siege};
        for id in 0..2 {
            let at = siege::base(id);
            let mut s = Siege::default();
            let mut bus = WorldAudio::default();
            let mut heard = vec![];
            for (frame, p, kind) in [
                (50, at, Fracture { core: false }),
                (51, at, Fracture { core: false }),
                (81, at, Fracture { core: true }),
                (111, siege::base(1 - id), Fracture { core: true }),
                (165, siege::base(1 - id), Breach),
            ] {
                s.time = frame;
                s.events.push(Event {
                    frame,
                    p,
                    team: 0,
                    kind,
                    amount: 0.,
                });
                // Repeated renders of the current committed tick must be silent.
                for _ in 0..3 {
                    bus.events(&s, Some(id), at, [1., 0.], |fx, _, _, _| heard.push(fx));
                }
            }
            assert_eq!(heard, [Masonry, Quartz, SealBreak]);
        }
    }

    #[test]
    fn six_listeners_get_independent_hit_cues_and_all_defenders_hear_the_core() {
        use siege::{Event, EventKind};
        let mut map = siege::Battlefield::<6>::default();
        map.time = 100;
        for (kind, team) in [
            (EventKind::Targeted, 3),
            (EventKind::Alarm, 0),
            (EventKind::Impact(StarBoy, HitSound::Normal), 2),
            (EventKind::Impact(Scorch, HitSound::Normal), 3),
            (EventKind::Impact(StarBoy, HitSound::Normal), 4),
            (EventKind::Impact(Scorch, HitSound::Normal), 5),
        ] {
            map.events.push(Event {
                frame: 100,
                p: HOME,
                team,
                kind,
                amount: 10.,
            });
        }
        for i in 0..6 {
            let mut heard = Vec::new();
            let mut audio = WorldAudio::default();
            for _ in 0..2 {
                audio.events(&map, Some(i), HOME, [1., 0.], |fx, _, _, _| heard.push(fx));
            }
            assert_eq!(heard.contains(&CoreAlarm), i & 1 == 0);
            assert_eq!(heard.contains(&Sentry), i == 3);
            assert_eq!(heard.iter().filter(|&&c| c == Glint).count(), 2);
            assert_eq!(heard.iter().filter(|&&c| c == Burn).count(), 2);
        }
    }

    #[test]
    fn the_fourth_hero_uses_their_own_impact_patch_even_on_another_players_screen() {
        let (mut d, mut boards) = Contest::new(art(), [Scorch, Kumbaba, Abaraku, StarBoy]).unwrap();
        d.phase = Phase::Live(LIMIT);
        d.step(&mut boards, art(), [Command::default(); 4]);
        let slot = enemy_slot(3, 0, false).unwrap();
        d.players[3].roster.a.hit(slot, 10., SUN);
        d.substep(&mut boards, true);
        for i in 0..4 {
            let mut bus = Bus::default();
            let mut heard = Vec::new();
            for _ in 0..2 {
                bus.read(&d, Listener::Hero(i, None), 0., |fx, _, _, _| {
                    heard.push(fx)
                });
            }
            assert_eq!(heard.iter().filter(|&&c| c == Glint).count(), 1);
            assert!(!heard.contains(&SteelHit));
        }
    }

    #[test]
    fn core_alarm_only_reaches_defenders_and_never_plays_twice() {
        use siege::{Event, EventKind::Alarm, Siege};
        for side in 0..2 {
            let mut m = Siege::default();
            let mut bus = WorldAudio::default();
            let mut heard = Vec::new();
            for frame in [70, 71, 91, 340, 340] {
                m.time = frame;
                m.events.push(Event {
                    frame,
                    p: siege::base(0),
                    team: 0,
                    kind: Alarm,
                    amount: 0.,
                });
                bus.events(&m, Some(side), siege::base(1), [1., 0.], |fx, _, _, _| {
                    heard.push(fx)
                });
            }
            if side == 0 {
                assert_eq!(heard, [CoreAlarm, CoreAlarm]);
            } else {
                assert!(heard.is_empty());
            }
        }
    }

    #[test]
    fn unseen_far_cast_stays_consumed_and_the_core_only_breaks_once() {
        use siege::{Event, EventKind as E};
        let mut bus = Bus::default();
        let (mut d, _) = Duel::new(art(), [Scorch, Scorch]).unwrap();
        d.set_siege();
        d.frame = 390;
        d.phase = Phase::Live(LIMIT);
        d.players[1].combat.skills.casts[2] = 1;
        let mut heard = vec![];
        bus.read(&d, Listener::Hero(0, None), 0., |fx, _, _, _| {
            heard.push(fx)
        });
        d.frame += 1;
        d.stage([HOME, add(HOME, [70., 0.])]);
        d.phase = Phase::Finish(30, 0);
        let m = d.siege.as_mut().unwrap();
        m.time = 291;
        m.events.push(Event {
            frame: 290,
            p: siege::base(1),
            kind: E::Shatter,
            team: 1,
            amount: 0.,
        });
        for _ in 0..3 {
            d.frame += 1;
            bus.read(&d, Listener::Hero(0, None), 0., |fx, _, _, _| {
                heard.push(fx)
            });
        }
        assert_eq!(heard, [Open, CoreDown]);
    }

    #[test]
    fn guest_and_fixed_lane_camera_hear_only_their_own_location() {
        use siege::{Event, EventKind as E};
        let (mut d, _) = Duel::new(art(), [Scorch, Scorch]).unwrap();
        d.set_siege();
        d.frame = 210;
        d.phase = Phase::Live(LIMIT);
        let south = siege::at(0., siege::ROAD);
        d.players[0].combat.skills.casts[2] = 1;
        d.players[1].combat.skills.casts[0] = 1;
        let m = d.siege.as_mut().unwrap();
        m.time = 95;
        for kind in [E::Sword, E::Targeted] {
            m.events.push(Event {
                frame: m.time,
                p: south,
                kind,
                team: 0,
                amount: 0.,
            });
        }
        let listen = |listener| {
            let mut heard = vec![];
            Bus::default().read(&d, listener, 0., |fx, _, _, _| heard.push(fx));
            heard
        };
        assert_eq!(listen(Listener::Camera(south)), [Open, Creep]);
        assert_eq!(listen(Listener::Hero(0, None)), [Open, Inferno, Sentry]);
        assert_eq!(listen(Listener::Hero(1, None)), [Open, Bombard]);
    }

    #[test]
    fn breeze_and_water_follow_terrain_but_stay_clear_of_a_fight() {
        let mut scene = WorldAudio::default();
        let mut map = siege::Siege::default();
        map.wave = 1;
        map.time = 60;
        let mut listen = |map: &siege::Siege, pos: V| {
            let mut heard = vec![];
            scene.ambience(map, Some(0), pos, [1., 0.], |fx, _, _, _| heard.push(fx));
            heard
        };
        let river = siege::at(0., siege::BANK);
        assert!(listen(&map, siege::at(0., siege::ROAD)).is_empty());
        assert_eq!(listen(&map, siege::base(0)), [GrassWind]);
        assert!(listen(&map, siege::base(0)).is_empty());
        assert_eq!(listen(&map, river), [RushingWater]);
        map.time += 600;
        map.last_damage[0] = map.time - 1;
        assert!(listen(&map, river).is_empty());
        assert!(listen(&map, siege::base(0)).is_empty());
        map.time += 180;
        assert_eq!(listen(&map, river), [RushingWater]);
        assert_eq!(listen(&map, siege::base(0)), [GrassWind]);
    }

    #[test]
    fn boulder_roll_crossfades_until_interrupted_or_the_match_ends() {
        let (mut d, mut boards) = Duel::new(art(), [Colossus, Kumbaba]).unwrap();
        d.phase = Phase::Live(LIMIT);
        let mut bus = Bus::default();
        let mut hits = vec![];
        let mut count = |d: &Duel, b: &mut Bus| {
            b.read(d, Listener::Hero(0, None), 0., |fx, _, _, _| {
                if fx == RollingRock {
                    hits.push(d.frame);
                }
            });
        };
        let mut cmd = Command {
            mv: [0, 127],
            ..Default::default()
        };
        for t in 0..35 {
            cmd.buttons = if t == 0 { 1 << SHIFT } else { 0 };
            d.step(&mut boards, art(), [cmd, Command::default()]);
            count(&d, &mut bus);
            count(&d, &mut bus);
        }
        assert!(d.players[0].roster.ice.rolling());
        let mut frozen = d.clone();
        let mut last = Bus::default();
        frozen.phase = Phase::Won(0);
        for t in 0..60 {
            frozen.frame += 1;
            count(&frozen, &mut last);
            cmd.buttons = if t == 0 { 1 << SHIFT } else { 0 };
            d.step(&mut boards, art(), [cmd, Command::default()]);
            count(&d, &mut bus);
        }
        assert!(!d.players[0].roster.ice.rolling());
        assert_eq!(hits, [1, 16, 31]);
    }

    #[test]
    fn all_roster_input_sequences_play_their_own_sound_with_cast_geometry() {
        let mut missed = Vec::new();
        for hero in STOCK_HEROES {
            let (mut original, mut b) = Duel::new(art(), [hero, Colossus]).unwrap();
            original.stage([add(HOME, [-66., 0.]), add(HOME, [66., 0.])]);
            original.phase = Phase::Live(LIMIT);
            let shape = art()
                .def(
                    [
                        "fx-sirocco",
                        "fx-cinder",
                        "fx-umbra-knot",
                        "fx-ice-fork",
                        "fx-quill",
                        "fx-sun-spear",
                        "fx-grove-leaf",
                        "fx-saya-feather",
                        "fx-mace",
                        "gh-talon",
                        "fx-wind-curl",
                    ][hero.stock_index()],
                )
                .unwrap();
            for slot in (0..8).filter(|&i| hero.supports_slot(i)) {
                let shape = if hero == Varek {
                    art()
                        .def(match slot {
                            L | B | SHIFT | JUMP => "fx-varek-silver",
                            C => "fx-silver-stake",
                            Q => "fx-varek-cross",
                            E => "fx-holy-flask",
                            R => "fx-varek-ember",
                            _ => unreachable!(),
                        })
                        .unwrap()
                } else {
                    shape
                };
                let mut d = original.clone();
                let mut bus = Bus::default();
                let mut seen = false;
                let mut heard = false;
                let cell = hero == Abaraku && matches!(slot, B | C | SHIFT);
                let tap = if cell { 32 } else { 1 };
                for t in 0..128 {
                    let mut cmd = if cell {
                        let spot = add(HOME, [-66., 130.]);
                        Command::from_keys(&Keys::default(), 0., Some([0., 1.]), Some(spot), false)
                    } else {
                        Command {
                            buttons: LOCK,
                            ..Default::default()
                        }
                    };
                    if cell && t == 1 {
                        cmd.buttons |= 1 << L;
                    }
                    if t == tap || (matches!(hero, Kumbaba | Varek) && slot == JUMP && t == 17) {
                        cmd.buttons |= 1 << slot;
                    }
                    if hero == Colossus && slot == JUMP && (1..23).contains(&t) {
                        cmd.buttons |= 1 << 10;
                    }
                    if slot == B
                        && (1..35).contains(&t)
                        && matches!(hero, StarBoy | Bekonto | Kumbaba)
                    {
                        cmd.buttons |= 1 << 9;
                    }
                    if slot == SHIFT && !cell {
                        cmd.mv = [0, 127];
                    }
                    d.step(&mut b, art(), [cmd, Command::default()]);
                    bus.read(&d, Listener::Hero(0, None), 0., |cue, level, _, _| {
                        if cue == action(hero, slot) && level > 0.1 {
                            heard = true;
                        }
                    });
                    if t >= tap && d.players[0].action_counts()[slot] > 0 {
                        seen |= d.players[0]
                            .combat
                            .fire
                            .pieces
                            .iter()
                            .any(|o| o.def == shape && o.opacity > 0.);
                    }
                    if seen && heard {
                        break;
                    }
                }
                if !seen || !heard {
                    missed.push((hero, slot, seen, heard, d.players[0].action_counts()));
                }
            }
        }
        assert!(
            missed.is_empty(),
            "Missing visual or sound on these button sequences: {missed:?}"
        );
    }

    #[test]
    fn last_sweep_follows_the_fifth_shade_only_if_the_cast_survived() {
        for cancelled in [false, true] {
            let (mut d, mut boards) = Duel::new(art(), [Kumbaba, Colossus]).unwrap();
            d.phase = Phase::Live(LIMIT);
            d.stage([add(HOME, [-130., 0.]), add(HOME, [130., 0.])]);
            let mut bus = Bus::default();
            let mut heard = Vec::new();
            for frame in 0..128 {
                let cmd = Command {
                    buttons: LOCK | (u16::from(frame == 1) << R),
                    ..Default::default()
                };
                if cancelled && frame == 65 {
                    d.players[0].ward.interrupt();
                }
                d.step(&mut boards, art(), [cmd, Command::default()]);
                for _ in 0..2 {
                    bus.read(&d, Listener::Hero(0, Some(&d)), 0., |fx, _, _, _| {
                        if matches!(fx, Flurry | LastArc) {
                            heard.push((fx, frame));
                        }
                    });
                }
            }
            assert_eq!(heard[0], (Flurry, 1));
            if cancelled {
                assert_eq!(heard.len(), 1);
            } else {
                assert_eq!(heard.len(), 2);
                assert_eq!(heard[1], (LastArc, 71));
            }
        }
    }

    #[test]
    fn melee_combos_and_final_fireball_follow_the_actual_chain() {
        for (h, sequence) in [
            (Kumbaba, [Cut, Backslash, SabreEnd]),
            (Colossus, [Punch, IceHook, HammerEnd]),
            (Scorch, [Orb, Orb, OrbEnd]),
        ] {
            let (mut d, mut boards) = Duel::new(art(), [h, Colossus]).unwrap();
            d.phase = Phase::Live(LIMIT);
            d.stage([add(HOME, [-48., 0.]), add(HOME, [48., 0.])]);
            let mut bus = Bus::default();
            let mut heard = Vec::new();
            for frame in 0..180 {
                let cmd = Command {
                    buttons: LOCK | 1 << 8 | u16::from(frame % 15 == 1),
                    ..Default::default()
                };
                d.step(&mut boards, art(), [cmd, Command::default()]);
                bus.read(&d, Listener::Hero(0, None), 0., |fx, _, _, _| {
                    if sequence.contains(&fx) {
                        heard.push(fx)
                    }
                });
                if heard.len() == 3 {
                    break;
                }
            }
            assert_eq!(heard, sequence, "{h:?}");
        }
    }

    #[test]
    fn arrowhead_selection_and_shot_each_have_their_own_sound() {
        let (mut d, mut boards) = Duel::new(art(), [Bekonto, Colossus]).unwrap();
        d.phase = Phase::Live(LIMIT);
        let mut bus = Bus::default();
        let mut heard = Vec::new();
        for n in 0..310u32 {
            let cmd = Command {
                buttons: LOCK | u16::from(n % 104 == 15),
                number: if n % 104 == 3 { 1 + (n / 104) as u8 } else { 0 },
                ..Default::default()
            };
            d.step(&mut boards, art(), [cmd, Command::default()]);
            bus.read(&d, Listener::Hero(0, None), 0., |fx, _, _, _| {
                if matches!(
                    fx,
                    LoadVenom | VenomBolt | LoadFrost | FrostBolt | LoadBlast | Bolt
                ) {
                    heard.push(fx);
                }
            });
        }
        assert_eq!(
            heard,
            [LoadVenom, VenomBolt, LoadFrost, FrostBolt, LoadBlast, Bolt]
        );
    }

    #[test]
    fn all_main_actions_have_different_patches() {
        let mut seen = vec![];
        for h in STOCK_HEROES {
            for slot in (0..8).filter(|&i| h.supports_slot(i)) {
                let fx = action(h, slot);
                assert!(!seen.contains(&fx), "{h:?} slot {slot}");
                seen.push(fx);
            }
        }
        assert_eq!(
            seen.len(),
            STOCK_HEROES
                .iter()
                .map(|h| h.slots().iter().filter(|&&slot| slot < 8).count())
                .sum::<usize>()
        );
    }
}
