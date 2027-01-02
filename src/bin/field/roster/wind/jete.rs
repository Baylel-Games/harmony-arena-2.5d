//! Grand Jeté. The landing ring follows the cursor until the descent commits.
use super::*;

#[cfg(test)]
mod tests;

const ASCENT: u8 = 36;
pub(in crate::roster) const COMMIT: u8 = 60;
const DURATION: u8 = 96;
pub(in crate::roster) const COOLDOWN: f32 = 9.;
pub(in crate::roster) const REACH: f32 = 345.;
pub(in crate::roster) const BLAST: f32 = 140.;
const SHOVE: f32 = 110.;

#[derive(Clone, Default)]
pub(in crate::roster) struct Jete {
    tick: u8,
    origin: V,
    goal: V,
    start_z: f32,
}

impl Jete {
    pub(in crate::roster) fn active(&self) -> bool {
        self.tick > 0
    }

    pub(in crate::roster) fn ascending(&self) -> bool {
        self.active() && self.tick <= ASCENT
    }

    pub(in crate::roster) fn aiming(&self) -> bool {
        self.active() && self.tick < COMMIT
    }

    pub(in crate::roster) fn fraction(&self) -> f32 {
        if self.active() {
            1. - self.tick as f32 / DURATION as f32
        } else {
            0.
        }
    }

    pub(in crate::roster) fn clears_ground(&self, a: &Arena) -> bool {
        !a.tumbling()
            && a.hp > 0.
            && self.tick + 1 < DURATION
            && (self.active() || activating(a, SHIFT))
    }

    pub(in crate::roster) fn evades_next(&self, a: &Arena) -> bool {
        self.tick < ASCENT && self.clears_ground(a)
    }
}

impl Dancer {
    pub(super) fn grand_jete(&mut self, a: &mut Arena, cursor: Option<V>) -> bool {
        if !self.jete.active() {
            if !a.want(SHIFT) {
                return false;
            }
            self.cancel_motion();
            a.tempest_brace = 0;
            a.start(SHIFT, COOLDOWN, "GRAND JETE");
            self.jete.origin = a.p;
            self.jete.start_z = a.z;
            self.jete.goal = offset(a.p, a.aim, REACH);
            a.fx.shock(a.p, 52., ROSE, 0.2);
            a.fx.burst(a.feet(), 14, PEARL, 120.);
        }
        let leap = &mut self.jete;
        leap.tick += 1;
        let tick = leap.tick;
        a.vel = O;
        if tick <= COMMIT {
            // Range stays relative to takeoff even on a last-moment reversal.
            let point = limited(leap.origin, cursor.unwrap_or(leap.goal), REACH);
            let range = dist(a.p, point);
            if range > 0.1 {
                let axis = towards(a.p, point);
                leap.goal = a.reach(a.p, axis, range, crate::RADIUS);
                let turn = (facing(axis) - a.yaw + PI).rem_euclid(TAU) - PI;
                a.yaw += turn.clamp(-0.22, 0.22);
            } else {
                leap.goal = a.p;
            }
            a.move_by(limited(O, sub(leap.goal, a.p), 245. * STEP));
        } else {
            let left = (DURATION + 1 - tick) as f32;
            a.move_by(mul(sub(leap.goal, a.p), 1. / left));
        }
        a.set("wind-jete", tick as f32 / DURATION as f32);
        if tick == DURATION {
            a.land_now();
            *leap = Jete::default();
            landing(a);
            return true;
        }
        let up = sat(tick as f32 / ASCENT as f32);
        let down = tick.saturating_sub(COMMIT) as f32 / (DURATION - COMMIT) as f32;
        let z = 136. * (1. - down * down) - (136. - leap.start_z) * (1. - up).powi(2);
        a.vz = (z - a.z) / STEP;
        a.z = z;
        a.air_time = tick as f32 * STEP;
        a.land = 0.;
        a.crossing = true;
        if leap.ascending() {
            a.immune = true;
            a.alpha = 0.62;
        }
        let tint = if leap.aiming() { ROSE } else { PEARL };
        a.fx.ring(leap.goal, BLAST, tint, 0.88);
        a.fx.sight(leap.goal, 26., tint, a.time * 5.);
        a.fx.piece(
            "wind-curl",
            pt(leap.goal, 2.),
            1.8,
            a.time * 7.,
            BLOOM,
            0.78,
        );
        a.fx.piece("wind-curl", a.feet(), 1.14, -a.time * 11., ROSE, 0.84);
        if leap.aiming() {
            a.meter("AIM LANDING", tick as f32 / COMMIT as f32);
        } else {
            a.fx.ring(leap.goal, BLAST * (1. - down), BLOOM, 0.8);
        }
        true
    }
}

fn landing(a: &mut Arena) {
    a.fx.shock(a.p, BLAST, BLOOM, 0.29);
    a.fx.shock(a.p, BLAST * 0.8, PEARL, 0.18);
    a.fx.burst(a.feet(), 24, ROSE, 220.);
    for i in 0..10 {
        let yaw = TAU * i as f32 / 10.;
        let d = polar(yaw);
        let gust = a.fx.obj(
            "wind-stroke",
            pt(offset(a.p, d, 23.), 6.),
            1.35,
            yaw,
            ROSE,
            0.94,
        );
        a.fx.fade(gust, 0.07, pt(mul(d, 445.), 52.), 0., 2., 0.25);
    }
    for i in 0..a.foes.len() {
        let foe = &a.foes[i];
        let p = foe.p;
        let range = dist(a.p, p);
        if foe.hidden || foe.structure || foe.z > 100. || range > BLAST || !a.clear(a.p, p) {
            continue;
        }
        let d = if range < 0.1 {
            polar(a.yaw)
        } else {
            towards(a.p, p)
        };
        let radius = if a.dueling && foe.form.is_some() {
            crate::RADIUS
        } else {
            15.
        };
        a.foes[i].p = a
            .walls
            .move_circle(p, mul(d, SHOVE), radius, crate::HEIGHT)
            .pos;
    }
}
