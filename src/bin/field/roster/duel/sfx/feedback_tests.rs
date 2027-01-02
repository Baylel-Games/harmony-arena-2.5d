//! Listen through the normal 60 Hz simulation. No sound device, GUI or
//! hand-scheduled impacts. Keep hit confirmation and spatial mixing active.
use super::*;
use crate::tests::art;

fn stage(hero: Hero, range: f32) -> (Duel, Boards) {
    let (mut d, b) = Duel::new(art(), [hero, Colossus]).unwrap();
    d.stage([add(HOME, [-range / 2., 0.]), add(HOME, [range / 2., 0.])]);
    d.phase = Phase::Live(LIMIT);
    (d, b)
}

#[test]
fn distant_storm_attacks_are_consumed_in_the_far_lane() {
    use super::super::kit_tests::game;
    use susuki::sound::Sound;
    let (mut d, _) = game([StarBoy, Boran], true, [O, [800., 0.]]);
    let listener = Listener::Hero(0, None);
    let sound = Sound::default();
    let mut bus = Bus::default();
    d.players[1].roster.boran.combo.audio.swing(0, false);
    assert_eq!(listener.seat(&d, 1, [1., 0.]).0, 0.);
    bus.duel(&mut d, listener, 0., &sound);

    struct NoReplay;
    impl StormSink for NoReplay {
        fn play(&self, _: &Clip, _: f32, _: f32, _: f32) {
            panic!("a distant cue was left pending");
        }
    }
    d.players[1].roster.boran.sound(&NoReplay);
}

#[test]
fn wind_sphere_reflection_has_one_parry_even_when_the_label_persists() {
    use super::super::kit_tests::{at, game};
    let (mut d, mut b) = game([WindDancer, StarBoy], false, [O, [178., 0.]]);
    let mut bus = Bus::default();
    let mut cmds = [at(Q, d.players[1].position), at(L, d.players[0].position)];
    let mut parries = 0;
    for _ in 0..80 {
        d.step(&mut b, art(), cmds);
        cmds = cmds.map(Command::hold);
        for _ in 0..2 {
            bus.read(&d, Listener::Hero(0, Some(&d)), 0., |cue, _, _, _| {
                if cue == Parried {
                    parries += 1;
                }
            });
        }
    }
    assert_eq!(d.players[0].roster.wind.guard.count, 1);
    assert_eq!(parries, 1);
}

#[test]
fn ghoul_casts_keep_their_own_cues_across_repeated_frames() {
    let (mut d, mut b) = stage(Ghoul, 170.);
    let mut bus = Bus::default();
    let mut heard = Vec::new();
    for t in 0..340 {
        let mut cmd = Command::default();
        match t {
            1 | 62 => cmd.buttons = 1 << B,
            88 => cmd.buttons = 1 << C,
            120 => cmd.buttons = 1 << SHIFT,
            260 | 276 => cmd.buttons = 1 << JUMP,
            _ => {}
        }
        d.step(&mut b, art(), [cmd, Command::default()]);
        for _ in 0..2 {
            bus.read(&d, Listener::Hero(0, Some(&d)), 0., |cue, _, _, _| {
                if matches!(
                    cue,
                    FrostboneCall | FrostboneHunt | BlackGrasp | ShadowIn | ShadowOut | GhoulJump | GhoulLand
                ) {
                    heard.push(cue);
                }
            });
        }
    }
    assert_eq!(
        heard,
        [
            FrostboneCall,
            FrostboneHunt,
            BlackGrasp,
            ShadowIn,
            ShadowOut,
            GhoulJump,
            GhoulJump,
            GhoulLand
        ]
    );
    assert_eq!(contact(Ghoul, HitSound::Hound), FrostboneHit);
    assert_eq!(contact(Ghoul, HitSound::Meteor), VoidboneBlast);
}

