use super::super::{meadow, Form, Storm, HOME, STEP};
use super::*;

struct Rig {
    world: World,
    combo: Combo,
    court: Court,
    body: Body,
    input: Input,
}
impl Rig {
    fn new() -> Self {
        Self {
            world: meadow::court_bounds(Vec::new(), []),
            combo: Combo::default(),
            court: Court::spar(HOME, 0.),
            body: Body::new(),
            input: Input {
                direction: [0.; 2],
                aim: Some(0.),
                walk: false,
                held: true,
                scale: 1.,
                charged: false,
            },
        }
    }
    fn frames(&mut self, n: usize) {
        for _ in 0..n * 2 {
            self.combo.tick(
                &mut self.body,
                &self.world,
                Some(&mut self.court),
                self.input,
                false,
                STEP,
            );
        }
    }
}

#[test]
fn hold_links_exactly_and_spends_one_direct_contact_per_swing() {
    let mut r = Rig::new();
    r.frames(8);
    assert_eq!(r.court.dummy_pair().map(|t| t.hits), [0, 0]);
    r.frames(1);
    assert_eq!(r.court.dummy_pair().map(|t| t.damage), [11., 5.5]);
    r.frames(14);
    assert_eq!(r.combo.attack(), Some((1, 0.)));
    r.frames(24);
    assert_eq!(r.combo.attack(), Some((2, 0.)));
    assert_eq!(r.court.dummy_pair().map(|t| t.hp), [77., 88.5]);
    r.frames(14);
    assert_eq!(r.court.dummy_pair().map(|t| t.hits), [2, 2]);
    r.frames(1);
    assert_eq!(r.combo.impact(), Some(r.body.pos));
    r.frames(16);
    assert_eq!(r.court.dummy_pair().map(|t| t.hits), [3, 3]);
    assert_eq!(r.court.targets[0].hp, 60.);
    assert!((r.court.targets[1].hp - 76.6).abs() < 0.001);
    assert_eq!(r.combo.attack(), Some((0, 0.)));
    r.frames(9);
    assert_eq!(r.court.dummy_pair().map(|t| t.hits), [4, 4]);
}

#[test]
fn confirmed_contact_and_footwork_are_separate_from_free_movement() {
    let mut r = Rig::new();
    r.input.direction = [1., 0.];
    r.frames(8);
    assert_eq!(r.combo.contact_age(), None);
    r.frames(1);
    assert_eq!(r.combo.contact_age(), Some(0.));
    let impact = r.body.pos;
    assert_eq!(r.combo.impact(), Some(impact));
    let (point, _) = r.combo.contact().unwrap();
    assert!(r.court.targets.iter().any(|target| target.pos == point));
    r.frames(2);
    assert_ne!(r.body.pos, impact);
    assert_eq!(r.combo.impact(), Some(impact));
    assert_eq!(r.combo.contact(), Some((point, 2.)));
    let [x, y] = r.combo.follow_offset();
    assert!(x.abs() < 0.001 && y > 10.);
    r.frames(12);
    assert_eq!(r.combo.follow_offset(), [0.; 2]);
    assert_eq!(r.combo.contact_age(), None);
    assert_eq!(r.combo.contact(), None);
    r.court = Court::new([400., 400.]);
    r.frames(11);
    assert_eq!(r.combo.contact_age(), None);
    r.frames(13 + 10);
    assert_eq!(r.combo.lift(), 1.);
    r.frames(21);
    assert_eq!(r.combo.lift(), 0.);
    assert_eq!(r.combo.follow_offset(), [0.; 2]);
}

#[test]
fn extra_target_entering_on_frame_sixteen_only_gets_cleave() {
    let mut r = Rig::new();
    let p = r.court.targets[1].pos;
    r.court.targets[1].pos = offset(HOME, [0., -1.], 40.);
    r.frames(15);
    assert_eq!(r.court.dummy_pair().map(|t| t.hits), [1, 0]);
    r.court.targets[1].pos = p;
    r.frames(1);
    assert_eq!(r.court.dummy_pair().map(|t| t.damage), [11., 5.5]);
    r.frames(4);
    assert_eq!(r.court.dummy_pair().map(|t| t.hits), [1, 1]);
}

#[test]
fn arc_edges_and_offcentre_slam_match_the_trails_in_both_forms() {
    for scale in [1., Form::Charged.scale()] {
        for step in 0..3 {
            let s = Swing {
                step,
                f: START[step],
                returning: false,
                entry: Entry::Rest,
                hit: 0,
                contact_frame: None,
                contact_pos: None,
                drive: [0.; 2],
                impact: None,
            };
            let axis = [0., 1.];
            let hit = |v: V| s.includes(v.map(|x| x * scale), axis, scale);
            if step < 2 {
                let radius = [151.2, 158.4][step];
                let edge = (ARC[step] * 0.5).to_radians();
                for sign in [-1., 1.] {
                    assert!(hit(heading(sign * edge).map(|d| d * radius)));
                    assert!(!hit(heading(sign * (edge + 0.001)).map(|d| d * 30.)));
                }
                assert!(hit([0., radius]));
                assert!(!hit([0., radius + 0.01]));
                assert!(!hit([0., -10.]));
            } else {
                for p in [[0., 184.8], [136.8, 48.], [0., -88.8], [-136.8, 48.]] {
                    assert!(hit(p), "{p:?}");
                }
                for p in [[0., 184.9], [136.9, 48.], [0., -88.9]] {
                    assert!(!hit(p));
                }
            }
        }
    }
}

#[test]
fn movement_prevents_diagonal_boost_and_does_not_redirect_the_hit() {
    for direction in [[1., 0.], [-1., 1.], [0., -1.]] {
        let mut r = Rig::new();
        r.input.direction = direction;
        r.court = Court::new([500., 500.]);
        r.frames(78);
        let d = delta(r.body.pos, HOME);
        let distance = (d[0]).hypot(d[1] - 50.);
        assert!((distance - 220. * 0.45 * 1.3).abs() < 0.03, "{distance}");
        assert_eq!(r.body.yaw, 0.);
    }
}

#[test]
fn tap_release_reentry_buffer_and_chain_reset() {
    let mut r = Rig::new();
    r.input.held = false;
    r.combo.press();
    r.frames(33);
    assert!(!r.combo.active());
    assert_eq!(r.court.dummy_pair().map(|t| t.hits), [1, 1]);
    r.combo.press();
    r.frames(4);
    assert_eq!(r.combo.attack(), Some((1, 4.)));
    r.combo.press();
    r.frames(20);
    assert_eq!(r.combo.attack(), Some((2, 0.)));
    r.frames(31);
    assert!(!r.combo.active());
    r.combo.press();
    r.frames(62);
    r.combo.press();
    r.frames(1);
    assert_eq!(r.combo.attack(), Some((0, 1.)));
}

#[test]
fn pending_ultimate_interrupts_holding_at_the_link_and_resumes_afterward() {
    let mut r = Rig::new();
    r.frames(7);
    let mut storm = Storm::default();
    storm.request();
    for _ in 0..250 {
        let hit = r.combo.tick(
            &mut r.body,
            &r.world,
            Some(&mut r.court),
            r.input,
            storm.busy(),
            STEP,
        );
        if !hit {
            storm.advance(&mut r.body, &r.world, [0.; 2], false, STEP);
        }
        if storm.form.take().is_some() {
            assert!(!r.combo.active());
        }
    }
    assert_eq!(storm.form, Form::Charged);
    assert_eq!(r.combo.attack().unwrap().0, 0);
}
