//! Scorch's grounded combo. Upper-body poses keep the original attack
//! timing. Foot placement runs on distance, on a separate clock.
use super::*;
use std::f32::consts::FRAC_PI_4;
use std::sync::LazyLock;

#[derive(Deserialize)]
struct MotionData {
    stride: f32,
    gait: Vec<Point>,
    // Missing pelvis samples denote a whole-body aerial kick.
    pivots: [Vec<Option<Point>>; 3],
}

static DATA: LazyLock<MotionData> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../../assets/attacks/footwork.json"))
        .expect("baked Scorch footwork")
});

#[derive(Clone)]
pub(super) struct Footwork {
    pub upper: [usize; 3],
    lower: [usize; 4],
    heading: f32,
    pub phase: f32,
    pub travel: f32,
}

impl Footwork {
    pub fn new(def: impl Fn(&str) -> Result<usize, String>) -> Result<Self, String> {
        Ok(Self {
            upper: [
                def("scorch-moving-punch")?,
                def("scorch-moving-kick")?,
                def("scorch-moving-leap")?,
            ],
            lower: [
                def("scorch-footwork-0")?,
                def("scorch-footwork-1")?,
                def("scorch-footwork-2")?,
                def("scorch-footwork-3")?,
            ],
            phase: 0.,
            heading: 0.,
            travel: 0.,
        })
    }

    fn octant(&self, yaw: f32) -> i32 {
        ((self.heading - yaw) / FRAC_PI_4).round() as i32
    }

    pub fn step(&mut self, from: V, to: V, yaw: f32) {
        let d = [to[0] - from[0], to[1] - from[1]];
        self.travel = d[0].hypot(d[1]);
        if self.travel > 0.001 {
            self.heading = facing(d);
            // Reverse the clock, not the current pose. A quick change from
            // forward to backward should keep the same foot on the ground.
            let reverse = (self.octant(yaw) + 1).rem_euclid(8) >= 4;
            let ds = if reverse { -self.travel } else { self.travel };
            self.phase = (self.phase + ds / DATA.stride).rem_euclid(1.);
        } else {
            // Settle into double support when the player stops or hits a wall.
            let planted = (self.phase * 2.).round() * 0.5;
            self.phase = (self.phase + (planted - self.phase).clamp(-STEP * 3., STEP * 3.)).fract();
        }
    }

    // Four baked axes cover eight directions. Turn only the legs for
    // angles between them. The chest stays on the player's firing line.
    fn gait(&self, yaw: f32) -> (usize, f32, usize) {
        let octant = self.octant(yaw);
        let frame = (self.phase * DATA.gait.len() as f32).round() as usize % DATA.gait.len();
        let turn = self.heading - octant as f32 * FRAC_PI_4;
        (self.lower[octant.rem_euclid(4) as usize], turn, frame)
    }

    fn pivot(s: Swing, frame: usize) -> Option<Point> {
        DATA.pivots[s.hit][frame]
    }

    // Grounded frames join at the belt. Carry the whole body into a
    // short hop on the second kick, merging with the airborne finisher.
    pub fn offset(&self, s: Swing, frame: usize, yaw: f32) -> Point {
        if let Some(hip) = Self::pivot(s, frame) {
            let (_, turn, index) = self.gait(yaw);
            let gait = place([0.; 2], turn, &DATA.gait[index]);
            let belt = place([0.; 2], yaw, &hip);
            return std::array::from_fn(|i| gait[i] - belt[i]);
        }
        let lift = if s.hit == 1 {
            let t = ((s.time - 0.37) / 0.38).clamp(0., 1.);
            11. * (PI * t).sin()
        } else {
            10. * (1. - s.time / 0.11).max(0.)
        };
        [0., 0., lift]
    }

    pub fn grounded(&self, s: Swing, frame: usize) -> bool {
        Self::pivot(s, frame).is_some()
    }

    pub fn draw(&self, s: Swing, frame: usize, o: &mut Object, tilt: f32) -> Option<Object> {
        let delta = self.offset(s, frame, o.turn);
        let anchor = o.pos;
        o.pos = [anchor[0] + delta[0], anchor[1] + delta[1]];
        o.alt += delta[2] * tilt.to_radians().cos();
        let hip = Self::pivot(s, frame)?;
        let (def, turn, index) = self.gait(o.turn);
        o.layer_range[0] = 1;
        o.tilt_at = hip[2] / susuki::scene::SLICE_THICK;
        Some(Object {
            def,
            turn,
            pos: anchor,
            phase: index as f32 / DATA.gait.len() as f32,
            speed: 0.,
            motion: Motion::Free,
            ..Default::default()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reversing_a_step_retraces_the_pose_without_swapping_feet() {
        let mut feet = Footwork::new(|_| Ok(0)).unwrap();
        for heading in 0..8 {
            let axis = forward(heading as f32 * FRAC_PI_4);
            let p = axis.map(|v| v * 13.);
            let q = axis.map(|v| v * 14.);
            feet.step([0.; 2], p, 0.);
            let (_, turn, index) = feet.gait(0.);
            feet.step(p, q, 0.);
            feet.step(q, p, 0.);
            let (_, back, pose) = feet.gait(0.);
            assert_eq!(pose, index);
            assert!((turn - back).cos() > 0.999);
        }
    }
}
