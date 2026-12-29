use super::*;
use crate::tests::{art, start};
use susuki::{assets::Solid, collide::Collider};

pub(super) fn court() -> (Scene, Field) {
    let (mut s, mut f) = start();
    f.select(&mut s, art(), WindDancer, true);
    f.combat.target = Some(1);
    (s, f)
}

pub(super) fn tap(s: &mut Scene, f: &mut Field) {
    f.update(
        s,
        art(),
        &Keys {
            primary: true,
            ..Default::default()
        },
        0.,
        STEP,
    );
}
pub(super) fn advance(s: &mut Scene, f: &mut Field, ticks: usize) {
    for _ in 0..ticks {
        f.update(s, art(), &Keys::default(), 0., STEP);
    }
}

#[test]
fn every_stroke_meets_the_next_and_the_last_returns_to_high_right() {
    let (_, f) = court();
    let fx = &f.roster.a.fx;
    let at = |id, u, slot| fx.socket(id, u, [0.; 3], 0., 1., slot);
    for (n, b) in BEATS.iter().enumerate() {
        let next = &BEATS[(n + 1) % 4];
        for slot in 0..7 {
            assert_eq!(at(b.clip, 1., slot), at(next.clip, 0., slot));
            assert_eq!(at(b.upper, 1., slot), at(next.upper, 0., slot));
            if let Some(rest) = b.rest {
                assert_eq!(at(b.clip, 1., slot), at(rest[0], 0., slot));
                assert_eq!(at(rest[0], 1., slot), at(BEATS[0].clip, 0., slot));
            }
        }
        let p = at(b.clip, 0.19, 6);
        let q = at(b.clip, 0.81, 6);
        // In local coordinates her right hand is on negative X.
        match n {
            0 => assert!(q[0] - p[0] > 85.),
            1 => assert!(p[0] - q[0] > 80.),
            2 => assert!(p[2] - q[2] > 100. && (p[0] - q[0]).abs() < 25.),
            _ => assert!(q[2] - p[2] > 85. && p[0] - q[0] > 60.),
        }
        let release = at(b.clip, b.release as f32 / b.duration as f32, 6);
        assert!(release[0].abs() < 5. && release[1] > 55.);
    }
}

#[test]
fn wand_only_strokes_draw_broad_blasts_without_a_persistent_barrier() {
    let (mut s, mut f) = court();
    assert!(art().def("fx-wind-shield").is_none());
    let shell = art().def("fx-wind-shell").unwrap();
    let gust = art().def("fx-wind-gust").unwrap();
    let stroke = art().def("fx-wind-stroke").unwrap();
    let mut k = Keys::default();
    let mut releases = Vec::new();
    for i in 0..300 {
        k.hero.attack_held = i >= 10;
        k.mv = if i > 68 && i < 180 { [0., 1.] } else { O };
        f.update(&mut s, art(), &k, 0., STEP);
        let a = &f.roster.a;
        assert!(
            !a.fx.still.iter().any(|o| o.def == shell),
            "stray wind sphere at tick {i}"
        );
        if f.roster.wind.age == Some(BEATS[f.roster.wind.beat].release + 1) {
            assert!(a.fx.still.iter().any(|o| o.def == gust && o.scale >= 0.9));
            assert!(s.objects.iter().any(|o| o.def == stroke && o.opacity > 0.6));
            releases.push(i - 10);
        }
    }
    assert_eq!(releases, [26, 86, 153, 219, 278]);
}

#[test]
fn tap_releases_once_then_damages_the_second_dummy_after_travelling() {
    let (mut s, mut f) = court();
    tap(&mut s, &mut f);
    advance(&mut s, &mut f, BEATS[0].release as usize - 1);
    assert!(f.roster.wind.blasts.is_empty());
    advance(&mut s, &mut f, 1);
    assert_eq!(f.roster.wind.blasts.len(), 1);
    assert_eq!(f.combat.hits, [0, 0]);
    let origin = f.roster.wind.blasts[0].p;
    advance(&mut s, &mut f, 1);
    assert!((dist(origin, f.roster.wind.blasts[0].p) - 1980. * STEP).abs() < 0.01);
    advance(&mut s, &mut f, 13);
    assert_eq!(f.combat.hits, [0, 1]);
    assert_eq!(f.roster.a.foes[1].damage, 10.);
    advance(&mut s, &mut f, 31);
    assert_eq!(f.combat.hits, [1, 1]);
    assert_eq!(f.roster.a.foes[0].damage, 4.);
    assert_eq!(f.roster.a.foes[0].tag, "RICOCHET");
    advance(&mut s, &mut f, 154);
    assert_eq!(f.combat.hits, [1, 1]);
    assert_eq!(f.action_counts(), [1, 0, 0, 0, 0, 0, 0, 0]);
    assert!(f.roster.wind.blasts.is_empty());
    tap(&mut s, &mut f);
    assert_eq!(f.roster.a.current().id, "wind-forehand");
}

