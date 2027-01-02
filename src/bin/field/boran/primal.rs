//! Primal Leap. Positions are in court units. Frame markers are shared
//! with the baked four-point takeoff, the contact light and the sound.
use super::{
    blast::Court, facing, leap_sound::LeapSound, motion::ease, screen_to_world, Body, CastClips,
    Form, World, PI, TAU, V,
};
use crate::{Contact, Strike};

pub(crate) const LAUNCH: f32 = 13.;
pub(crate) const LAND: f32 = 45.;
pub(crate) const RADIUS: f32 = 165.;
pub(crate) const RANGE: f32 = 702.;
const RECOVER: f32 = 64.;
pub(crate) const DAMAGE: f32 = 22.;
pub(crate) const COOLDOWN: f32 = 5.5;
const EPS: f32 = 0.0001;

// Unproject onto the floor of the last drawn frame. Store that world point
// when C is pressed, before changing the camera or waiting for an attack.
pub(crate) fn ground(pointer: V, view: V, zoom: f32, focus: V, angle: f32, tilt: f32) -> V {
    let dx = (pointer[0] - 0.5 * view[0]) / zoom;
    let dy = (pointer[1] - 0.5 * view[1]) / (zoom * tilt.to_radians().sin());
    let offset = screen_to_world([dx, dy], angle);
    [focus[0] + offset[0], focus[1] + offset[1]]
}

#[derive(Clone)]
struct Flight {
    f: f32,
    start: V,
    end: V,
    yaw: f32,
    turn: f32,
    peak: f32,
    entry: usize,
    form: Form,
}
impl Flight {
    fn new(body: &mut Body, world: &World, goal: V, form: Form) -> Self {
        let start = body.pos;
        let delta = [goal[0] - start[0], goal[1] - start[1]];
        let len = delta[0].hypot(delta[1]);
        let destination = if len > RANGE {
            std::array::from_fn(|i| start[i] + delta[i] * (RANGE / len))
        } else {
            goal
        };
        // Sweep to the arena wall with the locomotion footprint. On clear
        // ground retain the exact cursor point, avoiding accumulated error
        // from the collision solver's incremental movement.
        let step = std::array::from_fn(|i| destination[i] - start[i]);
        let sweep = world.move_circle(start, step, 16., [0., 100.]);
        let end = if sweep.hit.is_some() {
            sweep.pos
        } else {
            destination
        };
        let dir = [end[0] - start[0], end[1] - start[1]];
        let d = dir[0].hypot(dir[1]);
        let yaw = body.yaw;
        let turn = if d > 0.01 {
            (facing(dir) - yaw + PI).rem_euclid(TAU) - PI
        } else {
            0.
        };
        let entry = if body.drop > 0.5 {
            1 + (body.phase * 4.).round() as usize % 4
        } else {
            0
        };
        *body = Body::new();
        body.pos = start;
        body.yaw = yaw;
        Self {
            f: 0.,
            start,
            end,
            yaw,
            turn,
            peak: 74. + 63. * (d / RANGE).sqrt(),
            entry,
            form,
        }
    }
    fn progress(&self) -> f32 {
        ((self.f - LAUNCH) / (LAND - LAUNCH)).clamp(0., 1.)
    }
    fn height(&self) -> f32 {
        let u = self.progress();
        4. * self.peak * u * (1. - u)
    }
    fn land(&self, court: &mut Court) {
        for t in &mut court.targets {
            if t.hp <= 0. || t.height() > crate::tempo::FLOOR_HEIGHT {
                continue;
            }
            let delta = [t.pos[0] - self.end[0], t.pos[1] - self.end[1]];
            let r = delta[0].hypot(delta[1]);
            if r > RADIUS + EPS {
                continue;
            }
            let mut hit = Contact::default();
            hit.add(
                DAMAGE,
                Strike::touch(delta.map(|v| v / r.max(0.001))).from(self.end),
            );
            t.receive(hit);
            t.launch();
        }
    }
}

