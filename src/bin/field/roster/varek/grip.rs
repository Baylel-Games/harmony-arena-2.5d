//! Chain Snare and Hunter's Pursuit share the 60 Hz clip clock with the lash.
use super::*;

const SNARE_WIDTH: f32 = 34.;
pub(super) const SNARE_GAP: f32 = 145.;

impl Hunter {
    pub(super) fn charges(&self) -> usize {
        self.refills.iter().filter(|&&t| t <= 0.).count()
    }

    pub(super) fn begin_pursuit(&mut self, a: &mut Arena) {
        let axis = a.steer();
        let i = self.refills.iter().position(|&t| t <= 0.).unwrap();
        // Both clocks count down, but the second deadline is always five
        // seconds after the first. Spending a charge cannot restart the first.
        let other = self.refills[1 - i];
        self.refills[i] = other + PURSUIT_REFILL;
        a.start(SHIFT, other.max(0.20), "HUNTER'S PURSUIT");
        a.total[SHIFT] = PURSUIT_REFILL;

        // A pre-contact swing resumes once, with its remaining startup.
        // After contact the combo index already carries the next swing.
        self.paused = self.cast.filter(|c| c.f < Self::lash_contact(c.kind));
        self.cast = Some(Cast {
            kind: Pursuit,
            f: 0.,
            start: a.p,
            axis,
            goal: a.reach(a.p, axis, PURSUIT_REACH, RADIUS),
            hit: false,
            target: None,
            regrip: false,
            flight: Default::default(),
        });
        a.vel = O;
    }

    pub(super) fn advance_pursuit(&self, a: &mut Arena, c: &mut Cast) -> f32 {
        if c.f <= 17. {
            if self.paused.is_some() {
                a.cd[L] = (a.cd[L] + STEP).min(a.total[L]);
            }
            if c.f > 6. {
                // Step through an enemy's body, never through terrain. The
                // opponent remains targetable and Varek can still be hit.
                a.crossing = c.f < 17.;
                let step = pursuit_phase(c.f) - pursuit_phase(c.f - DF);
                a.move_by(mul(sub(c.goal, c.start), step));
                if c.f == 17. {
                    c.goal = a.p;
                }
            }
        }
        26.
    }

    pub(in crate::roster) fn held_target(&self) -> Option<usize> {
        self.cast
            .filter(|c| c.kind == Snare && c.hit && c.f < 34.)
            .and_then(|c| c.target)
    }

    pub(in crate::roster) fn miss_snare(&mut self) {
        if let Some(c) = self.cast.as_mut().filter(|c| c.kind == Snare) {
            c.hit = false;
            c.target = None;
        }
    }

    pub(super) fn advance_snare(&mut self, a: &mut Arena, c: &mut Cast) -> f32 {
        if c.f <= 14. {
            let first = Self::first(a, c.axis, SNARE_REACH, SNARE_WIDTH);
            c.goal = first.map_or_else(|| a.reach(a.p, c.axis, SNARE_REACH, 1.), |i| a.foes[i].p);
            if c.f == 14. {
                if let Some(i) = first.filter(|&i| a.hero_target(i) || a.foes[i].lane_unit) {
                    self.hit(a, i, Snare, a.p, 16., HitSound::Normal);
                    if !a.foes[i].snare_blocked {
                        c.hit = true;
                        c.target = Some(i);
                    }
                }
            }
        }
        if let Some(i) = c.target {
            let t = a.foes[i];
            if t.hidden || t.snare_blocked || !a.clear(a.p, t.p) {
                c.hit = false;
                c.target = None;
            } else {
                if !a.dueling || t.lane_unit {
                    a.foes[i].stun = t.stun.max(STEP);
                }
                if c.f > 18. {
                    // Integrate the remaining fraction against the current
                    // body. Never teleport a victim through new cover or
                    // push a close target out to the nominal stop radius.
                    let prev = smooth((c.f - DF - 18.) / 16.);
                    let next = smooth((c.f - 18.) / 16.);
                    let reel = (next - prev) / (1. - prev);
                    let travel = (dist(a.p, t.p) - SNARE_GAP).max(0.) * reel;
                    let delta = mul(towards(t.p, a.p), travel);
                    a.foes[i].p = a.walls.move_circle(t.p, delta, RADIUS, HEIGHT).pos;
                }
                c.goal = a.foes[i].p;
                if c.f >= 34. {
                    c.target = None;
                }
            }
        }
        if c.hit {
            54.
        } else {
            34.
        }
    }
}
