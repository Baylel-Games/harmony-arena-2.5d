//! An advancing front. Animation, gameplay and light use the same 60 Hz
//! clock, even when the window samples the action at irregular intervals.
use super::{
    blast::Court, clap_sound::ClapSound, motion::ease, Body, CastClips, Form, World, PI, TAU, V,
};
use crate::{Contact, Strike};

pub(crate) const CONTACT: f32 = 19.;
pub(crate) const TRAVEL: f32 = 18.;
pub(crate) const RANGE: f32 = 360.;
pub(crate) const HALF_ANGLE: f32 = std::f32::consts::FRAC_PI_3;
pub(crate) const SLOW: f32 = 0.40;
pub(crate) const DURATION: f32 = 2.;
const RECOVER: f32 = 48.;
pub(crate) const DAMAGE: f32 = 20.;
pub(crate) const COOLDOWN: f32 = 5.;
const EPS: f32 = 0.0001;

#[derive(Clone)]
struct Cast {
    f: f32,
    start: f32,
    turn: f32,
    origin: V,
    entry: usize,
    form: Form,
    hit: crate::HitMask,
}

pub(crate) struct Framing {
    pub(crate) weight: f32,
    pub(crate) span: V,
    pub(crate) look: V,
}

impl Cast {
    fn yaw(&self) -> f32 {
        self.start + self.turn * ease(self.f, 0., 9.)
    }

    fn strike(&mut self, before: f32, court: &mut Court, world: &World) {
        if self.f < CONTACT - EPS || before >= CONTACT + TRAVEL {
            return;
        }
        let (s, c) = self.yaw().sin_cos();
        let limit = RANGE * self.form.scale();
        let radius = |f: f32| ((f - CONTACT) / TRAVEL).clamp(0., 1.) * limit;
        let (near, far) = (radius(before), radius(self.f));
        for (i, t) in court.targets.iter_mut().enumerate() {
            if self.hit & (1 << i) != 0 || t.hp <= 0. || t.height() > crate::tempo::MELEE_HEIGHT {
                continue;
            }
            let [x, y] = [t.pos[0] - self.origin[0], t.pos[1] - self.origin[1]];
            let r = x.hypot(y);
            // Compare against the previous target distance as well. A moving
            // target can step through the leading edge between substeps.
            let prev = (t.previous[0] - self.origin[0]).hypot(t.previous[1] - self.origin[1]);
            if prev + EPS < near || r > far + EPS || y * c - x * s + EPS < r * HALF_ANGLE.cos() {
                continue;
            }
            let n = (r / 4.).ceil() as usize;
            if (1..n).any(|k| {
                let u = k as f32 / n as f32;
                world.depth(
                    [self.origin[0] + u * x, self.origin[1] + u * y],
                    1.,
                    [0., 100.],
                ) > 0.01
            }) {
                continue;
            }
            self.hit |= 1 << i;
            let mut contact = Contact::default();
            contact.add(DAMAGE, Strike::touch([-s, c]).from(self.origin));
            t.receive(contact);
            if t.hp > 0. {
                t.slow = DURATION;
            }
        }
    }
}

#[derive(Default, Clone)]
pub(crate) struct Clap {
    cast: Option<Cast>,
    pending: Option<f32>,
    pub(crate) cooldown: f32,
    pub(crate) audio: ClapSound,
}
impl Clap {
    pub(crate) fn request(&mut self, yaw: f32) {
        if self.cooldown <= EPS && self.pending.is_none() {
            self.pending = Some(yaw)
        }
    }
    pub(crate) fn busy(&self) -> bool {
        self.pending.is_some() || self.cast.as_ref().is_some_and(|c| c.f < RECOVER - EPS)
    }
    pub(crate) fn pose(&self, clips: &CastClips) -> Option<(usize, f32)> {
        let cast = self.cast.as_ref()?;
        if cast.f >= RECOVER - EPS {
            return None;
        }
        Some(clips.pose(cast.form, cast.entry, cast.f, 9., RECOVER))
    }
    pub(crate) fn effect(&self) -> Option<(V, f32, f32, Form)> {
        let c = self.cast.as_ref()?;
        (c.f < CONTACT + TRAVEL + 15.).then(|| (c.origin, c.yaw(), c.f, c.form))
    }
    // Fit the projected arc, not a circle around the caster. A side-on
    // camera needs the depth of the cone, a frontal one its full width.
    pub(crate) fn framing(&self, angle: f32, tilt: f32) -> Option<Framing> {
        let c = self.cast.as_ref()?;
        let weight = ease(c.f, 12., CONTACT + TRAVEL - 2.) * (1. - ease(c.f, 43., 70.));
        if weight <= 0. {
            return None;
        }
        let scale = c.form.scale();
        let (s, cos) = (angle + c.yaw()).sin_cos();
        let (pitch, up) = tilt.to_radians().sin_cos();
        // The extreme point on each screen axis is either on the arc
        // directly facing it, or on one of the two outer rays.
        let extent = |dot: f32| RANGE * (dot.acos() - HALF_ANGLE).max(0.).cos().max(0.);
        let left = extent(s).max(72.) + 24.;
        let right = extent(-s).max(72.) + 24.;
        let top = (extent(-cos) * pitch + 63. * up).max(55. * pitch + 119. * up) + 22.;
        let bottom = extent(cos).max(60.) * pitch + 31.;
        Some(Framing {
            weight,
            span: [(left + right) * scale, (top + bottom) * scale],
            look: super::screen_to_world(
                [
                    0.5 * (right - left) * scale,
                    0.5 * (bottom - top) * scale / pitch,
                ],
                angle,
            ),
        })
    }

    // LMB finishes its support before handing over the body. Cooldown and
    // the lingering floor light continue ticking during other actions.
    pub(crate) fn tick(
        &mut self,
        body: &mut Body,
        world: &World,
        court: Option<&mut Court>,
        form: Form,
        available: bool,
        dt: f32,
    ) -> bool {
        if available {
            if let Some(yaw) = self.pending.take() {
                let entry = if body.drop > 0.5 {
                    1 + (body.phase * 4.).round() as usize % 4
                } else {
                    0
                };
                let (origin, start) = (body.pos, body.yaw);
                *body = Body::new();
                body.pos = origin;
                body.yaw = start;
                self.cast = Some(Cast {
                    f: 0.,
                    start,
                    turn: (yaw - start + PI).rem_euclid(TAU) - PI,
                    origin,
                    form,
                    hit: 0,
                    entry,
                });
                self.audio.start(form == Form::Charged);
                self.cooldown = COOLDOWN;
            }
        }
        self.cooldown = (self.cooldown - dt).max(0.);
        let Some(c) = &mut self.cast else {
            return false;
        };
        let before = c.f;
        c.f += 60. * dt;
        if before >= RECOVER - EPS {
            if c.f >= 70. {
                self.cast = None;
            }
            return false;
        }
        body.yaw = c.yaw();
        if before < CONTACT - EPS && c.f >= CONTACT - EPS {
            self.audio.impact()
        }
        if let Some(court) = court {
            c.strike(before, court, world)
        }
        true
    }
}

#[cfg(test)]
#[path = "clap_tests.rs"]
mod tests;
