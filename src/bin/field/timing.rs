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
            _ => return None,
        })
    }

    pub(super) fn run_drill(&mut self, scene: &mut Scene, assets: &Assets, drill: Drill, dt: f32) {
        use Drill::*;
        let n = self.frames;
        if n == 0 {
            self.position = match drill {
                Run => [HOME[0] - 322., HOME[1] + 36.],
                _ => [HOME[0] - 345., meadow::TARGETS[0][1]],
            };
            self.yaw = facing([1., 0.]);
            let hero = match drill {
                Fault => Hero::Colossus,
                Mirage => Hero::Kumbaba,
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
            keys.secondary = n == 18 && matches!(drill, Inferno | Fault);
            keys.skills[1] = n == 18 && matches!(drill, Lava | Mirage);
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
            _ => self.combat.hits[0] > 0,
        }
    }
}
