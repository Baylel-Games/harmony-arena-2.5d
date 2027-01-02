//! Gameplay tests include both isolated receiver rules and actual abilities.
//! Contacts below pass through the same simultaneous substep as live input.
use super::*;

fn contact(d: &mut Duel, boards: &mut Boards, amount: f32, hit: Strike) {
    d.players[0].roster.a.dealt.add(amount, hit);
    d.step(boards, art(), [IDLE; 2]);
}

fn frames(d: &mut Duel, boards: &mut Boards, count: usize) {
    for _ in 0..count {
        d.step(boards, art(), [IDLE; 2])
    }
}
const RIGHT: V = [1., 0.];

#[test]
fn a_throw_during_eclipse_rise_keeps_armor_and_transforms_on_schedule() {
    let (mut d, mut b) = fight([Scorch, Abaraku], 180.);
    d.step(&mut b, art(), [IDLE, attack(R)]);
    frames(&mut d, &mut b, 190);
    contact(&mut d, &mut b, 20., Strike::blow(RIGHT, 3, 0., 1200.));
    assert!(d.players[1].roster.tumbling());
    assert_eq!(d.players[1].roster.a.hp, Abaraku.hp() - 10.);
    assert_eq!(d.players[1].roster.a.reduction, 0.5);
    frames(&mut d, &mut b, 18);
    contact(&mut d, &mut b, 20., Strike::touch(RIGHT));
    assert!(d.players[1].roster.tumbling());
    assert_eq!(d.players[1].roster.a.hp, Abaraku.hp() - 24.);
    assert_eq!(d.players[1].roster.a.reduction, 0.7);
    assert_eq!(d.players[1].roster.a.scale, 3.);
    frames(&mut d, &mut b, 80);
    assert!(!d.players[1].roster.tumbling());
    assert_eq!(d.players[1].roster.a.scale, 3.);
    contact(&mut d, &mut b, 400., Strike::touch(RIGHT));
    assert!(d.players[1].roster.knocked_out());
    assert_eq!(d.players[1].roster.voids.dark(), 0.);
}

#[test]
fn eclipse_survives_grab_launch_and_stun_but_cannot_fire_until_free() {
    let (mut d, mut b) = fight([StarBoy, Abaraku], 160.);
    d.step(&mut b, art(), [IDLE, attack(R)]);
    frames(&mut d, &mut b, 210);
    d.step(&mut b, art(), [attack(C), IDLE]);
    frames(&mut d, &mut b, 11);
    assert!(d.captured(1));
    let fire = Command {
        buttons: LOCK | (1 << 8),
        ..IDLE
    };
    for _ in 0..30 {
        d.step(&mut b, art(), [IDLE, fire]);
        let a = &d.players[1].roster.a;
        assert_eq!(a.scale, 3.);
        assert_eq!(a.reduction, 0.7);
        assert_ne!(a.current().id, "shadow-laser");
    }
    assert!(d.players[1].roster.tumbling());
    assert_eq!(d.players[1].roster.a.hp, Abaraku.hp() - 24.5);
    frames(&mut d, &mut b, 80);
    assert!(!d.players[1].roster.tumbling());
    d.players[0].roster.a.foes[0].stun = 0.2;
    for _ in 0..10 {
        d.step(&mut b, art(), [IDLE, fire]);
        assert_ne!(d.players[1].roster.a.current().id, "shadow-laser");
    }
    assert_eq!(d.players[0].roster.a.hp, StarBoy.hp());
    frames(&mut d, &mut b, 5);
    d.step(&mut b, art(), [IDLE, fire]);
    assert_eq!(d.players[1].roster.a.current().id, "shadow-laser");
    assert_eq!(d.players[0].roster.a.hp, StarBoy.hp() - 3.);
}