#[test]
fn blast_grazes_a_body_at_37_units_but_misses_beyond() {
    for (gap, damage) in [(37., 10.), (38., 0.)] {
        let (_, mut f) = court();
        let a = &mut f.roster.a;
        a.foes[0].hidden = true;
        a.foes[1].p = add(HOME, [100., gap]);
        let mut shot = Blast::new(HOME, [1., 0.], pt(HOME, HEIGHT));
        shot.fly(a, &mut Surface::default(), 200., &tether::Tether::default());
        assert_eq!(a.foes[1].damage, damage);
    }
}

#[test]
fn held_phrase_has_four_distinct_releases_and_retakes_aim() {
    let (mut s, mut f) = court();
    let mut keys = Keys::default();
    keys.hero.attack_held = true;
    let mut ids = Vec::new();
    for (i, beat) in BEATS.iter().enumerate() {
        let lock = i % 2;
        f.combat.target = Some(lock);
        for tick in 0..beat.duration {
            f.update(&mut s, art(), &keys, 0., STEP);
            assert_eq!(f.roster.a.current().id, beat.clip);
            if tick == beat.release {
                ids.push(s.objects[f.hero].def);
                let shot = f.roster.wind.blasts.last().unwrap();
                assert!(dot(shot.d, towards(HOME, TARGETS[lock])) > 0.999);
                let tip = f.roster.a.socket(6);
                assert!(dist(xy(tip), xy(shot.point())) < 1.);
                assert!(dist(xy(tip), HOME) > 44.);
            }
        }
    }
    advance(&mut s, &mut f, 80);
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), 4);
    assert_eq!(f.action_counts()[L], 4);
    assert_eq!(f.combat.hits, [4, 4]);
    assert_eq!(f.roster.a.current().id, "wind-idle");
    tap(&mut s, &mut f);
    assert_eq!(f.roster.wind.beat, 0);
}

#[test]
fn held_chain_is_independent_of_render_rate_and_clears_on_reset() {
    for hz in [30, 60, 120, 144] {
        let (mut s, mut f) = court();
        let mut k = Keys::default();
        k.hero.attack_held = true;
        for _ in 0..hz * 2 {
            f.update(&mut s, art(), &k, 0., 1. / hz as f32);
        }
        assert_eq!(f.action_counts()[L], 4, "{hz} Hz");
        advance(&mut s, &mut f, 100);
        assert_eq!(f.combat.hits, [4, 4]);
        tap(&mut s, &mut f);
        advance(&mut s, &mut f, BEATS[0].release as usize + 4);
        assert!(!f.roster.wind.blasts.is_empty());
        k = Keys::default();
        k.hero.reset = true;
        f.update(&mut s, art(), &k, 0., STEP);
        advance(&mut s, &mut f, 100);
        assert_eq!(f.roster.hero(), WindDancer);
        assert_eq!(f.combat.hits, [0, 0]);
        assert_eq!(f.action_counts(), [0; 8]);
    }
}

