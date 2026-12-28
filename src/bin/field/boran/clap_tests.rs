use super::super::{blast::HP, meadow, HOME, STEP};
use super::*;

struct Rig {
    world: World,
    court: Court,
    body: Body,
    form: Form,
    clap: Clap,
}
impl Rig {
    fn new(form: Form, targets: [V; 2]) -> Self {
        let mut court = Court::spar(HOME, 0.);
        for (t, p) in court.targets.iter_mut().zip(targets) {
            t.pos = [HOME[0] + p[0], HOME[1] + p[1]];
            t.previous = t.pos;
        }
        let mut clap = Clap::default();
        clap.request(0.);
        Self {
            world: meadow::court_bounds(Vec::new(), []),
            court,
            body: Body::new(),
            form,
            clap,
        }
    }
    fn tick(&mut self, dt: f32) {
        self.court.update(self.form, self.body.pos, dt);
        self.clap.tick(
            &mut self.body,
            &self.world,
            Some(&mut self.court),
            self.form,
            true,
            dt,
        );
    }
    fn frames(&mut self, n: usize) {
        for _ in 0..n * 2 {
            self.tick(STEP)
        }
    }
}

#[test]
fn wave_reaches_near_and_far_targets_in_order_once_per_cast() {
    for form in [Form::Base, Form::Charged] {
        let r = RANGE * form.scale();
        let mut rig = Rig::new(form, [[0., r / 2.], [0., r]]);
        rig.frames(27);
        assert_eq!(rig.court.dummy_pair().map(|t| t.hits), [0, 0]);
        rig.frames(1);
        assert_eq!(rig.court.dummy_pair().map(|t| t.hits), [1, 0]);
        assert_eq!(rig.court.targets[0].slow, DURATION);
        rig.frames(8);
        assert_eq!(rig.court.targets[1].hits, 0);
        rig.frames(1);
        assert_eq!(rig.court.dummy_pair().map(|t| t.hp), [HP - DAMAGE; 2]);
        rig.frames(11);
        assert!(!rig.clap.busy());
        rig.clap.request(1.);
        assert!(!rig.clap.busy());
        rig.frames(252);
        assert_eq!(rig.court.dummy_pair().map(|t| t.hits), [1; 2]);
        assert!(rig.court.targets.iter().all(|t| t.slow == 0.));
        rig.clap.request(0.);
        rig.frames(39);
        assert_eq!(rig.court.dummy_pair().map(|t| t.hits), [2; 2]);
    }
}

#[test]
fn side_edges_are_inclusive_but_back_and_missed_targets_are_untouched() {
    for form in [Form::Base, Form::Charged] {
        let r = 360. * form.scale();
        let (sin, cos) = 60_f32.to_radians().sin_cos();
        for side in [-1., 1.] {
            // The very tip of each wing is on both boundaries. Moving the
            // second target back puts it inside the radius but outside the cone.
            let (x, y) = (side * r * sin, r * cos);
            let mut rig = Rig::new(form, [[x, y], [x, y - 0.25]]);
            rig.frames(43);
            assert_eq!(rig.court.dummy_pair().map(|t| t.hits), [1, 0]);
            assert_eq!(rig.court.targets[1].slow, 0.);
        }
        let mut rig = Rig::new(form, [[0., -5.], [0., r + 0.25]]);
        rig.frames(42);
        assert_eq!(rig.court.dummy_pair().map(|t| t.hits), [0, 0]);
        assert_eq!(rig.court.dummy_pair().map(|t| t.slow), [0., 0.]);
    }
}