#[test]
fn directional_flinch_preserves_the_gait_and_releases_without_a_lock() {
    for h in HEROES {
        for along in [RIGHT, [-1., 0.], [0., 1.], [0., -1.]] {
            let (mut d, mut b) = fight([Bekonto, h], 260.);
            contact(&mut d, &mut b, 11., Strike::touch(along));
            let original = d.players[1].position;
            for _ in 0..3 {
                d.step(
                    &mut b,
                    art(),
                    [
                        IDLE,
                        Command {
                            mv: [0, 127],
                            ..IDLE
                        },
                    ],
                );
            }
            let f = &mut d.players[1];
            assert_eq!(f.roster.a.hp, h.hp() - 11.);
            assert!(dist(original, f.position) > 0., "{h:?}");
            let scene = &mut b.boards[1];
            f.paint(scene, art());
            let upper = &scene.objects[f.hero];
            let lower = &scene.objects[f.hero + POOL];
            assert!(upper.layer_range[0] > 0 && upper.flash > 0.);
            let axis = polar(f.yaw);
            let bend = add(mul(axis, upper.pitch), mul(side(axis), upper.roll));
            assert!(dot(bend, along) > 0.12, "{h:?} {bend:?} {along:?}");
            assert!(lower.layer_range[1] > upper.layer_range[0]);
            assert!(lower.layer_range[1] < u16::MAX && lower.opacity > 0.);
            assert_eq!(lower.pos, upper.pos);
            frames(&mut d, &mut b, 22);
            let f = &mut d.players[1];
            f.paint(&mut b.boards[1], art());
            let actor = &b.boards[1].objects[f.hero];
            assert_eq!(actor.layer_range, [0, u16::MAX]);
            assert!(actor.pitch.abs() < 0.001 && actor.roll.abs() < 0.001);
            assert!(!f.roster.tumbling() && !f.roster.knocked_out());
        }
    }
}

#[test]
fn an_entire_salvo_counts_once_and_expired_hits_do_not_launch() {
    let (mut d, mut b) = fight([Scorch, Bekonto], 240.);
    for _ in 0..3 {
        contact(
            &mut d,
            &mut b,
            7.,
            Strike::blow(RIGHT, 1, 74., 1020.).once(Group::ChargedShot),
        );
    }
    assert!(!d.players[1].roster.tumbling());
    frames(&mut d, &mut b, 181);
    contact(&mut d, &mut b, 25., Strike::blow(RIGHT, 2, 115., 1540.));
    assert!(!d.players[1].roster.tumbling());
    contact(&mut d, &mut b, 6., Strike::blow(RIGHT, 1, 10., 0.));
    assert!(
        !d.players[1].roster.tumbling(),
        "a non-launching hit only builds the count"
    );
    contact(&mut d, &mut b, 6., Strike::blow(RIGHT, 1, 0., 950.));
    assert!(d.players[1].roster.tumbling());
}

#[test]
fn all_six_fly_land_rise_and_resume_control_without_resetting_hp() {
    for h in HEROES {
        let (mut d, mut b) = fight([Scorch, h], 180.);
        let start = d.players[1].position;
        contact(&mut d, &mut b, 80., Strike::blow([0., 12.], 3, 165., 1840.));
        let signature = d.signature();
        assert!(d.players[1].roster.tumbling());
        let mut peak = 0f32;
        let mut saw_down = false;
        let mut saw_getup = false;
        let mut locked = 0;
        for _ in 0..92 {
            let victim = &mut d.players[1];
            if !victim.roster.tumbling() {
                break;
            }
            locked += 1;
            let mut k = attack(R);
            k.mv = [-127, 0];
            d.step(&mut b, art(), [IDLE, k]);
            let f = &mut d.players[1];
            assert_eq!(f.action_counts()[R], 0, "accepted buffered R for {h:?}");
            assert!((f.position[0] - start[0]).abs() < 0.1);
            let z = f.roster.height();
            peak = peak.max(z);
            assert!(z >= 0. && z.is_finite());
            let scene = &mut b.boards[1];
            f.paint(scene, art());
            let actor = &scene.objects[f.hero];
            let clip = &art().defs[actor.def].id;
            let (down, rise) = match h {
                // This rig rotates the full body in flight and stands it back up.
                Boran => {
                    let angle = actor.pitch.hypot(actor.roll);
                    assert!(clip.starts_with("boran-"));
                    (angle > 0.25, angle < 0.5)
                }
                Ghoul => (clip == "gh-sink", clip == "gh-rise"),
                _ => (clip.ends_with("-knock"), clip.ends_with("-getup")),
            };
            saw_down |= down && z > 50.;
            saw_getup |= rise && z <= 0.;
        }
        let f = &d.players[1];
        assert!((60..=80).contains(&locked), "invalid wakeup {h:?} {locked}");
        assert!(saw_down && saw_getup && peak > 73.);
        let reach = f.position[1] - start[1];
        assert!(
            (tempo::court(1840.)..tempo::court(2040.)).contains(&reach),
            "{h:?} {reach}"
        );
        assert!(!f.roster.knocked_out());
        assert_eq!(f.roster.a.hp, h.hp() - 80.);
        let landed = f.position;
        // A follow-up still damages, but cannot take control away again.
        contact(&mut d, &mut b, 7., Strike::blow(RIGHT, 3, 150., 1400.));
        assert_eq!(d.players[1].roster.a.hp, h.hp() - 87.);
        assert!(!d.players[1].roster.tumbling());
        for _ in 0..4 {
            d.step(
                &mut b,
                art(),
                [
                    IDLE,
                    Command {
                        mv: [-127, 0],
                        ..IDLE
                    },
                ],
            );
        }
        assert!(d.players[1].position[0] < landed[0]);
        assert_ne!(signature, d.signature());
        frames(&mut d, &mut b, 43);
        contact(&mut d, &mut b, 8., Strike::blow(RIGHT, 3, 150., 1400.));
        assert!(d.players[1].roster.tumbling());
    }
}