#[test]
fn early_second_press_buffers_one_follow_up_and_strafing_keeps_the_wand() {
    let (mut s, mut f) = court();
    tap(&mut s, &mut f);
    advance(&mut s, &mut f, BEATS[0].duration as usize - 9);
    tap(&mut s, &mut f);
    advance(&mut s, &mut f, 73);
    assert_eq!(f.action_counts()[L], 2);
    let mut k = Keys {
        mv: [0., 1.],
        ..Default::default()
    };
    k.hero.attack_held = true;
    for _ in 0..114 {
        f.update(&mut s, art(), &k, 0., STEP);
        let a = &f.roster.a;
        let pair = a.aimed_stride(a.current()).expect("overlapping lower gait");
        assert_eq!(pair.waist, 0);
        assert!(a.current().id.ends_with("-upper"));
        assert!(a.socket(6).iter().all(|x| x.is_finite()));
        assert_eq!(pair.legs.def, art().def("wind-run-feet").unwrap());
    }
    assert!((len(f.roster.a.vel) - 216.).abs() < 0.01);
    assert!((190. ..200.).contains(&dist(f.position, HOME)));
    f.select(&mut s, art(), Scorch, true);
    advance(&mut s, &mut f, 3);
    assert_eq!(s.objects[f.hero].layer_range, [0, u16::MAX]);
}

#[test]
fn actual_practice_cover_blocks_the_target_and_reflects_at_its_angle() {
    let (mut s, mut f) = court();
    f.toggle_cover();
    tap(&mut s, &mut f);
    advance(&mut s, &mut f, BEATS[0].release as usize + 4);
    let shot = &f.roster.wind.blasts[0];
    assert_eq!(shot.bounces, 1);
    let normal = side(polar(-0.42));
    assert!(dot(shot.d, reflect(towards(HOME, TARGETS[1]), normal)) > 0.999);
    assert_eq!(f.roster.wind.surface.count, 1);
    advance(&mut s, &mut f, 150);
    assert_eq!(f.roster.a.foes[1].hit_count, 0);
    assert_eq!(f.cover_mask(), cover::FULL);
}

#[test]
fn a_bank_still_deals_full_first_damage_then_chains_only_once() {
    let (_, mut f) = court();
    let a = &mut f.roster.a;
    // A 45-degree bank from a vertical wall sends the shot due south-west.
    a.walls = World::new(vec![Collider::new(
        Solid::Box([2., 250.]),
        [1088., 1000.],
        0.,
        1.,
        [0., 80.],
        0,
    )]);
    a.foes[0].p = [980., 1180.];
    a.foes[1].p = [830., 1180.];
    let mut shot = Blast::new(HOME, dir([1., 1.]), pt(HOME, 42.));
    let mut wall = Surface::default();
    assert!(shot.fly(a, &mut wall, 133., &tether::Tether::default()));
    assert!(shot.d[0] < 0. && shot.d[1] > 0.);
    assert_eq!(wall.count, 1);
    assert!(!shot.fly(a, &mut wall, 500., &tether::Tether::default()));
    assert_eq!(a.foes[0].damage, 10.);
    assert_eq!(a.foes[1].damage, 4.);
    assert_eq!(shot.bounces, 2);
}

#[test]
fn point_blank_hit_is_swept_and_a_sidestep_evades_the_chain() {
    let (mut s, mut f) = court();
    f.roster.a.foes[1].p = add(HOME, [30., 0.]);
    tap(&mut s, &mut f);
    advance(&mut s, &mut f, BEATS[0].release as usize);
    assert_eq!(f.combat.hits, [0, 1]);
    f.roster.a.foes[0].p[1] += 90.;
    advance(&mut s, &mut f, 160);
    assert_eq!(f.combat.hits, [0, 1]);
}

#[test]
fn ricochets_fall_off_and_skip_hidden_or_blocked_targets() {
    let (_, mut f) = court();
    let a = &mut f.roster.a;
    // Minion -> hero -> minion. Neither the hero nor the final bounce
    // gets the first-ricochet bonus.
    a.foes[0].p = add(HOME, [110., 0.]);
    a.foes[0].lane_unit = true;
    a.foes[1].p = add(HOME, [120., 155.]);
    a.foes[1].form = Some(StarBoy);
    a.foes.push(Dummy {
        p: add(HOME, [260., 190.]),
        lane_unit: true,
        ..Default::default()
    });
    a.foes.push(Dummy {
        p: add(HOME, [75., 55.]),
        hidden: true,
        ..Default::default()
    });
    a.foes.push(Dummy {
        p: add(HOME, [99., -49.]),
        ..Default::default()
    });
    a.walls = World::new(vec![Collider::new(
        Solid::Round(8.),
        add(HOME, [94., -24.]),
        0.,
        1.,
        [0., 90.],
        0,
    )]);
    let mut shot = Blast::new(HOME, [1., 0.], pt(HOME, 42.));
    assert!(!shot.fly(a, &mut Surface::default(), 600., &tether::Tether::default()));
    assert_eq!(
        a.foes.iter().map(|f| f.damage).collect::<Vec<_>>(),
        [10., 4., 2., 0., 0.]
    );
    assert_eq!(shot.hit, 7);
}

