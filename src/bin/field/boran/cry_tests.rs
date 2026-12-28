use super::super::{blast::HP, HOME, STEP};
use super::*;

struct Rig {
    body: Body,
    court: Option<Court>,
    form: Form,
    cry: Cry,
}

impl Rig {
    fn new(form: Form) -> Self {
        Self {
            body: Body::new(),
            court: Some(Court::spar(HOME, 0.)),
            form,
            cry: Cry::default(),
        }
    }

    fn press(&mut self) {
        self.cry
            .request(self.body.pos, self.form, self.court.as_ref());
    }

    fn tick(&mut self, available: bool, dt: f32) {
        if let Some(court) = &mut self.court {
            court.update(self.form, self.body.pos, dt);
        }
        self.cry.tick(&mut self.body, self.form, available, dt);
    }

    fn frames(&mut self, n: usize) {
        for _ in 0..n * 2 {
            self.tick(self.cry.busy(), STEP);
        }
    }
}

#[test]
fn cry_grants_a_base_shield_and_one_bonus_per_living_enemy_in_both_forms() {
    for form in [Form::Base, Form::Charged] {
        let reach = clap::RANGE * form.scale();
        for (n, expected) in [(0, 30.), (1, 45.), (2, 60.)] {
            let mut r = Rig::new(form);
            // Avoid losing precision when placing a target exactly on the outer edge.
            r.body.pos = [0.; 2];
            if n == 0 {
                r.court = None;
            } else {
                let targets = &mut r.court.as_mut().unwrap().targets;
                targets[0].pos = [0., -reach];
                targets[1].pos = [reach + if n == 1 { 0.25 } else { 0. }, 0.];
            }
            if let Some(court) = &mut r.court {
                court.targets[0].launch();
            }
            r.frames(2);
            r.press();
            assert_eq!(r.cry.count(), n);
            assert_eq!(r.cry.shield(), expected);
            assert_eq!(r.cry.remaining(), DURATION);
            assert_eq!(r.cry.cooldown(), COOLDOWN);
            r.frames(12);
            assert_eq!(r.cry.frame(), Some(BEATS[0]));
            assert_eq!(r.cry.shield(), expected);
            if let Some(court) = r.court {
                assert!(court.targets[0].height() > 0.);
                assert_eq!(court.dummy_pair().map(|t| (t.hp, t.hits)), [(HP, 0); 2]);
            }
        }
    }
}

#[test]
fn count_is_sampled_once_on_press_and_the_roar_cannot_refill_a_spent_shield() {
    let mut r = Rig::new(Form::Base);
    let targets = &mut r.court.as_mut().unwrap().targets;
    targets[0].hp = 0.;
    targets[1].pos[1] = HOME[1] + radius(r.form) + 1.;
    r.press();
    assert_eq!(r.cry.count(), 0);
    assert_eq!(r.cry.absorb(8.), 8.);
    r.court = Some(Court::new(HOME));
    r.press();
    r.frames(41);
    assert_eq!(r.cry.shield(), 22.);
    assert_eq!(r.cry.absorb(90.), 22.);
    assert_eq!(r.cry.absorb(40.), 0.);
    assert_eq!(r.cry.remaining(), 0.);
    r.frames(1);
    assert_eq!(r.cry.frame(), Some(ROAR));
    assert_eq!(r.cry.count(), 0);
    assert_eq!(r.cry.shield(), 0.);
    r.frames(36);
    assert_eq!(r.cry.shield(), 0.);
}

#[test]
fn interrupted_or_buffered_cast_keeps_the_original_shield_and_timers() {
    for playing in [true, false] {
        let mut r = Rig::new(Form::Charged);
        r.press();
        r.court = None;
        r.tick(playing, 0.2);
        assert_eq!(r.cry.frame().is_some(), playing);
        assert_eq!(r.cry.absorb(30.), 30.);
        r.cry.interrupt();
        r.press();
        r.tick(true, 0.1);
        assert!(!r.cry.busy());
        assert_eq!(r.cry.shield(), 30.);
        assert_eq!(r.cry.count(), 2);
        assert!((r.cry.remaining() - 6.7).abs() < EPS);
        assert!((r.cry.cooldown() - 8.7).abs() < EPS);
    }
}

#[test]
fn shield_expires_independently_of_animation_and_cooldown() {
    let mut r = Rig::new(Form::Base);
    r.press();
    r.frames(78);
    assert!(!r.cry.busy());
    assert_eq!(r.cry.frame(), None);
    assert_eq!(r.cry.absorb(5.), 5.);
    r.form = Form::Charged;
    r.frames(419 - 78);
    assert_eq!(r.cry.shield(), 55.);
    r.frames(1);
    assert_eq!(r.cry.shield(), 0.);
    assert_eq!(r.cry.remaining(), 0.);
    r.frames(119);
    r.press();
    assert!(!r.cry.busy());
    r.frames(1);
    assert_eq!(r.cry.cooldown(), 0.);
    r.press();
    assert!(r.cry.busy());
    assert_eq!(r.cry.shield(), 60.);
}

#[test]
fn pending_cry_preserves_facing_and_joins_the_correct_gallop_pose() {
    let clips = CastClips([[0, 1, 2, 3, 4], [5, 6, 7, 8, 9]]);
    for form in [Form::Base, Form::Charged] {
        let main = if form == Form::Charged { 5 } else { 0 };
        for quarter in 0..4 {
            let mut r = Rig::new(form);
            r.press();
            r.tick(false, 0.1);
            assert_eq!(r.cry.frame(), None);
            assert_eq!(r.cry.cooldown(), COOLDOWN - 0.1);
            assert_eq!(r.cry.absorb(10.), 10.);
            r.court = None;
            r.body.pos[0] += 25.;
            r.body.yaw = 1.8;
            r.body.drop = 1.;
            r.body.phase = quarter as f32 * 0.25;
            r.frames(1);
            assert_eq!(r.cry.shield(), 50.);
            assert_eq!(r.cry.pose(&clips).unwrap().0, main + quarter + 1);
            r.frames(7);
            assert_eq!(r.cry.pose(&clips).unwrap().0, main);
            r.frames(70);
            assert!(r.cry.pose(&clips).is_none());
            assert_eq!(r.body.pos, [HOME[0] + 25., HOME[1]]);
            assert_eq!(r.body.yaw, 1.8);
        }
    }
}