#[test]
fn shield_and_armor_prevent_knockdown_but_sandstorm_guard_allows_a_direct_blow() {
    let (mut d, mut b) = fight([Scorch, Abaraku], 230.);
    d.step(&mut b, art(), [IDLE, attack(Q)]);
    let heavy = Strike::blow(RIGHT, 3, 165., 1840.);
    contact(&mut d, &mut b, 24., heavy);
    assert_eq!(d.players[1].roster.a.shield, 6.);
    assert_eq!(d.players[1].roster.a.hp, Abaraku.hp());
    assert!(!d.players[1].roster.tumbling());
    contact(&mut d, &mut b, 10., heavy);
    assert!(d.players[1].roster.tumbling());
    assert_eq!(d.players[1].roster.a.hp, Abaraku.hp() - 4.);

    let (mut d, mut b) = fight([Scorch, Kumbaba], 200.);
    d.players[0].roster.a.dealt.add(50., heavy);
    d.step(
        &mut b,
        art(),
        [
            IDLE,
            Command {
                buttons: LOCK | (1 << B) | (1 << 9),
                ..IDLE
            },
        ],
    );
    assert!(d.players[1].roster.tumbling());
    assert_eq!(d.players[1].roster.a.hp, Kumbaba.hp() - 50.);
    assert_eq!(d.players[0].roster.a.hp, Scorch.hp());

    let (mut d, mut b) = fight([Scorch, Colossus], 390.);
    d.step(&mut b, art(), [IDLE, attack(B)]);
    frames(&mut d, &mut b, 17);
    assert!(d.players[1].roster.a.armored);
    contact(&mut d, &mut b, 30., heavy);
    assert_eq!(d.players[1].roster.a.hp, 270.);
    assert!(!d.players[1].roster.tumbling());
}

#[test]
fn simultaneous_ultimates_launch_both_and_fault_line_cannot_tunnel_out() {
    let (mut d, mut b) = fight([Scorch, Colossus], 337.);
    let mut both = false;
    let mut furthest = 0.;
    let mut reversed = false;
    for n in 0..180 {
        let keys = [
            if n == 7 { attack(R) } else { IDLE },
            if n == 4 { attack(R) } else { IDLE },
        ];
        d.step(&mut b, art(), keys);
        both |= d.players.iter().all(|p| p.roster.tumbling());
        let at = HOME[0] - d.players[0].position[0];
        if at > furthest {
            furthest = at
        }
        if furthest > 762. && at < furthest - 3. {
            reversed = true
        }
        for f in &d.players {
            assert!(f
                .position
                .iter()
                .zip(HOME)
                .all(|(p, c)| (p - c).abs() <= meadow::LIMIT - RADIUS + 0.02));
        }
    }
    assert!(
        both && reversed,
        "contact {both}, wall {furthest}, bounce {reversed}"
    );
    assert_eq!(d.players[0].roster.a.hp, Scorch.hp() - 68.);
    assert_eq!(
        d.players[1].roster.a.hp,
        Colossus.hp() - 80. - 3. * crate::fire::BURN_DAMAGE
    );
}

