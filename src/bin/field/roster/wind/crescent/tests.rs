use super::super::tests::{advance, court, tap};
use super::*;
use crate::tests::art;
use susuki::{assets::Solid, collide::Collider};

fn press(first: bool, held: bool) -> Keys {
    let mut keys = Keys::default();
    keys.skills[2] = first;
    keys.hero.guard_held = held;
    keys
}

fn hold(s: &mut Scene, f: &mut Field, ticks: usize) {
    for i in 0..ticks {
        f.update(s, art(), &press(i == 0, true), 0., STEP);
    }
}

#[test]
fn draw_matches_every_combo_exit_and_unwinds_into_guard() {
    let (_, f) = court();
    let fx = &f.roster.a.fx;
    let at = |id, u, slot| fx.socket(id, u, [0.; 3], 0., 1., slot);
    for upper in [false, true] {
        let n = usize::from(upper);
        let cleave = ["wind-cleave", "wind-cleave-upper"][n];
        for slot in 0..7 {
            for (i, b) in BEATS.iter().enumerate() {
                let draw = ENTRIES[(i + 1) % 4][n];
                let previous = if upper { b.upper } else { b.clip };
                assert_eq!(at(previous, 1., slot), at(draw, 0., slot));
                assert_eq!(at(draw, 1., slot), at(cleave, 0., slot));
            }
            assert_eq!(at(cleave, 1., slot), at(ENTRIES[0][n], 0., slot));
        }
        let start = at(cleave, 0., 6);
        let end = at(cleave, 0.51, 6);
        assert!(start[0] - end[0] > 95.);
        let tip = at(cleave, RELEASE as f32 / SWING as f32, 6);
        assert!(tip[0].abs() < 3. && tip[1] > 58.);
    }
}

#[test]
fn holding_fires_once_without_waiting_for_release_or_repeating() {
    let (mut s, mut f) = court();
    hold(&mut s, &mut f, (DRAW + RELEASE) as usize);
    assert_eq!(f.roster.a.current().id, "wind-cleave");
    assert_eq!(f.action_counts()[B], 0);
    f.update(&mut s, art(), &press(false, true), 0., STEP);
    assert_eq!(f.action_counts()[B], 1);
    assert_eq!(f.roster.a.cd[B], COOLDOWN);
    assert_eq!(f.combat.hits, [0, 0]);
    let def = art().def("fx-wind-crescent").unwrap();
    let wave = |f: &Field| {
        f.roster
            .a
            .fx
            .still
            .iter()
            .find(|o| o.def == def)
            .unwrap()
            .scale
    };
    let initial = wave(&f);
    assert!((0.2..0.6).contains(&initial));
    for _ in 0..12 {
        f.update(&mut s, art(), &press(false, true), 0., STEP);
    }
    assert_eq!(wave(&f), 1.);
    let stream = art().def("fx-wind-stream").unwrap();
    let trails: Vec<_> = f
        .roster
        .a
        .fx
        .still
        .iter()
        .filter(|o| o.def == stream)
        .collect();
    assert_eq!(trails.len(), 2);
    assert_ne!(trails[0].phase, trails[1].phase);
    assert_eq!(f.combat.hits, [0, 1]);
    assert_eq!(f.roster.a.foes[1].damage, DAMAGE);
    for _ in 0..400 {
        f.update(&mut s, art(), &press(false, true), 0., STEP);
    }
    assert_eq!(f.action_counts()[B], 1);
    assert_eq!(f.combat.hits, [0, 1]);
    assert!(f.roster.a.ready(B));
    assert!(f.roster.wind.crescent.wave.is_none());
    assert!(f.roster.wind.crescent.cast.is_none());
}

