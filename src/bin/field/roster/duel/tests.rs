use super::*;
use crate::tests::art;
use sync::Match;

fn fight(h: [Hero; 2], span: f32) -> (Duel, Boards) {
    let (mut d, b) = Duel::new(art(), h).unwrap();
    d.stage([add(HOME, [-span / 2., 0.]), add(HOME, [span / 2., 0.])]);
    d.phase = Phase::Live(LIMIT);
    (d, b)
}
fn attack(n: usize) -> Command {
    Command {
        buttons: LOCK | 1 << n,
        ..Default::default()
    }
}
const IDLE: Command = Command {
    mv: [0; 2],
    buttons: 0,
    number: 0,
    point: [0; 2],
    heading: [0; 2],
};

#[test]
fn three_player_arena_has_equal_spacing_and_each_hero_can_damage_both_opponents() {
    let (mut d, mut boards) = Contest::new(art(), [Abaraku; 3]).unwrap();
    d.phase = Phase::Live(LIMIT);
    let side = dist(d.players[0].position, d.players[1].position);
    for (i, player) in d.players.iter().enumerate() {
        assert!((dist(player.position, HOME) - 180.).abs() < 0.01);
        assert!((dist(player.position, d.players[(i + 1) % 3].position) - side).abs() < 0.01);
        assert_eq!(player.roster.a.foes.iter().filter(|f| !f.hidden).count(), 2);
    }

    // Both attack directions include P3, whose primary XOR slot is absent.
    for offset in [1, 2] {
        let bodies = d.snapshot();
        let shots = std::array::from_fn(|i| {
            let j = (i + offset) % 3;
            let keys = Keys {
                primary: true,
                ..Default::default()
            };
            let cmd = Command::from_keys(&keys, 0., None, Some(bodies[j].p), true);
            assert_eq!(
                cmd.lock(i, bodies[i].p, &bodies, false),
                enemy_slot(i, j, false)
            );
            cmd
        });
        d.step(&mut boards, art(), shots);
        for i in 0..3 {
            let j = (i + offset) % 3;
            assert_eq!(d.labels[j].source, Some(i));
            assert_eq!(d.players[j].roster.a.hp, Abaraku.hp() - 6.5 * offset as f32);
        }
        for _ in 0..30 {
            d.step(&mut boards, art(), [IDLE; 3]);
        }
    }
}

#[test]
fn trio_elimination_draw_and_third_player_victory_use_only_three_votes() {
    let heroes = [Abaraku, Bekonto, Colossus];
    let (mut d, mut boards) = Contest::new(art(), heroes).unwrap();
    d.phase = Phase::Live(1);
    d.step(&mut boards, art(), [IDLE; 3]);
    assert_eq!(d.phase, Phase::Finish(FINISH, 3));
    assert_eq!(d.score, [0; 3]);
    for round in 1..=2 {
        d.phase = Phase::Live(LIMIT);
        d.players[0].roster.a.hp = 0.;
        d.step(&mut boards, art(), [attack(L), IDLE, IDLE]);
        assert!(matches!(d.phase, Phase::Live(_)));
        assert!(!d.snapshot()[0].alive);
        assert_eq!(d.players[0].action_counts()[L], 0);
        let p3 = &d.players[2];
        let lock = attack(L).lock(2, p3.position, &d.snapshot(), false);
        assert_eq!(lock, enemy_slot(2, 1, false));
        d.players[1].roster.a.hp = 0.;
        d.step(&mut boards, art(), [IDLE; 3]);
        assert_eq!(d.phase, Phase::Finish(FINISH, 2));
        assert_eq!(d.score, [0, 0, round]);
        for _ in 0..FINISH {
            d.step(&mut boards, art(), [IDLE; 3]);
        }
        if round == 1 {
            assert_eq!(d.players[2].position, arena_spawn::<3>(0));
        }
    }
    assert_eq!(d.phase, Phase::Won(2));
    d.step(&mut boards, art(), heroes.map(Command::vote));
    assert_eq!(d.phase, Phase::Ready(READY));
    assert_eq!(d.score, [0; 3]);
}

#[test]
fn trio_prediction_corrects_a_late_guest_without_waiting_for_a_fourth() {
    let heroes = [StarBoy, Bekonto, Kumbaba];
    assert!(sync::Simulation::on_map(art(), heroes, 0, true).is_err());
    let mut peers = [0, 1, 2].map(|seat| {
        let mut sim = sync::Simulation::on_map(art(), heroes, seat, false).unwrap();
        sim.confirmed.phase = Phase::Live(LIMIT);
        sim.view.phase = Phase::Live(LIMIT);
        Box::new(sim)
    });
    let packets = peers.each_mut().map(|sim| {
        let mv = [[127, 0], [-127, 0], [0, 127]][sim.local];
        sim.submit(Command { mv, ..IDLE }).unwrap()
    });
    for sim in &mut peers {
        let first = (sim.local + 1) % 3;
        let late = (sim.local + 2) % 3;
        sim.receive(first, packets[first]).unwrap();
        sim.reconcile(art()).unwrap();
        assert_eq!((sim.view.frame, sim.confirmed.frame), (1, 0));
        let prediction = sim.view.signature();
        sim.receive(late, packets[late]).unwrap();
        sim.reconcile(art()).unwrap();
        assert_eq!(sim.confirmed.frame, 1);
        assert_ne!(sim.view.signature(), prediction);
        assert_eq!(sim.view.signature(), sim.confirmed.signature());
        assert!(sim.receive(3, packets[0]).is_err());
    }
    let digest = peers[0].confirmed.signature();
    assert!(peers.iter().all(|sim| sim.confirmed.signature() == digest));
}

#[test]
fn cannon_needs_a_lead_to_hit_a_strafing_hero_directly() {
    for lead in [false, true] {
        let (mut game, mut boards) = fight([StarBoy, Scorch], 420.);
        let run = Command {
            mv: [0, 127],
            ..IDLE
        };
        // A tap fires at 300 ms. The locked shot sees exactly 125 ms of
        // sidestepping after commitment. Manual aim can lead by that distance.
        for frame in 0..18 {
            let current = game.players[1].position;
            let direction = towards(add(HOME, [210., 0.]), current);
            let shot = if lead && frame == 10 {
                Command::free_point(&Keys::default(), offset(current, direction, 30.))
            } else if frame == 0 {
                attack(B)
            } else {
                attack(B).hold()
            };
            game.step(&mut boards, art(), [shot, run]);
            if frame < 17 {
                assert_eq!(game.players[1].roster.a.hp, Scorch.hp());
            }
        }
        assert_eq!(game.players[0].action_counts()[B], 1);
        let damage = Scorch.hp() - game.players[1].roster.a.hp;
        let expected = if lead { 25. } else { 25. * 15. / 35. };
        assert!(
            (damage - expected).abs() < 0.001,
            "lead={lead} damage={damage}"
        );
        assert!(!game.players[1].roster.tumbling());
    }
}

