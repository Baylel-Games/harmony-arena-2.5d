use super::*;
use crate::tests::{art, start};
use susuki::{assets::Solid, collide::Collider};

fn ready_barrage() -> Field {
    let (mut scene, mut f) = start();
    f.select(&mut scene, art(), StarBoy, true);
    f.combat.target = Some(0);
    let a = &mut f.roster.a;
    a.walls = World::new(vec![]);
    a.p = [-220., 0.];
    a.yaw = 0.;
    a.foes[0].p = [220., 0.];
    a.foes[1].p = [0., 400.];
    a.buttons.tap[E] = true;
    f
}

fn advance(f: &mut Field, ticks: usize) {
    for _ in 0..ticks {
        f.roster.step(&mut f.combat, &Keys::default(), 0.);
    }
}

#[test]
fn barrage_launches_each_satellite_in_order_without_extending_the_mouse_combo() {
    let mut f = ready_barrage();
    let mut launches = Vec::new();
    for tick in 1..=270 {
        f.roster.a.buttons.tap[L] = tick == 1 || tick == 54;
        advance(&mut f, 1);
        let r = &f.roster;
        for shot in r.light.shots.iter().filter(|s| !s.pair && s.t == 0.) {
            assert_eq!(shot.from, r.light.orbit(&r.a, launches.len()));
            launches.push(tick);
        }
        assert_eq!(r.a.foes[0].flinch, 0.);
    }
    assert_eq!(launches, [54, 72, 90, 108, 126, 144, 162, 180, 198, 216]);
    let r = &f.roster;
    assert_eq!((r.light.pulses, r.light.orbs, r.light.chain[0]), (2, 10, 2));
    assert_eq!((r.a.foes[0].hit_count, r.a.foes[0].damage), (12, 66.));
}

#[test]
fn flicker_pauses_the_barrage_clock_but_keeps_flying_satellites_moving() {
    for (airborne, transfer) in [(false, SHIFT), (true, SHIFT), (true, JUMP)] {
        let mut f = ready_barrage();
        advance(&mut f, 59);
        f.roster.a.buttons.tap[JUMP] = airborne;
        advance(&mut f, 1);
        let frozen = f.roster.light.barrage.unwrap();
        let flight = f.roster.light.shots[0].t;
        f.roster.a.buttons.tap[transfer] = true;
        for n in 0..21 {
            advance(&mut f, 1);
            assert_eq!(f.roster.light.barrage, Some(frozen));
            if n == 0 {
                assert!(f.roster.light.shots[0].t > flight);
            }
        }
        // The entire shorter flight now fits within the transfer.
        assert!(f.roster.light.shots.is_empty());
        assert_eq!(f.roster.a.foes[0].damage, 5.);
        // The 22nd transfer tick clears the warp before the orbit clock runs.
        advance(&mut f, 1);
        assert_eq!(f.roster.light.barrage, Some((frozen.0 + STEP, 1)));
        advance(&mut f, 10);
        assert_eq!(f.roster.light.orbs, 1);
        advance(&mut f, 1);
        assert_eq!(f.roster.light.orbs, 2);
    }
}

#[test]
fn cover_raised_in_flight_intercepts_both_the_first_photon_and_later_launches() {
    let mut f = ready_barrage();
    advance(&mut f, 60);
    let first = &f.roster.light.shots[0];
    assert!(first.t > 0. && xy(first.to) == f.roster.a.foes[0].p);
    f.roster.a.walls = World::new(vec![Collider::new(
        Solid::Round(30.),
        [100., 0.],
        0.,
        1.,
        HEIGHT,
        42,
    )]);
    advance(&mut f, 11);
    assert!(f.roster.light.shots.is_empty());
    advance(&mut f, 200);
    assert_eq!(f.roster.light.orbs, 10);
    assert_eq!(f.roster.a.foes[0].hit_count, 0);
    assert_eq!(f.roster.a.foes[0].damage, 0.);
}

#[test]
fn barrage_runs_through_volley_and_divine_punishment_on_independent_clocks() {
    // Physics ticks since C/R. The kick checks elapsed time directly, while
    // Divine Punishment uses the frame-crossing tolerance for each contact.
    for (slot, expected, total) in [
        (C, &[(59, 35.)][..], 85.),
        (
            R,
            &[(60, 15.), (108, 20.), (162, 20.), (240, 35.)][..],
            140.,
        ),
    ] {
        let mut f = ready_barrage();
        advance(&mut f, 1);
        f.roster.a.buttons.tap[slot] = true;
        let mut contacts = Vec::new();
        for tick in 1_usize..=300 {
            let before = f.roster.a.foes[0].hit_count;
            advance(&mut f, 1);
            let target = &f.roster.a.foes[0];
            if target.hit_count > before && target.latest > 5. {
                contacts.push((tick, target.latest));
            }
            // E started one tick earlier. Its first shot is due on tick 53.
            let emitted = (tick.saturating_sub(35) / 18).min(10);
            assert_eq!(f.roster.light.orbs, emitted, "slot {slot}, tick {tick}");
        }
        assert_eq!(contacts, expected);
        assert_eq!(f.roster.a.foes[0].damage, total);
        assert_eq!(f.roster.a.foes[0].hit_count, 10 + expected.len() as u32);
    }
}
