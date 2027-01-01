//! Arena regressions for Ice Block, Fault Line and Charged Leap.
use super::*;

// Start on the first frame and hold Space without synthesizing new presses.
fn channel(slot: usize, n: usize) -> Command {
    let mut c = if n == 0 { attack(slot) } else { IDLE };
    if slot == JUMP {
        c.buttons |= 1 << 10;
    }
    c
}

#[test]
fn skyfall_keeps_aim_private_and_shares_the_rings_as_soon_as_the_dive_is_committed() {
    use crate::roster::duel::kit_tests::{at, game};
    for siege in [false, true] {
        let (mut d, mut b) = game(
            [Scorch, Colossus, Varek, StarBoy],
            siege,
            [[-170., 0.], [170., 0.], [-310., 45.], [310., 45.]],
        );
        let mut scene = meadow::arena().scene;
        let target = d.players[0].position;
        let mut locked = None;
        for n in 0..110 {
            let mut input = [IDLE; 4];
            if n < 52 {
                input[1] = channel(JUMP, n);
            } else if n == 70 {
                input[1] = at(L, target);
            }
            d.step(&mut b, art(), input);
            if !matches!(n, 50 | 66 | 69 | 70 | 73 | 88) {
                continue;
            }
            let fx = &d.players[1].roster.a.fx;
            let private = fx.owner_aim.clone();
            let expected = fx.def_for(match n {
                50 => "mote",
                66 | 69 => "snow",
                _ => "ray",
            });
            assert!(private.iter().any(|o| o.def == expected), "frame {n}");
            let ring_defs = [fx.def_for("ring"), fx.def_for("rim")];
            // Exclude the faint position ring under every airborne fighter.
            let public: Vec<_> = fx
                .still
                .iter()
                .filter(|o| ring_defs.contains(&o.def) && o.opacity >= 0.8)
                .cloned()
                .collect();
            assert_eq!(public.len(), if n >= 70 { 3 } else { 0 }, "frame {n}");
            if n >= 70 {
                let center = *locked.get_or_insert(public[0].pos);
                assert!(public.iter().all(|o| dist(o.pos, center) < 0.01));
            }
            let before = d.signature();
            // Paint the same frame repeatedly, including an ally and a spectator.
            for viewer in [Some(1), Some(0), Some(3), None] {
                let view = camera::View {
                    viewer,
                    ..Default::default()
                };
                view.paint(&mut d, &mut b, art(), &mut scene);
                for marker in private.iter().chain(&public) {
                    let visible = scene.objects.iter().any(|o| {
                        o.def == marker.def
                            && dist(o.pos, marker.pos) < 0.01
                            && (o.scale - marker.scale).abs() < 0.001
                    });
                    let shared = n >= 70 && ring_defs.contains(&marker.def);
                    assert_eq!(
                        visible,
                        shared || viewer == Some(1),
                        "frame {n}, viewer {viewer:?}"
                    );
                }
            }
            assert_eq!(before, d.signature());
        }
        assert_eq!(d.players[1].roster.ice.landings, 1);
        assert!(d.players[1].roster.a.fx.owner_aim.is_empty());
    }
}

