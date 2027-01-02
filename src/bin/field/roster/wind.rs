//! Liora, the Wind Dancer. The player steers until the wrist snaps.
//! Each blast then travels independently, including after a change of aim.
use super::*;
use crate::strike::Surface;

pub(super) mod air_wave;
pub(super) mod crescent;
pub(super) mod jete;
pub(super) mod pirouette;
pub(super) mod sphere;
pub(super) mod storm;
pub(super) mod tether;
pub(super) use sphere::{Sphere, INTERCEPT};
pub(super) use storm::TEMPEST_FOLLOW_RANGE;
#[cfg(test)]
mod tests;

pub(super) const ROSE: Tint = [255, 147, 165];
const PEARL: Tint = [255, 222, 226];
const BLOOM: Tint = [255, 79, 149];
// The dense centre of the pressure wave hits. The curled tips are mist.
const RADIUS: f32 = 22.;
pub(super) const BLAST_SPEED: f32 = 1980.;
const CHAIN_RANGE: f32 = 450.;
pub(super) const DAMAGE: [f32; 3] = [11., 4.5, 2.];
pub(super) const BOUNCES: usize = DAMAGE.len() - 1;
pub(super) const TROOP_RICOCHET: f32 = 7.;
const HEIGHT: f32 = 42.;
const FOLLOW_UP: u8 = 66;
const RETURN: u8 = 24;
const BUFFER: u8 = 18;

// Both defenses need the upcoming input before either fighter moves.
// Mirror recovery_input for a new press or a cast buffered through cooldown.
fn activating(a: &Arena, slot: usize) -> bool {
    let mut cd = a.cd[slot];
    dec(&mut cd);
    cd == 0.
        && (a.buttons.tap[slot]
            || (!a.buttons.tap.contains(&true)
                && matches!(a.casts.clone().tick(), Some((key, _)) if key == slot)))
}

// Four strokes take 252 ticks (2.1s). Release on the nearest tick to
// the forward wand pose, at 7/16 of each side swing and 1/2 of each vertical swing.
struct Beat {
    clip: &'static str,
    upper: &'static str,
    rest: Option<[&'static str; 2]>,
    name: &'static str,
    duration: u8,
    release: u8,
}
const BEATS: [Beat; 4] = [
    Beat {
        clip: "wind-forehand",
        upper: "wind-forehand-upper",
        rest: Some(["wind-forehand-rest", "wind-forehand-rest-upper"]),
        name: "I   FOREHAND",
        duration: 60,
        release: 26,
    },
    Beat {
        clip: "wind-backhand",
        upper: "wind-backhand-upper",
        rest: Some(["wind-backhand-rest", "wind-backhand-rest-upper"]),
        name: "II   BACKHAND",
        duration: 60,
        release: 26,
    },
    Beat {
        clip: "wind-downstroke",
        upper: "wind-downstroke-upper",
        rest: Some(["wind-downstroke-rest", "wind-downstroke-rest-upper"]),
        name: "III   DOWNSTROKE",
        duration: 66,
        release: 33,
    },
    Beat {
        clip: "wind-upswing",
        upper: "wind-upswing-upper",
        rest: None,
        name: "IV   UPSWING",
        duration: 66,
        release: 33,
    },
];

pub(super) const COMBO_LEN: usize = BEATS.len();

pub(super) fn combo_cooldown(beat: usize) -> f32 {
    BEATS[beat].duration as f32 * STEP
}

#[derive(Clone, Default)]
pub(super) struct Dancer {
    pub(super) beat: usize,
    pub(super) surface: Surface,
    pub(super) guard: Sphere,
    pub(super) jete: jete::Jete,
    pub(super) footwork: pirouette::Footwork,
    age: Option<u8>,
    follow_up: u8,
    returning: u8,
    buffer: u8,
    tip: Option<Point>,
    blasts: Vec<Blast>,
    crescent: crescent::Crescent,
    wave: air_wave::AirWave,
    pub(super) tether: tether::Tether,
    pub(super) storm: storm::Storm,
}

impl Dancer {
    pub(super) fn interrupt(&mut self) {
        self.guard.cancel();
        self.jete = Default::default();
        self.cancel_motion();
    }

    fn cancel_motion(&mut self) {
        self.storm = Default::default();
        self.footwork.cancel();
        self.crescent.cancel();
        self.wave.cancel();
        self.age = None;
        self.follow_up = 0;
        self.returning = 0;
        self.buffer = 0;
        self.tip = None;
    }

