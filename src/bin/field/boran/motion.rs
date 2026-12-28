use super::*;

// Keep in step with art/boran/motion.mjs. A stride contains two footfalls.
const WALK_STRIDE: f32 = 68.;
const RUN_STRIDE: f32 = 132.;
pub(crate) use crate::roster::brawler::{RUN_SPEED, WALK_SPEED};
const LOWER: f32 = 14. / 60.;
const SETTLE: f32 = 12. / 60.;
const BRAKE: f32 = 17. / 60.;
const CHANGE: f32 = 15. / 60.;
const WALK_ENTRY: f32 = 0.25;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Clip {
    Idle,
    Walk,
    Run,
    Drop,
    Settle,
    Brake,
    Bound,
    Rise,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Study {
    Loop,
    Idle,
    Walk,
    Run,
    Compare,
    Forms,
    Storm,
    Blast,
    Combo,
    Clap,
    Leap,
    Cry,
}

#[derive(Clone)]
pub(crate) struct Body {
    pub(crate) pos: V,
    pub(crate) yaw: f32,
    pub(crate) phase: f32,
    pub(crate) drop: f32,
    clip: Clip,
    speed: f32,
    quarter: u8,
}

impl Body {
    pub(crate) fn new() -> Self {
        Self {
            pos: HOME,
            yaw: 0.,
            phase: 0.,
            drop: 0.,
            clip: Clip::Idle,
            speed: 0.,
            quarter: 1,
        }
    }

    pub(crate) fn pose(&self) -> (Clip, f32) {
        // Each transition atlas concatenates four closed, non-looping clips.
        let segment = |n: f32| (self.quarter as f32 * n + self.phase * (n - 1.)) / (4. * n - 1.);
        (
            self.clip,
            match self.clip {
                Clip::Drop => self.drop,
                Clip::Settle => segment(13.),
                Clip::Brake => segment(18.),
                Clip::Bound | Clip::Rise => segment(16.),
                _ => self.phase,
            },
        )
    }

    pub(crate) fn advance(&mut self, world: &World, direction: V, walking: bool, dt: f32) {
        self.stride(world, direction, walking, dt, 1.);
    }

    pub(crate) fn stride(
        &mut self,
        world: &World,
        direction: V,
        walking: bool,
        dt: f32,
        scale: f32,
    ) {
        let moving = direction[0].hypot(direction[1]) > 0.08;
        if moving {
            let delta = (facing(direction) - self.yaw + PI).rem_euclid(TAU) - PI;
            self.yaw = (self.yaw + delta.clamp(-dt * 16., dt * 16.)).rem_euclid(TAU);
        }
        let running = moving && !walking;
        let walk = moving && walking;
        if self.clip == Clip::Idle && moving {
            self.quarter = 1;
            self.phase = if walk { 1. } else { 0. };
            self.clip = if walk { Clip::Settle } else { Clip::Drop };
        }
        let target = match self.clip {
            Clip::Run if moving => RUN_SPEED,
            Clip::Drop if running => RUN_SPEED * self.drop.powi(3),
            Clip::Walk if moving => WALK_SPEED,
            Clip::Bound | Clip::Rise if moving => WALK_SPEED + (RUN_SPEED - WALK_SPEED) * self.drop,
            Clip::Settle if walk => WALK_SPEED * (1. - self.phase),
            _ => 0.,
        };
        let accel = if self.drop > 0. { 2300. } else { 575. };
        self.speed += (target - self.speed).clamp(-accel * dt, accel * dt);
        let delta = [-self.yaw.sin(), self.yaw.cos()].map(|v| v * self.speed * dt * scale);
        let next = world.move_circle(self.pos, delta, 16., [0., 100.]).pos;
        let ds = (next[0] - self.pos[0]).hypot(next[1] - self.pos[1]) / scale;
        self.pos = next;
        match self.clip {
            Clip::Idle => self.phase = (self.phase + dt / 4.).fract(),
            Clip::Drop => {
                self.drop =
                    (self.drop + if running { dt / LOWER } else { -dt / LOWER }).clamp(0., 1.);
                if self.drop == 1. || self.drop == 0. {
                    self.clip = if running { Clip::Run } else { Clip::Idle };
                    self.phase = 0.;
                }
            }
            Clip::Run | Clip::Walk => {
                let run = self.clip == Clip::Run;
                let stride = if run { RUN_STRIDE } else { WALK_STRIDE };
                if (run && running) || (!run && walk) {
                    self.phase = (self.phase + ds / stride).fract();
                } else {
                    // Transfer onto the next support pose, at most 1/4 stride away.
                    let q = (self.phase * 4.).ceil();
                    let step = if moving {
                        (ds / stride).max(dt)
                    } else {
                        dt * 2.35
                    };
                    self.phase = (self.phase + step).min(q / 4.);
                    if self.phase >= q / 4. {
                        self.quarter = q as u8 % 4;
                        self.phase = 0.;
                        self.clip = match (run, moving) {
                            (true, true) => Clip::Rise,
                            (false, true) => Clip::Bound,
                            (true, false) => Clip::Brake,
                            (false, false) => Clip::Settle,
                        };
                    }
                }
            }
            Clip::Bound | Clip::Rise => {
                let bound = self.clip == Clip::Bound;
                let forward = if moving {
                    bound == running
                } else {
                    self.phase >= 0.5
                };
                let step = dt / CHANGE;
                self.phase = (self.phase + if forward { step } else { -step }).clamp(0., 1.);
                self.drop = ease(if bound { self.phase } else { 1. - self.phase }, 0., 1.);
                if self.phase == 1. || self.phase == 0. {
                    if self.phase == 1. {
                        self.quarter = (self.quarter + 1) % 4;
                    }
                    self.clip = if self.drop == 1. {
                        Clip::Run
                    } else {
                        Clip::Walk
                    };
                    self.phase = self.quarter as f32 / 4.;
                }
            }
            Clip::Settle | Clip::Brake => {
                let run = self.clip == Clip::Brake;
                let resume = if run { running } else { walk };
                let step = dt / if run { BRAKE } else { SETTLE };
                self.phase = (self.phase + if resume { -step } else { step }).clamp(0., 1.);
                if run {
                    self.drop = 1. - self.phase;
                }
                if self.phase == 1. {
                    self.clip = Clip::Idle;
                    self.phase = 0.;
                } else if self.phase == 0. {
                    self.clip = if run { Clip::Run } else { Clip::Walk };
                    self.phase = self.quarter as f32 / 4.;
                }
            }
        }
    }
}

pub(crate) fn ease(t: f32, start: f32, end: f32) -> f32 {
    let x = ((t - start) / (end - start)).clamp(0., 1.);
    x * x * (3. - 2. * x)
}

impl Study {
    pub(crate) fn seconds(self) -> f64 {
        match self {
            Self::Loop => 16.,
            Self::Storm => 20.,
            Self::Blast => 4.5,
            Self::Combo => 10.,
            Self::Clap => 8.,
            Self::Leap | Self::Cry => 9.,
            Self::Run => 3.6,
            _ => 4.,
        }
    }

    pub(crate) fn sample(self, time: f32) -> (Body, f32, f32) {
        let mut b = Body::new();
        if self != Self::Loop {
            let (distance, stride) = match self {
                Self::Idle
                | Self::Compare
                | Self::Forms
                | Self::Storm
                | Self::Blast
                | Self::Combo
                | Self::Clap
                | Self::Cry
                | Self::Leap => {
                    b.phase = (time / 4.).fract();
                    return (b, 0., 0.);
                }
                Self::Run => {
                    b.clip = Clip::Run;
                    b.drop = 1.;
                    (time * RUN_SPEED, RUN_STRIDE)
                }
                Self::Walk => {
                    b.clip = Clip::Walk;
                    (time * WALK_SPEED, WALK_STRIDE)
                }
                Self::Loop => unreachable!(),
            };
            b.phase = (distance / stride).fract();
            b.pos[1] += distance
                - self.seconds() as f32
                    * 0.5
                    * stride
                    * if self == Self::Run {
                        RUN_SPEED / RUN_STRIDE
                    } else {
                        1.
                    };
            let low = b.drop;
            return (b, 0., low);
        }

        // The circular pass changes gait without losing forward momentum.
        // Integrate the same cubic speed curve used for manual controls.
        const START: f32 = 465. / 60.;
        const STOP: f32 = 681. / 60.;
        const END: f32 = 753. / 60.;
        const CHANGE_DIST: f32 = CHANGE * (WALK_SPEED + RUN_SPEED) * 0.5;
        const WALKED: f32 = WALK_STRIDE * 3.5;
        const LAP: f32 = WALKED + 2. * CHANGE_DIST + 6. * RUN_STRIDE + 0.75 * WALK_STRIDE;
        let ramp = |u: f32| {
            CHANGE * (WALK_SPEED * u + (RUN_SPEED - WALK_SPEED) * u.powi(3) * (1. - 0.5 * u))
        };
        let t = time.rem_euclid(16.);
        let distance = if t < 4. - SETTLE {
            b.phase = t / (4. - SETTLE);
            0.
        } else if t < 4. {
            b.clip = Clip::Settle;
            b.phase = (4. - t) / SETTLE;
            0.
        } else if t < START - CHANGE {
            b.clip = Clip::Walk;
            let strides = t - 4.;
            b.phase = (WALK_ENTRY + strides).fract();
            strides * WALK_STRIDE
        } else if t < START {
            b.clip = Clip::Bound;
            b.quarter = 3;
            b.phase = 1. - (START - t) / CHANGE;
            b.drop = ease(b.phase, 0., 1.);
            WALKED + ramp(b.phase)
        } else if t < STOP {
            b.clip = Clip::Run;
            b.drop = 1.;
            let d = (t - START) * RUN_SPEED;
            b.phase = (d / RUN_STRIDE).fract();
            WALKED + CHANGE_DIST + d
        } else if t < STOP + CHANGE {
            b.clip = Clip::Rise;
            b.quarter = 0;
            b.phase = (t - STOP) / CHANGE;
            b.drop = 1. - ease(b.phase, 0., 1.);
            LAP - 0.75 * WALK_STRIDE - ramp(1. - b.phase)
        } else if t < END - SETTLE {
            b.clip = Clip::Walk;
            let left = END - SETTLE - t;
            b.phase = 1. - left;
            LAP - left * WALK_SPEED
        } else if t < END {
            b.clip = Clip::Settle;
            b.quarter = 0;
            b.phase = 1. - (END - t) / SETTLE;
            LAP
        } else {
            b.phase = (t - END) / (16. - END);
            LAP
        };
        // Keep the camera turn continuous, but evaluate the lap seam at
        // exactly zero radians so the last planted pose has no position drift.
        b.yaw = TAU * (distance / LAP);
        let heading = b.yaw.rem_euclid(TAU);
        b.pos = [
            HOME[0] + LAP / TAU * heading.cos(),
            HOME[1] + LAP / TAU * heading.sin(),
        ];
        let angle = 0.70 - 1.38 * ease(t, 0., 4.) - 0.89 * ease(t, 4.5, 6.6)
            + 1.12 * ease(t, 9.4, 11.8)
            + 1.15 * ease(t, 12.1, 16.)
            - b.yaw;
        let low = ease(t, 7.2, 8.3) * (1. - ease(t, 10.95, 11.88));
        (b, angle, low)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loop_touches_down_before_galloping_and_closes_at_rest() {
        for (frame, clip) in [
            (0, Clip::Idle),
            (240, Clip::Walk),
            (450, Clip::Bound),
            (465, Clip::Run),
            (681, Clip::Rise),
            (697, Clip::Walk),
            (742, Clip::Settle),
            (753, Clip::Idle),
        ] {
            assert_eq!(Study::Loop.sample(frame as f32 / 60.).0.clip, clip);
        }
        let (first, angle, _) = Study::Loop.sample(0.);
        let (last, end, _) = Study::Loop.sample(15.999);
        assert_eq!(first.pos, last.pos);
        assert!((end + TAU - angle).abs() < 0.001);
    }

    #[test]
    fn isolated_gaits_follow_distance() {
        for (study, seconds, stride) in [
            (Study::Walk, 1., WALK_STRIDE),
            (Study::Run, 0.6, RUN_STRIDE),
        ] {
            let start = study.sample(0.).0;
            let mid = study.sample(seconds / 2.).0;
            assert!((mid.pos[1] - start.pos[1] - stride / 2.).abs() < 0.001);
            assert!((mid.phase - 0.5).abs() < 0.001);
        }
    }

    #[test]
    fn changing_gait_keeps_moving_from_each_support_pose() {
        let world = meadow::court_bounds(Vec::new(), []);
        for quarter in 0..4 {
            for walking in [true, false] {
                let mut b = Body::new();
                b.clip = if walking { Clip::Run } else { Clip::Walk };
                b.phase = quarter as f32 / 4.;
                b.speed = if walking { RUN_SPEED } else { WALK_SPEED };
                b.drop = if walking { 1. } else { 0. };
                let transition = if walking { Clip::Rise } else { Clip::Bound };
                let dest = if walking { Clip::Walk } else { Clip::Run };
                for _ in 0..(0.35 / STEP) as usize {
                    let y = b.pos[1];
                    b.advance(&world, [0., 1.], walking, STEP);
                    assert!(b.pos[1] > y && (b.clip == transition || b.clip == dest));
                    assert!(b.speed >= WALK_SPEED - 0.01);
                }
                assert_eq!(b.clip, dest);
            }
        }
    }

    #[test]
    fn releasing_run_lands_and_returns_to_idle() {
        let world = meadow::court_bounds(Vec::new(), []);
        let mut b = Body::new();
        for _ in 0..60 {
            b.advance(&world, [0., 1.], false, STEP);
        }
        assert_eq!(b.clip, Clip::Run);
        for _ in 0..60 {
            b.advance(&world, [0., 0.], false, STEP);
        }
        assert_eq!(b.clip, Clip::Idle);
        assert_eq!(b.drop, 0.);
    }
}