#[test]
fn a_tap_during_lmb_is_buffered_once_and_uses_its_press_direction() {
    let (mut s, mut f) = court();
    tap(&mut s, &mut f);
    f.combat.target = Some(0);
    f.update(&mut s, art(), &press(true, false), 0., STEP);
    f.combat.target = Some(1);
    advance(&mut s, &mut f, BEATS[0].duration as usize - 1);
    assert_eq!(f.roster.a.current().id, "wind-draw-cross");
    advance(&mut s, &mut f, (DRAW + RELEASE) as usize);
    let w = f.roster.wind.crescent.wave.as_ref().unwrap();
    assert!(dot(w.axis, towards(HOME, TARGETS[0])) > 0.999);
    assert_eq!(f.action_counts()[L..=B], [1, 1]);
    advance(&mut s, &mut f, (SWING - RELEASE - 4) as usize);
    tap(&mut s, &mut f);
    advance(&mut s, &mut f, 4);
    assert_eq!(f.roster.a.current().id, "wind-forehand");
    assert_eq!(f.action_counts()[L..=B], [2, 1]);
}

#[test]
fn strafe_uses_press_direction_even_when_aim_changes_while_held() {
    let (mut s, mut f) = court();
    let locked = towards(f.position, TARGETS[0]);
    for i in 0..(DRAW + SWING) {
        let mut k = press(i == 0, true);
        k.mv = [0., 1.];
        k.hero.attack_held = true;
        f.combat.target = Some(if i == 0 { 0 } else { 1 });
        f.update(&mut s, art(), &k, 0., STEP);
        let a = &f.roster.a;
        assert!(a.aimed_stride(a.current()).is_some());
        assert_eq!(a.uses[L], 0);
        assert_eq!(
            a.current().id,
            if i < DRAW {
                "wind-draw-upper"
            } else {
                "wind-cleave-upper"
            }
        );
        assert!(dot(polar(a.yaw), locked) > 0.999);
        if i == DRAW + RELEASE {
            let w = f.roster.wind.crescent.wave.as_ref().unwrap();
            assert!(dot(w.axis, locked) > 0.999);
        }
    }
    assert!(dist(f.position, HOME) > 80.);
}

#[test]
fn tap_and_hold_are_independent_of_render_rate() {
    for hz in [30, 60, 120, 144] {
        for frames in [0, hz / 2, hz] {
            let (mut s, mut f) = court();
            for i in 0..frames + hz {
                f.update(
                    &mut s,
                    art(),
                    &press(i == 0, i < frames),
                    0.,
                    1. / hz as f32,
                );
            }
            assert_eq!(f.action_counts()[B], 1, "{hz} Hz");
            assert_eq!(f.combat.hits, [0, 1]);
            assert_eq!(
                f.roster.a.foes[1].damage, DAMAGE,
                "{frames} frames at {hz} Hz"
            );
        }
    }
}

#[test]
fn tap_and_hold_have_identical_flight_and_reach_both_wings() {
    let (mut s, mut f) = court();
    let def = art().def("fx-wind-crescent").unwrap();
    let mut baseline = Vec::new();
    for held in [0, 54, 108] {
        f.select(&mut s, art(), WindDancer, true);
        f.combat.aim = Some([0., -1.]);
        f.roster.a.walls = World::new(vec![]);
        // Both stock dummies now fit across one cast from the spawn point.
        // Add targets near the far edge of an unobstructed lane.
        for distance in [tempo::RANGED_REACH - 5., tempo::RANGED_REACH + 45.] {
            f.roster.a.foes.push(Dummy {
                p: add(HOME, [0., -distance]),
                ..Default::default()
            });
        }
        for i in 0..=DRAW + RELEASE {
            f.update(&mut s, art(), &press(i == 0, i < held), 0., STEP);
        }
        let start = f.roster.wind.crescent.wave.as_ref().unwrap().distance;
        let ticks = ((tempo::RANGED_REACH - start) / (SPEED * STEP)).ceil() as usize;
        let mut path = Vec::new();
        while let Some(w) = f.roster.wind.crescent.wave.as_ref() {
            let sprite = f.roster.a.fx.still.iter().find(|o| o.def == def).unwrap();
            assert_eq!(sprite.scale, w.scale());
            path.push((sprite.pos, sprite.scale, w.hit));
            assert!(path.len() < 200);
            advance(&mut s, &mut f, 1);
        }
        assert_eq!(path.len(), ticks);
        assert_eq!(f.combat.hits, [1, 1]);
        assert_eq!(f.roster.a.foes[2].damage, DAMAGE);
        assert_eq!(f.roster.a.foes[3].damage, 0.);
        if held == 0 {
            baseline = path;
        } else {
            assert_eq!(path, baseline);
        }
    }
}