#[test]
fn colossus_damage_and_slow_cannot_cancel_or_build_stagger_during_either_windup() {
    for slot in [R, JUMP] {
        let (mut d, mut b) = fight([Scorch, Colossus], 340.);
        let repeated = Strike::blow(RIGHT, 1, 80., 1240.);
        // Enter the cast with two live stacks. Damage during it cannot
        // trigger a launch even when the next ordinary hit would qualify.
        contact(&mut d, &mut b, 5., Strike::blow(RIGHT, 2, 0., 0.));
        let mut clean = d.clone();
        let mut damage = 0.;
        for n in 0..53 {
            let cmd = [IDLE, channel(slot, n)];
            if matches!(n, 0 | 1 | 4 | 14 | 25 | 35 | 52) {
                let hit = match n {
                    1 => Strike::touch(RIGHT).sounding(HitSound::BurnTick),
                    14 => Strike::blow(RIGHT, 2, 120., 1200.),
                    _ => repeated,
                };
                d.players[0].roster.a.dealt.add(9., hit);
                d.players[0].roster.a.foes[0].slow = 0.4;
                d.players[0].roster.a.foes[0].chill = 0.5;
                damage += 9.;
            }
            d.step(&mut b, art(), cmd);
            clean.step(&mut b, art(), cmd);
            let f = &d.players[1];
            assert!(f.roster.a.channeling, "slot {slot}, frame {n}");
            assert!(f.roster.ice.channeling() && !f.roster.tumbling());
            assert_eq!(f.position, clean.players[1].position);
            assert_eq!(f.roster.a.hp, Colossus.hp() - 5. - damage);
        }
        d.step(&mut b, art(), [IDLE; 2]);
        clean.step(&mut b, art(), [IDLE; 2]);
        let f = &d.players[1];
        assert!(!f.roster.a.channeling);
        if slot == JUMP {
            assert!(f.roster.height() > 0.);
            assert_eq!(f.roster.a.vz, clean.players[1].roster.a.vz);
            assert!(f.roster.ice.can_skyfall(&f.roster.a));
        } else {
            assert!(f.roster.ice.fault_view().is_some());
        }
        contact(&mut d, &mut b, 5., repeated);
        assert!(
            d.players[1].roster.tumbling(),
            "casting must not confer lasting protection"
        );
        if slot == R {
            frames(&mut d, &mut b, 55);
            assert!(
                d.players[0].roster.a.hp < Scorch.hp(),
                "released wave was cancelled"
            );
        }
    }
}

#[test]
fn colossus_hard_control_interrupts_both_windups_without_restarting_on_hold() {
    for slot in [R, JUMP] {
        for kind in 0..5 {
            for at in [5, 52] {
                let (mut d, mut b) = fight([Scorch, Colossus], 320.);
                for n in 0..at {
                    d.step(&mut b, art(), [IDLE, channel(slot, n)]);
                }
                assert!(d.players[1].roster.ice.channeling());
                let src = &mut d.players[0].roster.a;
                match kind {
                    0 => src.foes[0].stun = 0.20,
                    1 => src.foes[0].freeze = 0.20,
                    2 => src.foes[0].net = 0.20,
                    3 => src.dealt.add(20., Strike::draw_in([-1., 0.], 80.)),
                    _ => src.dealt.add(20., Strike::blow(RIGHT, 3, 200., 1700.)),
                }
                for n in at..(at + 74) {
                    d.step(&mut b, art(), [IDLE, channel(slot, n)]);
                    let f = &d.players[1];
                    assert!(
                        !f.roster.ice.channeling() && !f.roster.a.channeling,
                        "{slot}, {kind}, {at}, {n}"
                    );
                    assert!(f.roster.ice.fault_view().is_none());
                    assert_eq!(f.roster.a.uses[JUMP], 0, "unintended Space release {kind}");
                    assert!(f.roster.ice.landing_preview.is_none());
                }
                assert_eq!(d.players[0].roster.a.hp, Scorch.hp());
            }
        }
    }
}

#[test]
fn colossus_net_interrupts_both_windups_through_winter_but_not_an_ordinary_shield() {
    for slot in [R, JUMP] {
        for (shield, winter) in [(false, false), (true, false), (true, true)] {
            let (mut d, mut b) = fight([Bekonto, Colossus], 230.);
            if winter {
                d.step(&mut b, art(), [IDLE, attack(E)]);
                assert!(d.players[1].roster.ice.winter_live());
            } else if shield {
                d.players[1].roster.a.shield = 45.;
            }
            for n in 0..40 {
                let fire = if n == 0 { attack(Q) } else { IDLE };
                d.step(&mut b, art(), [fire, channel(slot, n)]);
            }
            let blocked = shield && !winter;
            assert_eq!(d.control(1).net > 0., !blocked);
            assert_eq!(d.players[1].roster.a.shield, if shield { 36. } else { 0. });
            assert_eq!(
                d.players[1].roster.ice.channeling(),
                blocked,
                "{slot} shield {shield} winter {winter}"
            );
        }
    }
}