#[test]
fn the_weighted_net_fits_each_body_then_returns_control() {
    for h in HEROES {
        let (mut d, mut boards) = fight([Bekonto, h], 230.);
        let mut start = None;
        let mut end = None;
        let home = d.players[1].position;
        for n in 0..180 {
            let hunter = if n == 0 { attack(Q) } else { IDLE };
            let run = if n > 46 {
                Command {
                    mv: [127, 0],
                    ..IDLE
                }
            } else {
                IDLE
            };
            d.step(&mut boards, art(), [hunter, run]);
            let a = &d.players[0].roster.a;
            let fx = &a.fx;
            let net = a.foes[0].net;
            let pins = fx.def_for("net-weight");
            let cords = ["net", "net-long", "net-lead"].map(|s| fx.def_for(s));
            assert!(fx.still.len() < 300);
            if net > 0. {
                start.get_or_insert(n);
                assert!(dist(home, d.players[1].position) < 0.1);
                if (0.3..1.35).contains(&net) {
                    let anchor: Vec<_> = fx.still.iter().filter(|o| o.def == pins).collect();
                    assert_eq!(anchor.len(), 4);
                    for (i, &coord) in home.iter().enumerate() {
                        assert!(anchor.iter().any(|o| o.pos[i] > coord + 5.));
                        assert!(anchor.iter().any(|o| o.pos[i] < coord - 5.));
                    }
                    // 128 diagonals, 16 hems, 8 seam segments, 4 ground ties.
                    // A larger body uses longer lengths for the same weave.
                    assert_eq!(
                        fx.still.iter().filter(|o| cords.contains(&o.def)).count(),
                        156,
                        "{h:?}, frame {n}"
                    );
                    assert!(fx
                        .still
                        .iter()
                        .all(|o| o.pitch.is_finite() && o.scale.is_finite() && o.alt.is_finite()));
                }
            } else if start.is_some() {
                end.get_or_insert(n);
                assert!(!fx
                    .still
                    .iter()
                    .any(|o| o.def == pins || cords.contains(&o.def)));
            }
        }
        let duration = end.unwrap() - start.unwrap();
        assert!((107..=109).contains(&duration), "{h:?} {duration}");
        assert_eq!(d.players[1].roster.a.hp, h.hp() - 9.);
        assert!(d.players[1].position[0] > home[0] + 45.);
    }
}

#[test]
fn fully_absorbed_catch_and_launch_clear_both_root_and_mesh() {
    for shield in [true, false] {
        let (mut d, mut b) = fight([Bekonto, Abaraku], 230.);
        d.step(
            &mut b,
            art(),
            [attack(Q), if shield { attack(Q) } else { IDLE }],
        );
        frames(&mut d, &mut b, 39);
        if shield {
            assert_eq!(d.players[1].roster.a.hp, Abaraku.hp());
            assert_eq!(d.players[1].roster.a.shield, 21.);
        } else {
            assert!(d.players[0].roster.a.foes[0].net > 0.);
            contact(&mut d, &mut b, 60., Strike::blow(RIGHT, 3, 155., 1800.));
            assert!(d.players[1].roster.tumbling());
        }
        frames(&mut d, &mut b, 3);
        let a = &d.players[0].roster.a;
        assert_eq!(a.foes[0].net, 0.);
        assert!(!a
            .fx
            .still
            .iter()
            .any(|o| art().defs[o.def].id.starts_with("fx-net")));
    }
}