#[test]
fn star_cannon_splashes_around_the_first_hit_without_double_damage_or_collateral_launch() {
    for (held, damage) in [(0, 25.), (36, 35.), (72, 47.), (108, 53.), (144, 60.)] {
        let (mut game, mut boards) = Contest::new(art(), [StarBoy, Scorch, Saya]).unwrap();
        game.phase = Phase::Live(LIMIT);
        let nearby = add(HOME, [0., 60.]);
        game.stage([add(HOME, [-220., 0.]), HOME, nearby]);
        // Aim beyond both enemies so a blast at the cursor would miss them.
        let aim = add(HOME, [200., 0.]);
        for frame in 0..held + 20 {
            let mut keys = Keys::default();
            keys.skills[2] = frame == 0;
            keys.hero.guard_held = frame < held;
            game.step(
                &mut boards,
                art(),
                [Command::free_point(&keys, aim), IDLE, IDLE],
            );
            if game.players[0].action_counts()[B] == 1 {
                break;
            }
        }
        assert_eq!(game.players[1].roster.a.hp, Scorch.hp() - damage);
        let splash = Saya.hp() - game.players[2].roster.a.hp;
        assert!(
            (splash - damage * 15. / 35.).abs() < 0.001,
            "held={held} splash={splash}"
        );
        assert!(!game.players[2].roster.tumbling());
        for _ in 0..8 {
            game.step(&mut boards, art(), [IDLE; 3]);
        }
        assert!(dist(game.players[2].position, nearby) < 0.01);
    }
}

#[test]
fn star_cannon_needs_two_charges_to_launch_or_prevent_an_immediate_escape() {
    // At 60 Hz the launch becomes available at exactly frame 72.
    for (held, damage) in [
        (0, 25.),
        (36, 35.),
        (71, 35.),
        (72, 47.),
        (108, 53.),
        (144, 60.),
    ] {
        let (mut game, mut boards) = fight([StarBoy, Saya], 300.);
        let start = game.players[1].position;
        for frame in 0..held + 20 {
            let mut keys = Keys::default();
            keys.skills[2] = frame == 0;
            keys.hero.guard_held = frame < held;
            game.step(
                &mut boards,
                art(),
                [Command::free_point(&keys, start), IDLE],
            );
            if game.players[0].action_counts()[B] == 1 {
                break;
            }
        }
        let launch = held >= 72;
        assert_eq!(game.players[0].recharge(B).1, 5.);
        assert_eq!(
            game.players[1].roster.a.hp,
            Saya.hp() - damage,
            "held={held}"
        );
        assert_eq!(game.players[1].roster.tumbling(), launch, "held={held}");

        // Try a dash on the next frame, then replay without player movement
        // to measure the shove or flight separately.
        let mut escape = game.clone();
        escape.step(&mut boards, art(), [IDLE, attack(SHIFT)]);
        assert_eq!(
            escape.players[1].action_counts()[SHIFT],
            if launch { 0 } else { 1 }
        );
        for _ in 0..37 {
            game.step(&mut boards, art(), [IDLE; 2]);
        }
        let dx = game.players[1].position[0] - start[0];
        if launch {
            // 270 units of flight plus the first tick of skid.
            assert!((269.0..275.0).contains(&dx), "held={held} dx={dx}");
        } else {
            assert!((dx - 36.).abs() < 0.2, "held={held} dx={dx}");
        }
    }
}

#[test]
fn parrying_a_tapped_star_cannon_blocks_the_shove_and_damage() {
    let (mut game, mut boards) = fight([StarBoy, Saya], 300.);
    let start = game.players[1].position;
    for frame in 0..42 {
        let shot = if frame == 0 {
            attack(B)
        } else {
            attack(B).hold()
        };
        let guard = if frame == 14 { attack(E) } else { IDLE };
        game.step(&mut boards, art(), [shot, guard]);
    }
    assert_eq!(game.players[1].roster.swallow.parries, 1);
    assert_eq!(game.players[1].roster.a.hp, Saya.hp());
    assert!(!game.players[1].roster.tumbling());
    // A leaked shove would shorten Saya's 150-unit counter.
    assert!((start[0] - game.players[1].position[0] - 150.).abs() < 0.1);
}

#[test]
fn scorch_bombardment_hits_four_times_and_refreshes_one_continuous_burn() {
    let (mut d, mut b) = fight([Scorch, Bekonto], 182.);
    let mut changes = vec![];
    let mut hp = Bekonto.hp();
    for frame in 0..265 {
        let q = if frame == 0 || frame == 205 {
            attack(Q)
        } else {
            IDLE
        };
        d.step(&mut b, art(), [q, IDLE]);
        let current = d.players[1].roster.a.hp;
        if hp != current {
            changes.push((frame, hp - current));
            hp = current;
        }
    }
    let f = &d.players[0];
    assert_eq!(f.recharge(Q).1, 8.);
    assert_eq!(f.combat.skills.casts[0], 1);
    assert_eq!(f.combat.skills.landed, 4);
    assert_eq!(
        changes.iter().filter(|(_, dmg)| *dmg == 11.).count(),
        4,
        "{changes:?}"
    );
    let ticks: Vec<_> = changes
        .iter()
        .filter_map(|&(frame, damage)| (damage == 3.).then_some(frame))
        .collect();
    assert_eq!(ticks.len(), 4, "{changes:?}");
    assert!(
        ticks.windows(2).all(|pair| pair[1] - pair[0] == 27),
        "{ticks:?}"
    );
    assert_eq!(hp, Bekonto.hp() - 44. - 12.);
}

#[test]
fn scorch_meteors_and_lava_wave_both_wait_eight_seconds_before_recasting() {
    let seconds = 8;
    for slot in [Q, E] {
        let (mut d, mut b) = fight([Scorch, Bekonto], 182.);
        let frames = seconds * 60;
        for frame in 0..frames {
            let cmd = if frame == 0 || frame == frames - 30 {
                attack(slot)
            } else {
                IDLE
            };
            d.step(&mut b, art(), [cmd, IDLE]);
            assert_eq!(d.players[0].action_counts()[slot], 1);
        }
        let (left, total) = d.players[0].recharge(slot);
        assert_eq!(total, seconds as f32);
        assert!(left < 0.02);
        d.step(&mut b, art(), [attack(slot), IDLE]);
        assert_eq!(d.players[0].action_counts()[slot], 2);
    }
}

#[test]
fn scorch_damaging_skills_burn_but_normal_attacks_and_movement_do_not() {
    assert_eq!(Scorch.hp(), 220.);
    for slot in [L, B, C, E, R, SHIFT, JUMP] {
        let (mut d, mut b) = fight([Scorch, Bekonto], 155.);
        let mut ticks = 0;
        for frame in 0..240 {
            let cmd = if frame == 0 { attack(slot) } else { IDLE };
            let before = d.players[1].roster.a.hp;
            d.step(&mut b, art(), [cmd, IDLE]);
            if before - d.players[1].roster.a.hp == 3. {
                ticks += 1;
                assert_eq!(d.labels[1].sound, HitSound::BurnTick);
            }
        }
        let expected = if matches!(slot, B | C | E | R) { 3 } else { 0 };
        assert_eq!(ticks, expected, "slot {slot}");
        if slot == L {
            assert_eq!(d.players[1].roster.a.hp, Bekonto.hp() - 16.);
        }
    }
}

#[test]
fn only_the_meteor_that_breaks_void_shield_starts_a_burn() {
    let (mut d, mut b) = fight([Scorch, Abaraku], 170.);
    d.step(&mut b, art(), [attack(Q), attack(Q)]);
    for _ in 0..140 {
        d.step(&mut b, art(), [IDLE; 2]);
        let hits = d.players[0].combat.hits[0];
        let burn = d.players[0].roster.a.foes[0].burn.signature();
        if hits < 3 {
            assert_eq!(burn, 0);
            assert_eq!(d.players[1].roster.a.shield, 30. - 11. * hits as f32);
        } else {
            assert_ne!(burn, 0);
            assert_eq!(d.players[1].roster.a.shield, 0.);
            let damage = 11. * hits as f32 - 30.;
            assert_eq!(d.players[1].roster.a.hp, Abaraku.hp() - damage);
            if hits == 4 {
                return;
            }
        }
    }
    panic!("expected four meteor hits");
}