#[test]
fn rotated_wave_catches_a_strafing_hero_and_a_retreating_hero_at_run_speed() {
    for form in [Form::Base, Form::Charged] {
        // Face -X. By hand contact the first runner has crossed the old
        // 45-degree edge and the second has passed the old 235-unit reach.
        let mut rig = Rig::new(form, [[-160., 96.], [-204., 0.]]);
        rig.clap = Clap::default();
        rig.clap.request(PI * 0.5);
        for _ in 0..((CONTACT + TRAVEL) * 2.) as usize {
            rig.court.update(form, HOME, STEP);
            rig.court.targets[0].pos[1] += crate::tempo::RUN * STEP;
            rig.court.targets[1].pos[0] -= crate::tempo::RUN * STEP;
            rig.clap.tick(
                &mut rig.body,
                &rig.world,
                Some(&mut rig.court),
                form,
                true,
                STEP,
            );
        }
        assert_eq!(rig.court.dummy_pair().map(|t| t.hits), [1, 1]);
        assert!(rig.court.targets.iter().all(|t| t.slow > 0.));
    }
}

#[test]
fn camera_contains_both_wings_at_every_view_angle() {
    for form in [Form::Base, Form::Charged] {
        let mut rig = Rig::new(form, [[0., 0.]; 2]);
        rig.frames(37);
        for tilt in [10_f32, 20., 45., 90.] {
            for i in 0..36 {
                let angle = TAU * i as f32 / 36.;
                let frame = rig.clap.framing(angle, tilt).unwrap();
                assert_eq!(frame.weight, 1.);
                let (s, c) = angle.sin_cos();
                for j in -12..=12 {
                    let (u, v) = (HALF_ANGLE * j as f32 / 12.).sin_cos();
                    let x = u * RANGE * form.scale() - frame.look[0];
                    let y = v * RANGE * form.scale() - frame.look[1];
                    assert!((x * c - y * s).abs() + 20. <= frame.span[0] * 0.5);
                    assert!(
                        ((x * s + y * c) * tilt.to_radians().sin()).abs() + 20.
                            <= frame.span[1] * 0.5
                    );
                }
            }
        }
    }
}

#[test]
fn aim_locks_queue_waits_for_combo_and_missed_wave_does_not_hit_late() {
    let mut rig = Rig::new(Form::Base, [[-82., 0.], [0., 65.]]);
    rig.clap = Clap::default();
    rig.clap.request(PI * 0.5);
    for _ in 0..24 {
        assert!(!rig.clap.tick(
            &mut rig.body,
            &rig.world,
            Some(&mut rig.court),
            Form::Base,
            false,
            STEP
        ));
    }
    assert_eq!(rig.clap.cooldown, 0.);
    rig.frames(26);
    assert_eq!(rig.court.dummy_pair().map(|t| t.hits), [1, 0]);
    rig.court.targets[1].pos = [HOME[0] - 20., HOME[1]];
    rig.frames(18);
    assert_eq!(rig.court.targets[1].hits, 0);
}

#[test]
fn slow_changes_actual_displacement_and_recovers_mid_step() {
    let mut rig = Rig::new(Form::Base, [[0., 70.], [0., -70.]]);
    rig.frames(30);
    rig.court.moving = true;
    let initial = rig.court.dummy_pair();
    rig.frames(12);
    let dx = |i: usize| rig.court.targets[i].pos[0] - initial[i].pos[0];
    assert!((dx(0) - dx(1) * 0.6).abs() < 0.01);
    let t = &mut rig.court.targets[0];
    t.slow = 0.05;
    let start = t.pos[0];
    rig.court.update(Form::Base, HOME, 0.10);
    assert!((rig.court.targets[0].pos[0] - start - 76. * 0.08).abs() < 0.001);
    assert_eq!(rig.court.targets[0].slow, 0.);
}

#[test]
fn switching_frames_and_run_entry_keep_the_same_release_marker() {
    let mut rig = Rig::new(Form::Base, [[0., 0.], [0., 210.]]);
    rig.body.drop = 1.;
    rig.body.phase = 0.52;
    rig.tick(0.1);
    assert_eq!(rig.clap.cast.as_ref().unwrap().entry, 3);
    rig.tick(0.2);
    assert_eq!(rig.court.targets[0].hits, 0);
    rig.tick(1. / 60.);
    assert_eq!(rig.court.dummy_pair().map(|t| t.hits), [1, 0]);
    rig.tick(0.31);
    assert_eq!(rig.court.dummy_pair().map(|t| t.hits), [1, 1]);
}
