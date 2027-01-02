//! Heart of Winter runs on the fixed clock, including during leap and roll.
use super::*;

const DURATION: f32 = 4.;
const BURST_SLOW: f32 = 1.;

#[derive(Clone, Default)]
pub(super) struct Heart {
    pub(super) ticks: u16,
}

impl Heart {
    pub(super) fn start(a: &mut Arena) -> Self {
        a.shield = a.level_bonus.apply(a.value(E));
        for t in &mut a.foes {
            t.clear_frost();
        }
        a.fx.shock(a.p, STORM_RADIUS, ICE, 0.24);
        Self::default()
    }
    pub(super) fn strength(&self) -> f32 {
        0.24 + 0.76 * smooth(self.age() / 0.26)
    }
    fn age(&self) -> f32 {
        f32::from(self.ticks) * STEP
    }
    fn inside(a: &Arena, t: &Dummy) -> bool {
        !t.structure && dist(a.p, t.p).hypot(a.z - t.z) <= STORM_RADIUS && a.clear(a.p, t.p)
    }
}

impl Ice {
    pub(in crate::roster) fn winter_remaining(&self) -> f32 {
        self.winter.as_ref().map_or(0., |w| DURATION - w.age())
    }
    // A three-beat finisher can mark each target once, even if it is only
    // caught by the final beat. Contact rollback also rolls the mark back.
    pub(super) fn add_frost(&self, a: &mut Arena, slot: usize) {
        let t = &mut a.foes[slot];
        // Use the swing's serial, so an evade during the next windup
        // can't put a completed swing's "already hit" flag back in place.
        if self.winter_live() && !t.structure && t.frost_swing != a.uses[L] {
            t.frost_swing = a.uses[L];
            t.frost = (t.frost + 1).min(3);
        }
    }

    pub(super) fn shatter(&mut self, a: &mut Arena) {
        if self.winter.take().is_none() {
            return;
        }
        self.shatters += 1;
        a.shield = 0.;
        a.say("WINTER SHATTER");
        for i in 0..a.foes.len() {
            let stacks = a.foes[i].frost;
            a.foes[i].clear_frost();
            if !Heart::inside(a, &a.foes[i]) {
                continue;
            }
            let t = &mut a.foes[i];
            let mut hit = Strike::touch(sub(t.p, a.p));
            match stacks {
                1 => t.hinder(0.25, BURST_SLOW),
                2 => t.hinder(0.40, BURST_SLOW),
                3 => {
                    t.freeze = t.freeze.max(0.75);
                    t.tag("FROZEN", 0.75);
                    hit = hit.sounding(HitSound::Freeze);
                }
                _ => {}
            }
            a.strike(i, 10. + 5. * f32::from(stacks), SNOW, hit);
        }
        winter_fx::shatter(a);
    }

    pub(super) fn winter_step(&mut self, a: &mut Arena) {
        let Some(w) = &mut self.winter else { return };
        w.ticks += 1;
        if w.age() >= DURATION || (a.special(E) && a.shield <= 0.) {
            self.shatter(a);
            return;
        }
        if a.meter.title.is_empty() {
            a.meter("E  SHATTER", 1. - w.age() / DURATION);
        }
        winter_fx::aura(a, w.age(), a.shield);
        for i in 0..a.foes.len() {
            if Heart::inside(a, &a.foes[i]) {
                a.foes[i].hinder(0.20, STEP);
            }
            let frost = a.foes[i].frost;
            if frost != 0 && !a.foes[i].hidden {
                winter_fx::frost(a, i, frost);
            }
        }
    }
}
