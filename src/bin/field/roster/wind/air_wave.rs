//! A jet of pink steam. The rounded leading edge lifts enemies once,
//! while the vapour stretching back toward the wand is purely visual.
use super::*;

#[cfg(test)]
mod tests;

const RELEASE: u8 = 18;
const CAST: u8 = 48;
pub(in crate::roster) const COOLDOWN: f32 = 8.;
pub(in crate::roster) const REACH: f32 = tempo::court(3000.);
const SPEED: f32 = tempo::court(4480.);
const HALF_WIDTH: f32 = 96.;
const DEPTH: f32 = 10.;
const SEGMENTS: usize = 24;
const TOP: f32 = 110.;
pub(in crate::roster) const DAMAGE: f32 = 12.;
// Both ends of the 264-unit jet are inset in the sprite. Its forward end
// emerges inside the rolling head, 60 units behind the crest.
const JET_INSET: f32 = 60.;
const JET_LENGTH: f32 = 264.;

#[derive(Clone, Default)]
pub(super) struct AirWave {
    cast: Option<Cast>,
    front: Option<Front>,
}

#[derive(Clone, Copy)]
struct Cast {
    axis: V,
    tick: u8,
}

impl AirWave {
    pub(super) fn winding_up(&self) -> bool {
        self.cast.is_some_and(|c| c.tick <= RELEASE)
    }

    pub(super) fn cancel(&mut self) {
        self.cast = None;
    }

    pub(super) fn fly(&mut self, a: &mut Arena, surface: &mut Surface) {
        if let Some(front) = &mut self.front {
            if !front.advance(a, surface, SPEED * STEP) {
                self.front = None;
            }
        }
    }
}

impl Dancer {
    pub(super) fn updraft(&mut self, a: &mut Arena, turning: bool) -> bool {
        if turning {
            self.wave.cancel();
            return false;
        }
        if a.want(E) && self.wave.cast.is_none() {
            // Lock the cursor bearing once, like a released backhand.
            // Allow E to cut into a held combo without erasing fired blasts.
            self.wave.cast = Some(Cast {
                axis: a.aim,
                tick: 0,
            });
            a.casts.clear();
            self.age = None;
            self.buffer = 0;
            self.follow_up = 0;
            self.returning = 0;
            self.tip = None;
        }
        let Some(Cast { axis, tick }) = self.wave.cast else {
            return false;
        };
        a.face(axis);
        a.walk(1., false);
        a.set(
            if !a.split_cast() {
                "wind-updraft"
            } else {
                "wind-updraft-upper"
            },
            tick as f32 / CAST as f32,
        );
        let tip = a.socket(6);
        wand_trail(a, &mut self.tip, tip, (6..=33).contains(&tick));
        a.fx.orb(tip, 3.8, ROSE, 1.);
        a.fx.orb(raise(tip, 1.), 2.2, PEARL, 1.);
        if tick < RELEASE {
            a.fx.piece("wind-wisp", raise(tip, -3.), 0.43, facing(axis), WHITE, 0.9);
        }
        if tick == RELEASE {
            // Commit the cooldown at release, so an early dash can cancel
            // the wind-up. Sweep the space between her feet and wand, too.
            a.start(E, COOLDOWN, "AIR WAVE");
            a.fx.flash(tip, 18., ROSE);
            let mut front = Front {
                origin: a.p,
                axis,
                travel: 0.,
                hit: 0,
            };
            let reach = dot(sub(xy(tip), a.p), axis).max(0.);
            if front.advance(a, &mut self.surface, reach) {
                self.wave.front = Some(front);
            }
        }
        if tick + BUFFER >= CAST && a.buttons.tap[L] {
            self.buffer = BUFFER;
        }
        self.wave.cast = (tick + 1 < CAST).then_some(Cast {
            axis,
            tick: tick + 1,
        });
        true
    }
}

// Travel is measured at the centre of the leading edge, not at the
// middle of the long, non-damaging wake. The full span is 192 units.
#[derive(Clone)]
struct Front {
    origin: V,
    axis: V,
    travel: f32,
    hit: HitMask,
}

impl Front {
    fn scale(&self) -> f32 {
        smooth(self.travel / 106.)
    }

    fn head(&self) -> V {
        offset(self.origin, self.axis, self.travel)
    }

    // Match the gently bowed lip in art/wind/air-wave.mjs. Close-range
    // contacts are swept while the gust grows out of the wand.
    fn at(&self, t: f32, scale: f32) -> V {
        let x = t * (HALF_WIDTH - DEPTH);
        let lag = 20. * (x / HALF_WIDTH).powi(2);
        let p = offset(self.head(), self.axis, -lag * scale);
        offset(p, side(self.axis), x * scale)
    }

