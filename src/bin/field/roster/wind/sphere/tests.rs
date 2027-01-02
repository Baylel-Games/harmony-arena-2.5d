use super::super::tests::{advance, court};
use super::*;
use crate::tests::art;
use susuki::{assets::Solid, collide::Collider};

fn press() -> Keys {
    let mut k = Keys::default();
    k.skills[0] = true;
    k
}

fn bolt(f: &mut Field, source: usize) {
    let a = &mut f.roster.a;
    a.spar = true;
    a.timer = 10.;
    let incoming = towards(a.foes[source].p, a.p);
    a.hostile.push(Hostile {
        source,
        p: offset(a.p, incoming, -INTERCEPT - 1.),
        d: incoming,
        remaining: 320.,
    });
}

#[test]
fn guard_snapshot_matches_first_last_and_buffered_activation_ticks() {
    let (mut s, mut f) = court();
    for tick in 0..720 {
        let keys = if matches!(tick, 0 | 588) {
            press()
        } else {
            Keys::default()
        };
        f.begin_action(&mut s, art(), &keys);
        let expected = f.roster.wind.guard.guards_step(&f.roster.a);
        f.tick(&mut s, &keys);
        assert_eq!(f.roster.wind.guard.active(), expected, "tick {tick}");
    }
    assert_eq!(f.action_counts()[Q], 2);
}

#[test]
fn real_sparring_shot_returns_to_its_owner_while_aiming_at_the_other_dummy() {
    let (mut s, mut f) = court();
    let mut start = Keys::default();
    start.hero.spar = true;
    f.update(&mut s, art(), &start, 0., STEP);
    advance(&mut s, &mut f, 122);
    assert_eq!(f.roster.a.hostile[0].source, 0);
    assert_eq!(f.roster.a.shooter, 1);
    assert_eq!(f.combat.target, Some(1));
    f.update(&mut s, art(), &press(), 0., STEP);
    advance(&mut s, &mut f, 72);
    assert_eq!(f.action_counts(), [0, 0, 0, 1, 0, 0, 0, 0]);
    assert_eq!(f.roster.wind.guard.count, 1);
    assert!(f.roster.a.hostile.is_empty());
    assert_eq!(f.roster.wind.guard.shots[0].source, 0);
    assert_eq!(f.combat.hits, [0, 0]);
    advance(&mut s, &mut f, 29);
    assert_eq!(f.combat.hits, [1, 0]);
    assert_eq!(f.roster.a.foes[0].damage, 12.);
    assert_eq!(f.roster.a.hp, WindDancer.hp());
    assert!(f.roster.wind.guard.shots.is_empty());
}

#[test]
fn one_press_catches_both_sides_and_never_spends_hp_or_another_cast() {
    let (mut s, mut f) = court();
    bolt(&mut f, 0);
    bolt(&mut f, 1);
    f.update(&mut s, art(), &press(), 0., STEP);
    assert_eq!(f.roster.wind.guard.shots.len(), 2);
    assert_eq!(f.roster.a.cd[Q], COOLDOWN);
    for _ in 0..47 {
        f.update(&mut s, art(), &press(), 0., STEP);
    }
    assert_eq!(f.combat.hits, [1, 1]);
    assert_eq!(f.roster.wind.guard.count, 2);
    assert_eq!(f.action_counts()[Q], 1);
    assert_eq!(f.roster.a.hp, 200.);
    assert_eq!(f.roster.a.shield, 0.);
    assert!(!f.roster.a.immune);
}

#[test]
fn last_active_tick_returns_a_shot_then_the_next_shot_can_hit() {
    let (mut s, mut f) = court();
    f.update(&mut s, art(), &press(), 0., STEP);
    advance(&mut s, &mut f, DURATION as usize - 2);
    bolt(&mut f, 1);
    advance(&mut s, &mut f, 1);
    assert_eq!(f.roster.wind.guard.remaining, 1);
    assert_eq!(f.roster.wind.guard.count, 1);
    bolt(&mut f, 0);
    advance(&mut s, &mut f, 1);
    assert!(!f.roster.wind.guard.active());
    assert_eq!(f.roster.a.hostile.len(), 1);
    advance(&mut s, &mut f, 42);
    assert_eq!(f.roster.a.hp, 188.);
    assert_eq!(f.combat.hits, [0, 1]);
    assert_eq!(f.roster.wind.guard.count, 1);
}