    pub(super) fn step(&mut self, a: &mut Arena, cursor: Option<V>) {
        self.tether.step(a);

        let surface = &mut self.surface;
        self.blasts
            .retain_mut(|b| b.fly(a, surface, BLAST_SPEED * STEP, &self.tether));
        self.crescent.fly(a, surface);
        self.wave.fly(a, surface);
        self.guard.tick(a, surface);
        self.footwork.tick();

        if a.tumbling() {
            return;
        }
        if self.grand_jete(a, cursor) {
            return;
        }
        let turning = self.pirouette(a, cursor);
        if self.tempest(a, turning) {
            return;
        }
        let casting = self.updraft(a, turning);
        if self.air_crescent(a, turning || casting) || turning || casting {
            return;
        }
        if a.buttons.tap[L] {
            self.buffer = BUFFER;
        }
        if self.age.is_none() && a.ready(L) && (self.buffer > 0 || a.buttons.fire) {
            self.beat = if self.follow_up > 0 {
                (self.beat + 1) % BEATS.len()
            } else {
                0
            };
            let b = &BEATS[self.beat];
            self.age = Some(0);
            self.buffer = 0;
            self.returning = 0;
            self.tip = None;
            a.start(L, combo_cooldown(self.beat), b.name);
        }
        self.buffer = self.buffer.saturating_sub(1);
        // Firing commits her feet a little, but never slows a defensive hop.
        let firing = self.age.is_some();
        a.walk(
            if firing { 0.90 } else { 1. },
            !firing && !self.guard.active(),
        );
        if let Some(t) = self.age {
            let b = &BEATS[self.beat];
            // Plant in the direction of release. The next gesture is free
            // to start in any direction, including straight behind the last.
            if t <= b.release {
                a.aimed();
            }
            let u = t as f32 / b.duration as f32;
            a.set(if a.split_cast() { b.upper } else { b.clip }, u);
            let tip = a.socket(6);
            wand_trail(
                a,
                &mut self.tip,
                tip,
                t >= b.release - 13 && t <= b.release + 17,
            );
            let power = 1. - (t.abs_diff(b.release) as f32 / 23.).min(1.);
            a.fx.orb(tip, 2.7 + 2.9 * power, BLOOM, 1.);
            a.fx.orb(raise(tip, 1.6), 1.86 + 1.6 * power, PEARL, 1.);
            if t == b.release {
                let mut shot = Blast::new(a.p, polar(a.yaw), tip);
                a.fx.flash(tip, 12., BLOOM);
                // Sweep the distance to the tip too. A wall, or a target
                // standing inside the length of the wand, must still count.
                let reach = dot(sub(xy(tip), a.p), shot.d).max(0.);
                if shot.fly(a, &mut self.surface, reach, &self.tether) {
                    self.blasts.push(shot);
                }
            }
            if t + 1 == b.duration {
                self.age = None;
                self.follow_up = FOLLOW_UP;
                self.returning = RETURN;
            } else {
                self.age = Some(t + 1);
            }
        } else if self.guard.active() {
            self.guard.cast(a);
            self.returning = 0;
            self.follow_up = self.follow_up.saturating_sub(1);
        } else {
            // A tap can pause on the last silhouette. A continuous press
            // moves straight into the next stroke, even across IV -> I.
            if self.returning > 0 {
                if let Some(poses) = BEATS[self.beat].rest {
                    let u = 1. - self.returning as f32 / RETURN as f32;
                    a.set(poses[usize::from(a.split_cast())], u);
                }
                if self.follow_up == 0 {
                    self.returning -= 1;
                }
            }
            self.follow_up = self.follow_up.saturating_sub(1);
        }
    }
}

// The trail follows actual wand sockets, including when the lower body
// is moving independently. Skip large jumps when the player turns.
fn wand_trail(a: &mut Arena, previous: &mut Option<Point>, tip: Point, active: bool) {
    let Some(old) = previous.replace(tip) else {
        return;
    };
    let horizontal = dist(xy(old), xy(tip));
    let d = horizontal.hypot(tip[2] - old[2]);
    if !active || !(3.0..40.).contains(&d) {
        return;
    }
    let scale = d / 24.;
    let mut o = a.fx.obj(
        "wind-stroke",
        raise(
            mix3(old, tip, 0.5),
            -4. * susuki::scene::SLICE_THICK * scale,
        ),
        scale,
        facing(sub(xy(tip), xy(old))),
        WHITE,
        0.99,
    );
    o.tilt_at = 4.;
    o.pitch = -(tip[2] - old[2]).atan2(horizontal);
    a.fx.fade(o, scale * 0.97, [0., 0., 12.], 0., 0., 0.165);
}

#[derive(Clone)]
struct Blast {
    p: V,
    d: V,
    // Offset from the aim line at the wrist. It blends to the standard
    // chest plane without changing which side of the cursor the shot hits.
    muzzle: Point,
    travelled: f32,
    hit: HitMask,
    bounces: usize,
    banked: Option<usize>,
}

fn reflect(d: V, n: V) -> V {
    dir(offset(d, n, -2. * dot(d, n)))
}

impl Blast {
    fn new(p: V, d: V, tip: Point) -> Self {
        let across = mul(side(d), dot(sub(xy(tip), p), side(d)));
        Self {
            p,
            d,
            muzzle: pt(across, tip[2] - HEIGHT),
            travelled: 0.,
            hit: 0,
            bounces: 0,
            banked: None,
        }
    }

