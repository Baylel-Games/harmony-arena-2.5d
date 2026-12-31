use super::super::{
    blast::{AIRTIME, HP},
    meadow, HOME, STEP,
};
use super::*;

struct Rig {
    world: World,
    court: Court,
    body: Body,
    form: Form,
    leap: Leap,
}
impl Rig {
    fn new(form: Form, distance: f32) -> Self {
        let goal = [HOME[0], HOME[1] + distance];
        let mut leap = Leap::default();
        leap.request(goal);
        Self {
            world: meadow::court_bounds(Vec::new(), []),
            court: Court::new(goal),
            body: Body::new(),
            form,
            leap,
        }
    }
    fn tick(&mut self, available: bool, dt: f32) {
        self.court.update(self.form, self.body.pos, dt);
        self.leap.tick(
            &mut self.body,
            &self.world,
            Some(&mut self.court),
            self.form,
            available,
            dt,
        )
    }
    fn frames(&mut self, n: usize) {
        for _ in 0..n * 2 {
            self.tick(true, STEP)
        }
    }
}

#[test]
fn ground_cursor_roundtrips_through_turned_cameras_and_both_lenses() {
    let view = [1152., 648.];
    let focus = [1324., 721.];
    let delta = [-110., 78.];
    for tilt in [10_f32, 20., 40., 90.] {
        for theta in [0_f32, 0.82, 1.67, -2.36] {
            let (s, c) = theta.sin_cos();
            for zoom in [0.85, 2.1, 3.8] {
                let p = [
                    view[0] * 0.5 + (delta[0] * c - delta[1] * s) * zoom,
                    view[1] * 0.5 + (delta[0] * s + delta[1] * c) * tilt.to_radians().sin() * zoom,
                ];
                let aim = ground(p, view, zoom, focus, theta, tilt);
                for i in 0..2 {
                    assert!((aim[i] - focus[i] - delta[i]).abs() < 0.001)
                }
            }
        }
    }
}

#[test]
fn four_point_push_then_ballistic_flight_and_one_contact_in_both_forms() {
    for form in [Form::Base, Form::Charged] {
        let mut r = Rig::new(form, RANGE);
        let end = [HOME[0], HOME[1] + RANGE];
        r.court.targets[0].pos = [end[0] + RADIUS, end[1]];
        r.court.targets[1].pos = [end[0] - RADIUS - 0.25, end[1]];
        r.frames(13);
        assert_eq!(r.body.pos, HOME);
        assert_eq!(r.leap.height(), 0.);
        r.frames(16);
        assert_eq!(r.body.pos[1], HOME[1] + RANGE / 2.);
        assert!(r.leap.height() > 130.);
        r.frames(15);
        assert_eq!(r.court.dummy_pair().map(|t| t.hits), [0, 0]);
        assert!(r.leap.height() > 0.);
        r.frames(1);
        assert_eq!(r.body.pos, end);
        assert_eq!(r.leap.height(), 0.);
        assert_eq!(r.court.dummy_pair().map(|t| t.hp), [HP - DAMAGE, HP]);
        assert_eq!(r.court.dummy_pair().map(|t| t.air_left()), [AIRTIME, 0.]);
        r.frames(19);
        assert!(!r.leap.busy());
        assert!(r.court.targets[0].height() > 40.);
        r.leap.request(HOME);
        assert!(!r.leap.busy());
        r.frames(14);
        assert_eq!(r.court.targets[0].air_left(), 0.);
        assert_eq!(r.court.dummy_pair().map(|t| t.hits), [1, 0]);
        r.frames(342);
        r.leap.request(HOME);
        assert!(r.leap.busy());
    }
}

#[test]
fn leap_recharges_after_five_and_a_half_seconds_at_base_speed() {
    let mut r = Rig::new(Form::Base, RANGE);
    r.frames(329);
    r.leap.request(HOME);
    assert!(!r.leap.busy());
    r.frames(1);
    r.leap.request(HOME);
    assert!(r.leap.busy());
}

#[test]
fn target_is_locked_in_world_space_while_waiting_for_a_punch() {
    let mut r = Rig::new(Form::Base, 321.);
    r.tick(false, 0.1);
    assert_eq!(r.leap.frame(), None);
    assert_eq!(r.leap.cooldown, 0.);
    r.body.pos[0] += 53.;
    r.body.drop = 1.;
    r.body.phase = 0.76;
    r.leap.request(HOME);
    r.tick(true, STEP);
    assert_eq!(r.leap.flight.as_ref().unwrap().entry, 4);
    r.frames(45);
    assert_eq!(r.body.pos, [HOME[0], HOME[1] + 321.]);
    assert_eq!(r.court.dummy_pair().map(|t| t.hits), [1, 1]);
}

#[test]
fn leap_stays_inside_court_and_range_and_allows_near_casts() {
    for form in [Form::Base, Form::Charged] {
        for distance in [0., 5., 172., 630., 702., 900.] {
            let mut r = Rig::new(form, distance);
            r.frames(45);
            assert_eq!(r.body.pos, [HOME[0], HOME[1] + distance.min(702.)]);
            assert_eq!(r.leap.effect().unwrap().1, r.body.pos);
        }
    }
    let mut r = Rig::new(Form::Charged, 1100.);
    r.body.pos[1] += 680.;
    r.frames(60);
    assert!((r.body.pos[1] - HOME[1] - meadow::LIMIT + 16.).abs() < 0.01);
    assert!(r.world.depth(r.body.pos, 16., [0., 100.]) < 0.01);
}

#[test]
fn check_actual_target_positions_at_touchdown_even_if_step_skips_the_marker() {
    let mut r = Rig::new(Form::Base, 400.);
    r.court.targets[0].pos = HOME;
    r.frames(44);
    r.court.targets[0].pos = [HOME[0], HOME[1] + 400.];
    r.court.targets[1].pos = HOME;
    r.tick(true, 0.032);
    r.frames(33);
    assert_eq!(r.court.dummy_pair().map(|t| t.hits), [1, 0]);
}