#[test]
fn delayed_net_and_impaler_match_the_confirmed_catch_throw_and_wakeup() {
    let pair = [Bekonto, Abaraku];
    let mut m = Match::new(art(), pair, 1).unwrap();
    let (mut oracle, mut boards) = Duel::new(art(), pair).unwrap();
    let mut sent = std::collections::VecDeque::new();
    let mut expected = std::collections::VecDeque::new();
    let mut caught = false;
    let mut launched = false;
    let mut recovered = false;
    for n in 0..READY as u32 + snare::FRAMES {
        let keys = if n < READY as u32 {
            [IDLE; 2]
        } else {
            snare::controls(n - READY as u32)
        };
        let proof = (m.confirmed.frame, m.confirmed.signature());
        oracle.step(&mut boards, art(), keys);
        expected.push_back(oracle.signature());
        sent.push_back(keys[0].encode(n, proof.0, proof.1));
        m.submit(keys[1]).unwrap();
        if n % 4 == 0 {
            while sent.len() > 7 {
                m.ingest(sent.pop_front().unwrap()).unwrap();
            }
        }
        let before = m.confirmed.frame;
        m.reconcile(art()).unwrap();
        let d = &m.confirmed;
        if d.frame > before {
            assert_eq!(d.signature(), expected[(d.frame - 1) as usize]);
        }
        let f = &d.players[1].roster;
        caught |= d.players[0].roster.a.foes[0].net > 0.;
        launched |= caught && f.tumbling() && f.height() > 50.;
        recovered |= launched && !f.tumbling() && !f.knocked_out();
    }
    for p in sent {
        m.ingest(p).unwrap();
    }
    m.reconcile(art()).unwrap();
    assert!(caught && launched && recovered);
    assert_eq!(m.view.signature(), oracle.signature());
    assert_eq!(m.confirmed.signature(), oracle.signature());
}

fn armed_traps(victim: Hero, axis: V) -> (Duel, Boards) {
    let (mut d, mut b) = fight([Bekonto, victim], 360.);
    d.stage([add(HOME, [-180., 0.]), offset(HOME, axis, 200.)]);
    let mut keys = Keys::default();
    keys.skills[1] = true;
    let lay = Command::from_keys(&keys, 0., Some(RIGHT), Some(HOME), false);
    d.step(&mut b, art(), [lay, IDLE]);
    frames(&mut d, &mut b, 25);
    (d, b)
}

#[test]
fn silver_storm_triggers_steel_traps_throughout_a_normal_jump() {
    use super::kit_tests::{at, play};
    for frame in [11, 28, 45] {
        let (mut d, mut b) = armed_traps(Boran, RIGHT);
        play(&mut d, &mut b, 1, at(JUMP, HOME), frame);
        let z = d.players[1].roster.a.z;
        assert!(z > 0.);
        assert_eq!(z > tempo::FLOOR_HEIGHT, frame == 28);
        d.stage([d.players[0].position, HOME]);
        frames(&mut d, &mut b, 1);
        assert_eq!(d.players[1].roster.a.z, 0.);
        assert_eq!(d.players[1].roster.a.hp, Boran.hp() - 29.);
        assert_eq!(d.players[0].roster.hunter.action_detail()[2], 1);
        assert!(d.control(1).stun > 0.);
    }
}

#[test]
fn silver_storm_clears_steel_traps_until_landing() {
    use super::kit_tests::{at, play};
    for (skill, duration) in [(C, 45), (JUMP, 30)] {
        let (mut d, mut b) = armed_traps(Boran, RIGHT);
        if skill == JUMP {
            play(&mut d, &mut b, 1, at(JUMP, HOME), 28);
        }
        play(&mut d, &mut b, 1, at(skill, HOME), duration - 1);
        let z = d.players[1].roster.a.z;
        assert!(z > 0. && z < tempo::FLOOR_HEIGHT, "skill {skill}, z {z}");
        assert_eq!(d.players[1].roster.a.hp, Boran.hp());
        assert_eq!(d.control(1).stun, 0.);
        assert_eq!(d.players[0].roster.hunter.action_detail()[2], 0);
        frames(&mut d, &mut b, 2);
        assert_eq!(d.players[1].roster.a.z, 0.);
        assert_eq!(d.players[1].roster.a.hp, Boran.hp() - 29.);
        assert!(d.control(1).stun > 0.);
        assert_eq!(d.players[0].roster.hunter.action_detail()[2], 1);
    }
}

