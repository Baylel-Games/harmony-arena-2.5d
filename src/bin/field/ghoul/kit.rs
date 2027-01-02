//! Common timing, hit geometry and clips for practice and live matches.
use super::{TAU, V};
// Action IDs are shared with the floor shader and the HUD. The original
// courtyard films still use clips 5 and 6 for their scripted choreography.
pub(crate) const POUNCE: usize = 11;
pub(crate) const SWARM: usize = 12;
pub(crate) const POUNCE_RANGE: f32 = 360.;
pub(crate) const LAND: f32 = 0.22;
pub(crate) const SWARM_RANGE: f32 = 460.;
pub(crate) const WAIL_RADIUS: f32 = 360.;
pub(crate) const LENGTH: [f32; 13] = [
    0., 0.64, 0.64, 0.76, 0.60, 0.82, 2.2, 1.50, 0.78, 2.65, 0.38, 0.38, 0.52,
];
pub(crate) const CLIPS: [&str; 13] = [
    "gh-idle",
    "gh-left",
    "gh-right",
    "gh-call",
    "gh-point",
    "gh-grasp",
    "gh-swarm",
    "gh-sink",
    "gh-jump",
    "gh-scream",
    "gh-hit",
    "gh-jump",
    "gh-point",
];
pub(crate) fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let u = ((x - a) / (b - a)).clamp(0., 1.);
    u * u * (3. - 2. * u)
}
// Shared by the body, ghost silhouettes and trails at their own sample times.
pub(crate) fn swarm_transform(yaw: f32, t: f32) -> (f32, f32) {
    let altitude = 87. * smooth(0.16, 0.56, t) * (1. - smooth(1.72, 2.05, t));
    (altitude, yaw + TAU * 2. * smooth(0.19, 1.99, t))
}
// The baker emits three weight levels at each of twelve stride phases.
pub(crate) fn transition(phase: f32, level: usize, frames: usize) -> f32 {
    debug_assert!((1..=3).contains(&level));
    let phases = frames / 3;
    let frame = (phase * phases as f32).round() as usize % phases * 3 + level - 1;
    frame as f32 / (frames - 1) as f32
}
pub(crate) const GUARD_HP: f32 = 200.;
pub(crate) const RAKE_DAMAGE: f32 = 17.;
pub(crate) fn rake_damage(marked: bool) -> f32 {
    const HUNT_BONUS: f32 = 5.;
    RAKE_DAMAGE + if marked { HUNT_BONUS } else { 0. }
}

pub(crate) const RISE: f32 = 0.72;
pub(crate) const PUNCH: f32 = 0.94;
pub(crate) const CONTACT: f32 = 0.50;
pub(crate) const STRIDE: f32 = 110.;
pub(crate) const PET_RADIUS: f32 = 17.;
pub(crate) const IMP_STRIDE: f32 = 64.;
pub(crate) const IMP_RADIUS: f32 = 14.;
pub(crate) const SWARM_SPEED: f32 = 340.;
#[cfg(all(feature = "ghoul", not(target_arch = "wasm32")))]
pub(crate) const RUSH: f32 = 260.;
pub(crate) const POP: f32 = 0.27;
pub(crate) const FADE: f32 = 0.15;

// Distance along a unit direction at which the two silhouettes first touch.
// A thick step must produce the same victim as several short steps.
pub(crate) fn contact(from: V, direction: V, distance: f32, target: V, radius: f32) -> Option<f32> {
    let v = [target[0] - from[0], target[1] - from[1]];
    let along = v[0] * direction[0] + v[1] * direction[1];
    let across = v[0] * direction[1] - v[1] * direction[0];
    let span = radius * radius - across * across;
    if span < 0. {
        return None;
    }
    let half = span.sqrt();
    (along + half >= 0. && along - half <= distance).then_some((along - half).max(0.))
}