    fn point(&self) -> Point {
        let u = if self.bounces == 0 {
            1. - smooth((self.travelled - 52.) / 88.)
        } else {
            0.
        };
        pt(
            offset(self.p, xy(self.muzzle), u),
            HEIGHT + self.muzzle[2] * u,
        )
    }

    fn in_plane(&self, foe: &Dummy) -> bool {
        foe.z <= HEIGHT + RADIUS && foe.body(66.)[2] >= HEIGHT - RADIUS
    }

    // A body redirects once, toward the nearest exposed fresh target. This
    // is a decision at impact, not homing. A sidestep can dodge the rebound.
    fn next_target(&self, a: &Arena, victim: usize, pair: Option<[usize; 2]>) -> Option<V> {
        // Only redirect a hit on a tether endpoint. Normal height, cover,
        // hit mask and travel checks still apply to both ends.
        let linked = pair.filter(|ends| ends.contains(&victim));
        a.foes
            .iter()
            .enumerate()
            .filter(|(i, f)| {
                self.hit & (1 << i) == 0
                    && !f.hidden
                    && self.in_plane(f)
                    && dist(self.p, f.p) <= CHAIN_RANGE
                    && f.p != self.p
                    && a.clear(self.p, f.p)
            })
            .min_by(|(i, f), (j, g)| {
                let priority = |id: &usize| linked.is_some_and(|ends| ends.contains(id));
                priority(j)
                    .cmp(&priority(i))
                    .then_with(|| dist(self.p, f.p).total_cmp(&dist(self.p, g.p)))
            })
            .map(|(_, f)| towards(self.p, f.p))
    }

    fn impact(&self, a: &mut Arena, bank: bool) {
        let p = self.point();
        let c = if bank { ROSE } else { BLOOM };
        let mut curl = a.fx.obj("wind-curl", p, 0.27, facing(self.d), WHITE, 0.96);
        curl.pitch = 0.85;
        a.fx.fade(
            curl,
            if bank { 1.32 } else { 1.75 },
            [0., 0., 13.],
            0.,
            8.,
            0.21,
        );
        let halo = a.fx.obj(
            "wind-bloom",
            raise(p, -6.),
            0.42,
            facing(self.d),
            WHITE,
            0.84,
        );
        a.fx.fade(halo, 1.58, [0., 0., 11.], 0., -9., 0.17);
        a.fx.burst(p, 8, c, 126.);
        a.fx.flash(p, 15., c);
    }

