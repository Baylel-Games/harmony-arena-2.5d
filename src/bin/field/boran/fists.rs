//! LMB weapons use local animation time, in 60 Hz frames. A movement tick
//! never exceeds half a frame. Aim and contacts run at the movement rate.
use super::fists_sound::FistSound;
use super::{
    blast::Court,
    motion::{ease, RUN_SPEED, WALK_SPEED},
    Body, World, PI, TAU, V,
};
use crate::roster::brawler::{self, ADVANCE, SPEED};
pub(crate) use crate::roster::brawler::{ARC, AREA_SCALE, OFFSET, RADIUS, REACH};
use crate::{Contact, Strike};

const LENGTH: [f32; 3] = [23., 24., 31.];
const START: [f32; 3] = [9., 9., 15.];
pub(crate) const DAMAGE: [f32; 3] = [11., 12., 17.];
const SPLASH: [f32; 3] = [0.50, 0.50, 0.70];
const RESET: f32 = 0.36;
const RECOVER: f32 = 10.;
const EPS: f32 = 0.0001;

#[cfg(test)]
#[path = "fists_tests.rs"]
mod tests;

#[derive(Clone, Copy)]
pub(crate) struct Input {
    pub direction: V,
    pub aim: Option<f32>,
    pub walk: bool,
    pub held: bool,
    pub charged: bool,
    pub scale: f32,
}

#[derive(Default, Clone)]
pub(crate) struct Combo {
    current: Option<Swing>,
    // Only explicit down edges queue. A hold is checked on the link
    // itself so letting go during a swing never spends another attack.
    queued: bool,
    next: usize,
    grace: f32,
    pub(crate) audio: FistSound,
}

#[derive(Clone)]
struct Swing {
    step: usize,
    f: f32,
    hit: crate::HitMask,
    contact_frame: Option<f32>,
    contact_pos: Option<V>,
    drive: V,
    impact: Option<V>,
    returning: bool,
    entry: Entry,
}
#[derive(Clone, Copy)]
enum Entry {
    Continuation,
    Running(usize),
    Rest,
}

fn heading(yaw: f32) -> V {
    [-yaw.sin(), yaw.cos()]
}
fn dot(a: V, b: V) -> f32 {
    a[0] * b[0] + a[1] * b[1]
}
fn delta(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1]]
}
fn offset(p: V, d: V, k: f32) -> V {
    [p[0] + k * d[0], p[1] + k * d[1]]
}

impl Swing {
    fn open(&self, before: f32) -> bool {
        if self.step == 2 {
            before + EPS < START[2] && self.f + EPS >= START[2]
        } else {
            self.f + EPS >= START[self.step] && self.f <= 16. + EPS
        }
    }

    fn includes(&self, v: V, axis: V, scale: f32) -> bool {
        brawler::includes(self.step, v, axis, scale)
    }

    fn strike(&mut self, court: &mut Court, body: &Body, world: &World, scale: f32) -> bool {
        let axis = heading(body.yaw);
        let mut mask: crate::HitMask = 0;
        let mut closest = None;
        for (i, t) in court.targets.iter().enumerate() {
            if t.hp <= 0.
                || self.hit & (1 << i) != 0
                || t.height() > crate::tempo::MELEE_HEIGHT * scale
            {
                continue;
            }
            let v = delta(t.pos, body.pos);
            if !self.includes(v, axis, scale) {
                continue;
            }
            let distance = v[0].hypot(v[1]);
            let n = (distance / 4.).ceil() as usize;
            if (1..n).any(|j| {
                world.depth(offset(body.pos, v, j as f32 / n as f32), 1., [0., 100.]) > 0.01
            }) {
                continue;
            }
            mask |= 1 << i;
            // Direct hits favour the reticle, then the closer opponent.
            let score = dot(v, axis) / distance.max(0.001);
            let key = (score, -distance);
            if self.hit == 0 && closest.is_none_or(|(best, _)| key > best) {
                closest = Some((key, i));
            }
        }
        let first = self.hit == 0 && mask != 0;
        if let Some((_, i)) = closest {
            self.contact_pos = Some(court.targets[i].pos);
        }
        self.hit |= mask;
        for (i, t) in court.targets.iter_mut().enumerate() {
            if mask & (1 << i) == 0 {
                continue;
            }
            let full = closest.is_some_and(|(_, id)| id == i);
            let damage = DAMAGE[self.step] * if full { 1. } else { SPLASH[self.step] };
            let mut contact = Contact::default();
            // The two hands turn the torso in opposite directions. The
            // slam sends the reaction outwards from the grounded fists.
            let along = match self.step {
                0 => offset(axis, [axis[1], -axis[0]], 0.30),
                1 => offset(axis, [axis[1], -axis[0]], -0.65),
                _ => delta(t.pos, offset(body.pos, axis, OFFSET * scale)),
            };
            let mut blow = Strike::touch(along).from(body.pos);
            blow.heavy = true;
            contact.add(damage, blow);
            t.receive(contact);
            t.primary_fist = full;
        }
        first
    }
}

