use super::*;
use crate::tests::{art, start};

fn training() -> (Scene, Field) {
    let (mut scene, mut f) = start();
    f.select(&mut scene, art(), Varek, true);
    (scene, f)
}

#[test]
fn varek_free_chain_turns_with_inertia_and_settles_after_landing() {
    let (mut scene, mut f) = training();
    let mut prev = None;
    let mut peak = 0.0_f32;
    let mut angle_change = 0.0_f32;
    let mut swing_back = 0.0_f32;
    let mut post_turn = 0.;
    let mut max_length = 0.0_f32;
    let mut rise = 0.0_f32;
    let mut landing = 0.;
    let mut slide = 0.;
    let mut width = 0.0_f32;
    for tick in 0..440 {
        let mut keys = Keys::default();
        keys.mv = match tick {
            0..=70 => [0., 1.],
            71..=135 => [1., 0.],
            136..=196 => [-1., 0.],
            _ => O,
        };
        keys.hero.jump = tick == 87;
        f.update(&mut scene, art(), &keys, 0., STEP);
        let a = &f.roster.a;
        let whip = a.whip.as_ref().unwrap();
        let h = whip.p[BALL];
        let grip = a.socket(6);
        assert!(
            distance(whip.p[0], grip) < 0.02,
            "detached handle at {tick}"
        );
        assert!(whip.p.iter().flatten().all(|v| v.is_finite()));
        assert!(whip.p.iter().skip(1).all(|p| p[2] >= 1.82));
        assert!(h[2] >= 10.44);
        let span = whip.p.windows(2).map(|p| distance(p[0], p[1])).sum::<f32>();
        max_length = max_length.max(span);
        let flat = sub(xy(h), xy(grip));
        if tick == 80 {
            post_turn = dot(flat, side(polar(a.yaw))).abs();
        }
        let pendulum = dot(flat, polar(a.yaw));
        if (88..139).contains(&tick) {
            swing_back = swing_back.min(pendulum);
            angle_change = angle_change.max(pendulum);
        }
        if a.z > 10. {
            rise = rise.max(h[2]);
        }
        if let Some(q) = prev {
            peak = peak.max(distance(h, q));
            if tick == 213 {
                landing = distance(h, q)
            }
            if tick == 439 {
                slide = distance(h, q)
            }
        }
        if (47..69).contains(&tick) {
            width = width.max(len(flat))
        }
        prev = Some(h);
    }
    println!("physical chain: turn={post_turn:.2} trail={width:.2} rise={rise:.2} forward={angle_change:.2} back={swing_back:.2} length={max_length:.2} maxstep={peak:.2} landing={landing:.2} rest={slide:.2}");
    assert!(post_turn > 2. && width > 6.);
    assert!(rise > 60. && angle_change - swing_back > 8.);
    assert!(peak < 16. && max_length < 26.);
    let a = &f.roster.a;
    let grip = a.socket(6);
    let tip = a.whip.as_ref().unwrap().head();
    assert!((14. ..=20.).contains(&(grip[2] - tip[2])));
    assert!(tip[2] > 11. && distance(grip, tip) < 20.);
    assert!(slide < 0.7);
}

#[test]
fn varek_bell_flail_and_ribbon_share_the_480_unit_sweep() {
    for turn in [0., 0.79, 1.57, 3.14, 4.12] {
        let (mut scene, mut f) = training();
        f.combat.target = Some(1);
        let axis = polar(turn);
        f.roster.a.foes[1].p = offset(HOME, axis, 245.);
        let mut checks = 0;
        for frame in 1..=90 {
            let mut k = Keys::default();
            k.secondary = frame == 1;
            f.advance(&mut scene, art(), &k, 1. / 60.);
            let a = &f.roster.a;
            let rope = &a.whip.as_ref().unwrap().p;
            assert!(distance(rope[EYE], a.socket(6)) < 0.02);
            assert!(rope[BALL][2] >= 10.44);
            if (19..=39).contains(&frame) {
                let c = f.roster.varek.cast.unwrap();
                assert_eq!(c.kind, Bell);
                assert!(distance(mace(&c, c.f, None), rope[BALL]) < 0.08);
                if (23..=37).contains(&frame) {
                    let delta = sub(xy(rope[BALL]), c.start);
                    assert!(
                        (len(delta) - BELL_REACH).abs() < 0.05,
                        "f{frame}: {delta:?}"
                    );
                    assert!(dot(delta, c.axis) >= -0.02);
                    if frame == 30 {
                        assert!((dot(delta, axis) - BELL_REACH).abs() < 0.1);
                    }
                    checks += 1;
                }
            }
            if frame > 75 {
                assert!(distance(rope[EYE], rope[BALL]) < 24.);
            }
        }
        assert_eq!(checks, 15);
    }
}