#[test]
fn a_giant_fireball_overflows_void_shield_and_applies_burn() {
    let (mut d, mut b) = fight([Scorch, Abaraku], 170.);
    d.step(&mut b, art(), [attack(C), attack(Q)]);
    for _ in 0..140 {
        d.step(&mut b, art(), [IDLE; 2]);
    }
    assert_eq!(d.players[0].combat.hits[0], 1);
    assert_eq!(d.players[1].roster.a.shield, 0.);
    assert_eq!(d.players[1].roster.a.hp, Abaraku.hp() - 2. - 3. * 3.);
}

#[test]
fn every_hero_can_damage_a_moving_player() {
    for h in HEROES {
        let (mut d, mut b) = fight([h, Colossus], 52.);
        for t in 0..110 {
            let mut k = if t % 30 == 0 {
                attack(L)
            } else {
                attack(L).hold()
            };
            if t < 90 {
                k.buttons |= 1 << 8;
            }
            let retreat = Command {
                mv: [0, if t % 8 < 4 { 127 } else { -127 }],
                ..IDLE
            };
            d.step(&mut b, art(), [k, retreat])
        }
        let hp = d.players[1].roster.a.hp;
        println!("{h:?} -> hp {hp} uses {:?}", d.players[0].roster.a.uses);
        assert!(hp < Colossus.hp(), "{h:?} never connected")
    }
}
#[test]
fn fire_and_frost_ultimates_chase_the_real_target() {
    for h in [Scorch, Colossus] {
        let (mut d, mut b) = fight([h, Bekonto], 120.);
        for t in 0..260 {
            d.step(
                &mut b,
                art(),
                [if t == 1 { attack(R) } else { attack(R).hold() }, IDLE],
            );
        }
        assert!(d.players[1].roster.a.hp < Bekonto.hp(), "{h:?}")
    }
}
#[test]
fn lethal_trade_draws_and_both_votes_are_required() {
    let (mut d, mut b) = fight([Scorch, Scorch], 140.);
    for f in &mut d.players {
        f.roster.a.hp = 1.;
    }
    for t in 0..85 {
        d.step(
            &mut b,
            art(),
            [if t == 0 { attack(L) } else { attack(L).hold() }; 2],
        )
    }
    assert!(matches!(d.phase, Phase::Finish(_, DRAW)), "{:?}", d.phase);
    assert_eq!(d.score, [0, 0]);
    for round in 1..=2 {
        d.phase = Phase::Live(1);
        d.players[0].roster.a.hp = Scorch.hp();
        d.players[1].roster.a.hp = 1.;
        for _ in 0..=FINISH {
            d.step(&mut b, art(), [IDLE; 2]);
        }
        assert_eq!(d.score, [round, 0]);
    }
    assert_eq!(d.phase, Phase::Won(0));
    let vote = Command {
        buttons: VOTE,
        ..IDLE
    };
    d.step(&mut b, art(), [vote, IDLE]);
    assert_eq!(d.votes, [true, false]);
    d.step(&mut b, art(), [IDLE, vote]);
    assert_eq!(d.phase, Phase::Ready(READY));
    assert_eq!(d.score, [0; 2]);
}
#[test]
fn wire_round_trip_and_bad_controls() {
    let mut keys = Keys {
        mv: [-1., 1.],
        primary: true,
        ..Default::default()
    };
    keys.hero.guard_held = true;
    keys.hero.number = 3;
    let c = Command::from_keys(&keys, 0.3, Some([0.77, -0.23]), Some([120., 70.]), true);
    let mut bytes = c.encode(16, 12, 421);
    assert_eq!(Command::decode(bytes, 16).unwrap(), (c, 12, 421));
    assert!(Command::decode(bytes, 15).is_err());
    let mut retired = bytes;
    retired[13] |= 0x80;
    assert!(Command::decode(retired, 16).is_err());
    bytes[14] = 128;
    assert!(Command::decode(bytes, 16).is_err());
    let mut merged = IDLE;
    merged.merge(c);
    merged.merge(c.hold());
    assert_eq!(merged, c);
    assert_eq!(merged.hold().number, 0)
}
#[test]
fn wide_ground_aim_and_ammo_share_the_packet_without_rounding_or_overflow() {
    for number in 0..=3 {
        let mut keys = Keys::default();
        keys.hero.number = number;
        for x in [-5600., -4650., -4335., 0., 4335., 4650., 5600.] {
            for y in [-2800., -siege::HALF[1], 0., siege::HALF[1], 2800.] {
                let aim = siege::at(x, y);
                let cmd = Command::free_point(&keys, aim);
                let (decoded, _, _) = Command::decode(cmd.encode(1, 0, 0), 1).unwrap();
                assert_eq!(decoded, cmd);
                assert_eq!(decoded.number, number);
                assert_eq!(add(HOME, decoded.point.map(|d| d as f32 / POINT_SCALE)), aim);
            }
        }
        let mut bytes = IDLE.encode(1, 0, 0);
        let invalid = POINT_COUNT | (u32::from(number) << 30);
        bytes[16..20].copy_from_slice(&invalid.to_le_bytes());
        assert_eq!(Command::decode(bytes, 1), Err("BAD AIM"));
    }
}
fn drive(i: u32, side: usize) -> Command {
    let t = i.saturating_sub(READY as u32);
    let mut c = Command {
        buttons: LOCK,
        ..IDLE
    };
    if t < 25 {
        c.mv[0] = if side == 0 { 127 } else { -127 }
    }
    if t % 43 == 26 {
        c.buttons |= 1 << L
    }
    if t % 270 == 54 {
        c.buttons |= 1 << R
    }
    if t % 270 == 180 {
        c.buttons |= 1 << Q
    }
    if t % 270 == 248 {
        c.buttons |= 1 << E
    }
    if t % 270 == 214 {
        c.buttons |= 1 << JUMP
    }
    if t % 270 == 156 {
        c.buttons |= 1 << C
    }
    c
}
#[test]
fn asymmetric_jitter_resimulates_every_kit() {
    for pair in [[Scorch, Colossus], [StarBoy, Kumbaba], [Abaraku, Bekonto]] {
        let mut a = Match::new(art(), pair, 0).unwrap();
        let mut b = Match::new(art(), pair, 1).unwrap();
        let mut ab = std::collections::VecDeque::new();
        let mut ba = std::collections::VecDeque::new();
        let (mut oracle, mut boards) = Duel::new(art(), pair).unwrap();
        for i in 0..640 {
            let cmd = [drive(i, 0), drive(i, 1)];
            oracle.step(&mut boards, art(), cmd);
            ab.push_back(a.submit(cmd[0]).unwrap());
            ba.push_back(b.submit(cmd[1]).unwrap());
            if i % 4 == 0 {
                while ab.len() > 5 {
                    b.ingest(ab.pop_front().unwrap()).unwrap();
                }
            }
            if i % 6 == 0 {
                while ba.len() > 8 {
                    a.ingest(ba.pop_front().unwrap()).unwrap();
                }
            }
            a.reconcile(art()).unwrap();
            b.reconcile(art()).unwrap();
            assert_eq!(a.view.frame, i + 1);
            assert_eq!(b.view.frame, i + 1);
        }
        for p in ab {
            b.ingest(p).unwrap();
        }
        for p in ba {
            a.ingest(p).unwrap();
        }
        for game in [&mut a, &mut b] {
            game.reconcile(art()).unwrap();
            assert_eq!(game.view.signature(), oracle.signature());
            assert_eq!(game.confirmed.signature(), oracle.signature());
        }
    }
}
#[test]
fn lost_connection_cannot_advance_or_rewrite_the_match() {
    let mut m = Match::new(art(), [Colossus, Bekonto], 0).unwrap();
    for _ in 0..sync::WINDOW {
        m.submit(IDLE).unwrap();
    }
    m.reconcile(art()).unwrap();
    assert!(m.waiting() && m.submit(IDLE).is_err());
    assert_eq!(m.confirmed.frame, 0);
    assert!(m
        .ingest(IDLE.encode(0, 0, !m.confirmed.signature()))
        .is_err());
}

