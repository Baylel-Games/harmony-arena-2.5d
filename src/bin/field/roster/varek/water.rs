//! Both E branches use the same release. The ground patches form a single
//! field, and a target may be struck only once by the moving flame front.
use super::*;

pub(in crate::roster) const TOSS_REACH: f32 = 405.6 * 1.20;
pub(in crate::roster) const TOSS_CD: f32 = 8.;
pub(super) const TOSS_SPACING: f32 = 130.;
pub(super) const TOSS_STAGGER: f32 = 6.;
pub(super) const LAND: f32 = 66.;
pub(super) const GROUND_RADIUS: f32 = 83.;
pub(super) const LIFE: f32 = 180.;
const POOL_PERIOD: f32 = 20.;
const POOL_FIRST: f32 = 9.;
const POOL_TICK: f32 = 4.5;
pub(in crate::roster) const POOL_SLOW: f32 = 0.4;
pub(in crate::roster) const POOL_DURATION: f32 = LIFE / CLIP_HZ;
pub(in crate::roster) const WAVE_START: f32 = 130.;
pub(in crate::roster) const WAVE_END: f32 = 480.;
pub(super) const WAVE_WIDTH: f32 = 170.;
pub(in crate::roster) const WAVE_RADIUS: f32 = 32.;
pub(in crate::roster) const WAVE_CD: f32 = 0.38;
pub(in crate::roster) const WAVE_DAMAGE: f32 = 36.;

pub(in crate::roster) fn pool_damage() -> f32 {
    // The first hit replaces the pulse at landing. The expiry frame is excluded.
    POOL_FIRST + ((LIFE / POOL_PERIOD).ceil() - 1.) * POOL_TICK
}

fn phase(f: f32) -> f32 {
    sat((f - 44.) / 28.)
}
pub(super) fn wave_front(f: f32) -> f32 {
    WAVE_START + (WAVE_END - WAVE_START) * phase(f)
}
pub(super) fn wave_width(f: f32) -> f32 {
    70. + (WAVE_WIDTH - 70.) * phase(f)
}
pub(super) fn wave_depth(f: f32, x: f32) -> f32 {
    wave_front(f) - 25. * (x / wave_width(f)).powi(2)
}

impl Water {
    pub(super) fn new(a: &Arena) -> Self {
        // Free aim is projected from the chest for direct attacks. A lob
        // instead uses the cursor's ground point (or the locked body).
        // Snapshot both the heading and landing points at the same tick.
        let delta = sub(a.goal, a.p);
        let heading = dir(delta);
        let axis = if heading == O { a.aim } else { heading };
        let range = len(delta).min(TOSS_REACH);
        let centres = [-1., 0., 1.].map(|s: f32| {
            let forward = (range - s.abs() * TOSS_STAGGER).max(0.);
            let to = offset(offset(a.p, axis, forward), side(axis), s * TOSS_SPACING);
            a.reach(a.p, towards(a.p, to), dist(a.p, to), 2.)
        });
        Self {
            f: 0.,
            start: a.p,
            axis,
            cut: false,
            centres,
            altitude: a.z,
            tagged: 0,
        }
    }
}

impl Hunter {
    pub(super) fn advance_water(&mut self, a: &mut Arena) {
        let Some(mut w) = self.water.take() else {
            return;
        };
        w.f += DF;
        if w.f <= 22. {
            w.altitude = a.z;
        }
        if w.cut {
            if (44. ..=72.).contains(&w.f) {
                self.wave(a, &mut w);
            }
            if w.f >= 90. {
                return;
            }
        } else {
            if w.f >= LAND + LIFE {
                return;
            }
            if w.f == LAND {
                // A branch or a pillar may have appeared since release.
                for p in &mut w.centres {
                    if !a.clear(w.start, *p) {
                        *p = a.reach(w.start, towards(w.start, *p), dist(w.start, *p), 2.);
                    }
                }
            }
            if w.f >= LAND {
                self.pool(a, &mut w);
            }
        }
        self.water = Some(w);
    }

    fn pool(&mut self, a: &mut Arena, w: &mut Water) {
        let pulse = (w.f - LAND) % POOL_PERIOD == 0.;
        for i in 0..a.foes.len() {
            let t = a.foes[i];
            if t.p == duel::ABSENT || t.z > 14. {
                continue;
            }
            let Some(from) = w
                .centres
                .into_iter()
                .filter(|&p| dist(p, t.p) <= GROUND_RADIUS && a.clear(p, t.p))
                .min_by(|&p, &q| dist(p, t.p).total_cmp(&dist(q, t.p)))
            else {
                continue;
            };
            if !t.structure {
                a.foes[i].hinder(POOL_SLOW, STEP);
            }
            // First contact is immediate, including after the last pulse.
            // Later pulses share one clock across all three pools.
            let first = w.tagged & (1 << i) == 0;
            if first || pulse {
                let (amount, sound) = if first {
                    (POOL_FIRST, HitSound::Glass)
                } else {
                    (POOL_TICK, HitSound::PoisonTick)
                };
                self.hit(a, i, Toss, from, amount, sound);
                w.tagged |= 1 << i;
            }
        }
    }

    fn wave(&mut self, a: &mut Arena, w: &mut Water) {
        for i in 0..a.foes.len() {
            let t = a.foes[i];
            if w.tagged & (1 << i) != 0 || t.p == duel::ABSENT || t.z > 78. {
                continue;
            }
            let delta = sub(t.p, w.start);
            let x = dot(delta, side(w.axis));
            let y = dot(delta, w.axis);
            if x.abs() <= wave_width(w.f)
                && (y - wave_depth(w.f, x)).abs() <= WAVE_RADIUS
                && a.clear(w.start, t.p)
            {
                self.hit(a, i, Cut, w.start, WAVE_DAMAGE, HitSound::Lava);
                w.tagged |= 1 << i;
            }
        }
    }
}
