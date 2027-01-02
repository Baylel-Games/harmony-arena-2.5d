//! Wind Tether binds two opponents or pins a lone hero to a fixed wind knot.
use super::*;

pub(in crate::roster) const DURATION: u16 = 360;
pub(in crate::roster) const COOLDOWN: f32 = 9.;
pub(in crate::roster) const REACH: f32 = 675.;
const PICK: f32 = 90.;
pub(in crate::roster) const LINK: f32 = 380.;
// Leave room for a blast to hit the near edge before measuring its rebound.
const BREAK: f32 = 410.;
// Solo targets can cross the anchor during a channel. A shorter leash
// gives the outward push time to break it even after Air Wave's lift.
const SOLO_BREAK: f32 = 245.;
pub(in crate::roster) const SNAP: f32 = 24.;
const PULL: f32 = tempo::RUN * 0.15; // per endpoint
const SLACK: f32 = 72.;

#[derive(Clone, Default)]
pub(in crate::roster) struct Tether {
    target: usize,
    partner: Option<usize>,
    anchor: V,
    left: u16,
}

impl Tether {
    pub(in crate::roster) fn fraction(&self) -> f32 {
        self.left as f32 / DURATION as f32
    }

    pub(super) fn pair(&self) -> Option<[usize; 2]> {
        self.partner
            .filter(|_| self.left > 0)
            .map(|j| [self.target, j])
    }

    pub(super) fn knot(&self) -> Option<(usize, V)> {
        (self.left > 0 && self.partner.is_none()).then_some((self.target, self.anchor))
    }

    fn cast(&mut self, a: &mut Arena) {
        // On the practice court the two wooden targets stand in for heroes.
        let hero = |f: &Dummy| {
            !f.hidden && !f.structure && !f.lane_unit && (!a.dueling || f.form.is_some())
        };
        let Some((i, anchor)) = a
            .foes
            .iter()
            .enumerate()
            .filter(|(_, f)| {
                hero(f) && dist(a.goal, f.p) <= PICK && dist(a.p, f.p) <= REACH && a.clear(a.p, f.p)
            })
            .min_by(|(_, f), (_, g)| dist(a.goal, f.p).total_cmp(&dist(a.goal, g.p)))
        else {
            a.say("AIM AT A HERO");
            return;
        };
        let at = anchor.p;
        let partner = a
            .foes
            .iter()
            .enumerate()
            .filter(|(id, f)| {
                *id != i
                    && !f.hidden
                    && !f.structure
                    && (hero(f) || f.lane_unit)
                    && dist(at, f.p) <= LINK
                    && a.clear(at, f.p)
            })
            .min_by(|(_, f), (_, g)| dist(at, f.p).total_cmp(&dist(at, g.p)))
            .map(|(j, _)| j);
        self.target = i;
        self.partner = partner;
        self.left = DURATION;
        if partner.is_none() {
            // Prefer directly behind the victim. Near a wall, rotate onto
            // an exposed flank instead of placing the knot inside cover.
            let axis = towards(a.p, at);
            self.anchor = [axis, side(axis), mul(side(axis), -1.), mul(axis, -1.)]
                .into_iter()
                .map(|d| a.reach(at, d, 135., 10.))
                .find(|&p| dist(at, p) >= 105. && a.clear(a.p, p))
                .unwrap_or_else(|| a.reach(at, mul(axis, -1.), 135., 10.));
            a.fx.shock(self.anchor, 42., BLOOM, 0.26);
        }
        a.start(
            C,
            COOLDOWN,
            if partner.is_some() {
                "WIND TETHER"
            } else {
                "WIND ANCHOR"
            },
        );
        for id in [Some(i), partner].into_iter().flatten() {
            a.fx.flash(a.foes[id].body(34.), 15., ROSE);
            a.fx.shock(a.foes[id].p, 28., BLOOM, 0.24);
        }
    }

