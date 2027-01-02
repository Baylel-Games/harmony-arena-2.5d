//! Keep the lower gait playing through a moving upper-body animation.
//! The Wind Dancer's sweeping wand can pass below the belt. Her two
//! independently baked layers overlap in Z so the tip stays attached.
use super::*;
use susuki::scene::SLICE_THICK;

pub(super) struct Stride {
    pub legs: Object,
    pub pivot: Point,
    pub waist: u16,
    pub split: Option<Split>,
}

pub(super) struct Split {
    pub upper: &'static str,
    pub gait: &'static str,
    pub phase: f32,
}
impl Arena {
    pub(super) fn split_cast(&self) -> bool {
        self.mv != O || self.z > 0.
    }

    // Atlas frames cannot be cross-faded without a double silhouette.
    // These are actual intermediate poses evaluated at the current foot
    // phase. Simulation, hit detection and direction changes stay immediate.
    pub(super) fn blend_stride(&mut self) {
        if self.hero == Ghoul {
            self.run_weight = if self.pose.is_some_and(|p| self.moving_rake(p)) {
                1.
            } else if self.z > 0. || self.knock.is_some() || self.pose.is_some() {
                0.
            } else if self.mv == O {
                (self.run_weight - STEP / 0.17).max(0.)
            } else {
                (self.run_weight + STEP / 0.14).min(1.)
            };
            return;
        }
        if self.hero != Saya {
            return;
        }
        if self.z > 0. || self.knock.is_some() || self.speed < 100. {
            self.run_weight = 0.;
        } else if let Some(p) = self.pose {
            self.run_weight = if self.aimed_stride(p).is_some() {
                1.
            } else {
                0.
            };
        } else if self.mv == O {
            self.run_weight = (self.run_weight - STEP / 0.091).max(0.);
        } else {
            self.run_weight = (self.run_weight + STEP / 0.091).min(1.);
        }
    }

    pub(super) fn stride_transition(&self) -> Option<Pose> {
        if self.hero == Ghoul && self.z <= 0. && self.knock.is_none() {
            let level = (self.run_weight * 4.).round() as usize;
            if (1..=3).contains(&level) {
                return Some(Pose {
                    id: if self.speed < 100. { "gh-walk-ease" } else { "gh-run-ease" },
                    u: crate::ghoul_kit::transition(self.cycle, level, 36),
                });
            }
        }
        if self.z > 0. || self.speed < 100. || self.knock.is_some() {
            return None;
        }
        let id = match self.hero {
            Saya => "saya-stride",
            _ => return None,
        };
        // art/rig/perform.mjs emits four rows of sixteen stride phases.
        if self.run_weight <= 0. || self.run_weight >= 1. {
            return None;
        }
        let row = ((self.run_weight * 5.).round() as usize).clamp(1, 4);
        let phase = (self.cycle * 16.).round() as usize % 16;
        Some(Pose {
            id,
            u: ((row - 1) * 16 + phase) as f32 / 63.,
        })
    }

    pub(super) fn aimed_stride(&self, pose: Pose) -> Option<Stride> {
        if self.hero == Ghoul {
            return self.ghoul_stride(pose);
        }
        if self.hero == Varek {
            return self.varek_stride(pose);
        }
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
            "saya-throw" => {
                if self.speed < 100. {
                    "saya-walk"
                } else {
                    "saya-run"
                }
            }
            id if id.starts_with("wind-") && id.ends_with("-upper") => {
                if self.speed < 100. || id == "wind-tempest-upper" {
                    "wind-walk-feet"
                } else {
                    "wind-run-feet"
                }
            }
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
        let cut = |z: f32| ((z - self.z + belt) / SLICE_THICK).round() as u16;
        let base = cut(hips[2]);
        let waist = cut(spine[2]);
        let mut legs = self.fx.pose(gait, phase, self.feet(), heading, 1.);
        if self.hero != WindDancer {
            legs.layer_range = [0, base + 1];
        }
        legs.tint = self.tint;
        legs.flash = self.hurt * 2.7;
        legs.opacity = self.alpha;
        let rise = (base as f32 - waist as f32) * SLICE_THICK;
        let pivot = pt(add(self.p, sub(xy(hips), xy(spine))), self.z + rise);
        Some(Stride {
            legs,
            pivot,
            waist: if self.hero == WindDancer { 0 } else { waist },
            split: None,
        })
    }

    fn moving_rake(&self, pose: Pose) -> bool {
        self.z <= 0. && self.knock.is_none() && self.vel != O
            && matches!(pose.id, "gh-left" | "gh-right")
    }