#[test]
fn varek_bell_tolls_once_per_phase_even_if_the_body_starts_another_move() {
    for (range, marked) in [(240., true), (525., false)] {
        let (mut d, mut b) = stage(Varek, range);
        let mut bus = Bus::default();
        let mut heard = Vec::new();
        for t in 0..132 {
            let cmd = Command {
                buttons: LOCK
                    | match t {
                        1 => 1 << R,
                        43 => 1 << C,
                        _ => 0,
                    },
                ..Default::default()
            };
            d.step(&mut b, art(), [cmd, Command::default()]);
            let r = &d.players[0].roster;
            for _ in 0..2 {
                bus.read(&d, Listener::Hero(0, Some(&d)), 0., |cue, _, _, _| {
                    let at = match cue {
                        BellDraw | BellSweep => None,
                        BellMark => Some(varek::BELL_HIT),
                        BellLock => Some(varek::BELL_LOCK),
                        BellJudgment => Some(varek::BELL_STRIKE),
                        _ => return,
                    };
                    if let Some(at) = at {
                        let f = r.varek.bell.as_ref().unwrap().f;
                        assert!((at..at + 1.).contains(&f), "{cue:?} f{f}");
                    }
                    heard.push(cue);
                });
            }
        }
        let mut expected = vec![BellDraw, BellSweep];
        if marked {
            expected.extend([BellMark, BellLock, BellJudgment]);
        }
        assert_eq!(d.players[0].roster.a.uses[C], 1);
        assert_eq!(heard, expected, "range {range}");
    }
}

#[test]
fn varek_whipnado_sounds_each_turn_once_and_stops_on_cancel() {
    for cancel in [None, Some(48)] {
        let (mut d, mut b) = stage(Varek, 190.);
        let mut bus = Bus::default();
        let mut heard = Vec::new();
        for t in 0..192 {
            let cmd = Command {
                buttons: if t == 1 || Some(t) == cancel {
                    1 << B
                } else {
                    0
                },
                ..Default::default()
            };
            d.step(&mut b, art(), [cmd, Command::default()]);
            for _ in 0..2 {
                bus.read(&d, Listener::Hero(0, Some(&d)), 0., |cue, _, _, _| {
                    if matches!(cue, WhipUncoil | WhipOrbit) {
                        heard.push(cue);
                    }
                });
            }
        }
        let mut expected = vec![WhipUncoil];
        expected.extend(vec![WhipOrbit; if cancel.is_some() { 2 } else { 6 }]);
        assert_eq!(heard, expected);
    }
}

#[test]
fn varek_vault_sounds_the_ground_strike_once_at_any_target_distance() {
    for range in [85., 200.] {
        let (mut d, mut b) = stage(Varek, range);
        let mut bus = Bus::default();
        let mut heard = Vec::new();
        for t in 0..50 {
            let cmd = Command {
                buttons: LOCK | (u16::from(matches!(t, 1 | 17)) << JUMP),
                ..Default::default()
            };
            d.step(&mut b, art(), [cmd, Command::default()]);
            let cast = d.players[0].roster.varek.cast;
            // Read the same view twice, as on a frame presented again
            // while waiting for the next confirmed network tick.
            for _ in 0..2 {
                bus.read(&d, Listener::Hero(0, Some(&d)), 0., |cue, _, _, _| {
                    match cue {
                        DustLeap => assert_eq!(t, 1),
                        VaultCast => assert_eq!(t, 17),
                        VaultLash => assert!(cast.is_some_and(|c| (5. ..6.).contains(&c.f))),
                        VaultRise => assert!(cast.is_some_and(|c| {
                            c.kind == varek::Move::Vault && c.hit && (8. ..9.).contains(&c.f)
                        })),
                        _ => return,
                    }
                    heard.push(cue);
                });
            }
        }
        let expected = vec![DustLeap, VaultCast, VaultLash, VaultRise];
        assert_eq!(heard, expected, "range {range}");
    }
}

fn aim_portal(t: u32) -> Command {
    let spot = add(HOME, [43., 102.]);
    let mut cmd = Command::from_keys(&Keys::default(), 0., Some([0., 1.]), Some(spot), false);
    match t {
        1 => cmd.buttons |= 1 << L,
        36 => cmd.buttons |= 1 << C,
        _ => {}
    }
    cmd
}

