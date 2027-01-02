//! Wind Sphere follows the caster, independently of the wand's attack
//! clock. A parry can overlap a combo or a held crescent.
use super::*;
use susuki::scene::SLICE_THICK;

#[cfg(test)]
mod tests;

pub(in crate::roster) const INTERCEPT: f32 = 44.;
pub(in crate::roster) const DURATION: u8 = 144;
pub(in crate::roster) const COOLDOWN: f32 = 5.;
pub(in crate::roster) const RETURN_RATIO: f32 = 1.;
const RETURN_SPEED: f32 = 610.;

#[derive(Clone, Default)]
pub(in crate::roster) struct Sphere {
    remaining: u8,
    flare: u8,
    pub(in crate::roster) count: u32,
    shots: Vec<ReturnShot>,
}

impl Sphere {
    pub(in crate::roster) fn clear_returns(&mut self) {
        self.shots.clear();
    }

    pub(in crate::roster) fn active(&self) -> bool {
        self.remaining > 0
    }

    // Snapshot the upcoming guard for every attacker before any of them
    // advances. A fresh Q, including one buffered through cooldown, must
    // catch a same-tick shot regardless of which player is simulated first.
    pub(in crate::roster) fn guards_step(&self, a: &Arena) -> bool {
        if a.tumbling() || a.hp <= 0. {
            return false;
        }
        self.remaining > 1 || activating(a, Q)
    }

    pub(in crate::roster) fn fraction(&self) -> f32 {
        self.remaining as f32 / DURATION as f32
    }

    pub(super) fn just_cast(&self) -> bool {
        self.remaining == DURATION
    }

    pub(super) fn cancel(&mut self) {
        self.remaining = 0;
        self.flare = 0;
    }

    pub(super) fn tick(&mut self, a: &mut Arena, surface: &mut Surface) {
        self.shots.retain_mut(|shot| shot.fly(a, surface));
        self.remaining = self.remaining.saturating_sub(1);
        self.flare = self.flare.saturating_sub(1);
        if !a.tumbling() && a.want(Q) {
            a.start(Q, COOLDOWN, "WIND SPHERE");
            self.remaining = DURATION;
            a.fx.shock(a.p, INTERCEPT, ROSE, 0.16);
        }
    }

    // Preserve the player's aim. Shots return to their own casters from
    // any direction, even while the dancer is facing somewhere else.
    pub(super) fn cast(&self, a: &mut Arena) {
        let u = 1. - self.fraction();
        a.aimed();
        a.set(
            if !a.split_cast() {
                "wind-orbit"
            } else {
                "wind-orbit-upper"
            },
            u,
        );
        let tip = a.socket(6);
        a.fx.orb(tip, 3.7, BLOOM, 0.94);
        a.fx.orb(raise(tip, 1.), 2.1, PEARL, 1.);
        a.meter(
            if self.flare > 0 {
                "DEFLECTED"
            } else {
                "WIND SPHERE"
            },
            self.fraction(),
        );
    }

    // Draw after movement and collision resolution so every stream shares
    // the same pivot, even when the upper body plays another animation.
    pub(in crate::roster) fn display(&self, a: &mut Arena) {
        if !self.active() {
            return;
        }
        let u = 1. - self.fraction();
        let flare = self.flare as f32 / 18.;
        let open = smooth(u / 0.13) * smooth((1. - u) / 0.15);
        let scale = 0.76 + 0.24 * open + 0.052 * flare;
        let alpha = 0.47 + 0.53 * open;
        let centre = pt(a.p, a.z + 33. * SLICE_THICK);
        // Rotate in world space. Turning the cursor shouldn't spin the globe.
        for (id, pivot, turn, opacity) in [
            ("wind-shell", 38., TAU * u, 0.30 + 0.24 * flare),
            ("wind-meridian", 38., -0.78 - TAU * u, 0.82 + 0.17 * flare),
            ("wind-jet", 11., TAU * 2. * u, 0.92 + 0.08 * flare),
        ] {
            a.fx.piece(
                id,
                raise(centre, -pivot * SLICE_THICK * scale),
                scale,
                turn,
                WHITE,
                alpha * opacity,
            );
        }
        a.fx.glow(centre, BLOOM, 0.53 + 0.47 * flare);
    }

    pub(in crate::roster) fn send_back(
        &mut self,
        a: &mut Arena,
        source: usize,
        at: Point,
        damage: f32,
    ) {
        self.count += 1;
        self.flare = 18;
        a.lens.hurt(true);
        a.say("DEFLECTED");
        a.fx.burst(at, 10, PEARL, 113.);
        a.fx.flash(at, 23., BLOOM);
        // A curl breaks off the sphere in the direction of the return.
        let d = towards(a.p, xy(at));
        let curl =
            a.fx.obj("wind-curl", raise(at, -3.), 0.44, facing(d), WHITE, 0.97);
        a.fx.fade(curl, 1.22, pt(mul(d, 74.), 38.), 0., 8., 0.17);
        let Some(foe) = a.foes.get(source).filter(|f| !f.hidden) else {
            return;
        };
        let target = foe.body(39.);
        let length = dist(xy(at), xy(target)).hypot(at[2] - target[2]);
        self.shots.push(ReturnShot {
            source,
            from: at,
            target,
            damage: damage * RETURN_RATIO,
            length: length.max(1.),
            travel: 0.,
        });
    }
}

// Aim once on contact. A shooter can dodge or take cover. A nearer
// bystander must never steal the return, even if the cursor moves.
#[derive(Clone)]
struct ReturnShot {
    source: usize,
    from: Point,
    target: Point,
    damage: f32,
    length: f32,
    travel: f32,
}

impl ReturnShot {
    fn fly(&mut self, a: &mut Arena, surface: &mut Surface) -> bool {
        let Some(foe) = a.foes.get(self.source).filter(|f| !f.hidden) else {
            return false;
        };
        let d = towards(xy(self.from), xy(self.target));
        let end = (self.travel + STEP * RETURN_SPEED).min(self.length);
        let mut at = mix3(self.from, self.target, self.travel / self.length);
        while self.travel < end {
            let old = at;
            self.travel = (self.travel + 2.5).min(end);
            at = mix3(self.from, self.target, self.travel / self.length);
            if a.walls.depth(xy(at), 3., [at[2] - 3., at[2] + 3.]) > 0. {
                surface.burst(xy(at), HitSound::Normal);
                a.fx.burst(at, 7, ROSE, 96.);
                return false;
            }
            if foe.z <= at[2] + 4.
                && foe.body(68.)[2] >= at[2] - 4.
                && near_segment(xy(old), xy(at), foe.p) < 18.
            {
                if a.deflections.intercept_sand(self.source, self.damage, xy(at)) {
                    return false;
                }
                a.strike(self.source, self.damage, ROSE, Strike::touch(d));
                a.foes[self.source].tag("RETURN", 0.54);
                a.fx.flash(at, 18., PEARL);
                a.fx.burst(at, 8, BLOOM, 122.);
                return false;
            }
        }
        if self.travel >= self.length {
            return false;
        }
        let tail = mix3(
            self.from,
            self.target,
            (self.travel - 37.).max(0.) / self.length,
        );
        a.fx.streak(tail, at, 7., BLOOM, 0.92);
        a.fx.streak(raise(tail, 1.5), raise(at, 1.5), 2., PEARL, 0.94);
        a.fx.piece("dart", raise(at, -5.), 0.9, facing(d), ROSE, 1.);
        a.fx.orb(at, 6., PEARL, 1.);
        a.fx.glow(at, BLOOM, 0.87);
        true
    }
}
