//! Harmony Arena distances are in centimetres. The court is a compressed
//! overhead view: use the visible body for footwork, a shorter ruler for
//! long travel. Seconds, montage notifies and reloads stay in real time.
//! Apply a ruler to both distance and speed, never to the simulation clock.

/// A standing 180 cm capsule occupies about 72 units in the playable stack.
pub const fn body(cm: f32) -> f32 {
    cm * 0.40
}

// Heights use the same vertical units as the fighters' feet. Use a skill's
// own reach for taller effects, airborne moves and projectiles.
pub const FLOOR_HEIGHT: f32 = 24.;
pub const MELEE_HEIGHT: f32 = 80.;

/// Half a screen is roughly 18 m at 800x450. This is also the conversion
/// for an attack's lateral reach and the art that shows that reach.
pub const fn court(cm: f32) -> f32 {
    cm * 0.225
}

/// Horizontal reach from the caster's feet at release. Only basic attacks
/// use the shorter range. Neither distance affects missile speed or area.
pub const RANGED_REACH: f32 = court(2000.);
pub const SKILL_REACH: f32 = RANGED_REACH * 1.5;

/// Persistent radial fields surround the player on *both* sides. Leave
/// room to read their far edge as well as the hero and the HUD.
pub const fn area(cm: f32) -> f32 {
    cm * 0.16
}

/// A pitched airborne path loses some horizontal travel in projection.
/// Scale its speed with its length to keep the original transfer time.
pub const fn air(cm: f32) -> f32 {
    cm * 0.14
}

pub const RUN: f32 = body(600.);
pub const WALK: f32 = 63.;
pub const GROUND_ACCEL: f32 = RUN / 0.115;
pub const BRAKE: f32 = RUN / 0.085;

/// SwordAbilityComponent::BufferTime. One recent press can bridge a
/// recovery window. Reading it never extends its lifetime.
pub const BUFFER_TIME: f32 = 0.25;
/// Only a grounded jump can be held through a recovery. Never replay a
/// mid-air press as a jet, charged leap or a second jump.
pub const JUMP_BUFFER: f32 = 0.12;
#[derive(Clone)]
pub struct InputBuffer<T> {
    pending: Option<T>,
    left: f32,
}

impl<T> Default for InputBuffer<T> {
    fn default() -> Self {
        Self {
            pending: None,
            left: 0.,
        }
    }
}

impl<T: Copy> InputBuffer<T> {
    pub fn press(&mut self, value: T) {
        self.press_for(value, BUFFER_TIME);
    }
    pub fn press_for(&mut self, value: T, seconds: f32) {
        self.pending = Some(value);
        self.left = seconds;
    }
    pub fn clear(&mut self) {
        self.pending = None;
    }
    pub fn tick(&mut self) -> Option<T> {
        let value = self.pending?;
        self.left -= super::STEP;
        if self.left < -0.00001 {
            self.clear();
        }
        Some(value)
    }
}

pub const FLAME_DASH: f32 = court(805.);
pub const JET: f32 = court(1450.);
pub const METEOR_RADIUS: f32 = court(300.) * 1.20;
const FIRE_BASE: f32 = court(3500. * 1.35);
pub const FIRE_SPEED: f32 = FIRE_BASE * 1.15 * 1.30;
pub const VOLLEY_SPEED: f32 = FIRE_BASE * 1.10 * 1.25;
pub const GIANT_SPEED: f32 = FIRE_BASE * 0.74 * 1.35;

/// The wave's first step already includes its offset from Scorch's feet.
pub mod lava {
    use super::court;
    pub const OFFSET: f32 = court(120.);
    pub const START: f32 = OFFSET + court(80.);
    // Speed up the wave after release without accelerating the cast or Mirage.
    pub const SPEED: f32 = court(850. * 1.25) * super::super::E_RATE * 1.25;
    pub const RANGE: f32 = super::SKILL_REACH;
    pub const HALF_WIDTH: f32 = court(600.) * 0.5;
    pub const SPIKE: [f32; 2] = [court(180.), court(220.)];
}

/// SwordInfernoFist.h. One advancing section, no damaging tail. Use the
/// same smooth expansion for the projectile, ground marks and damage.
pub mod inferno {
    use super::court;
    pub const SPEED: f32 = court(4300.);
    pub const RANGE: f32 = super::SKILL_REACH;
    pub const NOSE: f32 = court(118.);
    pub const TRAVEL: f32 = RANGE - NOSE;
    pub const OPEN: f32 = court(980.);
    pub const SECOND: f32 = TRAVEL;
    pub const AFTERGLOW: f32 = 0.55;

    pub fn expansion(distance: f32) -> f32 {
        let u = (distance / OPEN).clamp(0., 1.);
        u * u * (3. - 2. * u)
    }

    pub fn radius(distance: f32) -> f32 {
        court(94. + (420. - 94.) * expansion(distance))
    }

    /// Project the target's cylinder into punch space. The cross-section
    /// widens *during* a step. Taking only the radius at its end would hit
    /// opponents behind the growing edge; sampling only the centre can miss
    /// a legitimate graze. Minimise distance over the overlapping interval.
    pub fn crosses(before: f32, next: f32, along: f32, side: f32, body: f32) -> bool {
        let mut a = before.max(along - body);
        let mut b = next.min(along + body);
        if a > b || side.abs() > radius(b) + body {
            return false;
        }
        let separation =
            |d: f32| ((along - d) / body).powi(2) + (side / (radius(d) + body)).powi(2);
        let station = along.clamp(a, b);
        if separation(station) <= 1. {
            return true;
        }
        if station >= OPEN || station >= b {
            return false;
        }
        a = station;
        for _ in 0..8 {
            let third = (b - a) / 3.;
            if separation(a + third) < separation(b - third) {
                b -= third;
            } else {
                a += third;
            }
        }
        separation((a + b) * 0.5) <= 1.
    }
}

/// Fault Line keeps its row cadence and width over the shorter path.
pub mod fault {
    use super::court;
    pub const FIRST: f32 = court(82.);
    pub const RANGE: f32 = court(3032. * 1.5);
    pub const LAUNCH_CM: f32 = 3900.;
    pub const HALF_WIDTH: f32 = court(600.);
    pub const FINISH: f32 = court(850.);
    pub const ROWS: usize = 1 + 15;
    pub const SPACING: f32 = (RANGE - FIRST) / (ROWS - 1) as f32;
    pub const INTERVAL: f32 = 0.072 / 3.;
    pub const RISE: f32 = 0.046;
    pub const CREST: f32 = 0.203;
    pub const CONTACT: f32 = RISE + (CREST - RISE) / 3.;
    pub const AFTERMATH: f32 = 4.8;
}