impl Combo {
    pub(crate) fn press(&mut self) {
        self.queued = true;
    }
    pub(crate) fn active(&self) -> bool {
        self.current.is_some()
    }
    // At e.g. 144 Hz a link can occur between two regular substeps. Spend
    // only the time to the link and pass the remainder to the next attack.
    pub(crate) fn split(&self, dt: f32) -> f32 {
        let Some(s) = &self.current else { return dt };
        let last = if s.returning { RECOVER } else { LENGTH[s.step] };
        dt.min(((last - s.f) / 60.).max(0.000001))
    }
    pub(crate) fn attack(&self) -> Option<(usize, f32)> {
        let swing = self.current.as_ref()?;
        (!swing.returning).then_some((swing.step, swing.f))
    }

    // Let the character travel through the shot as the back foot pushes
    // off. Follow the actual step (including blocked lunges), not WASD.
    pub(crate) fn follow_offset(&self) -> V {
        let Some(s) = &self.current else {
            return [0.; 2];
        };
        if s.returning {
            return [0.; 2];
        }
        let start = START[s.step] + 2.;
        let gain = 0.76 * (1. - ease(s.f, start, LENGTH[s.step] - 1.));
        s.drive.map(|x| x * gain)
    }

    pub(crate) fn lift(&self) -> f32 {
        match self.attack() {
            Some((2, f)) => ease(f, 0., 8.) * (1. - ease(f, 10., 18.)),
            _ => 0.,
        }
    }

    pub(crate) fn contact_age(&self) -> Option<f32> {
        let s = self.current.as_ref()?;
        if s.returning || s.step == 2 {
            return None;
        }
        s.contact_frame.map(|at| s.f - at)
    }
    pub(crate) fn contact(&self) -> Option<(V, f32)> {
        Some((self.current.as_ref()?.contact_pos?, self.contact_age()?))
    }
    fn begin(&mut self, body: &mut Body, input: Input, continuation: bool) {
        let step = self.next;
        let entry = if continuation {
            Entry::Continuation
        } else if body.drop > 0.5 && step == 0 {
            Entry::Running((body.phase * 4.).round() as usize % 4)
        } else {
            Entry::Rest
        };
        // The attack owns the body until it has rejoined idle at the last
        // sampled pose. Never resume the partway-through locomotion clip.
        let (pos, yaw) = (body.pos, body.yaw);
        *body = Body::new();
        body.pos = pos;
        body.yaw = yaw;
        self.current = Some(Swing {
            step,
            f: 0.,
            hit: 0,
            contact_frame: None,
            contact_pos: None,
            drive: [0.; 2],
            impact: None,
            returning: false,
            entry,
        });
        self.audio.swing(step, input.charged);
        self.queued = false;
        self.grace = 0.;
    }