#[test]
fn interruptions_stop_a_backhand_before_launch_and_reset_clears_a_flying_wave() {
    let (mut s, mut f) = court();
    hold(&mut s, &mut f, DRAW as usize);
    f.interrupt_launch();
    advance(&mut s, &mut f, 60);
    assert_eq!(f.action_counts()[B], 0);
    hold(&mut s, &mut f, DRAW as usize);
    advance(&mut s, &mut f, RELEASE as usize + 1);
    f.interrupt_launch();
    assert!(f.roster.wind.crescent.wave.is_some());
    let mut k = Keys::default();
    k.hero.reset = true;
    f.update(&mut s, art(), &k, 0., STEP);
    advance(&mut s, &mut f, 70);
    assert_eq!(f.action_counts()[B], 0);
    assert_eq!(f.combat.hits, [0, 0]);
    assert!(f.roster.wind.crescent.wave.is_none());
}

#[test]
fn the_bow_hits_in_order_and_the_hollow_stays_safe() {
    let (_, mut f) = court();
    let a = &mut f.roster.a;
    a.walls = World::new(vec![]);
    let mut surface = Surface::default();
    a.foes = [
        [25., 0.],
        [250., 0.],
        [250., 225.],
        [320., -226.],
        [360., 270.],
        [500., 0.],
        [tempo::RANGED_REACH - 5., 0.],
        [-54., 0.],
    ]
    .into_iter()
    .map(|p| Dummy {
        p: add(HOME, p),
        ..Default::default()
    })
    .collect();
    let mut w = Wave::new(HOME, [1., 0.]);
    assert!(w.advance(a, &mut surface, 260.));
    assert_eq!(w.hit, 0b11);
    // Move a fresh target into the gap behind the leading edge.
    a.foes[5].p = add(HOME, [210., 0.]);
    assert!(!w.advance(a, &mut surface, 2000.));
    assert_eq!(w.distance, tempo::RANGED_REACH);
    let expected = 0b0100_1111;
    assert_eq!(w.hit, expected);
    for (i, f) in a.foes.iter().enumerate() {
        let hit = expected & (1 << i) != 0;
        assert_eq!(f.damage, if hit { DAMAGE } else { 0. });
        assert_eq!(f.hit_count, u32::from(hit));
    }
}

#[test]
fn practice_cover_and_a_thin_wall_at_the_outer_tip_stop_the_crescent() {
    let (mut s, mut f) = court();
    f.toggle_cover();
    hold(&mut s, &mut f, DRAW as usize);
    advance(&mut s, &mut f, 90);
    assert_eq!(f.roster.wind.surface.count, 1);
    assert_eq!(f.combat.hits, [0, 0]);
    let a = &mut f.roster.a;
    a.walls = World::new(vec![Collider::new(
        Solid::Round(2.),
        add(HOME, [260., HALF_WIDTH - 1.]),
        0.,
        1.,
        [20., 75.],
        0,
    )]);
    a.foes[1].p = add(HOME, [510., 0.]);
    let mut w = Wave::new(HOME, [1., 0.]);
    let mut surface = Surface::default();
    assert!(!w.advance(a, &mut surface, 700.));
    assert_eq!(surface.count, 1);
    assert!(w.distance > 317. && w.distance < 360.);
    assert_eq!(a.foes[1].damage, 0.);
}
