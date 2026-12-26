//! Keep the lower gait playing through a moving upper-body animation.
//! Both halves reuse ordinary atlas slices, with no second set of textures.
use super::*;
use susuki::scene::SLICE_THICK;

pub(super) struct Stride {
    pub legs: Object,
    pub pivot: Point,
    pub waist: u16,
}
impl Arena {
    pub(super) fn aimed_stride(&self, pose: Pose) -> Option<Stride> {
        if self.z > 0. || self.mv == O || self.knock.is_some() {
            return None;
        }
        let gait = match pose.id {
            "hunt-fire" | "hunt-aim" | "hunt-raise" | "hunt-reload" => {
                if self.speed < 100. {
                    "hunt-walk"
                } else {
                    "hunt-run"
                }
            }
            "star-twins" | "star-snap" => "star-run",
            "elder-cast1" | "elder-cast2" | "elder-cast3" => "elder-run",
            _ => return None,
        };
        // Backpedal instead of turning the hips all the way away from the aim.
        let backwards = dot(self.mv, polar(self.yaw)) < -0.5;
        let heading = if backwards {
            facing(mul(self.mv, -1.))
        } else {
            facing(self.mv)
        };
        let phase = if backwards {
            1. - self.cycle
        } else {
            self.cycle
        };
        let hips = self.fx.socket(gait, phase, self.feet(), heading, 1., 5);
        let spine = self
            .fx
            .socket(pose.id, pose.u, self.feet(), self.yaw, 1., 5);
        // Keep the low points of the running crossbow out of the lower
        // half, otherwise they appear as floating pixels beneath the rail.
        let belt = if self.hero == Bekonto { -4.5 } else { 1. };
        let cut = |z: f32| ((z + belt) / SLICE_THICK).round() as u16;
        let base = cut(hips[2]);
        let waist = cut(spine[2]);
        let mut legs = self.fx.pose(gait, phase, self.feet(), heading, 1.);
        legs.layer_range = [0, base + 1];
        legs.tint = self.tint;
        legs.flash = self.hurt * 2.7;
        legs.opacity = self.alpha;
        let pivot = pt(
            add(self.p, sub(xy(hips), xy(spine))),
            (base as f32 - waist as f32) * SLICE_THICK,
        );
        Some(Stride { legs, pivot, waist })
    }
}
