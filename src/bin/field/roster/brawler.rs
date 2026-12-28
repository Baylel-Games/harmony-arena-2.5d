//! Base fist geometry and locomotion shared by Silver Storm and Colossus.
use super::{dot, offset, V};

pub(crate) const WALK_SPEED: f32 = 68.;
pub(crate) const RUN_SPEED: f32 = 220.;
pub(crate) const SPEED: f32 = 0.45;
pub(crate) const ADVANCE: [f32; 3] = [18., 20., 12.];
pub(crate) const AREA_SCALE: f32 = 1.20;
pub(crate) const REACH: [f32; 2] = [126. * AREA_SCALE, 132. * AREA_SCALE];
pub(crate) const ARC: [f32; 2] = [145., 155.];
pub(crate) const OFFSET: f32 = 40. * AREA_SCALE;
pub(crate) const RADIUS: f32 = 114. * AREA_SCALE;

// All three shapes test the opponent's centre. No extra body allowance.
pub(crate) fn includes(step: usize, delta: V, axis: V, scale: f32) -> bool {
    const EPS: f32 = 0.0001;
    if step == 2 {
        let d = offset(delta, axis, -OFFSET * scale);
        return dot(d, d) <= (RADIUS * scale + EPS).powi(2);
    }
    let length = delta[0].hypot(delta[1]);
    let half = 0.5 * ARC[step].to_radians();
    length <= REACH[step] * scale + EPS && dot(delta, axis) + EPS >= length * half.cos()
}
