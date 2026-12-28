//! One downward strike per jump. The ground under Varek is the anchor.
use super::*;

const STRIKE: f32 = 8.;

#[derive(Clone, Copy, Default)]
pub(super) struct Flight {
    pub(super) from: Point,
    pub(super) feet: Point,
    pub(super) dive_height: f32,
}

impl Hunter {
    pub(super) fn begin_vault(&mut self, a: &mut Arena) {
        let from = a
            .whip
            .as_ref()
            .map_or_else(|| raise(a.feet(), 18.), |w| w.head());
        self.cast = Some(Cast {
            kind: Vault,
            f: 0.,
            start: a.p,
            axis: a.aim,
            goal: a.p,
            target: None,
            regrip: false,
            hit: false,
            flight: Flight {
                from,
                feet: a.feet(),
                dive_height: 0.,
            },
        });
        self.paused = None;
        self.buffered = 0.;
        a.jump_used = true;
        a.casts.clear();
        a.uses[JUMP] += 1;
        a.say("VAULT");
    }

    pub(super) fn advance_vault(&self, a: &mut Arena, c: &mut Cast) -> f32 {
        a.walk(1., false);
        if c.f <= STRIKE {
            c.goal = a.p;
        }
        if c.f == STRIKE {
            // At unchanged gravity, rise is proportional to launch speed squared.
            // A late press may touch down during the wind-up. The boost
            // still spends the double jump until the next landing.
            a.jump_used = true;
            c.hit = true;
            a.vz = 340. * 2.5_f32.sqrt();
            a.air_time = 0.;
            a.land = 0.;
            a.say("VAULT   REBOUND");
        }
        26.
    }
}
