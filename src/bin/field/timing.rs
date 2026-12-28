//! Short reproducible input drills. The measure-* scenes share a fixed
//! world-space camera for side-by-side captures on different builds.
//! Only the spawn and inputs are scripted. Hits, physics, the animation
//! clock and VFX all go through the same advance() as keyboard input.
use super::*;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Drill {
    Run,
    Inferno,
    Fault,
    Lava,
    Mirage,
    Barrage,
    Reach { beyond: bool },
}

impl Field {
    pub(super) fn drill(&self) -> Option<Drill> {
        use Drill::*;
        if !self.scripted {
            return None;
        }
        Some(match self.demo.as_str() {
            "measure-run" => Run,
            "inferno" | "measure-inferno" => Inferno,
            "fault" | "measure-fault" => Fault,
            "measure-lava" => Lava,
            "measure-mirage" => Mirage,
            "measure-barrage" => Barrage,
            "measure-range" => Reach { beyond: false },
            "measure-range-out" => Reach { beyond: true },
            _ => return None,
        })
    }

    pub(super) fn run_drill(&mut self, scene: &mut Scene, assets: &Assets, drill: Drill, dt: f32) {
        use Drill::*;
        let n = self.frames;
        if n == 0 {
            self.position = match drill {
                Run => [HOME[0] - 322., HOME[1] + 36.],
                Inferno => [
                    meadow::TARGETS[1][0] - tempo::inferno::RANGE,
                    meadow::TARGETS[1][1],
                ],
                // Keep both the crown and the full flight clear of the
                // other dummy. No light from simultaneous mouse shots.
                Barrage => [HOME[0] - 202., HOME[1] + 209.],
                Reach { beyond } => {
                    let [x, y] = meadow::TARGETS[1];
                    let gap = tempo::RANGED_REACH + if beyond { 1. } else { 0. };
                    [x + gap + self.combat.opening_lunge(), y]
                }
                _ => [HOME[0] - 345., meadow::TARGETS[0][1]],
            };
            self.yaw = facing([1., 0.]);
            let hero = match drill {
                Fault => Hero::Colossus,
                Mirage => Hero::Kumbaba,
                Reach { .. } => {
                    self.yaw = facing([-1., 0.]);
                    Hero::Scorch
                }
                Barrage => {
                    self.yaw = facing([382., -235.]);
                    Hero::StarBoy
                }
                _ => Hero::Scorch,
            };
            self.select(scene, assets, hero, false);
            if self.demo.starts_with("measure-") {
                self.camera_motion = roster::MotionLevel::Off;
            }
        }
        let mut keys = Keys::default();
        if drill == Run {
            if (18..138).contains(&n) {
                keys.mv = [1., 0.];
            }
            keys.hero.dash = n == 112;
        } else {
            self.combat.target = Some(1);
            keys.primary = n == 18 && matches!(drill, Reach { .. });
            keys.secondary = n == 18 && matches!(drill, Inferno | Fault);
            keys.skills[1] = n == 18 && matches!(drill, Lava | Mirage | Barrage);
        }
        self.advance(scene, assets, &keys, dt);
    }
    pub(super) fn drill_report(&self, drill: Drill) -> bool {
        println!(
            "{} frames={} at={:?} hits={:?}",
            self.demo, self.frames, self.position, self.combat.hits
        );
        match drill {
            Drill::Run => self.position[0] > HOME[0],
            Drill::Barrage => self.combat.hits == [0, 10],
            Drill::Reach { beyond } => {
                self.combat.counts == [1, 0, 0] && self.combat.hits == [0, u32::from(!beyond)]
            }
            _ => self.combat.hits[0] > 0,
        }
    }
}