#[test]
fn colossus_charging_is_neither_immunity_nor_a_permanent_buff() {
    for slot in [R, JUMP] {
        let (mut d, mut b) = fight([Scorch, Colossus], 300.);
        let mut fresh = d.clone();
        for n in 0..3 {
            let hit = Strike::blow(RIGHT, 1, 10., 1040.);
            contact(&mut fresh, &mut b, 10., hit);
            d.players[0].roster.a.dealt.add(10., hit);
            d.step(&mut b, art(), [IDLE, channel(slot, n)]);
        }
        assert!(fresh.players[1].roster.tumbling());
        assert!(!d.players[1].roster.tumbling());
        d.players[0]
            .roster
            .a
            .dealt
            .add(Colossus.hp(), Strike::touch(RIGHT));
        d.step(&mut b, art(), [IDLE, channel(slot, 3)]);
        assert!(d.players[1].roster.knocked_out());
        assert!(!d.players[1].roster.ice.channeling());
        assert!(!d.players[1].roster.a.channeling);
    }
}

#[test]
fn colossus_three_piece_wall_absorbs_only_the_first_piece_hit_and_leaves_a_hole() {
    let (mut d, mut b) = fight([Scorch, Colossus], 350.);
    d.step(&mut b, art(), [IDLE, attack(Q)]);
    frames(&mut d, &mut b, 22);
    assert_eq!(d.players[1].roster.a.ice_wall.standing().count(), 0);
    frames(&mut d, &mut b, 1);
    let a = &d.players[1].roster.a;
    assert_eq!(a.total[Q], 8.25);
    let row: Vec<_> = a.ice_wall.standing().map(|(_, p, _)| p).collect();
    assert_eq!(row.len(), 3);
    assert_eq!(dist(row[1], a.p), 54.);
    for pair in row.windows(2) {
        assert_eq!(dist(pair[0], pair[1]), 86.);
    }
    let from = d.players[0].position;
    for (i, &p) in row.iter().enumerate() {
        let origin = offset(a.p, towards(a.p, p), 350.);
        assert_eq!(a.ice_wall.intercept(origin, a.p), Some(i));
        assert_eq!(a.ice_wall.target(a.p, towards(a.p, p)), Some(i));
    }
    assert_eq!(a.ice_wall.intercept(offset(a.p, RIGHT, 300.), a.p), None);
    assert_eq!(a.ice_wall.intercept(from, a.p), Some(1));
    contact(&mut d, &mut b, 69., Strike::touch(RIGHT));
    assert_eq!(d.players[1].roster.a.ice_wall.standing().count(), 3);
    contact(&mut d, &mut b, 1., Strike::touch(RIGHT));
    let a = &d.players[1].roster.a;
    assert_eq!(a.hp, Colossus.hp());
    assert_eq!(a.ice_wall.standing().count(), 2);
    assert_eq!(a.ice_wall.intercept(from, a.p), None);
    contact(&mut d, &mut b, 15., Strike::touch(RIGHT));
    assert_eq!(d.players[1].roster.a.hp, Colossus.hp() - 15.);
    let a = &mut d.players[1].roster.a;
    a.ice_wall.hit(0, 69.);
    a.ice_wall.hit(2, 69.);
    assert_eq!(a.ice_wall.standing().count(), 2);
    frames(&mut d, &mut b, 364);
    let a = &d.players[1].roster.a;
    assert_eq!(a.ice_wall.standing().count(), 0);
    assert!(!a.ready(Q));
    frames(&mut d, &mut b, 106);
    assert!(d.players[1].roster.a.ready(Q));
}