    /// Spend the remaining distance in this tick even across a contact.
    /// Terrain wins ties and uses Susuki's actual turned-box/circle normal.
    /// All rebounds spend the same travel distance and damage sequence.
    fn fly(
        &mut self,
        a: &mut Arena,
        surface: &mut Surface,
        distance: f32,
        tether: &tether::Tether,
    ) -> bool {
        let mut left = distance.min(tempo::RANGED_REACH - self.travelled);
        let mut from = self.point();
        while left > 0.0001 {
            let step = left.min(2.);
            left -= step;
            self.travelled += step;
            let next = offset(self.p, self.d, step);
            let heights = [HEIGHT - RADIUS, HEIGHT + RADIUS];
            let direction = if a.walls.depth(next, RADIUS, heights) > 0. {
                let stop = a
                    .walls
                    .move_circle(self.p, mul(self.d, step), RADIUS, heights);
                let Some(normal) = stop.hit else { return false };
                self.p = offset(stop.pos, normal, 0.05);
                surface.burst(self.p, HitSound::Normal);
                self.impact(a, true);
                reflect(self.d, normal)
            } else {
                let contact = a
                    .foes
                    .iter()
                    .enumerate()
                    .filter(|(i, f)| {
                        (self.hit & (1 << i) == 0 || self.banked == Some(*i))
                            && !f.hidden
                            && self.in_plane(f)
                            && near_segment(self.p, next, f.p) <= 15. + RADIUS
                            && a.clear(self.p, f.p)
                    })
                    .min_by(|(_, f), (_, g)| dist(self.p, f.p).total_cmp(&dist(self.p, g.p)))
                    .map(|(i, _)| i);
                self.p = next;
                let Some(i) = contact else {
                    // Only a real contact with the knot permits a second
                    // hit on the bound hero. Keep the first hit in the mask
                    // so the return uses the weaker second damage tier.
                    if let Some((id, knot)) = tether.knot() {
                        let foe = &a.foes[id];
                        if self.banked.is_none()
                            && self.bounces < BOUNCES
                            && dist(next, knot) <= 18. + RADIUS
                            && !foe.hidden
                            && self.in_plane(foe)
                            && a.clear(next, foe.p)
                            && dist(next, foe.p) > 0.1
                        {
                            self.banked = Some(id);
                            self.wake(a, from);
                            self.impact(a, true);
                            self.bounces += 1;
                            self.d = towards(next, a.foes[id].p);
                            from = self.point();
                        }
                    }
                    continue;
                };
                // Only the receiving unit gets the bonus. A shot that
                // bounces off a minion onto a hero keeps its normal damage.
                let tier = self.hit.count_ones() as usize;
                let target = &a.foes[i];
                let damage = if tier == 1 && (target.lane_unit || target.camp_unit) {
                    TROOP_RICOCHET
                } else {
                    DAMAGE[tier]
                };
                if a.deflections.intercept(i, damage, self.p) {
                    return false;
                }
                a.strike(i, damage, ROSE, Strike::touch(self.d));
                if self.bounces > 0 {
                    a.foes[i].tag("RICOCHET", 0.48);
                }
                self.hit |= 1 << i;
                self.impact(a, false);
                if self.banked == Some(i) {
                    return false;
                }
                let knot = tether
                    .knot()
                    .filter(|&(id, p)| id == i && self.bounces == 0 && a.clear(self.p, p));
                knot.map(|(_, p)| towards(self.p, p))
                    .or_else(|| self.next_target(a, i, tether.pair()))
                    .unwrap_or_else(|| reflect(self.d, towards(a.foes[i].p, self.p)))
            };
            self.wake(a, from);
            if self.bounces == BOUNCES {
                return false;
            }
            self.bounces += 1;
            self.d = direction;
            from = self.point();
        }
        if self.travelled + 0.0001 >= tempo::RANGED_REACH {
            return false;
        }
        self.wake(a, from);
        let p = self.point();
        let size = 1. - self.bounces as f32 * 0.055;
        let mut o = a.fx.obj(
            "wind-gust",
            raise(p, -12. * susuki::scene::SLICE_THICK * size),
            size,
            facing(self.d),
            WHITE,
            1.,
        );
        o.tilt_at = 12.;
        o.roll = 0.18 * (self.travelled * 0.023).sin();
        a.fx.still.push(o);
        a.fx.glow(p, BLOOM, 0.83);
        true
    }

    fn wake(&self, a: &mut Arena, from: Point) {
        let to = self.point();
        if dist(xy(from), xy(to)) < 1. || self.travelled < 64. {
            return;
        }
        // Two eddies peel off the wings. Leave the centre open so the
        // gust never turns into a line between the caster and the hit.
        let wing = side(self.d);
        for sign in [-1., 1.] {
            let p = pt(offset(xy(to), wing, sign * 17.), to[2] - 3.);
            let mut o = a.fx.obj("wind-curl", p, 0.52, facing(self.d), ROSE, 0.62);
            o.pitch = sign * 0.47;
            o.tilt_at = 2.;
            a.fx.fade(
                o,
                0.21,
                pt(offset(mul(self.d, -84.), wing, sign * 88.), 29.),
                0.,
                sign * 14.,
                0.106,
            );
        }
    }
}