#[test]
fn the_whole_roster_including_mirror_matches_stays_inside_the_arena() {
    let mut fights = 0;
    for (n, h) in HEROES.into_iter().enumerate() {
        for j in HEROES.into_iter().skip(n) {
            fights += 1;
            let (mut d, mut boards) = fight([h, j], 208.);
            let mut rng = Rng(16485 + fights);
            let mut scene = meadow::arena().scene;
            let mut view = camera::View::default();
            let mut hits = false;
            for t in 0..960 {
                let cmds = std::array::from_fn(|i| {
                    let aim = towards(d.players[i].position, d.players[1 - i].position);
                    let mv = match (t / 39 + i * 5) % 9 {
                        2 => side(aim),
                        3 => mul(aim, -1.),
                        4 => mul(side(aim), -1.),
                        8 => O,
                        _ => aim,
                    };
                    let mut k = Keys {
                        mv,
                        ..Default::default()
                    };
                    k.hero.attack_held = (t + 3 * i) % 107 < 65;
                    k.hero.guard_held = (t + 99 * i) % 241 >= 175;
                    k.hero.space_held = t % 263 < 36;
                    if t % 47 == i * 7 {
                        k.hero.number = (1 + ((t / 47) % 3)) as u8;
                    }
                    let mut c = Command::from_keys(
                        &k,
                        0.,
                        Some(aim),
                        Some(d.players[1 - i].position),
                        t % 113 < 92,
                    );
                    if t % 15 == i * 3 {
                        c.buttons |= 1 << (rng.f() * 8.).floor() as u16;
                    }
                    if t == 50 + i * 65 || t == 756 + i * 45 {
                        c.buttons |= 1 << R;
                    }
                    if t % 263 == 0 {
                        c.buttons |= 1 << JUMP
                    }
                    if t % 191 == 109 {
                        c.buttons |= 1 << SHIFT;
                    }
                    if matches!(d.phase, Phase::Won(_)) {
                        c = Command::vote(d.players[i].roster.hero());
                    }
                    c
                });
                d.step(&mut boards, art(), cmds);
                if t % 19 == 0 {
                    view.angle = t as f32 * 0.003;
                    view.tilt = if t % 38 == 0 { 22. } else { 33. };
                    view.fit(&d, [470., 266.], 1. / 60., t == 0);
                    view.paint(&mut d, &mut boards, art(), &mut scene);
                    assert!(scene.objects.iter().all(|obj| obj.scale.is_finite()
                        && obj.pos.iter().all(|v| v.is_finite())
                        && obj.def < art().defs.len()));
                }
                for (i, p) in d.players.iter().enumerate() {
                    let a = &p.roster.a;
                    assert!(
                        a.hp >= 0.
                            && a.hp <= a.hero.hp() + 0.001
                            && a.shield >= 0.
                            && a.z.is_finite(),
                        "{h:?} {j:?} step {t}"
                    );
                    assert!(a.p.iter().all(|v| v.is_finite()), "non-finite {h:?} {j:?}");
                    assert!(
                        a.p.iter()
                            .all(|v| (*v - 1000.).abs() <= meadow::LIMIT + 0.1),
                        "{h:?} {j:?} frame {t} player {i} escaped: {:?}",
                        a.p
                    );
                    assert_eq!(a.p, p.position);
                    assert_eq!(a.foes[0].p, d.players[1 - i].position);
                    assert_eq!(a.foes[1].p, ABSENT);
                    hits |= a.hp < a.hero.hp();
                }
            }
            assert!(hits, "no contact {h:?} {j:?}");
        }
    }
    assert_eq!(fights, (HEROES.len() * (HEROES.len() + 1) / 2) as u64);
}
#[test]
fn sandstorm_guard_lasts_up_to_three_seconds_and_ends_on_release() {
    for held_frames in [20, 210] {
        let (mut d, mut b) = fight([Scorch, Kumbaba], 194.);
        for frame in 0..=185 {
            let guard = Command {
                buttons: LOCK | if frame < held_frames { 1 << 9 } else { 0 }
                    | if frame == 0 { 1 << B } else { 0 },
                ..IDLE
            };
            d.step(&mut b, art(), [IDLE, guard]);
            assert_eq!(d.players[1].ward.guarding(), frame < held_frames.min(179), "frame {frame}");
            assert_eq!(d.players[1].recharge(B).1, 14.);
        }
    }
}

#[test]
fn sandstorm_guard_only_stops_front_projectiles_and_never_ground_meteors() {
    for (spell, facing, blocked) in [(L, true, true), (L, false, false), (Q, true, false)] {
        let (mut d, mut boards) = fight([Scorch, Kumbaba], 194.);
        let mut keys = Keys::default();
        keys.skills[2] = true;
        keys.hero.guard_held = true;
        let direction = if facing { [-1., 0.] } else { [1., 0.] };
        let guard = Command::from_keys(&keys, 0., Some(direction), None, false);
        for n in 0..135 {
            let shot = if n == 4 { attack(spell) } else { IDLE };
            let block = if n == 0 { guard } else { guard.hold() };
            d.step(&mut boards, art(), [shot, block]);
        }
        assert_eq!(d.players[1].roster.a.hp == Kumbaba.hp(), blocked);
        assert_eq!(d.players[0].roster.a.hp < Scorch.hp(), blocked);
    }
}