    fn advance(&mut self, a: &mut Arena, surface: &mut Surface, travel: f32) -> bool {
        let end = (self.travel + travel).min(REACH);
        while self.travel < end {
            self.travel = (self.travel + 4.).min(end);
            let scale = self.scale();
            let head = self.head();
            let radius = 3. + (DEPTH - 3.) * scale;
            let edge: [V; SEGMENTS + 1] =
                std::array::from_fn(|i| self.at(2. * i as f32 / SEGMENTS as f32 - 1., scale));
            let extent = dist(head, edge[0]) + radius;
            // A wing can hit cover before the centre. Sweep the whole
            // front in small steps so a fast cast cannot skip a thin wall.
            if a.walls.depth(head, extent, [0., TOP]) > 0. {
                if let Some(&at) = edge
                    .iter()
                    .find(|&&p| a.walls.depth(p, radius, [0., TOP]) > 0.)
                {
                    surface.burst(at, HitSound::Normal);
                    self.break_at(a, at);
                    return false;
                }
            }
            for i in 0..a.foes.len() {
                let f = &a.foes[i];
                if self.hit & (1 << i) != 0
                    || f.hidden
                    || f.structure
                    || f.z > TOP
                    || dist(head, f.p) > extent + 15.
                    || dot(sub(f.p, self.origin), self.axis) < 0.
                    || !edge
                        .windows(2)
                        .any(|pair| near_segment(pair[0], pair[1], f.p) <= radius + 15.)
                    || !a.clear(self.origin, f.p)
                {
                    continue;
                }
                let at = f.p;
                if a.deflections.intercept(i, DAMAGE, head) {
                    self.jet(a, true);
                    return false;
                }
                self.hit |= 1 << i;
                a.strike(
                    i,
                    DAMAGE,
                    ROSE,
                    Strike {
                        knock_up: true,
                        ..Strike::touch(self.axis)
                    },
                );
                a.fx.shock(at, 34., ROSE, 0.16);
                a.fx.burst(pt(at, 15.), 10, PEARL, 128.);
            }
        }
        if self.travel >= REACH {
            self.break_at(a, self.head());
            return false;
        }
        self.draw(a);
        true
    }

    fn phase(&self) -> f32 {
        // Loop only the ten rolling poses. The other three are for release.
        ((self.travel / SPEED * 30.).floor() % 10.) / 24.
    }

    fn cloud_phase(&self) -> f32 {
        if self.travel < 88. {
            10. / 24.
        } else if self.travel < 108. {
            11. / 24.
        } else if self.travel < 140. {
            12. / 24.
        } else {
            self.phase()
        }
    }

    fn jet(&self, a: &mut Arena, disperse: bool) {
        // Keep the rear end at the cast origin until the full plume fits.
        // It then follows the leading cloud, independent of caster movement.
        let k = sat((self.travel - JET_INSET) / JET_LENGTH);
        if k < 0.02 {
            return;
        }
        let center = offset(self.head(), self.axis, -JET_INSET - JET_LENGTH * 0.5 * k);
        let mut jet = a.fx.obj(
            "wind-steam",
            pt(center, 6. + 26. * (1. - k)),
            k,
            facing(self.axis),
            WHITE,
            0.85 * smooth(k * 2.),
        );
        jet.phase = self.phase();
        jet.speed = 0.;
        if disperse {
            // Collapse toward the front without pushing the steam past cover.
            a.fx.fade(
                jet,
                k * 0.64,
                pt(mul(self.axis, 240. * k), 110.),
                0.,
                0.,
                0.17,
            );
        } else {
            a.fx.still.push(jet);
        }
    }

    fn draw(&self, a: &mut Arena) {
        let scale = self.scale();
        let time = self.travel / SPEED;
        let yaw = facing(self.axis);
        let p = offset(self.head(), self.axis, -48. * scale);
        let opacity = 0.56 + 0.31 * smooth((self.travel - 62.) / 106.);
        let mut wave = a.fx.obj("wind-wave", pt(p, 0.), scale, yaw, WHITE, opacity);
        wave.phase = self.cloud_phase();
        wave.speed = 0.;
        a.fx.still.push(wave);
        self.jet(a, false);
        a.fx.glow(pt(p, 24.), BLOOM, 0.96 * scale);
        // Looser pockets of steam peel away from the shoulders, expand,
        // and drift up as the fast centre overtakes them.
        if self.travel > 142. && pulse(time, 0.07) {
            for sign in [-1., 1.] {
                let roll = (time * 39. + sign * 1.32).sin();
                let lateral = sign * (78. + 7. * roll);
                let at = offset(offset(p, self.axis, -34.), side(self.axis), lateral);
                let vapor = a.fx.obj(
                    "wind-puff",
                    pt(at, 13. + 11. * roll),
                    0.41,
                    yaw,
                    WHITE,
                    0.83,
                );
                let drift = offset(
                    mul(self.axis, 315. + 60. * roll),
                    side(self.axis),
                    sign * 69.,
                );
                a.fx.fade(
                    vapor,
                    0.77 + 0.2 * roll,
                    pt(drift, 64. + 19. * roll),
                    0.,
                    sign * 1.2,
                    0.20,
                );
            }
        }
    }

    fn break_at(&self, a: &mut Arena, at: V) {
        self.jet(a, true);
        let scale = self.scale();
        for i in -3..=3 {
            let t = i as f32 / 3.;
            let p = pt(self.at(t, scale), 16. + 13. * (1. - t.abs()));
            if i % 2 == 0 {
                let cloud =
                    a.fx.obj("wind-puff", p, scale * 0.67, facing(self.axis), WHITE, 0.65);
                a.fx.fade(
                    cloud,
                    scale * 1.53,
                    pt(mul(side(self.axis), t * 98.), 146.),
                    0.,
                    t,
                    0.22,
                );
            }
            let mut wisp = a.fx.obj(
                "wind-wisp",
                p,
                scale,
                facing(self.axis) - t * 0.28,
                WHITE,
                0.85,
            );
            wisp.tilt_at = 3.;
            wisp.pitch = -0.52;
            a.fx.fade(
                wisp,
                0.04,
                pt(mul(side(self.axis), t * 92.), 238. - 82. * t.abs()),
                0.,
                -t,
                0.19,
            );
        }
        a.fx.burst(pt(at, 26.), 15, PEARL, 146.);
    }
}