#[derive(Default, Clone)]
pub(crate) struct Leap {
    pending: Option<V>,
    flight: Option<Flight>,
    pub(crate) audio: LeapSound,
    pub(crate) cooldown: f32,
}
impl Leap {
    pub(crate) fn request(&mut self, goal: V) {
        if self.cooldown <= EPS && self.pending.is_none() && goal.iter().all(|v| v.is_finite()) {
            self.pending = Some(goal);
        }
    }
    pub(crate) fn busy(&self) -> bool {
        self.pending.is_some() || self.flight.as_ref().is_some_and(|c| c.f < RECOVER - EPS)
    }
    pub(crate) fn frame(&self) -> Option<f32> {
        self.flight.as_ref().map(|c| c.f)
    }
    pub(crate) fn height(&self) -> f32 {
        self.flight.as_ref().map_or(0., Flight::height)
    }
    pub(crate) fn effect(&self) -> Option<(V, V, f32, bool)> {
        let c = self.flight.as_ref()?;
        Some((c.start, c.end, c.f, c.form == Form::Charged))
    }
    pub(crate) fn pose(&self, clips: &CastClips) -> Option<(usize, f32)> {
        let c = self.flight.as_ref()?;
        (c.f < RECOVER - EPS).then(|| clips.pose(c.form, c.entry, c.f, 7., RECOVER))
    }
    // Hold on the floor at take-off. Follow only part of the jump height
    // and keep both the shadow and the descending wrists in shot.
    pub(crate) fn focus(&self, angle: f32, tilt: f32) -> V {
        let Some(c) = &self.flight else {
            return [0.; 2];
        };
        let pull = 0.63 * (ease(c.f, 7., LAND + 5.) - c.progress());
        let rise = 0.5 * c.height() + 24. * ease(c.f, 8., 24.) * (1. - ease(c.f, 65., 83.));
        let vertical = screen_to_world([0., -rise / tilt.to_radians().tan()], angle);
        std::array::from_fn(|i| pull * (c.end[i] - c.start[i]) + vertical[i])
    }
    pub(crate) fn lens(&self, normal: f32, [w, h]: V, tilt: f32) -> f32 {
        let Some(c) = &self.flight else { return normal };
        let (s, u) = tilt.to_radians().sin_cos();
        let scale = c.form.scale();
        let flight = (c.peak + 141. * scale) * u + 114. * s + 52.;
        let landing = 2. * RADIUS * s + 162. * u + 44.;
        let span = flight + (landing - flight) * ease(c.f, 32., LAND + 3.);
        let fit = (h / span).min(w / (2. * RADIUS + 64.)).min(normal);
        let weight = ease(c.f, 1., 19.) * (1. - ease(c.f, 66., 83.));
        normal / (1. + weight * (normal / fit - 1.))
    }

    pub(crate) fn tick(
        &mut self,
        body: &mut Body,
        world: &World,
        court: Option<&mut Court>,
        form: Form,
        available: bool,
        dt: f32,
    ) {
        if available {
            if let Some(goal) = self.pending.take() {
                self.flight = Some(Flight::new(body, world, goal, form));
                self.cooldown = COOLDOWN;
                self.audio.start(form == Form::Charged);
            }
        }
        self.cooldown = (self.cooldown - dt).max(0.);
        let Some(c) = &mut self.flight else { return };
        let before = c.f;
        c.f += 60. * dt;
        // Keep the landing effect, but let a follow-up grab move the body.
        if before >= LAND - EPS {
            if c.f >= LAND + 38. {
                self.flight = None;
            }
            return;
        }
        body.yaw = c.yaw + c.turn * ease(c.f, 0., 6.);
        let u = c.progress();
        body.pos = if u >= 1. {
            c.end
        } else {
            std::array::from_fn(|i| c.start[i] + (c.end[i] - c.start[i]) * u)
        };
        if before < LAUNCH - EPS && c.f >= LAUNCH - EPS {
            self.audio.launch()
        }
        if before < LAND - EPS && c.f >= LAND - EPS {
            body.pos = c.end;
            self.audio.land();
            if let Some(court) = court {
                c.land(court)
            }
        }
    }
}

#[cfg(test)]
#[path = "primal_tests.rs"]
mod tests;