#[test]
fn spent_range_and_bounce_budget_end_misses_even_in_a_small_corridor() {
    let (_, mut f) = court();
    let a = &mut f.roster.a;
    a.foes.clear();
    a.walls = World::new(vec![]);
    let mut shot = Blast::new(HOME, [0., 1.], pt(HOME, 42.));
    assert!(!shot.fly(
        a,
        &mut Surface::default(),
        tempo::RANGED_REACH + 400.,
        &tether::Tether::default()
    ));
    assert!((shot.travelled - tempo::RANGED_REACH).abs() < 0.01);
    a.walls = World::new(
        [-1., 1.]
            .map(|s| {
                Collider::new(
                    Solid::Box([2., 180.]),
                    offset(HOME, [0., 1.], s * 35.),
                    PI * 0.5,
                    1.,
                    [0., 80.],
                    0,
                )
            })
            .to_vec(),
    );
    let mut shot = Blast::new(HOME, [0., 1.], pt(HOME, 42.));
    let mut hits = Surface::default();
    assert!(!shot.fly(a, &mut hits, 300., &tether::Tether::default()));
    assert_eq!(hits.count, 3);
    assert_eq!(shot.bounces, 2);
}

fn tether(s: &mut Scene, f: &mut Field) {
    let mut key = Keys::default();
    key.hero.giant = true;
    f.update(s, art(), &key, 0., STEP);
}

#[test]
fn tether_expires_without_damage_but_sparring_breaks_once() {
    for spar in [false, true] {
        let (mut s, mut f) = court();
        f.roster.a.spar = spar;
        tether(&mut s, &mut f);
        assert_eq!(f.roster.wind.tether.pair(), Some([1, 0]));
        assert_eq!(f.roster.a.uses[C], 1);
        advance(&mut s, &mut f, 119);
        for (id, foe) in f.roster.a.foes.iter().enumerate() {
            assert!((dist(foe.p, TARGETS[id]) - 36.).abs() < 0.05);
        }
        advance(&mut s, &mut f, 120);
        assert_eq!(f.roster.wind.tether.pair().is_some(), !spar);
        advance(&mut s, &mut f, 121);
        assert_eq!(f.roster.wind.tether.pair(), None);
        for foe in &f.roster.a.foes {
            assert_eq!(foe.damage, if spar { 24. } else { 0. });
            assert_eq!(foe.hit_count, u32::from(spar));
        }
    }
}

#[test]
fn tether_needs_a_hero_and_prefers_an_exposed_partner_then_keeps_the_pair() {
    let (_, mut f) = court();
    let a = &mut f.roster.a;
    a.dueling = true;
    a.goal = TARGETS[1];
    a.buttons.tap[C] = true;
    let link = &mut f.roster.wind.tether;
    a.foes[0].lane_unit = true;
    link.step(a);
    assert!(a.ready(C));
    a.foes[1].form = Some(StarBoy);

    a.foes.push(Dummy {
        structure: true,
        p: add(a.goal, [40., 0.]),
        ..Default::default()
    });
    a.foes.push(Dummy {
        lane_unit: true,
        p: add(a.goal, [0., 150.]),
        ..Default::default()
    });
    link.step(a);
    assert_eq!(link.pair(), Some([1, 3]));
    assert!(a.foes[1].p[1] > a.goal[1]);
    assert!(a.foes[3].p[1] < a.goal[1] + 150.);
    a.foes[0].p = add(a.goal, [0., -55.]);
    link.step(a);
    assert_eq!(link.pair(), Some([1, 3]));
    let mut shot = Blast::new(HOME, towards(HOME, a.goal), pt(HOME, 42.));
    shot.fly(a, &mut Surface::default(), 360., link);
    assert_eq!(a.foes[1].damage, 10.);
    assert_eq!(a.foes[3].damage, 7.);
    assert_eq!(a.foes[0].damage, 0.);
    a.foes[3].hidden = true;
    a.foes[3].p = duel::ABSENT;
    link.step(a);
    assert_eq!(link.pair(), None);
    assert_eq!(a.foes[1].damage, 10.);
}

