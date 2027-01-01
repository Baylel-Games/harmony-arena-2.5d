use super::super::tests::{advance, court};
use super::*;
use crate::tests::art;
use susuki::{assets::Solid, collide::Collider};

fn press() -> Keys {
    let mut k = Keys::default();
    k.skills[1] = true;
    k
}

#[test]
fn windup_tracks_the_wand_then_launches_once_along_the_original_cursor_bearing() {
    let (mut s, mut f) = court();
    let def = art().def("fx-wind-wave").unwrap();
    let axis = towards(HOME, TARGETS[1]);
    f.combat.target = None;
    f.combat.aim = Some(axis);
    f.update(&mut s, art(), &press(), 0., STEP);
    f.combat.aim = Some(mul(axis, -1.));
    advance(&mut s, &mut f, RELEASE as usize - 1);
    assert_eq!(f.action_counts()[E], 0);
    assert_eq!(f.roster.a.current().id, "wind-updraft");
    advance(&mut s, &mut f, 1);
    let a = &f.roster.a;
    let wave = a.fx.still.iter().find(|o| o.def == def).unwrap();
    let start = offset(wave.pos, axis, 48. * wave.scale);
    let phase = wave.phase;
    let turn = wave.turn;
    assert!(dist(start, xy(a.socket(6))) < 5.);
    assert!(dist(start, HOME) > 52.);
    assert_eq!(a.cd[E], COOLDOWN);
    assert_eq!(f.combat.hits, [0, 0]);
    advance(&mut s, &mut f, 10);
    let moving = f.roster.a.fx.still.iter().find(|o| o.def == def).unwrap();
    let crest = offset(moving.pos, axis, 48. * moving.scale);
    assert!(dist(crest, offset(start, axis, 84.)) < 0.1);
    assert_eq!(moving.turn, turn);
    assert_eq!(moving.scale, 1.);
    assert_ne!(moving.phase, phase);
    f.update(&mut s, art(), &press(), 0., STEP);
    advance(&mut s, &mut f, 200);
    assert_eq!(f.combat.hits, [0, 1]);
    assert_eq!(f.action_counts()[E], 1);
    assert!(f.roster.wind.wave.front.is_none());
}

#[test]
fn steam_unrolls_from_the_origin_then_follows_the_crest_and_fades() {
    let (_, mut f) = court();
    let a = &mut f.roster.a;
    a.foes.clear();
    a.walls = World::new(vec![]);
    let axis = dir([3., 4.]);
    let mut front = Front {
        origin: HOME,
        axis,
        travel: 0.,
        hit: 0,
    };
    let mut surface = Surface::default();
    let cloud = art().def("fx-wind-wave").unwrap();
    let steam = art().def("fx-wind-steam").unwrap();
    let puff = art().def("fx-wind-puff").unwrap();
    for distance in [56., 78., 97., 126., 152., 304., 410., 628.] {
        a.fx.still.clear();
        let step = distance - front.travel;
        assert!(front.advance(a, &mut surface, step));
        let jet = a.fx.still.iter().find(|o| o.def == steam);
        if distance < 60. {
            assert!(jet.is_none());
            continue;
        }
        let jet = jet.unwrap();
        let head = a.fx.still.iter().find(|o| o.def == cloud).unwrap();
        if distance < 140. {
            let frame = if distance < 88. {
                10.
            } else if distance < 108. {
                11.
            } else {
                12.
            };
            assert_eq!(head.phase, frame / 24.);
        } else {
            assert_eq!(jet.phase, head.phase);
            assert!(head.phase < 10. / 24.);
        }
        assert_eq!(jet.turn, head.turn);
        assert!(jet.opacity < head.opacity);
        let back = offset(jet.pos, axis, -132. * jet.scale);
        let end = offset(jet.pos, axis, 132. * jet.scale);
        assert!(dist(back, offset(HOME, axis, (distance - 324.).max(0.))) < 0.01);
        assert!(dist(end, offset(HOME, axis, distance - 60.)) < 0.01);
    }
    a.fx.still.clear();
    assert!(!front.advance(a, &mut surface, REACH));
    assert!(!a.fx.still.iter().any(|o| o.def == steam || o.def == cloud));
    let fire = &mut f.combat.fire;
    a.fx.flush(fire);
    assert!(fire.pieces.iter().any(|o| o.def == puff));
    assert!(fire.pieces.iter().any(|o| o.def == steam));
    for _ in 0..36 {
        a.fx.tick();
    }
    fire.pieces.clear();
    a.fx.flush(fire);
    assert!(!fire.pieces.iter().any(|o| o.def == steam || o.def == puff));
}