#[test]
fn parry_and_invulnerability_protect_the_player_in_both_slots() {
    for host in 0..2 {
        let mut heroes = [Kumbaba; 2];
        heroes[host] = Scorch;
        let (mut d, mut boards) = fight(heroes, 194.);
        for t in 0..77 {
            let mut pair = [IDLE; 2];
            pair[host] = if t == 2 { attack(C) } else { attack(C).hold() };
            pair[1 - host] = Command {
                buttons: LOCK | (1 << 9) | if t == 0 { 1 << B } else { 0 },
                ..IDLE
            };
            d.step(&mut boards, art(), pair);
        }
        assert_eq!(d.players[1 - host].roster.a.hp, Kumbaba.hp());
        assert!(d.players[host].roster.a.hp < Scorch.hp());
    }
}
#[test]
fn defence_and_shield_can_absorb_the_others_primary() {
    let (mut d, mut boards) = fight([Scorch, Abaraku], 184.);
    for n in 0..75 {
        d.step(
            &mut boards,
            art(),
            [
                if n == 2 { attack(L) } else { attack(L).hold() },
                if n == 0 { attack(Q) } else { IDLE },
            ],
        );
    }
    let b = &d.players[1].roster.a;
    assert!(b.shield > 0. && b.shield < 30., "{} shield", b.shield);
    assert_eq!(b.hp, Abaraku.hp());
}
#[test]
fn two_cameras_see_the_same_world_command() {
    let mut k = Keys {
        mv: [1., 0.],
        ..Default::default()
    };
    k.hero.dash = true;
    let a = Command::from_keys(&k, 0., Some([1., 0.]), None, false);
    k.mv = [0., 1.];
    let b = Command::from_keys(&k, PI * 0.5, Some([1., 0.]), None, false);
    assert_eq!(a, b);
}
#[test]
fn time_limit_uses_health_fraction_and_alternates_sides() {
    let (mut d, mut b) = fight([Colossus, Scorch], 183.);
    d.players[0].roster.a.hp = 161.;
    d.players[1].roster.a.hp = 138.;
    d.phase = Phase::Live(1);
    d.step(&mut b, art(), [IDLE; 2]);
    assert!(matches!(d.phase, Phase::Finish(_, 1)));
    for _ in 0..FINISH {
        d.step(&mut b, art(), [IDLE; 2])
    }
    assert!(d.players[0].position[0] > d.players[1].position[0]);
    assert_eq!(d.players[0].roster.a.hp, 300.);
}

#[test]
fn ranged_attacks_intersect_sky_volley_at_its_real_height() {
    for h in [Scorch, Bekonto, StarBoy, Abaraku] {
        let (mut d, mut boards) = fight([h, Bekonto], 220.);
        for t in 0..145 {
            let mut k = if t == 65 { attack(L) } else { attack(L).hold() };
            if (65..122).contains(&t) {
                k.buttons |= 1 << 8;
            }
            d.step(
                &mut boards,
                art(),
                [k, if t == 0 { attack(R) } else { IDLE }],
            );
        }
        let target = &d.players[1].roster.a;
        assert!(target.z > 215., "sky volley did not rise");
        assert!(
            target.hp < Bekonto.hp(),
            "{h:?} did not connect above the ground"
        );
        let from = &d.players[0].roster.a;
        assert_eq!(from.foes[0].z, target.z);
        let q = target.p;
        let low = from.trace_shot(pt(add(q, [-35., 0.]), 40.), pt(q, 40.), 3.);
        let high = from.trace_shot(
            pt(add(q, [-35., 0.]), target.z + 37.),
            pt(q, target.z + 37.),
            3.,
        );
        assert!(low.1.is_none());
        assert_eq!(high.1, Some(0));
    }
}

#[test]
fn rematch_hero_choices_are_reliable_and_do_not_mutate_a_checkpoint() {
    let (mut d, mut boards) = fight([Scorch, Colossus], 250.);
    d.frame = 400;
    d.phase = Phase::Won(0);
    d.score = [2, 1];
    let checkpoint = d.clone();
    let mut scene = meadow::arena().scene;
    for (i, h) in HEROES.into_iter().enumerate() {
        let other = HEROES[(i + 2) % HEROES.len()];
        d.phase = Phase::Won(0);
        let vote = Command::vote(h);
        assert_eq!(vote.hold(), IDLE);
        assert_eq!(
            Command::decode(vote.encode(d.frame, 0, 0), d.frame)
                .unwrap()
                .0,
            vote
        );
        d.step(&mut boards, art(), [vote, IDLE]);
        assert_eq!(d.votes, [true, false]);
        d.step(
            &mut boards,
            art(),
            [Command::vote(other), Command::vote(other)],
        );
        assert_eq!(d.phase, Phase::Ready(READY));
        assert_eq!(d.players.each_ref().map(|p| p.roster.hero()), [h, other]);
        assert_eq!(d.score, [0, 0]);
        assert_eq!(
            checkpoint.initial.each_ref().map(|p| p.roster.hero()),
            [Scorch, Colossus]
        );
        assert_eq!(checkpoint.score, [2, 1]);
        for _ in 0..READY {
            d.step(&mut boards, art(), [IDLE; 2]);
        }
        assert_eq!(d.phase, Phase::Live(LIMIT));
        for n in 0..35 {
            d.step(
                &mut boards,
                art(),
                [if n == 0 { attack(L) } else { attack(L).hold() }; 2],
            );
        }
        let mut v = camera::View::default();
        v.fit(&d, [802., 452.], 1. / 60., true);
        v.paint(&mut d, &mut boards, art(), &mut scene);
        assert!(scene.objects.len() >= 2);
        for p in &d.players {
            assert!(p.roster.a.dueling);
            assert_eq!(p.roster.a.foes[1].p, ABSENT);
        }
    }
    let invalid = Command {
        buttons: VOTE | (HEROES.len() as u16 + 1),
        ..IDLE
    };
    assert!(Command::decode(invalid.encode(0, 0, 0), 0).is_err());
}

#[test]
fn mirage_hides_the_real_actor_only_on_the_rivals_screen() {
    for owner in 0..2 {
        let rival = 1 - owner;
        let mut heroes = [Kumbaba; 2];
        heroes[rival] = Bekonto;
        let (mut d, mut boards) = fight(heroes, 340.);
        // Inspect both views while the decoy is still on its way to Bekonto.
        for t in 0..38 {
            let mut k = [IDLE; 2];
            if t == 0 {
                k[owner] = attack(E);
            }
            if t >= 29 {
                k[owner].mv[1] = 127;
            }
            d.step(&mut boards, art(), k);
        }
        let owner_state = &d.players[owner];
        assert!(owner_state.ward.concealed());
        assert!(owner_state.ward.decoy().is_some());
        assert!(owner_state.ward.private_blade.is_some());
        let target = owner_state.position;
        let recorder = d.signature();
        let mut scene = meadow::arena().scene;
        let size = [702., 396.];
        let mut v = camera::View {
            viewer: Some(owner),
            ..Default::default()
        };
        v.fit(&d, size, 1. / 60., true);
        v.paint(&mut d, &mut boards, art(), &mut scene);
        let id = boards.boards[owner].objects[0].def;
        assert!(scene
            .objects
            .iter()
            .any(|o| o.def == id && o.opacity > 0.75));
        let own = scene.objects.len();
        v.viewer = Some(rival);
        v.fit(&d, size, 1. / 60., true);
        v.paint(&mut d, &mut boards, art(), &mut scene);
        assert!(scene.objects.len() + 2 <= own);
        assert!(!scene.objects.iter().any(|o| o.def == id));
        let at = v.center;
        let z = v.zoom;
        d.players[owner].position = add(target, [301., 153.]);
        v.fit(&d, size, 1. / 60., true);
        assert_eq!((at, z), (v.center, v.zoom));
        d.players[owner].position = target;
        assert_eq!(recorder, d.signature());
        let mut keys = [IDLE; 2];
        keys[rival] = attack(C);
        d.step(&mut boards, art(), keys);
        assert_eq!(d.players[rival].roster.a.uses[C], 0);
        assert!(d.players[rival].combat.target.is_none());
        let a = &d.players[rival].roster.a;
        assert!(a.foes[0].hidden);
        assert!(a.first(a.p, towards(a.p, target), 600., 10.).is_none());
        for _ in 0..176 {
            d.step(&mut boards, art(), [IDLE; 2]);
        }
        assert!(!d.players[owner].ward.concealed());
        let a = &d.players[rival].roster.a;
        assert!(!a.foes[0].hidden);
        assert_eq!(a.first(a.p, towards(a.p, target), 600., 10.), Some(0));
    }
}