#[test]
fn varek_visual_contacts_track_near_and_extended_ranges() {
    for d in [114., 188., 253.8, 291.87, WHIP_REACH] {
        let (mut scene, mut f) = training();
        f.roster.a.foes[1].p = add(HOME, [0., d]);
        f.combat.target = Some(1);
        for n in 1..=80 {
            let mut k = Keys::default();
            k.hero.attack_held = true;
            f.advance(&mut scene, art(), &k, 1. / 60.);
            if matches!(n, 25 | 50 | 80) {
                let a = &f.roster.a;
                let tip = a.whip.as_ref().unwrap().p[BALL];
                assert!(
                    dist(xy(tip), a.foes[1].p) < 1.0,
                    "at {d} f{n}: {tip:?} vs {:?}",
                    a.foes[1].p
                );
                assert!(a.foes[1].flash > 0.);
            }
        }
        assert_eq!(f.roster.a.foes[1].damage, 56.);
    }
}
#[test]
fn varek_pursuit_shares_the_visual_tip_with_its_effects() {
    let (mut scene, mut f) = training();
    f.combat.target = Some(1);
    f.roster.a.foes[1].p = add(HOME, [0., 395.]);
    for n in 1..=25 {
        let mut k = Keys::default();
        k.hero.dash = n == 1;
        f.advance(&mut scene, art(), &k, 1. / 60.);
        let a = &f.roster.a;
        let c = f.roster.varek.cast.unwrap();
        let tip = a.whip.as_ref().unwrap().p[BALL];
        let projected = tether(a, &c, c.f);
        assert!(
            distance(tip, projected) < 0.04,
            "mace separated from its glow at {n}"
        );
    }
}

#[test]
fn varek_whipnado_tip_tracks_the_moving_radius_and_six_beats() {
    let (mut scene, mut f) = training();
    let mut beats = 0;
    for n in 1..=179 {
        let mut k = Keys::default();
        k.skills[2] = n == 1;
        k.mv = if n < 80 { [0., 1.] } else { [0., -1.] };
        f.advance(&mut scene, art(), &k, 1. / 60.);
        let a = &f.roster.a;
        let c = f.roster.varek.cast.unwrap();
        assert_eq!(c.kind, Whipnado);
        let rope = &a.whip.as_ref().unwrap().p;
        assert!(distance(rope[0], a.socket(6)) < 0.04);
        let tip = xy(rope[BALL]);
        if (10..=170).contains(&n) {
            assert!((dist(tip, a.p) - 240.).abs() < 0.04);
        }
        if n % 30 == 15 {
            assert!(dist(tip, offset(a.p, c.axis, 240.)) < 0.04);
            beats += 1;
        }
    }
    assert_eq!(beats, 6);
}

#[test]
fn varek_held_loops_leave_a_short_weight_then_pay_out_and_return() {
    let (mut scene, mut f) = training();
    let mut keys = Keys::default();
    for frame in 0..=72 {
        keys.primary = frame == 1;
        f.advance(&mut scene, art(), &keys, 1. / 60.);
        let a = &f.roster.a;
        let mut pieces = Vec::new();
        a.carry_varek(&mut pieces);
        let grip = a.socket(6);
        let tip = a.whip.as_ref().unwrap().head();
        if matches!(frame, 0 | 63 | 72) {
            assert!(
                distance(grip, tip) <= 21.,
                "loose end at {frame}: {tip:?} vs {grip:?}"
            );
            assert!(pieces.len() >= 19);
            for item in &pieces[..16] {
                assert!(
                    distance(
                        raise(pt(item.pos, item.alt), SLICE_THICK * 2.5 * item.scale),
                        a.socket(0)
                    ) < 15.
                );
            }
        }
        if frame == 25 {
            assert!(distance(tip, grip) > 130.);
            assert!(pieces.len() > 20);
        }
    }
}