    pub(super) fn step(&mut self, a: &mut Arena) {
        self.left = self.left.saturating_sub(1);
        if !a.tumbling() && a.want(C) {
            self.cast(a);
        }
        if self.left == 0 {
            return;
        }
        let i = self.target;
        let ends = [Some(i), self.partner];
        // A dead, phased or hidden endpoint must neither reveal a position
        // nor pass its tether to the next occupant of a lane slot.
        if ends
            .into_iter()
            .flatten()
            .any(|id| a.foes.get(id).is_none_or(|f| f.hidden || f.structure))
        {
            self.left = 0;
            return;
        }
        let p = a.foes[i].p;
        let q = self.partner.map_or(self.anchor, |j| a.foes[j].p);
        let limit = if self.partner.is_some() {
            BREAK
        } else {
            SOLO_BREAK
        };
        let gap = dist(p, q);
        if gap > limit {
            self.left = 0;
            for id in ends.into_iter().flatten() {
                a.hit(id, SNAP, BLOOM);
                a.foes[id].tag("SNAP", 0.55);
                a.fx.flash(a.foes[id].body(34.), 23., PEARL);
                a.fx.shock(a.foes[id].p, 43., ROSE, 0.29);
            }
            a.say("TETHER SNAPPED");
            return;
        }

        // Pull from the same two starting positions and leave room for
        // separate bodies. Duel and lane contacts resolve these deltas
        // against the victims' own movement after all players have stepped.
        let step = (0.5 * (gap - SLACK)).clamp(0., PULL * STEP);
        if step > 0. {
            let delta = mul(towards(p, q), step);
            for id in ends.into_iter().flatten() {
                let d = if id == i { delta } else { mul(delta, -1.) };
                let f = &mut a.foes[id];
                f.p = a.walls.move_circle(f.p, d, 15., crate::HEIGHT).pos;
            }
        }

        // Y enables moving targets. Give the player time for a few banks
        // before the partner tries to dash out of the tether.
        if let Some(j) = self.partner {
            if !a.dueling && a.spar && self.left == DURATION / 2 {
                a.push(j, towards(p, q), BREAK - gap + 65.);
            }
        }
        let from = a.foes[i].body(34.);
        let to = self.partner.map_or(pt(q, HEIGHT), |j| a.foes[j].body(34.));
        let tension = sat((gap - limit + 50.) / 50.);
        let colour = if tension > 0.55 { [255, 83, 78] } else { BLOOM };
        let alpha = (self.left as f32 / 24.).min(1.);
        let phase = a.time * (5. + tension * 3.);
        if self.partner.is_none() {
            a.fx.piece("wind-curl", pt(q, 3.), 1.36, -phase, WHITE, alpha);
            a.fx.piece("wind-bloom", raise(to, -8.), 1.03, phase, WHITE, alpha);
            a.fx.streak(pt(q, 4.), to, 6., ROSE, alpha);
            a.fx.orb(to, 8., PEARL, alpha);
            a.fx.glow(to, BLOOM, alpha);
        }
        // Twisted bands unwind to a taut, brighter thread before breaking.
        for point in [from, to] {
            a.fx.rim(point, 21., phase, 0.28, colour, 0.94 * alpha);
            a.fx.ring(xy(point), 18., ROSE, 0.8 * alpha);
        }
        let axis = side(towards(p, q));
        // Streaks scale with segment length. Use fewer pieces at close
        // range so the link stays continuous at practice camera zoom.
        let pieces = (gap / 42.).round().clamp(3., 10.) as usize;
        for (sign, tint) in [(1., colour), (-1., PEARL)] {
            let mut prev = from;
            for k in 1..=pieces {
                let u = k as f32 / pieces as f32;
                let wave = phase + u * 1.5 * TAU;
                let r = sign * (1. - tension) * 12. * (u * TAU * 0.5).sin();
                let mid = mix3(from, to, u);
                let point = pt(
                    offset(xy(mid), axis, r * wave.cos()),
                    mid[2] + r * wave.sin(),
                );
                a.fx.streak(prev, point, 7., tint, alpha);
                prev = point;
            }
        }
        let t = (a.time * 1.6).fract();
        for u in [t, 1. - t] {
            let point = mix3(from, to, u);
            a.fx.orb(point, 6., colour, alpha);
            a.fx.orb(raise(point, 1.), 3.7, PEARL, alpha);
        }
    }
}