// 100 ms each way, six missing 60 Hz input packets per player. Compare the
// local animation start with an offline reference, not with a wall timer.
#[test]
fn local_movement_and_cast_start_do_not_wait_for_a_200_ms_round_trip() {
    for local in 0..2 {
        let other = 1 - local;
        let mut heroes = [Colossus; 2];
        heroes[local] = Scorch;
        let mut m = Match::new(art(), heroes, local).unwrap();
        let (mut oracle, mut boards) = Duel::new(art(), heroes).unwrap();
        let mut delayed = std::collections::VecDeque::new();
        let origin = oracle.players[local].position;
        for i in 0..u32::from(READY) + 35 {
            let frame = i as i32 - i32::from(READY);
            let mut input = [IDLE; 2];
            if (0..5).contains(&frame) {
                input[local].mv[1] = 127;
                input[local].buttons |= 1 << 11;
            }
            if frame == 10 {
                input[local] = attack(E);
            }
            let at = m.confirmed.frame;
            delayed.push_back(input[other].encode(i, at, m.confirmed.signature()));
            m.submit(input[local]).unwrap();
            if delayed.len() > 6 {
                m.ingest(delayed.pop_front().unwrap()).unwrap();
            }
            m.reconcile(art()).unwrap();
            oracle.step(&mut boards, art(), input);
            assert_eq!(m.view.signature(), oracle.signature());
            if frame == 0 {
                assert_ne!(m.view.players[local].position, origin);
                assert_eq!(m.confirmed.players[local].position, origin);
            }
            if frame == 10 {
                assert_eq!(m.view.players[local].action_counts()[E], 1);
                assert_eq!(m.confirmed.players[local].action_counts()[E], 0);
            }
            if frame == 16 {
                assert_eq!(m.confirmed.players[local].action_counts()[E], 1);
            }
        }
        for packet in delayed {
            m.ingest(packet).unwrap();
        }
        m.reconcile(art()).unwrap();
        assert_eq!(m.confirmed.signature(), oracle.signature());
    }
}

#[path = "impact_tests.rs"]
mod reactions;

/// Independent peers receive asymmetrical bursts, then compare the authoritative
/// map after projectiles, control effects, kills and the first captain wave.
#[test]
fn twin_gates_rollback_covers_all_kits_and_both_lanes() {
    for pair in [
        [Scorch, Colossus],
        [Bekonto, Kumbaba],
        [Abaraku, StarBoy],
        [Elder, Saya],
    ] {
        let mut a = Match::on_map(art(), pair, 0, true).unwrap();
        let mut b = Match::on_map(art(), pair, 1, true).unwrap();
        let mut ab = std::collections::VecDeque::new();
        let mut ba = std::collections::VecDeque::new();
        let (mut oracle, mut boards) = Duel::new(art(), pair).unwrap();
        oracle.set_siege();
        for n in 0..1920 {
            let map = oracle.siege.as_ref().unwrap();
            let cmds = [map.bot(&oracle, 0), map.bot(&oracle, 1)];
            oracle.step(&mut boards, art(), cmds);
            ab.push_back(a.submit(cmds[0]).unwrap());
            ba.push_back(b.submit(cmds[1]).unwrap());
            if n % 4 == 0 {
                while ab.len() > 6 {
                    b.ingest(ab.pop_front().unwrap()).unwrap();
                }
            }
            if n % 7 == 0 {
                while ba.len() > 10 {
                    a.ingest(ba.pop_front().unwrap()).unwrap();
                }
            }
            a.reconcile(art()).unwrap();
            b.reconcile(art()).unwrap();
            assert_eq!(a.view.frame, n + 1);
            assert_eq!(b.view.frame, n + 1);
        }
        for p in ab {
            b.ingest(p).unwrap();
        }
        for p in ba {
            a.ingest(p).unwrap();
        }
        let expected = oracle.signature();
        // A 32-second run covers the forward patrol (0.8), the first
        // base pack (9.8) and the captain pack (27.8), plus countdown.
        let map = oracle.siege.as_ref().unwrap();
        assert_eq!(map.wave, 3);
        for lane in 0..2 {
            for team in 0..2 {
                assert!(map.units.iter().any(|u| u.alive()
                    && u.kind == siege::UnitKind::Captain
                    && u.team == team
                    && u.lane == lane));
            }
        }
        for m in [&mut a, &mut b] {
            m.reconcile(art()).unwrap();
            assert_eq!(m.view.signature(), expected);
            assert_eq!(m.confirmed.signature(), expected);
        }
        let m = oracle.siege.as_mut().unwrap();
        m.posts[4].hp -= 13.;
        assert_ne!(
            oracle.signature(),
            expected,
            "tower health missing from sync"
        );
    }
}

fn pick_live(hero: Hero) -> Command {
    let mut keys = Keys::default();
    keys.hero.choose = hero as u8 + 1;
    Command::from_keys(&keys, 0., None, None, false)
}

#[test]
fn live_choices_are_one_shot_and_cannot_vote_or_turn_into_attacks() {
    for h in HEROES {
        let c = pick_live(h);
        assert_eq!(c.switch_to(), Some(h));
        assert_eq!(c.hold(), IDLE);
        assert_eq!(Command::decode(c.encode(67, 50, 123), 67).unwrap().0, c);
        assert_eq!(Command::vote(h).switch_to(), None);
        let mut pending = attack(Q);
        pending.merge(c);
        pending.merge(attack(R));
        pending.merge(attack(E));
        assert_eq!(pending, c);
        pending.merge(pick_live(StarBoy));
        assert_eq!(pending, pick_live(StarBoy));
    }
    for n in [
        VOTE | (HEROES.len() as u16 + 1),
        SWITCH,
        SWITCH | (HEROES.len() as u16 + 1),
        SWITCH | 0x100 | 2,
        RESERVED,
        SWITCH | RESERVED | 1,
    ] {
        assert!(Command::decode(Command { buttons: n, ..IDLE }.encode(1, 0, 0), 1).is_err());
    }
    let (mut d, mut boards) = fight([Kumbaba, Scorch], 200.);
    d.step(&mut boards, art(), [Command::vote(Bekonto); 2]);
    assert_eq!(d.next_heroes, [Kumbaba, Scorch]);
    d.phase = Phase::Won(0);
    d.step(&mut boards, art(), [pick_live(StarBoy); 2]);
    assert_eq!(d.votes, [false; 2]);
    assert_eq!(d.next_heroes, [Kumbaba, Scorch]);
}