#[test]
fn pull_tracks_the_portal_until_expiry_or_detonation() {
    for pop in [false, true] {
        let (mut d, mut b) = stage(Abaraku, 190.);
        let mut bus = Bus::default();
        let mut windows = vec![];
        let mut endings = vec![];
        let mut start = vec![];
        let mut pan = vec![];
        for t in 0..195 {
            let mut cmd = aim_portal(t);
            if pop && t == 92 {
                cmd.buttons |= 1 << B;
            }
            d.step(&mut b, art(), [cmd, Command::default()]);
            for _ in 0..2 {
                bus.read(
                    &d,
                    Listener::Hero(0, Some(&d)),
                    0.,
                    |fx, _, x, _| match fx {
                        Gravity => start.push(t),
                        Vortex => {
                            windows.push(t);
                            pan.push(x);
                        }
                        VortexEnd | CollapseOrb => endings.push((t, fx)),
                        _ => {}
                    },
                );
            }
        }
        assert_eq!(start, [36]);
        assert!((53..=55).contains(&windows[0]), "{windows:?}");
        assert!(windows.windows(2).all(|w| w[1] - w[0] == patches::HOP));
        assert!(
            pan.iter().any(|&p| p > 0.30) && pan.iter().any(|&p| p < 0.15),
            "{pan:?}"
        );
        if pop {
            assert_eq!(endings, [(92, CollapseOrb)]);
            assert!(windows.iter().all(|&t| t < 92));
        } else {
            assert_eq!(windows.len(), 7);
            assert_eq!(endings, [(windows[0] + 7 * patches::HOP, VortexEnd)]);
        }
    }
}

#[test]
fn a_bolt_keeps_its_tip_when_the_next_round_changes_in_flight() {
    let (mut d, mut b) = stage(Bekonto, 310.);
    let mut bus = Bus::default();
    let mut sounds = vec![];
    for t in 0..165 {
        let cmd = Command {
            buttons: LOCK | u16::from(t == 85),
            number: match t {
                1 => 1,
                94 => 2,
                _ => 0,
            },
            ..Default::default()
        };
        d.step(&mut b, art(), [cmd, Command::default()]);
        bus.read(&d, Listener::Hero(0, None), 0., |fx, _, _, _| {
            if matches!(fx, VenomBolt | LoadFrost | FrostTip | VenomTip | PoisonTick) {
                sounds.push(fx);
            }
        });
    }
    assert!(
        sounds.starts_with(&[VenomBolt, LoadFrost, VenomTip, PoisonTick]),
        "{sounds:?}"
    );
}

#[test]
fn low_damage_heavy_attacks_keep_their_impact_and_guard_takes_priority() {
    for (hero, key, fx) in [
        (Scorch, C, Blast),
        (Scorch, E, LavaHit),
        (Kumbaba, Q, DuneHit),
        (Colossus, C, Crush),
    ] {
        let (mut d, mut b) = stage(hero, 127.);
        let mut bus = Bus::default();
        let mut heard = vec![];
        for t in 0..146 {
            let cmd = Command {
                buttons: LOCK | (u16::from(t == 2) << key),
                ..Default::default()
            };
            d.step(&mut b, art(), [cmd, Command::default()]);
            bus.read(&d, Listener::Hero(0, None), 0., |fx, _, _, _| {
                heard.push(fx)
            });
        }
        assert!(
            d.labels[1].hp > 0. && d.labels[1].hp < 35.,
            "{hero:?} {}",
            d.labels[1].hp
        );
        assert!(heard.contains(&fx), "{hero:?} {heard:?}");
        d.frame += 22;
        d.labels[1].block(d.frame, "PARRY");
        heard.clear();
        bus.read(&d, Listener::Hero(0, None), 0., |fx, _, _, _| {
            heard.push(fx)
        });
        assert_eq!(heard, [Parried]);
    }
}

#[test]
fn ground_bursts_are_spatial_and_do_not_claim_an_enemy_hit() {
    let (mut d, _) = stage(Scorch, 210.);
    let mut details = Details::default();
    let field = &mut d.players[0];
    let ear = field.position;
    let axis = [1., 0.];
    field
        .combat
        .fire
        .surface
        .burst(add(ear, [184., 0.]), HitSound::Normal);
    let (fx, gain, pan) = details.on_ground(field, 3, ear, axis).unwrap();
    assert_eq!(fx, Fizzle);
    assert!(pan > 0. && gain < contact_level(Burn, false, false));
    assert!(details.on_ground(field, 21, ear, axis).is_none());
    for (n, kind) in [HitSound::Heavy, HitSound::Lava, HitSound::Meteor]
        .into_iter()
        .enumerate()
    {
        field.combat.fire.surface.burst(ear, kind);
        let tick = 30 + 9 * n as u32;
        let (cue, _, _) = details.on_ground(field, tick, ear, axis).unwrap();
        assert_ne!(cue, contact(Scorch, kind));
    }
    field
        .combat
        .fire
        .surface
        .burst(add(ear, [0., 880.]), HitSound::Heavy);
    assert!(details.on_ground(field, 58, ear, axis).is_none());
    assert!(details
        .on_ground(field, 78, add(ear, [0., 880.]), axis)
        .is_none());
}