#[test]
fn tether_stops_at_slack_and_cannot_drag_through_cover() {
    let (mut s, mut f) = court();
    f.roster.a.foes[0].p = offset(TARGETS[1], [-1., 0.], 90.);
    tether(&mut s, &mut f);
    advance(&mut s, &mut f, 120);
    let [left, right] = f.roster.positions();
    assert!((dist(left, right) - 72.).abs() < 0.01);
    let (mut s, mut f) = court();
    tether(&mut s, &mut f);
    let wall = offset(TARGETS[1], [-1., 0.], 40.);
    f.roster.a.walls = World::new(vec![Collider::new(
        Solid::Box([1., 80.]),
        wall,
        0.,
        1.,
        [0., 80.],
        0,
    )]);
    advance(&mut s, &mut f, 200);
    assert!(f.roster.a.foes[1].p[0] >= wall[0] + 15.);
}

fn tempest(s: &mut Scene, f: &mut Field) {
    f.update(
        s,
        art(),
        &Keys {
            secondary: true,
            ..Default::default()
        },
        0.,
        STEP,
    );
}

#[test]
fn tempest_brace_is_one_use_and_cannot_outlive_the_cast() {
    let (mut s, mut f) = court();
    let mut q = Keys::default();
    q.skills[0] = true;
    let axis = [1., 0.];
    let launch = Strike::blow(axis, 3, 0., 1200.);
    // A pre-existing sphere is not a timed brace.
    f.update(&mut s, art(), &q, 0., STEP);
    tempest(&mut s, &mut f);
    assert_eq!(f.roster.a.tempest_brace, 0);
    for ticks in [0, 41, 42] {
        let (mut s, mut f) = court();
        tempest(&mut s, &mut f);
        f.update(&mut s, art(), &q, 0., STEP);
        advance(&mut s, &mut f, ticks);
        let a = &mut f.roster.a;
        a.react(8., Strike::touch(axis), axis);
        a.react(35., launch, axis);
        assert_eq!(a.tumbling(), ticks == 42);
        assert_eq!(a.tempest_brace, 0);
        if ticks < 42 {
            assert_eq!(a.meter.title, "BRACED");
            a.react(35., launch, axis);
            assert!(a.tumbling());
        }
    }
    for cancel in [true, false] {
        let (mut s, mut f) = court();
        tempest(&mut s, &mut f);
        advance(&mut s, &mut f, 390);
        f.update(&mut s, art(), &q, 0., STEP);
        assert!(f.roster.a.tempest_brace > 0);
        let mut k = Keys::default();
        k.hero.jump = cancel;
        f.update(&mut s, art(), &k, 0., STEP);
        if !cancel {
            advance(&mut s, &mut f, 10);
        }
        assert_eq!(f.roster.a.tempest_brace, 0);
        assert!(f.roster.wind.guard.active());
    }
}

#[test]
fn tempest_solo_anchor_pulls_banks_once_then_snaps_once() {
    let (mut s, mut f) = court();
    f.roster.a.foes[0].hidden = true;
    let start = f.roster.a.foes[1].p;
    tether(&mut s, &mut f);
    let (id, knot) = f.roster.wind.tether.knot().unwrap();
    assert_eq!(id, 1);
    assert!((dist(knot, start) - 135.).abs() < 0.1);
    tap(&mut s, &mut f);
    advance(&mut s, &mut f, 104);
    let foe = &f.roster.a.foes[1];
    assert_eq!(foe.damage, 14.);
    assert_eq!(foe.hit_count, 2);
    assert!(dist(knot, foe.p) < dist(knot, start));
    assert_eq!(f.roster.wind.tether.knot(), Some((id, knot)));
    f.roster.a.foes[1].p = add(knot, [0., 260.]);
    advance(&mut s, &mut f, 3);
    assert_eq!(f.roster.a.foes[1].damage, 38.);
    assert_eq!(f.roster.wind.tether.knot(), None);
}

