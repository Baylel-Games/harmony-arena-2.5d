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
    bytes[14] = 128;
    assert!(Command::decode(bytes, 16).is_err());
    let mut merged = IDLE;
    merged.merge(c);
    merged.merge(c.hold());
    assert_eq!(merged, c);
    assert_eq!(merged.hold().number, 0)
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
    assert_eq!(fights, 21);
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
    assert!(b.shield > 0. && b.shield < 60., "{} shield", b.shield);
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
        buttons: VOTE | 7,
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
                assert_eq!(sfx::counts(&m.view.players[local])[E], 1);
                assert_eq!(sfx::counts(&m.confirmed.players[local])[E], 0);
            }
            if frame == 16 {
                assert_eq!(sfx::counts(&m.confirmed.players[local])[E], 1);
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