#[test]
fn choosing_a_hero_keeps_health_fraction_control_and_recharge_through_all_six_kits() {
    let (mut d, mut boards) = fight([Bekonto, Scorch], 270.);
    d.score = [1, 0];
    d.players[0].roster.a.hp = 88.;
    d.players[0].roster.a.shield = 40.;
    d.players[0].roster.a.cd[R] = 33.;
    d.players[0].roster.a.total[R] = 45.;
    d.players[0].roster.a.cd[E] = 4.;
    d.players[1].roster.a.foes[0].net = 1.;
    let spot = d.players[0].position;
    let checkpoint = d.clone();
    let hash = checkpoint.signature();
    for h in [Kumbaba, Scorch, Colossus, StarBoy, Abaraku, Bekonto] {
        d.step(&mut boards, art(), [pick_live(h), pick_live(Colossus)]);
        let f = &d.players[0];
        assert_eq!(f.roster.hero(), h);
        assert_eq!(f.position, spot);
        assert!((f.roster.a.hp - h.hp() * 0.4).abs() < 0.001);
        assert_eq!(f.roster.a.shield, 0.);
        assert!(f.recharge(R).0 > 32.8 && f.recharge(R).0 < 33.);
        assert!(f.recharge(E).0 > 3.8 && f.recharge(E).0 < 4.);
        assert!(d.players[1].roster.a.foes[0].net > 0.8);
        assert_eq!(d.score, [1, 0]);
        assert_eq!(d.initial[0].roster.hero(), h);
        assert_eq!(d.initial[0].roster.a.hp, h.hp());
        assert_eq!(checkpoint.signature(), hash);
        assert_eq!(checkpoint.initial[0].roster.hero(), Bekonto);
    }
    d.reset_round();
    assert_eq!(d.players[0].roster.hero(), Bekonto);
    assert_eq!(d.players[1].roster.hero(), Colossus);
    assert_eq!(d.players[0].recharge(R).0, 0.);
}

#[test]
fn abaraku_cannot_refresh_phase_by_switching_in_the_air_or_on_landing() {
    // Delay the hold so Phase is still active on the landing frame.
    let phase_input = |i| {
        let mut keys = Keys::default();
        keys.hero.jump = i == 0;
        keys.hero.space_held = i == 0 || i >= 6;
        Command::from_keys(&keys, 0., None, None, false)
    };
    for grounded in [false, true] {
        let (mut d, mut boards) = fight([Abaraku, Scorch], 360.);
        for i in 0..110 {
            d.step(&mut boards, art(), [phase_input(i), IDLE]);
            let r = &d.players[0].roster;
            if r.voids.phase_count > 0 && (!grounded || r.a.z == 0.) {
                break;
            }
        }
        let r = &d.players[0].roster;
        assert_eq!(r.voids.phase_count, 1);
        assert_eq!(r.a.z == 0., grounded);
        if grounded {
            assert!((4.98..=5.).contains(&r.a.cd[JUMP]));
        } else {
            assert_eq!(r.a.cd[JUMP], 0.);
        }
        d.step(&mut boards, art(), [pick_live(StarBoy), IDLE]);
        assert_eq!(d.players[0].roster.hero(), StarBoy);
        assert_eq!(d.players[0].roster.a.z, 0.);
        d.step(&mut boards, art(), [pick_live(Abaraku), IDLE]);
        assert_eq!(d.players[0].roster.hero(), Abaraku);
        assert!((4.9..5.).contains(&d.players[0].recharge(JUMP).0));
        for i in 0..24 {
            d.step(&mut boards, art(), [phase_input(i), IDLE]);
        }
        assert!(
            d.players[0].roster.a.z > 0.,
            "basic jump should remain available"
        );
        assert_eq!(d.players[0].roster.voids.phase_count, 0);
    }
}

#[test]
fn switching_back_does_not_refill_spent_rolls_or_detonations() {
    let (mut d, mut boards) = fight([Bekonto, Abaraku], 300.);
    d.players[0].roster.hunter.rolls = 1;
    d.players[0].roster.hunter.refill = 0.5;
    d.players[1].roster.voids.renew = vec![0.5, 2., 4.];
    d.step(&mut boards, art(), [pick_live(Kumbaba); 2]);
    d.step(&mut boards, art(), [pick_live(Scorch); 2]);
    for _ in 0..60 {
        d.step(&mut boards, art(), [IDLE; 2]);
    }
    d.step(&mut boards, art(), [pick_live(Bekonto), pick_live(Abaraku)]);
    assert_eq!(d.players[0].roster.hunter.rolls, 2);
    assert!((5.8..6.1).contains(&d.players[0].roster.hunter.refill));
    assert_eq!(d.players[1].roster.voids.renew.len(), 2);
    d.step(&mut boards, art(), [pick_live(Kumbaba), IDLE]);
    assert_eq!(d.players[0].roster.hero(), Kumbaba);
}

#[test]
fn local_and_remote_switches_reconcile_across_both_maps() {
    for twin in [false, true] {
        let pair = [Scorch, Bekonto];
        let mut a = Match::on_map(art(), pair, 0, twin).unwrap();
        let mut b = Match::on_map(art(), pair, 1, twin).unwrap();
        let mut queue = std::collections::VecDeque::new();
        let (mut oracle, mut boards) = Duel::new(art(), pair).unwrap();
        if twin {
            oracle.set_siege();
        }
        for i in 0..716 {
            let cmd = std::array::from_fn(|side| {
                if i % 83 == 5 || i == READY as u32 || i == READY as u32 + 1 {
                    pick_live(HEROES[((i as usize / 83) + 2 * side) % HEROES.len()])
                } else {
                    drive(i, side)
                }
            });
            oracle.step(&mut boards, art(), cmd);
            queue.push_back([a.submit(cmd[0]).unwrap(), b.submit(cmd[1]).unwrap()]);
            if i % 4 == 0 {
                while queue.len() > 7 {
                    let [ab, ba] = queue.pop_front().unwrap();
                    a.ingest(ba).unwrap();
                    b.ingest(ab).unwrap();
                }
            }
            a.reconcile(art()).unwrap();
            b.reconcile(art()).unwrap();
        }
        for [ab, ba] in queue {
            a.ingest(ba).unwrap();
            b.ingest(ab).unwrap();
        }
        for game in [&mut a, &mut b] {
            game.reconcile(art()).unwrap();
            assert_eq!(game.view.signature(), oracle.signature());
            assert_eq!(game.confirmed.signature(), oracle.signature());
            assert_eq!(game.confirmed.next_heroes, oracle.next_heroes);
            assert!(game.confirmed.switches.iter().all(|epoch| epoch.at > 0));
        }
    }
}

#[test]
fn bekonto_reload_completes_while_playing_another_hero() {
    let (mut d, mut boards) = fight([Bekonto, Scorch], 300.);
    d.players[0].roster.hunter.ammo = 0;
    d.players[0].roster.hunter.reload = 0.5;
    d.step(&mut boards, art(), [pick_live(Colossus), IDLE]);
    for _ in 0..60 {
        d.step(&mut boards, art(), [IDLE; 2]);
    }
    d.step(&mut boards, art(), [pick_live(Bekonto), IDLE]);
    let h = &d.players[0].roster.hunter;
    assert_eq!(h.ammo, 11);
    assert_eq!(h.reload, 0.);
}