#[test]
fn varek_cut_intersects_all_glasses_on_near_far_and_airborne_tosses() {
    for (d, air) in [
        (0., false),
        (20., false),
        (162., false),
        (TOSS_REACH, false),
        (90., true),
        (TOSS_REACH, true),
    ] {
        let (mut scene, mut f) = training();
        f.combat.target = Some(1);
        f.roster.a.foes[1].p = add(HOME, [0., 125.]);
        if air {
            for n in 1..=31 {
                let mut k = Keys::default();
                k.hero.jump = matches!(n, 1 | 21);
                f.advance(&mut scene, art(), &k, 1. / 60.);
                if n > 20 {
                    let c = f.roster.varek.cast.unwrap();
                    assert_eq!(c.kind, Vault);
                    if n == 28 {
                        let head = f.roster.a.whip.as_ref().unwrap().head();
                        assert!(dist(xy(head), f.roster.a.p) < 0.05);
                        assert!((head[2] - 10.65).abs() < 0.05);
                    }
                    assert!(
                        distance(f.roster.a.whip.as_ref().unwrap().head(), vault_tip(&c, c.f))
                            < 0.05
                    );
                }
            }
            assert!(f.roster.a.z > 60.);
        }
        f.combat.target = None;
        let axis = dir([0.6, 0.8]);
        f.combat.aim = Some(axis);
        f.combat.skills.ground = Some(offset(f.roster.a.p, axis, d));
        for n in 1..=46 {
            let mut k = Keys::default();
            k.skills[1] = n == 1;
            // Last possible whole frame before the shatter window closes.
            k.primary = n == 40;
            f.advance(&mut scene, art(), &k, 1. / 60.);
            let a = &f.roster.a;
            let cast = f.roster.varek.cast.unwrap();
            let water = f.roster.varek.water.as_ref().unwrap();
            if n == 21 && air {
                assert!(water.altitude > 85.);
                assert!(a.aimed_stride(a.current()).is_some());
                let glass = flask(water, 1, n as f32);
                assert!(distance(glass, a.socket(1)) < 10.);
            }
            if matches!(n, 40 | 42 | 44) {
                let p = flask(water, (n - 40) / 2, n as f32);
                let m = a.whip.as_ref().unwrap().head();
                assert!(water.cut);
                assert!(
                    distance(p, m) < 0.10,
                    "{d} air={air} at f{n}: {p:?} vs {m:?}"
                );
                assert!(distance(m, mace(&cast, cast.f, Some(water))) < 0.1);
            }
        }
    }
}

#[test]
fn varek_moving_lash_keeps_the_grip_and_hips_joined_in_eight_directions() {
    for direction in 0..8 {
        let (mut scene, mut f) = training();
        f.combat.aim = Some([0., 1.]);
        for frame in 1..=123 {
            let mut k = Keys::default();
            k.mv = polar(direction as f32 * TAU / 8.);
            k.hero.attack_held = true;
            f.advance(&mut scene, art(), &k, 1. / 60.);
            let a = &f.roster.a;
            let stride = a.aimed_stride(a.current()).unwrap();
            let step = stride.split.as_ref().unwrap();
            let l = &stride.legs;
            let hip =
                a.fx.socket(step.gait, step.phase, pt(l.pos, l.alt), l.turn, l.scale, 5);
            assert!(distance(hip, a.socket(5)) < 0.05);
            let held = a.socket(6);
            assert!(distance(a.whip.as_ref().unwrap().p[0], held) < 0.03);
            assert!(held[2] > 0.);
            let top = a.model();
            assert!(
                distance(
                    a.fx.socket(
                        step.upper,
                        a.current().u,
                        pt(top.pos, top.alt),
                        top.turn,
                        top.scale,
                        6
                    ),
                    held
                ) < 0.04
            );
            if matches!(frame, 25 | 50 | 80) {
                let caster = f.roster.varek.cast.as_ref().unwrap();
                assert!(
                    distance(
                        mace(caster, caster.f, None),
                        a.whip.as_ref().unwrap().head()
                    ) < 0.04
                );
            }
        }
    }
}