#[test]
fn colossus_punch_locks_the_chosen_ice_piece_and_cannot_throw_a_shattered_one() {
    let (mut d, mut b) = fight([Scorch, Colossus], 380.);
    d.step(&mut b, art(), [IDLE, attack(Q)]);
    frames(&mut d, &mut b, 89);
    let a = &d.players[1].roster.a;
    let row: Vec<_> = a.ice_wall.standing().map(|(_, p, _)| p).collect();
    let mut gone = d.clone();
    gone.step(&mut b, art(), [IDLE, attack(L)]);
    contact(&mut gone, &mut b, 70., Strike::touch(RIGHT));
    frames(&mut gone, &mut b, 29);
    assert_eq!(gone.players[1].roster.ice.launched, 0);
    assert_eq!(gone.players[1].roster.a.ice_wall.standing().count(), 2);
    for (n, i) in [0, 2, 1].into_iter().enumerate() {
        let fire = Command::free_point(
            &Keys {
                primary: true,
                ..Keys::default()
            },
            row[i],
        );
        d.step(&mut b, art(), [IDLE, fire]);
        frames(&mut d, &mut b, 37);
        let f = &d.players[1];
        assert_eq!(f.roster.ice.launched, n + 1);
        assert_eq!(f.roster.a.ice_wall.standing().count(), 2 - n);
        assert!(f.roster.a.ice_wall.standing().all(|(s, _, _)| s != i));
    }
}

#[test]
fn colossus_row_recenters_at_a_boundary_and_impossible_cast_spends_nothing() {
    let (mut d, mut boards) = fight([Colossus, Scorch], 350.);
    let at = add(HOME, [0., meadow::LIMIT - 47.]);
    d.stage([at, offset(at, RIGHT, 320.)]);
    d.step(&mut boards, art(), [attack(Q), IDLE]);
    frames(&mut d, &mut boards, 25);
    let a = &d.players[0].roster.a;
    assert_eq!(a.ice_wall.standing().count(), 3);
    for (_, p, _) in a.ice_wall.standing() {
        assert!(a.free(p, 22.));
        assert!(p[1] <= at[1] + 0.01);
    }
    let (mut blocked, mut boards) = fight([Colossus, Scorch], 54.);
    blocked.step(&mut boards, art(), [attack(Q), IDLE]);
    let a = &blocked.players[0].roster.a;
    assert!(a.ready(Q));
    assert_eq!(a.uses[Q], 0);
    assert_eq!(a.ice_wall.standing().count(), 0);
}

#[test]
fn colossus_one_ice_piece_blocks_simultaneous_arena_hits_in_either_seat_order() {
    for damage in [[72., 20.], [20., 72.]] {
        let (mut d, mut b) = Contest::new(art(), [Colossus, Scorch, Scorch]).unwrap();
        d.stage([HOME, add(HOME, [330., -30.]), add(HOME, [330., 30.])]);
        d.phase = Phase::Live(LIMIT);
        let mut keys = Keys::default();
        keys.skills[0] = true;
        let q = Command::free_point(&keys, add(HOME, [330., 0.]));
        d.step(&mut b, art(), [q, IDLE, IDLE]);
        for _ in 0..30 {
            d.step(&mut b, art(), [IDLE; 3]);
        }
        assert_eq!(d.players[0].roster.a.ice_wall.standing().count(), 3);
        d.players[1]
            .roster
            .a
            .dealt
            .add(damage[0], Strike::touch([-1., 0.]));
        d.players[2]
            .roster
            .a
            .collateral
            .push((1, damage[1], Strike::touch([-1., 0.])));
        d.step(&mut b, art(), [IDLE; 3]);
        let a = &d.players[0].roster.a;
        assert_eq!(a.hp, Colossus.hp());
        assert_eq!(a.ice_wall.standing().count(), 2);
        d.players[1]
            .roster
            .a
            .dealt
            .add(12., Strike::touch([-1., 0.]));
        d.step(&mut b, art(), [IDLE; 3]);
        assert_eq!(d.players[0].roster.a.hp, Colossus.hp() - 12.);
    }
}