#[test]
fn steel_traps_can_stun_the_same_hero_once_per_plate() {
    let (mut d, mut b) = armed_traps(Scorch, RIGHT);
    let caster = d.players[0].position;
    let outer = add(HOME, [110., 63.]);
    d.stage([caster, HOME]);
    frames(&mut d, &mut b, 1);
    assert!(d.control(1).stun > 0.89);
    frames(&mut d, &mut b, 65);
    assert_eq!(d.control(1).stun, 0.);
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 29.);
    d.stage([caster, outer]);
    frames(&mut d, &mut b, 1);
    assert!(d.control(1).stun > 0.89);
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 58.);
    assert_eq!(d.players[0].roster.hunter.action_detail()[2], 2);
    // Neither staying on the second plate nor returning to the first re-arms it.
    frames(&mut d, &mut b, 65);
    d.stage([caster, HOME]);
    frames(&mut d, &mut b, 1);
    assert_eq!(d.control(1).stun, 0.);
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 58.);

    frames(&mut d, &mut b, 640);
    d.stage([caster, HOME]);
    let mut keys = Keys::default();
    keys.skills[1] = true;
    let lay = Command::from_keys(&keys, 0., Some(RIGHT), Some(HOME), false);
    d.step(&mut b, art(), [lay, IDLE]);
    frames(&mut d, &mut b, 24);
    assert_eq!(d.players[0].action_counts()[E], 2);
    assert!(d.control(1).stun > 0.);
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 87.);
}

#[test]
fn boulder_roll_takes_full_damage_without_losing_speed_or_being_launched() {
    let (mut d, mut b) = fight([Scorch, Colossus], 550.);
    let mut clean = d.clone();
    let heavy = Strike::blow(RIGHT, 3, 165., 1840.);
    for frame in 0..42 {
        let input = [IDLE, if frame == 0 { attack(SHIFT) } else { IDLE }];
        if matches!(frame, 0 | 15 | 27) {
            d.players[0].roster.a.dealt.add(30., heavy);
        }
        let before = d.players[1].position;
        d.step(&mut b, art(), input);
        clean.step(&mut b, art(), input);
        assert!(d.players[1].roster.ice.rolling());
        if (20..30).contains(&frame) {
            let speed = dist(before, d.players[1].position) * 60.;
            assert!((speed - 579.6).abs() < 0.1, "speed {speed}");
        }
        assert!(!d.players[1].roster.tumbling());
        assert_eq!(d.players[1].position, clean.players[1].position);
    }
    assert_eq!(d.players[1].roster.a.hp, Colossus.hp() - 90.);

    // A voluntary stop restores ordinary knockback immediately.
    d.step(&mut b, art(), [IDLE, attack(SHIFT)]);
    assert!(!d.players[1].roster.ice.rolling());
    contact(&mut d, &mut b, 30., heavy);
    assert!(d.players[1].roster.tumbling());

    contact(&mut clean, &mut b, Colossus.hp(), heavy);
    assert!(clean.players[1].roster.knocked_out());
    assert!(!clean.players[1].roster.ice.rolling());
}

#[test]
fn boulder_roll_stops_on_a_trap_stun_or_freeze_and_does_not_resume() {
    let (mut d, mut b) = armed_traps(Colossus, RIGHT);
    d.step(&mut b, art(), [IDLE, attack(SHIFT)]);
    assert!(d.players[1].roster.ice.rolling());
    let mut frozen = d.clone();
    frozen.players[0].roster.a.foes[0].freeze = 0.5;
    frozen.step(&mut b, art(), [IDLE; 2]);
    assert!(!frozen.players[1].roster.ice.rolling());
    for _ in 0..40 {
        d.step(&mut b, art(), [IDLE; 2]);
        if d.control(1).stun > 0. {
            break;
        }
    }
    assert!(d.control(1).stun > 0.);
    assert_eq!(d.players[1].roster.a.hp, Colossus.hp() - 29.);
    assert!(!d.players[1].roster.ice.rolling());
    let stopped = d.players[1].position;
    frames(&mut d, &mut b, 70);
    assert_eq!(d.control(1).stun, 0.);
    assert_eq!(d.players[1].position, stopped);
}

