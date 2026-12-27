use super::*;

#[test]
fn colossus_bot_holds_space_releases_then_clicks_for_a_damaging_skyfall() {
    let art = crate::tests::art();
    for siege in [false, true] {
        for seat in 0..2 {
            let mut heroes = [Scorch; 2];
            heroes[seat] = Colossus;
            let (mut d, mut stages) = Duel::new(art, heroes).unwrap();
            let center = if siege {
                d.set_siege();
                let progress = &mut d.siege.as_mut().unwrap().progress[seat];
                progress.gain(1, progression::THRESHOLDS[1]);
                assert!(progress.learn(C) && progress.learn(JUMP));
                at(0., -ROAD)
            } else {
                HOME
            };
            d.phase = Phase::Live(LIMIT);
            d.stage([add(center, [-160., 0.]), add(center, [160., 0.])]);
            if siege {
                // Both players have appeared in the first two snapshots.
                for _ in 0..12 {
                    d.step(&mut stages, art, [Command::default(); 2]);
                }
            }
            let mut bot = ArenaBot::default();
            let mut held = 0;
            let mut released = false;
            let mut clicked = false;
            for _ in 0..150 {
                let cmd = match &d.siege {
                    Some(m) => m.bot(&d, seat),
                    None => bot.command(&d, seat),
                };
                assert!(cmd.unassisted());
                let k = cmd.keys();
                let f = &d.players[seat].roster;
                if k.hero.space_held {
                    held += 1;
                } else if held > 0 {
                    released = true;
                }
                if k.primary && f.ice.can_skyfall(&f.a) {
                    assert!(released && f.a.z > 64.);
                    clicked = true;
                }
                let mut cmds = [Command::default(); 2];
                cmds[seat] = cmd;
                let hp = d.players[1 - seat].roster.a.hp;
                d.step(&mut stages, art, cmds);
                if d.players[seat].roster.ice.landings == 1 {
                    assert!(held >= 30 && clicked);
                    assert!(d.players[1 - seat].roster.a.hp < hp);
                    break;
                }
            }
            assert_eq!(
                d.players[seat].roster.ice.landings, 1,
                "siege={siege} seat={seat}"
            );
        }
    }
}

#[test]
fn colossus_bot_uses_winter_and_pops_a_full_stack() {
    let art = crate::tests::art();
    let (mut d, mut stages) = Duel::new(art, [Colossus, Scorch]).unwrap();
    d.set_siege();
    d.phase = Phase::Live(LIMIT);
    d.stage([at(-24., -ROAD), at(24., -ROAD)]);
    let progress = &mut d.siege.as_mut().unwrap().progress[0];
    progress.gain(1, progression::THRESHOLDS[2]);
    for slot in [C, JUMP, E] {
        assert!(progress.learn(slot));
    }
    let mut shield = false;
    let mut recast = false;
    for _ in 0..225 {
        let cmd = d.siege.as_ref().unwrap().bot(&d, 0);
        let f = &d.players[0].roster;
        shield |= f.ice.winter_live() && f.a.shield > 0.;
        if f.ice.winter_live() && cmd.keys().skills[1] {
            assert_eq!(f.a.foes[0].frost, 3);
            recast = true;
        }
        d.step(&mut stages, art, [cmd, Command::default()]);
        if recast {
            assert!(!d.players[0].roster.ice.winter_live());
            break;
        }
    }
    assert!(shield && recast);
}

#[test]
#[ignore = "Colossus bot decisions across both seats and all non-mirror opponents"]
fn skyfall_report() {
    let art = crate::tests::art();
    for siege in [false, true] {
        let mut totals = [0; 6];
        for rival in HEROES.into_iter().filter(|&h| h != Colossus) {
            for seat in 0..2 {
                let mut heroes = [rival; 2];
                heroes[seat] = Colossus;
                let (mut d, mut stages) = Duel::new(art, heroes).unwrap();
                if siege {
                    d.set_siege();
                }
                d.phase = Phase::Live(LIMIT);
                let mut bots = [ArenaBot::default(), ArenaBot::default()];
                let mut stats = [0; 6];
                for _ in 0..if siege { 60 * 180 } else { 60 * 60 } {
                    let cmds = std::array::from_fn(|i| match &d.siege {
                        None => bots[i].command(&d, i),
                        Some(m) => m.bot(&d, i),
                    });
                    let f = &d.players[seat].roster;
                    let jumps = f.ice.landings;
                    let cd = f.a.cd[JUMP];
                    let keys = cmds[seat].keys();
                    stats[0] += usize::from(keys.hero.jump && keys.hero.space_held);
                    stats[2] += usize::from(keys.primary && f.ice.can_skyfall(&f.a));
                    stats[4] += usize::from(f.ice.landing_preview.is_some());
                    d.step(&mut stages, art, cmds);
                    let f = &d.players[seat].roster;
                    stats[1] += usize::from(f.a.cd[JUMP] > cd + 1.);
                    stats[3] += usize::from(f.ice.landings > jumps);
                    stats[5] += 1;
                    if !matches!(d.phase, Phase::Live(_)) {
                        break;
                    }
                }
                println!("SKYFALL siege={siege} seat={seat} rival={rival:?} {stats:?}");
                for (sum, n) in totals.iter_mut().zip(stats) {
                    *sum += n;
                }
            }
        }
        println!("SKYFALL TOTAL siege={siege} [requests, launches, clicks, landings, preview_frames, frames] {totals:?}");
    }
}

#[test]
fn level_one_colossus_bot_uses_a_dodgeable_fist_without_an_unlearned_charge() {
    let art = crate::tests::art();
    for dodge in [false, true] {
        let (mut d, mut stages) = Duel::new(art, [Colossus, Scorch]).unwrap();
        d.set_siege();
        d.phase = Phase::Live(LIMIT);
        d.stage([at(-140., -ROAD), at(140., -ROAD)]);
        for _ in 0..39 {
            d.step(&mut stages, art, [Command::default(); 2]);
        }
        let m = d.siege.as_mut().unwrap();
        assert!(m.progress[0].learn(C));
        let fist = d.siege.as_ref().unwrap().bot(&d, 0);
        assert!(fist.unassisted() && fist.keys().hero.giant);
        for t in 0..30 {
            let cmd = if t == 0 {
                fist
            } else {
                d.siege.as_ref().unwrap().bot(&d, 0)
            };
            assert!(!cmd.keys().hero.space_held);
            let mut k = Keys::default();
            if dodge {
                k.mv = [0., -1.];
            }
            d.step(
                &mut stages,
                art,
                [cmd, Command::from_keys(&k, 0., None, None, false)],
            );
        }
        assert_eq!(d.players[1].roster.a.hp == Scorch.hp(), dodge);
        assert_eq!(d.players[0].roster.a.uses[C], 1);
    }
}