    pub(crate) fn tick(
        &mut self,
        body: &mut Body,
        world: &World,
        court: Option<&mut Court>,
        input: Input,
        casting: bool,
        dt: f32,
    ) -> bool {
        if casting {
            self.queued = false;
            self.next = 0;
            self.grace = 0.;
        }
        let wants = !casting && (self.queued || input.held);
        if self.current.is_none() {
            if !wants {
                self.grace -= dt;
                if self.grace <= 0. {
                    self.next = 0;
                }
                return false;
            }
            self.begin(body, input, false);
        }
        let s = self.current.as_mut().unwrap();
        let k = s.step;
        let before = s.f;
        s.f += dt * 60.;
        let mut drive = 0.;
        if !s.returning {
            let lock = START[k] - 2.;
            if before < lock {
                if let Some(yaw) = input.aim {
                    let change = (yaw - body.yaw + PI).rem_euclid(TAU) - PI;
                    let turn = (lock - before).min(dt * 60.) * 0.49;
                    body.yaw += change.clamp(-turn, turn);
                }
            }
            let step = |f| ease(f, START[k] - 6., START[k] + 2.);
            drive = ADVANCE[k] * (step(s.f) - step(before)) * input.scale;
        }
        let axis = heading(body.yaw);
        // Keep the passive lunge from pushing through a point-blank foe.
        // Intentional WASD movement remains independent of the facing.
        if let Some(court) = court.as_deref() {
            for target in &court.targets {
                if target.hp <= 0. || target.height() > crate::tempo::MELEE_HEIGHT * input.scale {
                    continue;
                }
                let v = delta(target.pos, body.pos);
                let forward = dot(v, axis);
                if forward > 0. && forward * forward >= dot(v, v) * 0.07 {
                    drive = drive.min((forward - 32. * input.scale).max(0.));
                }
            }
        }
        let speed = if input.walk { WALK_SPEED } else { RUN_SPEED };
        let rate = if s.returning {
            SPEED + (1. - SPEED) * ease(s.f, 0., RECOVER)
        } else {
            SPEED
        };
        let distance =
            dt * rate * speed * input.scale / input.direction[0].hypot(input.direction[1]).max(1.);
        let movement = offset(input.direction.map(|v| v * distance), axis, drive);
        let previous = body.pos;
        body.pos = world.move_circle(body.pos, movement, 16., [0., 100.]).pos;
        if drive > 0. {
            let planned = dot(movement, axis) - drive;
            let amount = (dot(delta(body.pos, previous), axis) - planned).clamp(0., drive);
            s.drive = offset(s.drive, axis, amount);
        }
        if s.returning {
            if s.f + EPS >= RECOVER {
                self.current = None;
                if wants {
                    self.begin(body, input, false);
                }
            }
            return true;
        }
        if s.open(before) {
            // Hold the shockwave in world space while the attacker recovers.
            s.impact.get_or_insert(body.pos);
            if let Some(court) = court {
                if s.strike(court, body, world, input.scale) {
                    s.contact_frame = Some(s.f);
                    self.audio.hit(k, input.charged);
                }
            }
        }
        if s.f + EPS >= LENGTH[k] {
            self.next = if casting { 0 } else { (k + 1) % 3 };
            self.grace = RESET;
            if !casting && (self.queued || input.held) {
                self.begin(body, input, true);
            } else if k < 2 {
                s.f = 0.;
                s.returning = true;
            } else {
                self.current = None;
            }
        }
        true
    }
}

// First nine frames differ by entry pose. All six alternates are back
// on the canonical pose before the damage window opens.
pub(super) const NAMES: [&str; 11] = [
    "right",
    "backhand",
    "slam",
    "right-out",
    "backhand-out",
    "run-right",
    "run-right-1",
    "run-right-2",
    "run-right-3",
    "idle-backhand",
    "idle-slam",
];
pub(crate) struct Clips([[usize; 11]; 2]);
impl Clips {
    pub(crate) fn load(assets: &super::Assets) -> Result<Self, String> {
        let mut defs = [[0; 11]; 2];
        for (i, prefix) in ["boran-", "boran-storm-"].iter().enumerate() {
            for (j, name) in NAMES.iter().enumerate() {
                let key = format!("{prefix}{name}");
                defs[i][j] = assets.def(&key).ok_or_else(|| format!("Missing {key}"))?;
            }
        }
        Ok(Self(defs))
    }
}
impl Combo {
    pub(crate) fn impact(&self) -> Option<V> {
        self.current.as_ref()?.impact
    }
    pub(super) fn clip_index(&self) -> Option<usize> {
        let s = self.current.as_ref()?;
        Some(if s.returning {
            s.step + 3
        } else if s.f.round() < 9. {
            match s.entry {
                Entry::Running(q) => 5 + q,
                Entry::Rest if s.step != 0 => 8 + s.step,
                _ => s.step,
            }
        } else {
            s.step
        })
    }

    pub(crate) fn pose(&self, clips: &Clips, charged: bool) -> Option<(usize, f32)> {
        let s = self.current.as_ref()?;
        let i = self.clip_index()?;
        let end = if i < 3 {
            LENGTH[i]
        } else if i < 5 {
            RECOVER
        } else {
            8.
        };
        Some((clips.0[charged as usize][i], s.f / end))
    }
}