#[test]
fn live_choices_keep_the_quiver_flicker_charges_and_jet_fuel_on_their_own_clocks() {
    let (mut d, mut boards) = fight([Scorch, StarBoy], 300.);
    d.players[0].combat.skills.refuel_in(5.);
    d.players[1].roster.light.spent = 2;
    d.players[1].roster.light.refill = 2.5;
    d.step(&mut boards, art(), [pick_live(Bekonto), pick_live(Scorch)]);
    let hunter = &mut d.players[0].roster.hunter;
    hunter.ammo = 2;
    hunter.tip = bekonto::Tip::Frost;
    hunter.swap = 1.5;
    d.step(&mut boards, art(), [pick_live(Colossus); 2]);
    for _ in 0..60 {
        d.step(&mut boards, art(), [IDLE; 2]);
    }
    d.players[1].roster.a.cd[SHIFT] = 5.;
    d.step(&mut boards, art(), [pick_live(Scorch), pick_live(StarBoy)]);
    assert!((3.86..4.05).contains(&d.players[0].combat.skills.refuel_time()));
    assert_eq!(d.players[1].roster.light.spent, 2);
    assert!((1.3..1.55).contains(&d.players[1].roster.light.refill));
    assert!(d.players[1].recharge(SHIFT).0 > 4.9);
    d.step(&mut boards, art(), [pick_live(Bekonto), IDLE]);
    let h = &d.players[0].roster.hunter;
    assert_eq!(h.ammo, 2);
    assert!(h.tip == bekonto::Tip::Frost);
    assert!((0.37..0.55).contains(&h.swap));
}

#[test]
fn flicker_second_charge_keeps_its_full_interval_while_switched_out() {
    let (mut d, mut boards) = fight([Scorch, StarBoy], 300.);
    d.players[1].roster.light.spent = 2;
    d.players[1].roster.light.refill = 0.5;
    d.step(&mut boards, art(), [IDLE, pick_live(Colossus)]);
    for _ in 0..60 {
        d.step(&mut boards, art(), [IDLE; 2]);
    }
    d.step(&mut boards, art(), [IDLE, pick_live(StarBoy)]);
    let light = &d.players[1].roster.light;
    assert_eq!(light.spent, 1);
    assert!((light.refill - 4.).abs() < 0.06);
}

#[test]
fn swapping_during_a_launch_cannot_break_the_stun_or_start_a_counterattack() {
    let (mut d, mut boards) = fight([Scorch, Kumbaba], 260.);
    d.players[0]
        .roster
        .a
        .dealt
        .add(80., Strike::blow([0., 12.], 3, 165., 1840.));
    for _ in 0..7 {
        d.step(&mut boards, art(), [IDLE; 2]);
    }
    let old = d.players[1].roster.height();
    assert!(old > 1.);
    d.step(&mut boards, art(), [IDLE, pick_live(StarBoy)]);
    let p = &d.players[1];
    assert!(p.roster.tumbling() && p.roster.height() > 1.);
    assert_eq!(p.roster.hero(), StarBoy);
    assert!((p.roster.a.hp - 136.).abs() < 0.001);
    for _ in 0..8 {
        d.step(&mut boards, art(), [IDLE, attack(R)]);
        assert!(d.players[1].roster.tumbling());
        assert_eq!(d.players[1].action_counts()[R], 0);
    }
    for _ in 0..150 {
        d.step(&mut boards, art(), [IDLE; 2]);
    }
    assert!(!d.players[1].roster.tumbling());
    assert_eq!(d.players[1].roster.height(), 0.);
}

#[test]
fn sandwhirl_protects_for_exactly_the_cast_and_then_takes_damage_again() {
    let (mut d, mut boards) = fight([Kumbaba, Bekonto], 220.);
    let mut seen = 0;
    for n in 0..95 {
        let c = if n == 0 { attack(C) } else { IDLE };
        d.step(&mut boards, art(), [c, IDLE]);
        let player = &d.players[0];
        assert_eq!(player.roster.a.immune, player.ward.whirling());
        if player.ward.whirling() {
            seen += 1;
        }
    }
    assert!(seen > 20);
    assert!(!d.players[0].roster.a.immune);
    d.stage([HOME, add(HOME, [145., 0.])]);
    for n in 0..28 {
        d.step(
            &mut boards,
            art(),
            [IDLE, if n == 0 { attack(L) } else { attack(L).hold() }],
        );
    }
    assert!(d.players[0].roster.a.hp < Kumbaba.hp());
}

#[test]
fn mirage_rush_stays_hidden_to_rivals_until_the_original_expiry() {
    use super::kit_tests::{at, game, play};
    for siege in [false, true] {
        let mut expiry = None;
        for rush in [false, true] {
            let (mut d, mut boards) = game([Kumbaba, Bekonto], siege, [[-120., 0.], [120., 0.]]);
            let p = d.players[0].position;
            play(&mut d, &mut boards, 0, at(E, add(p, [0., 300.])), 54);
            assert!(d.players[0].ward.concealed());
            for n in 0..150 {
                let cmd = if rush && n == 0 {
                    at(SHIFT, d.players[1].position)
                } else {
                    IDLE
                };
                d.step(&mut boards, art(), [cmd, IDLE]);
                if n == 0 {
                    assert_eq!(d.players[0].ward.rushing(), rush);
                }
                if !d.players[0].ward.concealed() {
                    assert!(n > 90);
                    assert_eq!(*expiry.get_or_insert(n), n);
                    break;
                }
                assert!(d.players[1].roster.a.foes[0].hidden);
                assert!(d.players[1].combat.target.is_none());
            }
            assert!(!d.players[0].ward.concealed());
            d.step(&mut boards, art(), [IDLE; 2]);
            assert!(!d.players[1].roster.a.foes[0].hidden);
        }
    }
}

#[test]
fn wind_tether_snaps_on_separation_in_a_three_hero_match() {
    let (mut game, mut boards) = Contest::new(art(), [WindDancer, StarBoy, Scorch]).unwrap();
    let at = add(HOME, [0., -200.]);
    let other = add(HOME, [330., 0.]);
    game.stage([at, HOME, other]);
    game.phase = Phase::Live(LIMIT);
    let mut k = Keys::default();
    k.hero.giant = true;
    let cast = Command::from_keys(&k, 0., Some([0., 1.]), Some(HOME), true);
    game.step(&mut boards, art(), [cast, IDLE, IDLE]);
    assert_eq!(game.players[0].action_counts()[C], 1);
    let run = Command::from_keys(
        &Keys {
            mv: [1., 0.],
            ..Default::default()
        },
        0.,
        None,
        None,
        false,
    );
    for _ in 0..50 {
        game.step(&mut boards, art(), [IDLE, IDLE, run]);
    }
    for i in [1, 2] {
        let a = &game.players[i].roster.a;
        assert_eq!(a.hp, a.hero.hp() - 24.);
    }
}

#[test]
fn tempest_after_lift_keeps_an_idle_star_boy_tethered() {
    let (mut game, mut boards) = fight([WindDancer, StarBoy], 342.);
    let start = game.players[1].position;
    let mut lifted = false;
    let mut snapped = false;
    for tick in 0..220 {
        let mut k = Keys::default();
        k.hero.giant = tick == 0;
        k.skills[1] = tick == 4;
        k.secondary = tick == 8;
        // Follow the push to keep Star Boy in range of the finishing burst.
        if tick >= 8 {
            k.mv = [1., 0.];
        }
        let cmd = Command::from_keys(&k, 0., Some([1., 0.]), Some(start), true);
        game.step(&mut boards, art(), [cmd, IDLE]);
        lifted |= game.players[1].roster.a.z > 72.;
        snapped |= game.players[0].roster.a.foes[0].tag == "SNAP";
    }
    let target = &game.players[1];
    for i in [C, E, R] {
        assert_eq!(game.players[0].action_counts()[i], 1);
    }
    assert!(lifted);
    assert!(!snapped);
    assert_eq!(target.roster.a.hp, StarBoy.hp() - 12. - 80.);
    assert!(dist(start, target.position) < 300.);
}