#[test]
fn traps_nets_and_hounds_sound_at_the_victim_without_an_arrow_hit() {
    for (key, distance, cue) in [(C, 146., Bite), (Q, 155., Snag), (E, 61., Clamp)] {
        let (mut d, mut b) = stage(Bekonto, distance);
        let mut bus = Bus::default();
        let mut heard = vec![];
        for t in 0..195 {
            let cmd = Command {
                buttons: LOCK | (u16::from(t == 1) << key),
                ..Default::default()
            };
            d.step(&mut b, art(), [cmd, Command::default()]);
            bus.read(&d, Listener::Hero(0, None), 0., |fx, _, pan, _| {
                heard.push((fx, pan));
            });
        }
        assert!(
            heard.iter().any(|&(fx, p)| fx == cue && p > 0.),
            "{cue:?}: {heard:?}"
        );
        assert!(!heard.iter().any(|&(fx, _)| matches!(fx, Shaft | Broadhead)));
    }
}

#[test]
fn only_the_bolt_that_freezes_a_target_has_the_ice_lock_sound() {
    let (mut d, mut b) = stage(Bekonto, 144.);
    let mut bus = Bus::default();
    let mut heard = vec![];
    for t in 0..198 {
        let cmd = Command {
            buttons: LOCK | (1 << 8) | u16::from(t == 1),
            number: 2,
            ..Default::default()
        };
        d.step(&mut b, art(), [cmd, Command::default()]);
        bus.read(&d, Listener::Hero(0, None), 0., |fx, _, _, _| {
            if matches!(fx, FrostTip | FreezeTip) {
                heard.push(fx);
            }
        });
    }
    assert!(
        heard.starts_with(&[FrostTip, FrostTip, FrostTip, FreezeTip, FrostTip]),
        "{heard:?}"
    );
    assert_eq!(heard.iter().filter(|&&fx| fx == FreezeTip).count(), 1);
}

#[test]
fn winter_shatter_follows_its_visible_beat() {
    let (mut d, mut b) = stage(Colossus, 127.);
    let mut bus = Bus::default();
    let mut cues = vec![];
    for t in 0..439 {
        let cmd = Command {
            buttons: LOCK | if t == 2 { 1 << E } else { 0 },
            ..Default::default()
        };
        d.step(&mut b, art(), [cmd, Command::default()]);
        for _ in 0..2 {
            bus.read(&d, Listener::Hero(0, Some(&d)), 0., |fx, _, _, _| {
                if matches!(fx, Rime | Cleave) {
                    cues.push((fx, t));
                }
            });
        }
    }
    // The one burst lands at the end of the 240th frame, counting frame 2.
    assert_eq!(cues, [(Rime, 241)]);
}

#[test]
fn a_poison_tick_never_steals_the_next_impact() {
    let (mut d, _) = stage(Bekonto, 120.);
    let mut bus = Bus::default();
    let mut heard = vec![];
    for (frame, sound) in [
        (11, HitSound::PoisonTick),
        (12, HitSound::IceArrow),
        (39, HitSound::BlastArrow),
        (39, HitSound::PoisonTick),
    ] {
        d.frame = frame;
        d.labels[1].strike(frame, 2., 0., sound);
        if sound == HitSound::BlastArrow {
            continue;
        }
        for _ in 0..2 {
            bus.read(&d, Listener::Hero(0, Some(&d)), 0., |fx, _, _, _| {
                heard.push(fx)
            });
        }
    }
    assert_eq!(heard, [Open, PoisonTick, FrostTip, BlastTip]);
}

#[test]
fn a_void_shield_absorbs_a_fireball_without_a_flame_or_sword_hit() {
    let (mut d, mut b) = Duel::new(art(), [Scorch, Abaraku]).unwrap();
    d.stage([add(HOME, [-100., 0.]), add(HOME, [100., 0.])]);
    d.phase = Phase::Live(LIMIT);
    let mut bus = Bus::default();
    let mut heard = vec![];
    for t in 0..78 {
        let cmd = |k| Command {
            buttons: LOCK | (u16::from(t == 1) << k),
            ..Default::default()
        };
        d.step(&mut b, art(), [cmd(L), cmd(Q)]);
        bus.read(&d, Listener::Hero(1, None), 0., |fx, _, _, _| {
            heard.push(fx)
        });
    }
    assert!(heard.contains(&Absorb), "{heard:?}");
    assert!(!heard.iter().any(|fx| matches!(fx, Burn | Blast | Parried)));
}