#[test]
fn colossus_grab_breaks_both_windups_and_real_projectiles_preserve_them() {
    for slot in [R, JUMP] {
        let (mut d, mut b) = fight([StarBoy, Colossus], 160.);
        for n in 0..23 {
            let beam = if n == 5 { attack(C) } else { IDLE };
            d.step(&mut b, art(), [beam, channel(slot, n)]);
        }
        assert!(d.captured(1));
        assert!(!d.players[1].roster.ice.channeling());
        assert_eq!(d.players[1].roster.a.uses[JUMP], 0);
        let (mut d, mut b) = fight([Scorch, Colossus], 342.);
        for n in 0..104 {
            let mut fire = attack(L);
            fire.buttons |= 1 << 8;
            let cast = if n >= 20 { channel(slot, n - 20) } else { IDLE };
            d.step(&mut b, art(), [fire, cast]);
            if (20..73).contains(&n) {
                assert!(d.players[1].roster.a.channeling);
            }
        }
        assert!(d.players[1].roster.a.hp < Colossus.hp() - 20.);
        if slot == JUMP {
            assert!(d.players[1].roster.ice.charging_leap().is_some());
        } else {
            assert!(d.players[0].roster.a.hp < Scorch.hp());
        }
    }
}

#[test]
fn colossus_wall_state_replays_and_each_pieces_health_changes_the_signature() {
    let (mut d, mut b) = fight([Scorch, Colossus], 350.);
    d.step(&mut b, art(), [IDLE, attack(Q)]);
    frames(&mut d, &mut b, 85);
    let mut signatures = vec![d.signature()];
    for i in 0..3 {
        let mut copy = d.clone();
        copy.players[1].roster.a.ice_wall.hit(i, 1.);
        assert!(!signatures.contains(&copy.signature()));
        signatures.push(copy.signature());
    }
    let mut replay = d.clone();
    for n in 0..106 {
        let cmd = if n == 0 { attack(L) } else { IDLE };
        for copy in [&mut d, &mut replay] {
            copy.step(&mut b, art(), [IDLE, cmd]);
        }
        assert_eq!(d.signature(), replay.signature());
    }
    assert_eq!(d.players[0].roster.a.hp, Scorch.hp() - 36.);
    assert_eq!(d.players[1].roster.a.ice_wall.standing().count(), 2);
    d.reset_round();
    assert_eq!(d.players[1].roster.a.ice_wall.standing().count(), 0);
}

#[test]
fn colossus_each_wing_can_be_aimed_at_the_cursor_after_clicking_the_ice() {
    let (mut d, mut boards) = fight([Scorch, Colossus], 350.);
    d.step(&mut boards, art(), [IDLE, attack(Q)]);
    frames(&mut d, &mut boards, 89);
    let at = d.players[0].position;
    let pos = d.players[1].position;
    for (slot, p, _) in d.players[1].roster.a.ice_wall.standing() {
        for mouse in [false, true] {
            let cmd = |point, primary| {
                let keys = Keys {
                    primary,
                    ..Keys::default()
                };
                if mouse {
                    Command::from_keys(&keys, 0., Some(towards(pos, point)), Some(point), false)
                } else {
                    Command::free_point(&keys, point)
                }
            };
            let mut attempt = d.clone();
            attempt.step(&mut boards, art(), [IDLE, cmd(p, true)]);
            for _ in 0..52 {
                attempt.step(&mut boards, art(), [IDLE, cmd(at, false)]);
            }
            let f = &attempt.players[1].roster;
            assert_eq!(f.ice.launched, 1);
            assert!(f.a.ice_wall.standing().all(|(i, _, _)| i != slot));
            assert_eq!(
                attempt.players[0].roster.a.hp,
                Scorch.hp() - 36.,
                "piece {slot}, mouse {mouse}"
            );
        }
    }
}
