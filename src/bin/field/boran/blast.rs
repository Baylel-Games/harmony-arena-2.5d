//! The awakening releases one ground blast, with the same radius as
//! War Cry in the form from which the transformation starts.
use super::{clap, Form, V};
use crate::{Contact, Strike};

pub(crate) const RADIUS: f32 = clap::RANGE;
pub(crate) const DAMAGE: f32 = 35.;
pub(crate) const IMPACT: f32 = 40. / 60.;
pub(crate) const HP: f32 = 100.;
pub(crate) const AIRTIME: f32 = 0.55;
const APEX: f32 = 58.;
const RESPAWN: f32 = 2.5;
const EPS: f32 = 0.00001;

fn contact(origin: V, pos: V) -> Option<Contact> {
    let delta = [pos[0] - origin[0], pos[1] - origin[1]];
    let distance = delta[0].hypot(delta[1]);
    if distance > RADIUS {
        return None;
    }
    let along = if distance > 0. {
        delta.map(|d| d / distance)
    } else {
        [0.; 2]
    };
    let mut hit = Contact::default();
    hit.add(DAMAGE, Strike::touch(along).from(origin));
    Some(hit)
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Target {
    pub(crate) hero: bool,
    pub(crate) pos: V,
    z: f32,
    pub(crate) previous: V,
    pub(crate) slow: f32,
    pub(crate) launch_age: Option<f32>,
    travelled: f32,
    pub(crate) hp: f32,
    pub(crate) since: Option<f32>,
    pub(crate) damage: f32,
    pub(crate) strike: Strike,
    pub(crate) primary_fist: bool,
    pub(crate) hits: u32,
}

impl Target {
    // Keep the previous position for Thunderclap's swept front. Vacant
    // slots do not leave a trail to a newly spawned hero, soldier or pet.
    pub(crate) fn bind(&mut self, pos: V, z: f32, present: bool, hero: bool) {
        *self = Self {
            pos,
            z,
            previous: if self.hp > 0. { self.pos } else { pos },
            hero,
            hp: if present { HP } else { 0. },
            ..Default::default()
        };
    }

    pub(crate) fn launch(&mut self) {
        if self.hp > 0. && self.air_left() == 0. {
            self.launch_age = Some(0.);
        }
    }

    pub(crate) fn air_left(&self) -> f32 {
        (AIRTIME - self.launch_age.unwrap_or(AIRTIME)).max(0.)
    }

    // Sample the constant-gravity arc analytically. Other impacts reset
    // the hit flash, but cannot move the apex or postpone the landing.
    pub(crate) fn height(&self) -> f32 {
        let u = self.air_left() / AIRTIME;
        self.z + 4. * APEX * u * (1. - u)
    }

    fn blast(&mut self, origin: V) {
        // The burst reaches a short backflip but passes beneath high flight.
        if self.hp <= 0. || self.height() > crate::tempo::MELEE_HEIGHT {
            return;
        }
        if let Some(hit) = contact(origin, self.pos) {
            self.receive(hit);
        }
    }

    fn advance(&mut self, dt: f32, strafe: Option<V>) {
        let blocked = self.air_left().min(dt);
        let walking = dt - blocked;
        // A slow keeps expiring in the air. Apply it only to the part
        // of this step after touchdown that still overlaps its duration.
        let slowed = (dt.min(self.slow) - blocked).max(0.);
        if let Some(age) = &mut self.launch_age {
            *age += dt;
            if (*age - AIRTIME).abs() < EPS {
                *age = AIRTIME;
            }
            if *age >= AIRTIME + 0.4 {
                self.launch_age = None;
            }
        }
        self.slow = (self.slow - dt).max(0.);
        if let Some(axis) = strafe.filter(|_| self.hp > 0. && walking > 0.) {
            // Walk a 64-unit lane. Integrate both parts of the step if
            // the slow expires partway through it. Pausing never teleports.
            let lane = |d: f32| 32. - ((d + 32.).rem_euclid(128.) - 64.).abs();
            let start = lane(self.travelled);
            self.travelled =
                (self.travelled + 76. * (walking - clap::SLOW * slowed)).rem_euclid(128.);
            let shift = lane(self.travelled) - start;
            self.pos = std::array::from_fn(|i| self.pos[i] + axis[i] * shift);
        }
        if let Some(age) = &mut self.since {
            *age += dt;
            if self.hp <= 0. && *age >= RESPAWN - EPS {
                self.hp = HP;
                self.since = None;
            }
        }
    }

    pub(crate) fn receive(&mut self, hit: Contact) {
        if self.hp > 0. && hit.damage > 0. {
            self.damage = hit.damage;
            self.strike = hit.strike;
            self.primary_fist = false;
            self.hp = (self.hp - hit.damage).max(0.);
            if self.hp == 0. {
                self.slow = 0.;
                self.launch_age = None;
            }
            self.since = Some(0.);
            self.hits += 1;
        }
    }
}

#[derive(Clone, Default)]
pub(crate) struct Court {
    pub(crate) targets: Vec<Target>,
    previous: Option<Form>,
    lateral: V,
    pub(crate) moving: bool,
}

impl Court {
    pub(crate) fn new(center: V) -> Self {
        Self {
            targets: [-1., 1.]
                .map(|s| {
                    let pos = [center[0] + s * 119., center[1] + s * 21.];
                    Target {
                        pos,
                        previous: pos,
                        hero: true,
                        hp: HP,
                        ..Default::default()
                    }
                })
                .into(),
            previous: None,
            lateral: [1., 0.],
            moving: false,
        }
    }

    #[cfg(test)]
    pub(super) fn dummy_pair(&self) -> [Target; 2] {
        self.targets.as_slice().try_into().unwrap()
    }

    // Both targets fit in the opening sweep and the ground impact. Re-placing
    // them uses the current facing, independently of the camera orbit.
    pub(crate) fn spar(center: V, yaw: f32) -> Self {
        let mut court = Self::new(center);
        let (s, c) = yaw.sin_cos();
        court.lateral = [c, s];
        for (t, x) in court.targets.iter_mut().zip([-49., 49.]) {
            t.pos = [center[0] + x * c - 86. * s, center[1] + x * s + 86. * c];
            t.previous = t.pos;
        }
        court
    }

    // Sample after advancing the form. A single long step may go straight
    // from wind-up to Charged. Starting a preview already Charged is silent.
    fn impact_age(&mut self, form: Form, dt: f32) -> Option<f32> {
        let previous = self.previous.replace(form);
        if matches!(previous, Some(Form::Awaken(t)) if t >= IMPACT - EPS) {
            return None;
        }
        let elapsed = match (previous, form) {
            (_, Form::Awaken(t)) => t,
            (Some(Form::Awaken(t)), Form::Charged) => t + dt,
            (Some(Form::Base), Form::Charged) => dt,
            _ => return None,
        };
        (elapsed >= IMPACT - EPS).then(|| (elapsed - IMPACT).clamp(0., dt))
    }

    // In a match the arena owns movement, health and respawns, including
    // the previous position used by a travelling Thunderclap.
    pub(crate) fn arena_blast(&mut self, form: Form, origin: V, dt: f32) {
        if self.impact_age(form, dt).is_some() {
            for t in &mut self.targets {
                t.blast(origin);
            }
        }
    }

    pub(crate) fn update(&mut self, form: Form, origin: V, dt: f32) {
        let dt = dt.max(0.);
        let since = self.impact_age(form, dt);
        let strafe = self.moving.then_some(self.lateral);
        for target in &mut self.targets {
            target.previous = target.pos;
            if let Some(age) = since {
                // Resolve respawns on the correct side of the impact, even
                // when the render clock jumps across both instants.
                target.advance(dt - age, strafe);
                target.blast(origin);
                target.advance(age, strafe);
            } else {
                target.advance(dt, strafe);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CENTER: V = [1000., 1000.];

    #[test]
    fn airborne_targets_stop_strafing_and_land_without_retriggering() {
        let mut court = Court::spar(CENTER, 0.);
        court.moving = true;
        let start = court.targets[0].pos;
        court.targets[0].launch();
        for i in 1..=66 {
            court.update(Form::Base, CENTER, 1. / 120.);
            let target = &mut court.targets[0];
            assert_eq!(target.pos, start);
            if i == 1 {
                target.launch();
            }
            if i == 33 {
                assert!((target.height() - 58.).abs() < 0.001);
                target.receive(contact(CENTER, start).unwrap());
            }
            if i < 66 {
                assert!(target.height() > 0.);
            }
        }
        assert_eq!(court.targets[0].height(), 0.);
        assert_eq!(court.targets[0].air_left(), 0.);
        court.update(Form::Base, CENTER, 0.1);
        assert!((court.targets[0].pos[0] - start[0] - 7.6).abs() < 0.001);
    }

    #[test]
    fn airborne_slow_only_limits_movement_after_landing_and_before_expiry() {
        for (slow, slowed_walk) in [(0.3, 0.), (0.6, 0.05), (2., 0.1)] {
            let mut court = Court::spar(CENTER, 0.);
            court.moving = true;
            let start = court.targets[0].pos;
            court.targets[0].slow = slow;
            court.targets[0].launch();
            court.update(Form::Base, CENTER, AIRTIME + 0.1);
            let walked = court.targets[0].pos[0] - start[0];
            assert!((walked - 76. * (0.1 - clap::SLOW * slowed_walk)).abs() < 0.001);
        }
    }

    #[test]
    fn lethal_contact_clears_the_arc_and_dead_targets_cannot_launch() {
        let mut t = Court::spar(CENTER, 0.).targets[0];
        t.hp = 1.;
        t.launch();
        t.advance(0.1, None);
        assert!(t.height() > 0.);
        t.receive(contact(CENTER, t.pos).unwrap());
        t.launch();
        assert_eq!(t.hp, 0.);
        assert_eq!(t.height(), 0.);
        t.advance(RESPAWN, None);
        assert_eq!(t.hp, HP);
        assert_eq!(t.launch_age, None);
    }

    #[test]
    fn contact_uses_inclusive_center_distance_and_the_actual_cast_origin() {
        assert_eq!(RADIUS, super::super::cry::radius(Form::Base));
        let hit = contact(CENTER, [1216., 1288.]).unwrap();
        assert_eq!(hit.strike.origin, Some(CENTER));
        assert_eq!(hit.strike.along, [0.6, 0.8]);
        assert_eq!(hit.damage, 35.);
        assert!(contact(CENTER, [1216., 1288.01]).is_none());
        assert_eq!(contact(CENTER, CENTER).unwrap().strike.along, [0.; 2]);

        let mut court = Court::new(CENTER);
        court.update(Form::Awaken(IMPACT), [721., 979.], IMPACT);
        assert_eq!(court.dummy_pair().map(|t| t.hp), [65., 100.]);
        // Moving the caster afterwards cannot bring a missed target into play.
        court.update(Form::Awaken(1.), CENTER, 1. - IMPACT);
        assert_eq!(court.dummy_pair().map(|t| t.hits), [1, 0]);
    }

    #[test]
    fn live_substeps_and_film_hit_once_on_frame_forty() {
        use super::super::{meadow, Body, Storm};

        let world = meadow::court_bounds(Vec::new(), []);
        let mut body = Body::new();
        let mut live = Court::new(body.pos);
        let mut storm = Storm::default();
        storm.request();
        for step in 1..=240 {
            storm.advance(&mut body, &world, [0.; 2], false, 1. / 120.);
            live.update(storm.form, body.pos, 1. / 120.);
            assert_eq!(live.targets[0].hits, u32::from(step >= 80));
        }

        let mut film = Court::new(Form::film(0.).1.pos);
        for frame in 0..1200 {
            let (form, body, _, _) = Form::film(frame as f32 / 60.);
            film.update(form, body.pos, 1. / 60.);
            // Film has 54 frames of normal idle before the transformation.
            let hits = u32::from(frame >= 54 + 40);
            for target in &film.targets {
                assert_eq!(target.hits, hits);
                assert_eq!(target.hp, HP - hits as f32 * DAMAGE);
            }
        }
        assert_eq!(
            live.dummy_pair().map(|t| t.hp),
            film.dummy_pair().map(|t| t.hp)
        );
    }

    #[test]
    fn a_long_step_can_cross_impact_and_the_end_of_awakening() {
        let mut court = Court::new(CENTER);
        court.update(Form::Charged, CENTER, 2.);
        court.update(Form::Release(0.7), CENTER, 0.7);
        assert_eq!(court.targets[0].hits, 0);
        court.update(Form::Awaken(0.5), CENTER, 0.6);
        court.update(Form::Charged, CENTER, 1.1);
        for target in &court.targets {
            assert_eq!(target.hits, 1);
            assert!((target.since.unwrap() - (1.6 - IMPACT)).abs() < EPS);
        }
        court.update(Form::Release(0.5), CENTER, 0.5);
        court.update(Form::Base, CENTER, 0.3);
        court.update(Form::Charged, CENTER, 1.6);
        assert_eq!(court.dummy_pair().map(|t| t.hits), [2, 2]);
    }

    #[test]
    fn recasts_kill_then_respawn_without_counting_hits_while_dead() {
        let mut court = Court::new(CENTER);
        for hp in [65., 30., 0.] {
            court.update(Form::Awaken(IMPACT), CENTER, IMPACT);
            assert_eq!(court.targets[0].hp, hp);
            assert_eq!(court.targets[0].since, Some(0.));
            court.update(Form::Charged, CENTER, 1.5 - IMPACT);
            court.update(Form::Release(0.4), CENTER, 0.4);
            court.update(Form::Base, CENTER, 0.4);
        }
        court.update(Form::Awaken(IMPACT), CENTER, IMPACT);
        assert_eq!(court.targets[0].hits, 3);
        assert_eq!(court.targets[0].hp, 0.);
        court.update(Form::Awaken(IMPACT + 0.19), CENTER, 0.19);
        assert_eq!(court.targets[0].hp, 0.);
        court.update(Form::Awaken(IMPACT + 0.2), CENTER, 0.01);
        for target in &court.targets {
            assert_eq!(target.hp, HP);
            assert_eq!(target.hits, 3);
            assert_eq!(target.since, None);
        }
    }
}
