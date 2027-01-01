//! War Cry protects on press. Only the animation waits for a punch to end.
use super::{blast::Court, clap, Body, CastClips, Clip, Form, World, V};

pub(crate) const BEATS: [f32; 3] = [12., 23., 33.];
pub(crate) const ROAR: f32 = 42.;
pub(crate) const JOIN: f32 = 8.;
pub(crate) const END: f32 = 78.;
const MOVE_UNLOCK: f32 = 0.5 * 60.;
pub(crate) const BASE: f32 = 30.;
pub(crate) const PER_HERO: f32 = 15.;
pub(crate) const DURATION: f32 = 7.;
pub(crate) const COOLDOWN: f32 = 9.;
const EPS: f32 = 0.0001;

#[derive(Clone)]
struct Cast {
    f: f32,
    entry: usize,
    form: Form,
    moving: bool,
}

#[derive(Default, Clone)]
pub(crate) struct Cry {
    pending: bool,
    cast: Option<Cast>,
    cooldown: f32,
    remaining: f32,
    shield: f32,
    count: usize,
}

pub(crate) fn radius(form: Form) -> f32 {
    clap::RANGE * form.scale()
}

// Count living enemy centers only. Ignore height and target collision radius.
fn nearby(origin: V, form: Form, enemies: impl Iterator<Item = (V, f32)>) -> usize {
    let limit = radius(form);
    enemies
        .filter(|(p, hp)| *hp > 0. && (p[0] - origin[0]).hypot(p[1] - origin[1]) <= limit)
        .count()
}

impl Cry {
    pub(crate) fn interrupt(&mut self) {
        self.pending = false;
        self.cast = None;
    }

    pub(crate) fn request(&mut self, origin: V, form: Form, court: Option<&Court>) {
        if self.cooldown > EPS || self.busy() {
            return;
        }
        let enemies = court
            .into_iter()
            .flat_map(|c| &c.targets)
            .filter(|t| t.hero)
            .map(|t| (t.pos, t.hp));
        self.count = nearby(origin, form, enemies);
        self.shield = BASE + self.count as f32 * PER_HERO;
        self.remaining = DURATION;
        self.cooldown = COOLDOWN;
        self.pending = true;
    }

    pub(crate) fn busy(&self) -> bool {
        self.pending || self.cast.is_some()
    }

    pub(crate) fn frame(&self) -> Option<f32> {
        self.cast.as_ref().map(|cast| cast.f)
    }

    // Let footwork replace the planted pose without cutting off the roar
    // or changing when another attack can start.
    pub(crate) fn stride(&mut self, body: &mut Body, world: &World, dir: V, walk: bool, dt: f32) {
        let Some(c) = &mut self.cast else { return };
        if c.f < MOVE_UNLOCK - EPS {
            return;
        }
        body.stride(world, dir, walk, dt, c.form.scale());
        c.moving |= body.pose().0 != Clip::Idle;
    }

    pub(super) fn planted_frame(&self) -> Option<f32> {
        self.cast.as_ref().filter(|c| !c.moving).map(|c| c.f)
    }

    pub(crate) fn pose(&self, clips: &CastClips) -> Option<(usize, f32)> {
        let c = self.cast.as_ref().filter(|c| !c.moving)?;
        Some(clips.pose(c.form, c.entry, c.f, JOIN, END))
    }

    pub(crate) fn shield(&self) -> f32 {
        self.shield
    }

    pub(crate) fn set_shield(&mut self, amount: f32) {
        self.shield = amount;
        if amount == 0. {
            self.remaining = 0.;
        }
    }

    pub(crate) fn remaining(&self) -> f32 {
        self.remaining
    }

    pub(crate) fn cooldown(&self) -> f32 {
        self.cooldown
    }

    pub(crate) fn inherit_recharge(&mut self, remaining: f32) {
        self.cooldown = remaining.max(0.);
    }

    pub(crate) fn count(&self) -> usize {
        self.count
    }

    // Same contract as roster::Arena::absorb. The caller applies any excess.
    pub(crate) fn absorb(&mut self, amount: f32) -> f32 {
        let spent = self.shield.min(amount.max(0.));
        self.set_shield(self.shield - spent);
        spent
    }

    pub(crate) fn tick(&mut self, body: &mut Body, form: Form, playing: bool, dt: f32) {
        if playing && self.pending {
            let entry = if body.drop > 0.5 {
                1 + (body.phase * 4.).round() as usize % 4
            } else {
                0
            };
            let (origin, yaw) = (body.pos, body.yaw);
            *body = Body::new();
            body.pos = origin;
            body.yaw = yaw;
            self.cast = Some(Cast {
                f: 0.,
                entry,
                form,
                moving: false,
            });
            self.pending = false;
        }
        self.cooldown -= dt;
        if self.cooldown <= EPS {
            self.cooldown = 0.;
        }
        self.remaining -= dt;
        if let Some(c) = &mut self.cast {
            c.f += 60. * dt;
            if c.f >= END - EPS {
                self.cast = None;
            }
        }
        if self.remaining <= EPS {
            self.shield = 0.;
            self.remaining = 0.;
        }
    }
}

#[cfg(test)]
#[path = "cry_tests.rs"]
mod tests;