#[test]
fn aligned_dummies_rise_once_and_recover_in_place() {
    let (mut s, mut f) = court();
    f.roster.a.walls = World::new(vec![]);
    f.roster.a.foes[0].p = offset(HOME, towards(HOME, TARGETS[1]), 374.);
    let feet = f.roster.positions();
    assert_eq!(feet, f.roster.target_marks(0., f.tilt));
    f.update(&mut s, art(), &press(), 0., STEP);
    advance(&mut s, &mut f, 80);
    let marks = f.roster.target_marks(0., f.tilt);
    for i in 0..2 {
        let foe = f.roster.a.foes[i];
        assert!(foe.held() && foe.z > 30.);
        assert_eq!(foe.p, feet[i]);
        assert_eq!(marks[i][0], feet[i][0]);
        assert!(marks[i][1] < feet[i][1] - 30.);
        assert_eq!(foe.tag, "AIRBORNE");
        let body = &s.objects[f.hero + 1 + POOL + i];
        assert!((body.alt - foe.z * f.tilt.to_radians().cos()).abs() < 0.01);
    }
    assert!(f.roster.a.foes[1].z > 83.);
    advance(&mut s, &mut f, 110);
    assert_eq!(f.roster.positions(), feet);
    assert_eq!(f.roster.target_marks(0., f.tilt), feet);
    assert_eq!(f.combat.hits, [1, 1]);
    for foe in &f.roster.a.foes {
        assert!(!foe.held());
        assert_eq!(foe.damage, DAMAGE);
        assert_eq!(foe.z, 0.);
    }
}

#[test]
fn e_overlaps_sphere_and_resumes_the_backhand_after_the_scoop() {
    let (mut s, mut f) = court();
    for i in 0..115 {
        let mut k = Keys::default();
        k.skills[2] = i == 0;
        k.hero.guard_held = i < 31;
        k.skills[1] = i == 17;
        k.skills[0] = i == 21;
        if (17..65).contains(&i) {
            k.mv = [1., 0.];
        }
        f.update(&mut s, art(), &k, 0., STEP);
        if (17..65).contains(&i) {
            assert_eq!(f.roster.a.current().id, "wind-updraft-upper");
            assert_eq!(f.action_counts()[B], 0);
        }
        if i > 21 {
            assert!(f.roster.wind.guard.active());
        }
    }
    assert_eq!(f.action_counts(), [0, 1, 0, 1, 1, 0, 0, 0]);
}

#[test]
fn dash_cancels_the_windup_but_never_erases_a_released_wave() {
    for started in [false, true] {
        let (mut s, mut f) = court();
        f.update(&mut s, art(), &press(), 0., STEP);
        advance(&mut s, &mut f, if started { RELEASE as usize } else { 7 });
        let mut k = Keys::default();
        k.hero.jump = true;
        f.combat.skills.ground = Some(add(HOME, [0., 240.]));
        f.update(&mut s, art(), &k, 0., STEP);
        assert!(f.roster.wind.footwork.turning());
        assert!(f.roster.wind.wave.cast.is_none());
        advance(&mut s, &mut f, 80);
        assert_eq!(f.action_counts()[E], u32::from(started));
        assert_eq!(f.combat.hits, [0, u32::from(started)]);
        assert_eq!(f.roster.a.ready(E), !started);
    }
}

#[test]
fn held_attacks_resume_after_e_at_all_render_rates() {
    for hz in [30, 60, 120, 144] {
        let (mut s, mut f) = court();
        for frame in 0..hz {
            let mut k = Keys::default();
            k.hero.attack_held = true;
            k.skills[1] = frame == hz / 10;
            f.update(&mut s, art(), &k, 0., 1. / hz as f32);
        }
        assert_eq!(f.action_counts()[E], 1);
        // E interrupts the opening attack. The resumed 64-tick forehand
        // is still in progress at 1 s, with the backhand starting by 1.1 s.
        assert_eq!(f.action_counts()[L], 2, "{hz} Hz");
        assert!(f.roster.a.foes[1].lift.is_some());
        let mut held = Keys::default();
        held.hero.attack_held = true;
        for _ in 0..hz / 10 {
            f.update(&mut s, art(), &held, 0., 1. / hz as f32);
        }
        assert_eq!(f.action_counts()[L], 3, "{hz} Hz");
    }
}