    pub(super) fn ghoul_step_height(&self, pose: Pose) -> f32 {
        if !self.moving_rake(pose) {
            return self.z;
        }
        // The feet pass under the body twice per cycle. Keep claws and
        // lighting on the same small rise as the chest between footfalls.
        let lift = if self.speed < 100. { 0.8 } else { 2. };
        self.z + lift * (0.5 - 0.5 * ((self.cycle - 0.15) * TAU * 2.).cos())
    }

    fn ghoul_stride(&self, pose: Pose) -> Option<Stride> {
        if !self.moving_rake(pose) {
            return None;
        }
        let upper = if pose.id == "gh-left" { "gh-left-upper" } else { "gh-right-upper" };
        let gait = if self.speed < 100. { "gh-legs-walk" } else { "gh-legs-run" };
        let backward = dot(dir(self.vel), polar(self.yaw)) < -0.5;
        let turn = facing(if backward { mul(self.vel, -1.) } else { self.vel });
        let phase = self.cycle;
        let mut legs = self.fx.pose(gait, phase, self.feet(), turn, 1.);
        legs.tint = self.tint;
        legs.opacity = self.alpha;
        legs.flash = self.hurt * 2.7;
        Some(Stride {
            legs,
            pivot: pt(self.p, self.ghoul_step_height(pose)),
            waist: 0,
            split: Some(Split { upper, gait, phase }),
        })
    }

    fn lash_heading(&self) -> (i32, f32) {
        let quarter = PI * 0.25;
        let motion = facing(self.mv);
        let turn = ((motion - self.yaw) / quarter).round();
        ((turn as i32).rem_euclid(8), motion - turn * quarter)
    }

    pub(super) fn stride_advance(&self, distance: f32, ordinary: f32) -> f32 {
        if self.hero == Ghoul && self.pose.is_some_and(|p| self.moving_rake(p))
            && dot(dir(self.vel), polar(self.yaw)) < -0.5
        {
            return -distance / ordinary;
        }
        if self.hero == Varek
            && self.mv != O
            && self.pose.is_some_and(|p| Self::whip_top(p.id).is_some())
        {
            // Reverse the clock, not the pose, on a retreat. Four planted
            // gaits give eight directions without twisting the firing arm.
            let sign = if matches!(self.lash_heading().0, 3..=6) {
                -1.
            } else {
                1.
            };
            sign * distance / 56.
        } else {
            distance / ordinary
        }
    }

    fn whip_top(id: &str) -> Option<&'static str> {
        Some(match id {
            "varek-swing" => "varek-swing-upper",
            "varek-rest1" => "varek-rest1-upper",
            "varek-rest2" => "varek-rest2-upper",
            "varek-lead2" => "varek-lead2-upper",
            "varek-lead3" => "varek-lead3-upper",
            _ => return None,
        })
    }

    fn varek_stride(&self, pose: Pose) -> Option<Stride> {
        if self.knock.is_some() {
            return None;
        }
        let airborne = self.z > 0.;
        let (upper, gait, phase, turn) = if airborne {
            let top = match pose.id {
                "varek-water-toss" => "varek-water-toss-upper",
                "varek-water-cut" => "varek-water-cut-upper",
                _ => return None,
            };
            let duration = if self.jump_used { 1.13 } else { 0.82 };
            (
                top,
                "varek-air-legs",
                sat(self.air_time / duration),
                self.yaw,
            )
        } else {
            if self.mv == O {
                return None;
            }
            let (axis, turn) = self.lash_heading();
            let gait = match axis % 4 {
                0 => "varek-step-0",
                1 => "varek-step-1",
                2 => "varek-step-2",
                _ => "varek-step--1",
            };
            (Self::whip_top(pose.id)?, gait, self.cycle, turn)
        };
        // The elbow, long coat and handle dip well below the waist. They
        // stay on the upper stack, so a low sweep never clips the hand.
        let spine = self
            .fx
            .socket(pose.id, pose.u, self.feet(), self.yaw, self.scale, 5);
        let hip = self
            .fx
            .socket(gait, phase, self.feet(), turn, self.scale, 5);
        let shift: Point = std::array::from_fn(|i| hip[i] - spine[i]);
        let mut pivot = self.feet();
        let mut origin = pivot;
        for i in 0..3 {
            if airborne {
                origin[i] -= shift[i];
            } else {
                pivot[i] += shift[i];
            }
        }
        let mut legs = self.fx.pose(gait, phase, origin, turn, self.scale);
        legs.tint = self.tint;
        legs.opacity = self.alpha;
        legs.flash = self.hurt * 2.7;
        Some(Stride {
            legs,
            pivot,
            waist: 0,
            split: Some(Split { upper, gait, phase }),
        })
    }
}