#[test]
fn ultimates_play_the_release_once_and_only_after_windup() {
    for (hero, expected) in [(Scorch, Detonate), (Colossus, FaultRip)] {
        for cancel in [false, true] {
            let (mut d, mut b) = stage(hero, 200.);
            let mut bus = Bus::default();
            let mut heard = vec![];
            for frame in 0..145 {
                if frame == 7 && cancel {
                    d.players[0].interrupt_launch();
                }
                let cmd = Command {
                    buttons: LOCK | (u16::from(frame == 1) << R),
                    ..Default::default()
                };
                d.step(&mut b, art(), [cmd, Command::default()]);
                for _ in 0..2 {
                    bus.read(&d, Listener::Hero(0, Some(&d)), 0., |fx, _, _, _| {
                        if fx == expected {
                            heard.push(fx);
                        }
                    });
                }
            }
            assert_eq!(heard, if cancel { vec![] } else { vec![expected] });
        }
    }
}

#[test]
fn roster_sound_reel() {
    let mut sound = Sound::default();
    sound.record();
    for (hero, range, frames, expected) in [
        (StarBoy, 190., 159, &[Twin, Glint][..]),
        (Scorch, 174., 251, &[Orb, Burn, Giant, Blast]),
        (Abaraku, 190., 206, &[Ray, Gravity, Vortex, VortexEnd]),
        (Kumbaba, 73., 119, &[Cut, Backslash, SabreEnd, SteelHit]),
        (
            Colossus,
            76.,
            260,
            &[Punch, IceHook, HammerEnd, FrostHit, Crush],
        ),
        (Saya, 74., 205, &[Talon, BootHit, LowSweep]),
        (Ghoul, 77., 185, &[RakeLeft, RakeRight, RakeHit]),
        (
            Varek,
            94.,
            245,
            &[
                ChainDraw,
                ChainSnap,
                ReverseSnap,
                ArcSnap,
                ChainHit,
                StakeDraw,
                StakeRush,
                StakeDrive,
                HunterTurn,
                HunterLand,
            ],
        ),
        (Bekonto, 180., 270, &[VenomTip, FrostTip, BlastTip]),
        (
            Elder,
            186.,
            208,
            &[BriarCast, SeedStrike, PlantBud, BloomBite],
        ),
    ] {
        let (mut d, mut b) = stage(hero, range);
        let mut bus = Bus {
            round: d.round,
            started: true,
            ..Default::default()
        };
        let mut mixer = Mixer::default();
        let mut heard = vec![];
        for t in 0..frames {
            let mut cmd = Command {
                buttons: LOCK,
                ..Default::default()
            };
            match hero {
                StarBoy | Kumbaba | Colossus | Scorch | Elder | Saya | Varek | Ghoul | Boran | WindDancer => {
                    let end = match hero {
                        StarBoy => 133,
                        Scorch => 94,
                        Kumbaba => 81,
                        _ => 116,
                    };
                    if (7..end).contains(&t) {
                        cmd.buttons |= 1 << 8;
                        if t == 7 {
                            cmd.buttons |= 1 << L;
                        }
                    }
                    if t == 145 && matches!(hero, Colossus | Scorch | Elder | Saya | Varek) {
                        cmd.buttons |= 1 << C;
                    }
                }
                Abaraku => cmd = aim_portal(t),
                Bekonto => {
                    if t % 96 == 3 {
                        cmd.number = 1 + (t / 96) as u8;
                    }
                    if t % 96 == 18 {
                        cmd.buttons |= 1 << L;
                    }
                }
            }
            d.step(&mut b, art(), [cmd, Command::default()]);
            bus.read(&d, Listener::Hero(0, None), 0., |fx, gain, pan, rate| {
                heard.push((t, fx));
                mixer.play(&sound, fx, gain, pan, rate);
            });
            sound.tick(1. / 60.);
            sound.advance(1. / 60.);
        }
        println!("{hero:?} {heard:?}");
        for cue in expected {
            assert!(
                heard.iter().any(|(_, fx)| fx == cue),
                "{hero:?} missing {cue:?}"
            );
        }
    }
    if let Some(path) = std::env::var_os("HARMONY_SFX_WAV") {
        sound.save(std::path::Path::new(&path)).unwrap();
    }
}