#[test]
fn reflected_darts_can_be_dodged_or_stopped_by_fresh_cover() {
    for cover in [false, true] {
        let (mut s, mut f) = court();
        bolt(&mut f, 0);
        f.update(&mut s, art(), &press(), 0., STEP);
        let a = &mut f.roster.a;
        // Moving another body into the shot must never change its owner.
        a.foes[1].p = mix(HOME, TARGETS[0], 0.53);
        if cover {
            a.walls = World::new(vec![Collider::new(
                Solid::Box([2., 63.]),
                mix(HOME, TARGETS[0], 0.62),
                0.,
                1.,
                [0., 78.],
                0,
            )]);
        } else {
            a.foes[0].p[1] += 78.;
        }
        advance(&mut s, &mut f, 53);
        assert_eq!(f.combat.hits, [0, 0]);
        assert_eq!(f.roster.wind.surface.count, u32::from(cover));
        assert!(f.roster.wind.guard.shots.is_empty());
    }
}

#[test]
fn sphere_surrounds_the_whole_dancer_and_drops_on_interrupt() {
    let ids = ["fx-wind-shell", "fx-wind-meridian", "fx-wind-jet"].map(|id| art().def(id).unwrap());
    for moving in [false, true] {
        let (mut s, mut f) = court();
        let mut turns = [0.; 3];
        for t in 0..84 {
            let mut k = if t == 0 { press() } else { Keys::default() };
            if moving {
                k.mv = [0., 1.];
            }
            f.update(&mut s, art(), &k, 0., STEP);
            let a = &f.roster.a;
            assert_eq!(
                a.current().id,
                if moving {
                    "wind-orbit-upper"
                } else {
                    "wind-orbit"
                }
            );
            for (n, &id) in ids.iter().enumerate() {
                let layer = a.fx.still.iter().find(|o| o.def == id).unwrap();
                assert_eq!(layer.pos, f.position);
                let pivot = if n == 2 { 11. } else { 38. };
                let centre = layer.alt + pivot * SLICE_THICK * layer.scale;
                assert!((centre - a.z - 33. * SLICE_THICK).abs() < 0.01);
                assert!(s.objects.iter().any(|o| o.def == id && o.opacity > 0.1));
                if t > 0 {
                    let spin = layer.turn - turns[n];
                    assert!(if n == 1 { spin < 0. } else { spin > 0. });
                }
                turns[n] = layer.turn;
            }
        }
        assert_eq!(f.position != HOME, moving);
        f.interrupt_launch();
        assert!(!f.roster.wind.guard.active());
        advance(&mut s, &mut f, 2);
        assert!(f.roster.a.fx.still.iter().all(|o| !ids.contains(&o.def)));
    }
}

#[test]
fn incoming_shots_cannot_drag_aim_and_the_sphere_ends_with_the_window() {
    let (mut s, mut f) = court();
    bolt(&mut f, 0);
    let shell = art().def("fx-wind-shell").unwrap();
    for tick in 0..=DURATION {
        let k = if tick == 0 { press() } else { Keys::default() };
        f.update(&mut s, art(), &k, 0., STEP);
        let a = &f.roster.a;
        assert_eq!(a.fx.still.iter().any(|o| o.def == shell), tick < DURATION);
        assert!(dot(polar(a.yaw), towards(a.p, a.foes[1].p)) > 0.999);
    }
    assert_eq!(f.combat.hits, [1, 0]);
}

#[test]
fn a_parry_preserves_the_full_four_strokes_and_the_crescent_cast() {
    for casting_rmb in [false, true] {
        let (mut s, mut f) = court();
        let shell = art().def("fx-wind-shell").unwrap();
        for tick in 0..204 {
            let mut k = if tick == 12 { press() } else { Keys::default() };
            k.skills[2] = casting_rmb && tick == 0;
            k.hero.guard_held = casting_rmb && tick < 112;
            k.hero.attack_held = !casting_rmb;
            if tick == 16 {
                bolt(&mut f, 0);
            }
            f.update(&mut s, art(), &k, 0., STEP);
            assert_eq!(
                f.roster.a.fx.still.iter().any(|o| o.def == shell),
                (12..12 + DURATION).contains(&tick)
            );
        }
        assert_eq!(f.action_counts()[Q], 1);
        assert_eq!(f.roster.wind.guard.count, 1);
        assert_eq!(f.roster.a.hp, 200.);
        if casting_rmb {
            assert_eq!(f.action_counts()[B], 1);
            assert_eq!(f.roster.a.foes[1].damage, 28.);
        } else {
            assert_eq!(f.action_counts()[L], 4);
            assert_eq!(f.roster.wind.beat, 3);
        }
    }
}

#[test]
fn compact_and_full_bars_map_the_wind_dancer_inputs() {
    for (size, span) in [
        ([320., 240.], 38.),
        ([608., 350.], 49.),
        ([640., 360.], 40.5),
        ([640., 480.], 40.5),
        ([800., 450.], 40.5),
    ] {
        let layout = hud::BarLayout::new(WindDancer, size);
        for (i, slot) in [L, B, C, Q, E, R, SHIFT, JUMP].into_iter().enumerate() {
            let point = [size[0] * 0.5 + (i as f32 - 3.5) * span, size[1] - 22.];
            assert_eq!(layout.slot(point), Some(slot));
        }
    }
}