#[test]
fn tempest_winds_up_steers_slowly_and_space_cancels_into_a_hop() {
    let (mut s, mut f) = court();
    tempest(&mut s, &mut f);
    advance(&mut s, &mut f, 41);
    assert_eq!(f.combat.hits, [0, 0]);
    assert_eq!(f.roster.a.current().id, "wind-tempest");
    let yaw = f.roster.a.yaw;
    f.combat.target = None;
    f.combat.aim = Some(polar(yaw + PI * 0.5));
    for _ in 0..12 {
        f.update(
            &mut s,
            art(),
            &Keys {
                mv: [1., 0.],
                ..Default::default()
            },
            0.,
            STEP,
        );
    }
    assert!((6.0..=9.7).contains(&dist(f.position, HOME)));
    let a = &f.roster.a;
    assert!((len(a.vel) - a.speed * 0.4).abs() < 0.1);
    assert_eq!(a.current().id, "wind-tempest-upper");
    let stride = a.aimed_stride(a.current()).unwrap();
    assert_eq!(stride.legs.def, art().def("wind-walk-feet").unwrap());
    assert!((0.12..0.16).contains(&(f.roster.a.yaw - yaw)));
    assert_eq!(f.roster.a.foes[1].damage, 2.);
    let mut k = Keys::default();
    k.hero.jump = true;
    f.update(&mut s, art(), &k, 0., STEP);
    assert_eq!(f.roster.wind.storm.fraction(), 0.);
    assert_eq!(f.roster.a.current().id, "wind-pirouette");
    assert_eq!(f.roster.a.total[R], 40.);
    advance(&mut s, &mut f, 375);
    assert_eq!(f.roster.a.foes[1].damage, 2.);
}

#[test]
fn tempest_stops_damage_and_push_at_basic_attack_range() {
    let (mut s, mut f) = court();
    f.combat.target = None;
    f.combat.aim = Some([1., 0.]);
    let a = &mut f.roster.a;
    a.walls = World::new(vec![]);
    let edge = add(HOME, [450., 0.]);
    let beyond = add(HOME, [451., 0.]);
    a.foes[0].p = edge;
    a.foes[1].p = beyond;
    tempest(&mut s, &mut f);
    advance(&mut s, &mut f, 401);
    let foes = &f.roster.a.foes;
    // The first hit pushes the edge target out of reach for the rest of R.
    assert_eq!(foes[0].damage, 2.);
    assert!(foes[0].p[0] > edge[0]);
    assert_eq!(foes[1].damage, 0.);
    assert_eq!(foes[1].p, beyond);
}

#[test]
fn tempest_widens_at_distance_stops_at_cover_and_ends_in_a_burst() {
    let (mut s, mut f) = court();
    f.combat.target = None;
    f.combat.aim = Some([1., 0.]);
    let a = &mut f.roster.a;
    a.foes[0].p = add(HOME, [75., 145.]);
    a.foes[1].p = add(HOME, [300., 145.]);
    a.walls = World::new(vec![Collider::new(
        Solid::Box([3., 290.]),
        add(HOME, [448., 0.]),
        0.,
        1.,
        [0., 100.],
        0,
    )]);
    let start = a.foes[1].p;
    tempest(&mut s, &mut f);
    advance(&mut s, &mut f, 400);
    assert_eq!(f.roster.a.foes[0].damage, 0.);
    assert_eq!(f.roster.a.foes[1].damage, 60.);
    assert!((119. ..=120.).contains(&dist(start, f.roster.a.foes[1].p)));
    advance(&mut s, &mut f, 1);
    assert_eq!(f.roster.a.foes[1].damage, 80.);
    assert_eq!(f.roster.wind.storm.fraction(), 0.);
    assert!(f.roster.a.foes[1].p[0] < HOME[0] + 448.);
    let (mut s, mut f) = court();
    f.roster.a.walls = World::new(vec![Collider::new(
        Solid::Box([4., 200.]),
        mix(HOME, TARGETS[1], 0.5),
        0.,
        1.,
        [0., 100.],
        0,
    )]);
    tempest(&mut s, &mut f);
    advance(&mut s, &mut f, 402);
    assert_eq!(f.combat.hits, [0, 0]);
}