#[test]
fn the_front_hits_at_point_blank_but_misses_high_and_out_of_range_targets() {
    let (_, mut f) = court();
    let a = &mut f.roster.a;
    a.walls = World::new(vec![]);
    a.foes.clear();
    for (x, y, z) in [
        (36., 0., 0.),
        (152., HALF_WIDTH + 17., 0.),
        (231., 0., TOP + 1.),
        (334., 0., TOP - 1.),
        (REACH + 60., 0., 0.),
    ] {
        a.foes.push(Dummy {
            p: add(HOME, [x, y]),
            z,
            ..Default::default()
        });
    }
    let mut front = Front {
        origin: HOME,
        axis: [1., 0.],
        travel: 0.,
        hit: 0,
    };
    assert!(!front.advance(a, &mut Surface::default(), REACH + 150.));
    assert_eq!(front.travel, REACH);
    assert_eq!(front.hit, 0b01001);
    assert!(a.foes[0].held());
    a.spar = true;
    a.shooter = 0;
    a.timer = 0.;
    a.incoming(&f.roster.grove, &mut f.roster.swallow, None);
    assert!(a.hostile.is_empty());
}

#[test]
fn both_outer_edges_lift_once_and_the_wake_is_safe() {
    let (_, mut f) = court();
    let a = &mut f.roster.a;
    a.walls = World::new(vec![]);
    let axis = dir([3., 4.]);
    let across = side(axis);
    let center = offset(HOME, axis, 248.);
    a.foes = [-112., -110., -86., 0., 86., 110., 112.]
        .map(|x| Dummy {
            p: offset(center, across, x),
            ..Default::default()
        })
        .to_vec();
    let mut front = Front {
        origin: HOME,
        axis,
        travel: 0.,
        hit: 0,
    };
    let mut surface = Surface::default();
    assert!(front.advance(a, &mut surface, 305.));
    assert_eq!(front.hit, 0b0111110);
    // Step under the visible trailing wisps after the lip has passed.
    a.foes[0].p = center;
    assert!(!front.advance(a, &mut surface, REACH));
    for (i, d) in a.foes.iter().enumerate() {
        let hit = (1..=5).contains(&i);
        assert_eq!(d.hit_count, if hit { 1 } else { 0 });
        assert_eq!(d.damage, if hit { DAMAGE } else { 0. });
        assert_eq!(d.held(), hit);
    }
}

#[test]
fn off_axis_cover_catches_the_rolling_edge_before_it_reaches_a_foe() {
    let (mut s, mut f) = court();
    let axis = towards(HOME, TARGETS[1]);
    let wall = offset(offset(HOME, axis, 123.), side(axis), -78.);
    f.roster.a.walls = World::new(vec![Collider::new(
        Solid::Round(2.),
        wall,
        0.,
        1.,
        [0., 76.],
        0,
    )]);
    f.update(&mut s, art(), &press(), 0., STEP);
    advance(&mut s, &mut f, 80);
    assert_eq!(f.combat.hits, [0, 0]);
    assert_eq!(f.roster.wind.surface.count, 1);
    assert!(f.roster.wind.wave.front.is_none());
}

#[test]
fn cover_blocks_even_the_wand_sweep() {
    let (mut s, mut f) = court();
    let p = offset(HOME, towards(HOME, TARGETS[1]), 34.);
    f.roster.a.walls = World::new(vec![Collider::new(
        Solid::Round(3.),
        p,
        0.,
        1.,
        [0., 76.],
        0,
    )]);
    f.update(&mut s, art(), &press(), 0., STEP);
    advance(&mut s, &mut f, 80);
    assert_eq!(f.combat.hits, [0, 0]);
    assert_eq!(f.roster.wind.surface.count, 1);
    assert!(f.roster.wind.wave.front.is_none());
}