#[test]
fn active_sandwhirl_immunity_blocks_every_triggered_trap() {
    let (mut d, mut b) = armed_traps(Kumbaba, RIGHT);
    d.step(&mut b, art(), [IDLE, attack(C)]);
    frames(&mut d, &mut b, 24);
    // Sandwhirl crosses three live plates or wires during its immune dash.
    assert_eq!(d.players[0].roster.hunter.action_detail()[2], 3);
    assert_eq!(d.control(1).stun, 0.);
    assert_eq!(d.players[1].roster.a.hp, Kumbaba.hp());
}

#[test]
fn running_across_an_armed_plate_or_wire_stuns_on_the_trigger_frame() {
    // At 0 degrees the runner crosses the middle of an outer wire.
    // At 30 degrees they step straight onto one of its plates.
    for (victim, angle) in [(Scorch, 0_f32), (Kumbaba, PI / 6.)] {
        let axis = [angle.cos(), angle.sin()];
        let (mut d, mut b) = armed_traps(victim, axis);
        let run = Command::from_keys(
            &Keys {
                mv: mul(axis, -1.),
                ..Default::default()
            },
            0.,
            None,
            None,
            false,
        );
        for _ in 0..50 {
            d.step(&mut b, art(), [IDLE, run]);
            if d.players[0].roster.hunter.action_detail()[2] == 1 {
                break;
            }
        }
        assert_eq!(d.players[0].roster.hunter.action_detail()[2], 1);
        assert!(d.control(1).stun > 0.89, "{victim:?} ran through the trap");
        assert_eq!(d.players[1].roster.a.hp, victim.hp() - 29.);
        let stopped = d.players[1].position;
        let dash = Command {
            buttons: 1 << SHIFT,
            ..run
        };
        for _ in 0..50 {
            d.step(&mut b, art(), [IDLE, dash]);
            assert_eq!(d.players[1].position, stopped);
        }
        assert_eq!(d.players[1].action_counts()[SHIFT], 0);
        // After the first stun the runner continues towards the centre.
        // They must actually leave the spent trap before the next hit.
        assert_eq!(d.players[0].roster.hunter.action_detail()[2], 1);
        for _ in 0..50 {
            d.step(&mut b, art(), [IDLE, run]);
            if d.players[0].roster.hunter.action_detail()[2] == 2 {
                break;
            }
        }
        assert_eq!(d.players[0].roster.hunter.action_detail()[2], 2);
        assert!(d.control(1).stun > 0.89);
        assert!(dist(stopped, d.players[1].position) > 60.);
        assert_eq!(d.players[1].roster.a.hp, victim.hp() - 58.);
    }
}

#[test]
fn replacing_a_floor_trap_does_not_remove_the_mesh_of_a_late_capture() {
    let (mut duel, mut boards) = fight([Bekonto, Scorch], 200.);
    let at = duel.players[1].position;
    duel.step(&mut boards, art(), [attack(Q), IDLE]);
    duel.stage([duel.players[0].position, add(at, [0., 200.])]);
    frames(&mut duel, &mut boards, 560);
    assert_eq!(duel.players[0].roster.a.foes[0].net, 0.);
    duel.stage([duel.players[0].position, at]);
    frames(&mut duel, &mut boards, 25);
    duel.step(&mut boards, art(), [attack(Q), IDLE]);
    frames(&mut duel, &mut boards, 3);
    let hunter = &duel.players[0].roster.a;
    assert_eq!(hunter.uses[Q], 2);
    assert!(hunter.foes[0].net > 1.);
    assert_eq!(
        hunter
            .fx
            .still
            .iter()
            .filter(|o| o.def == hunter.fx.def_for("net-weight"))
            .count(),
        8
    );
    assert!(hunter.fx.still.len() < 512);
    assert_eq!(hunter.foes[0].hit_count, 1);
}

#[test]
fn star_boy_keeps_the_sixth_slot_including_legacy_capture_scripts() {
    for s in ["starboy", "star-boy", "radiant", "starcaster"] {
        let h = Hero::from_scene(s);
        assert_eq!(h as usize, 5);
        assert_eq!(h.name(), "STAR BOY");
    }
}

#[path = "colossus_regressions.rs"]
mod colossus_regressions;
