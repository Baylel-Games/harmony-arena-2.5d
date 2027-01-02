//! Weighted diamond mesh for Hunter Net. Gameplay tests the swept mouth,
//! never individual cosmetic knots. Geometry follows the captive's pose on
//! the fixed clock so both views see the same catch from any camera yaw.
use super::*;
use susuki::scene::SLICE_THICK;

use super::NET_HOLD as HOLD;
const COLS: usize = 16;
const ROWS: usize = 8;
const COUNT: usize = (COLS + 1) * (ROWS + 1);
const TWINE: Tint = [255, 223, 152];
const BRASS: Tint = [255, 191, 92];
const JADE: Tint = [145, 255, 183];

#[derive(Default, Clone, Copy)]
struct Knot {
    p: Point,
    prev: Point,
}

#[derive(Clone, Copy)]
struct Catch {
    index: usize,
    time: f32,
    feet: V,
}

#[derive(Clone)]
pub(super) struct Net {
    origin: V,
    from: Point,
    at: V,
    axis: V,
    flight: f32,
    time: f32,
    caught: Option<Catch>,
    knots: Box<[Knot; COUNT]>,
}

impl Net {
    pub fn new(origin: V, from: Point, at: V, direction: V) -> Self {
        let axis = towards(xy(from), at);
        let distance = dist(origin, at);
        Self {
            origin,
            from,
            at,
            axis: if axis == O { direction } else { axis },
            flight: (distance / tempo::court(2800.)).clamp(0.32, 1.28) / 1.15,
            time: 0.,
            caught: None,
            knots: Box::new([Knot::default(); COUNT]),
        }
    }

    fn center(&self, t: f32) -> Point {
        let u = sat(t / self.flight);
        let mut p = mix3(self.from, pt(self.at, 39.), u);
        p[2] += 28. * (PI * u).sin();
        p
    }

    fn spread(t: f32) -> f32 {
        0.1 + 0.9 * smooth(t * 1.15 / 0.22)
    }

    fn try_catch(&mut self, a: &mut Arena) -> bool {
        let p = self.center(self.time);
        let last = xy(self.center(self.time - STEP));
        let traveled = dist(last, xy(p));
        let width = NET_RADIUS * Self::spread(self.time);
        let side = side(self.axis);
        let mut best = f32::INFINITY;
        let mut victim = None;
        for (i, foe) in a.foes.iter().enumerate() {
            if !a.hero_target(i)
                || foe.snare_blocked
                || foe.net > 0.
                || dist(self.origin, foe.p) > NET_RANGE + 0.001
                || !a.clear(last, foe.p)
            {
                continue;
            }
            let delta = sub(foe.p, last);
            let across = dot(delta, side);
            let along = dot(delta, self.axis);
            let score = if self.time <= self.flight + STEP {
                let half = 35. * foe.scale.max(1.);
                let high = (foe.z + half - p[2]).abs();
                if across.abs() > width
                    || along < -12.
                    || along > traveled + 12.
                    || high > half + 33. * Self::spread(self.time)
                {
                    continue;
                }
                along
            } else {
                let d = (across / NET_RADIUS).powi(2) + (along / tempo::court(320.)).powi(2);
                if d > 1. || foe.z > 23. || foe.ground_immune {
                    continue;
                }
                d
            };
            if score < best {
                best = score;
                victim = Some(i);
            }
        }
        if let Some(i) = victim {
            // A thrown web is a projectile until it settles into a trap.
            if self.time <= self.flight + STEP && a.deflections.intercept(i, NET_DAMAGE, xy(p)) {
                return false;
            }
            self.caught = Some(Catch {
                index: i,
                time: self.time,
                feet: a.foes[i].p,
            });
            a.strike(
                i,
                NET_DAMAGE,
                GOLD,
                Strike::touch(self.axis).sounding(HitSound::Net).from(last),
            );
            a.foes[i].net = HOLD;
            a.foes[i].tag("NETTED", HOLD);
        }
        true
    }

    pub(super) fn holding(&self) -> bool {
        self.caught.is_some()
    }

    pub fn tick(&mut self, a: &mut Arena) -> bool {
        self.time += STEP;
        if self.caught.is_none() {
            if self.time <= self.flight + STEP {
                let last = xy(self.center(self.time - STEP));
                let next = xy(self.center(self.time));
                if !a.clear(last, next) {
                    a.fx.burst(pt(last, 36.), 7, GOLD, 85.);
                    return false;
                }
            }
            if self.time > self.flight + 14. || !self.try_catch(a) {
                return false;
            }
        }
        // When an escape moves the hero beyond the ground pins, release
        // the root and cloth in the same fixed step.
        if let Some(c) = self.caught {
            let f = &mut a.foes[c.index];
            if dist(f.p, c.feet) > tempo::court(150.) {
                f.net = 0.;
                if f.tag == "NETTED" {
                    f.tag_left = 0.;
                }
            }
        }
        let captive = self.caught.map(|c| a.foes[c.index]);
        if captive.is_some_and(|f| f.net <= 0.) {
            return false;
        }
        let cast = self.caught.map_or(self.time, |h| h.time);
        let p = self.center(cast);
        let held = captive.map_or(0., |f| HOLD - f.net);
        let open = Self::spread(cast);
        let flat = smooth((cast - self.flight) / 0.24);
        let tight = smooth(held / 0.26);
        let loose = smooth((held - 1.62) / 0.18);
        let axis = self.axis;
        let across = side(axis);
        let recoil = (-held * 6.5).exp() * (held * 30.).sin();
        let phase = self.time;
        // Only alternating vertices are knots. A weighted corner settles
        // earlier than the loose centre of the web.
        for j in 0..=ROWS {
            let v = j as f32 / ROWS as f32;
            let y = 2. * v - 1.;
            for i in ((j & 1)..=COLS).step_by(2) {
                let u = i as f32 * 2. / COLS as f32 - 1.;
                let edge = (u.abs() + y.abs()) * 0.5;
                let ripple = (phase * 20. + 4. * u + 2.1 * y).sin();
                let slack = (1. - u * u) * (1. - y * y);
                let wide = NET_RADIUS * u * open * (1. - 0.48 * y * y).sqrt();
                let back = (-32. * slack + 3.2 * ripple) * open;
                let mouth = offset(offset(xy(p), across, wide), axis, back);
                let h = p[2]
                    + open
                        * (33. * y * (1. - 0.46 * u * u).sqrt() - 5. * (1. - u * u) + 1.7 * ripple);
                let floor = offset(
                    offset(self.at, across, wide),
                    axis,
                    tempo::court(320.) * y * (1. - 0.48 * u * u).sqrt(),
                );
                let mut goal = mix3(pt(mouth, h), pt(floor, 1.7), flat);
                if let Some(f) = captive {
                    let s = f.scale.max(1.);
                    let (radius, height) = match f.form {
                        Some(Colossus | Boran) => (28., 72.),
                        Some(Ghoul) => (27., 45.),
                        Some(Kumbaba) => (18., 51.),
                        Some(Bekonto) => (18., 54.),
                        Some(StarBoy | WindDancer) => (17.5, 54.),
                        Some(Scorch | Elder | Saya | Varek) => (18.5, 54.),
                        Some(Abaraku) => (17.5, 60.),
                        None => (17., 42.),
                    };
                    let wrap = smooth((held - 0.04 * u.abs()) / 0.245);
                    let angle = u * (1.42 + 1.83 * wrap)
                        + y * 0.24
                        + 0.066 * (v * 8. + phase * 4.).sin()
                        + ripple * (0.028 + 0.055 * (1. - tight));
                    // A laced back, flared lower hem, narrow waist and an
                    // open collar. Keep the head above the last strand.
                    let arms = if f.form == Some(Colossus) {
                        9. * smooth((v - 0.19) / 0.36) * (1. - smooth((v - 0.73) / 0.3))
                    } else {
                        0.
                    };
                    let r = s
                        * (radius + arms + 5. * (1. - v).powi(4) + 2.5 * y * y
                            - 2.8 * (v * PI).sin()
                            + 0.72 * ripple
                            + 14. * (1. - wrap)
                            + 10. * loose);
                    let lean = mix(f.hips, f.chest, smooth((v - 0.34) / 0.66));
                    let body = offset(f.p, lean, smooth(v * 2.));
                    let pos = offset(
                        offset(body, axis, -angle.cos() * r - 6. * v * recoil),
                        across,
                        angle.sin() * r,
                    );
                    let z = f.z
                        + s * (3.
                            + height * v * (1. - 0.56 * loose)
                            + 2.1 * (angle * 2. + v * 3.).sin()
                            + 1.2 * (angle + phase * 5.).cos()
                            + 4. * recoil);
                    goal = mix3(goal, pt(pos, z), tight);
                }
                let knot = &mut self.knots[j * (COLS + 1) + i];
                if phase <= STEP || (flat == 1. && tight == 0.) {
                    knot.p = goal;
                    knot.prev = goal;
                } else {
                    let last = knot.p;
                    for k in 0..3 {
                        let speed = (last[k] - knot.prev[k]) * (0.57 - edge * 0.11);
                        knot.p[k] += speed + (goal[k] - last[k]) * (0.21 + 0.18 * edge);
                    }
                    knot.prev = last;
                }
                knot.p[2] = knot.p[2].max(1.35);
            }
        }
        if captive.is_none() && phase < self.flight {
            a.fx.sight(self.at, NET_RADIUS, BRASS, phase * 2.5);
        }
        if let Some(f) = captive {
            if cross_at(held, 0.235) {
                for sign in [-1., 1.] {
                    let p = offset(f.p, across, 17. * sign);
                    a.fx.burst(pt(p, f.z + 6.), 7, TWINE, 69.);
                }
            }
            if cross_at(held, 1.70) {
                a.fx.burst(f.body(32.), 9, JADE, 96.);
            }
            // Concealment must also hide a snare that would give away the target.
            if f.hidden {
                return true;
            }
        }
        self.draw(a, held, flat, tight, loose, captive);
        true
    }

    fn draw(
        &self,
        a: &mut Arena,
        held: f32,
        flat: f32,
        tight: f32,
        loose: f32,
        captive: Option<Dummy>,
    ) {
        let opacity = (1. - loose) * (1. - 0.26 * flat * (1. - tight));
        let at = |i: usize, j: usize| self.knots[j * (COLS + 1) + i].p;
        let cinch = 1. - sat((held - 0.25).abs() / 0.092);
        let fx = &mut a.fx;
        let s = captive.map_or(1., |f| f.scale.max(1.));
        for j in 0..=ROWS {
            let shine = cinch * 0.31
                + if captive.is_some() {
                    0.18 * sat(1. - ((held * 11. - j as f32).rem_euclid(11.) - 1.).abs())
                } else {
                    0.
                };
            for i in ((j & 1)..=COLS).step_by(2) {
                let p = at(i, j);
                if j > 0 {
                    if i > 0 {
                        cord(fx, at(i - 1, j - 1), p, WHITE, opacity, shine);
                    }
                    if i < COLS {
                        cord(fx, at(i + 1, j - 1), p, TWINE, opacity, shine * 0.78);
                    }
                }
                let hem = j == 0 || j == ROWS;
                if hem && i >= 2 {
                    cord(fx, at(i - 2, j), p, BRASS, opacity, cinch * 0.18);
                }
                if (i == 0 || i == COLS) && j >= 2 {
                    cord(fx, at(i, j - 2), p, BRASS, opacity, shine);
                }
                if hem || (i + j) % 4 == 0 {
                    fx.piece(
                        "net-bind",
                        raise(p, -1.95 * s),
                        0.62 * s,
                        0.,
                        WHITE,
                        opacity,
                    );
                }
                if hem && (i == 0 || i == COLS) && tight < 1. {
                    fx.piece(
                        "net-weight",
                        raise(p, -3.),
                        0.86,
                        self.time * 7.,
                        WHITE,
                        opacity * (1. - tight),
                    );
                }
            }
        }
        // The four lead weights plant on the court while the upper edge
        // tightens. All four ties let go before the web disappears.
        if let Some(f) = captive {
            if tight > 0.10 && f.z < 24. {
                for i in [2, 6, 10, 14] {
                    let base = self.caught.map_or(f.p, |c| c.feet);
                    let d = polar(facing(self.axis) + PI * (0.25 + (i / 4) as f32 * 0.5));
                    let spread = if f.form == Some(Colossus) { 44. } else { 35. };
                    let anchor = pt(mix(xy(at(i, 0)), offset(base, d, spread * s), tight), 1.);
                    let alpha = opacity * tight * (1. - sat(f.z / 24.));
                    cord(fx, at(i, 2), raise(anchor, 4.), TWINE, alpha, cinch * 0.4);
                    fx.piece("net-weight", anchor, 0.93 * s, facing(d), WHITE, alpha);
                    if cinch > 0. {
                        fx.star(raise(anchor, 6.), 10. * cinch, JADE, cinch);
                    }
                }
            }
        }
    }

    // Use the final muzzle pose, which is chosen after collision checks.
    pub(super) fn leads(&self, a: &mut Arena) {
        if self.time < STEP || a.tumbling() || dist(xy(self.from), a.p) > 120. {
            return;
        }
        let release = if let Some(c) = self.caught {
            if a.foes[c.index].hidden {
                return;
            }
            smooth((self.time - c.time - 0.045) / 0.14)
        } else {
            smooth((self.time - self.flight) / 0.16)
        };
        if release > 0.99 {
            return;
        }
        let muzzle = a.socket(6);
        for i in [4, 12] {
            let p = self.knots[4 * (COLS + 1) + i].p;
            let mut tail = muzzle;
            let n = (dist(xy(muzzle), xy(p)) / 54.).ceil().clamp(2., 16.) as usize;
            for k in 1..=n {
                let u = k as f32 / n as f32;
                let mut q = mix3(muzzle, p, u);
                q[2] = (q[2] - (11. + 36. * release) * u * (1. - u)).max(1.5);
                cord(&mut a.fx, tail, q, BRASS, 0.55 * (1. - release), 0.);
                tail = q;
            }
        }
    }
}

/// A real volume, aligned end to end in XYZ. Choose the closest nominal
/// length to keep the weave legible without a thick band across the hero.
fn cord(fx: &mut Effects, from: Point, to: Point, tint: Tint, alpha: f32, shine: f32) {
    let v = sub(xy(to), xy(from));
    let up = to[2] - from[2];
    let span = len(v);
    let length = span.hypot(up);
    if length < 0.72 || alpha < 0.01 {
        return;
    }
    let (id, unit) = if length < 14. {
        ("net", 24.)
    } else if length < 31. {
        ("net-long", 44.)
    } else {
        ("net-lead", 96.)
    };
    let scale = length / unit;
    let mut o = fx.obj(
        id,
        raise(mix3(from, to, 0.5), -2. * SLICE_THICK * scale),
        scale,
        facing(v),
        tint,
        alpha,
    );
    o.tilt_at = 2.;
    o.pitch = -up.atan2(span);
    o.roll = 0.0001;
    o.flash = shine;
    fx.still.push(o);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{art, start};

    #[test]
    fn hunter_net_passes_through_minions_and_camp_units_and_waits_for_a_hero() {
        for on_ground in [false, true] {
            let (mut scene, mut field) = start();
            field.select(&mut scene, art(), Bekonto, true);
            let a = &mut field.roster.a;
            a.dueling = true;
            a.walls = World::new(vec![]);
            let goal = add(a.p, [300., 0.]);
            let mut net = Net::new(a.p, pt(a.p, 48.), goal, [1., 0.]);
            a.foes[0].form = None;
            a.foes[0].lane_unit = !on_ground;
            a.foes[0].p = if on_ground { goal } else { add(a.p, [150., 0.]) };
            a.foes[1].form = Some(Scorch);
            a.foes[1].p = if on_ground { add(goal, [0., 160.]) } else { goal };
            for _ in 0..84 {
                a.fx.tick();
                assert!(net.tick(a));
                if net.holding() {
                    break;
                }
            }
            if on_ground {
                assert!(!net.holding());
                a.foes[1].p = goal;
                assert!(net.tick(a));
            }
            assert_eq!(net.caught.map(|c| c.index), Some(1));
            assert_eq!((a.foes[0].net, a.foes[0].damage), (0., 0.));
            assert_eq!((a.foes[1].net, a.foes[1].damage), (HOLD, 9.));
        }
    }

    #[test]
    fn a_high_jump_clears_the_mouth_but_the_landing_can_trigger_the_trap() {
        let (mut scene, mut field) = start();
        field.select(&mut scene, art(), Bekonto, true);
        let a = &mut field.roster.a;
        let goal = add(a.p, [239., 0.]);
        let mut net = Net::new(a.p, pt(a.p, 48.), goal, [1., 0.]);
        a.foes[0].p = goal;
        a.foes[0].z = 139.;
        a.foes[1].p = add(goal, [0., 384.]);
        for _ in 0..123 {
            a.fx.tick();
            assert!(net.tick(a));
            assert!(!net.holding());
        }
        let vertex = net.knots[0];
        assert!((vertex.p[2] - 1.7).abs() < 0.01);
        a.foes[0].z = 0.;
        a.foes[0].p = add(goal, [0., NET_RADIUS + 1.]);
        assert!(net.tick(a) && !net.holding());
        a.foes[0].p = add(goal, [0., NET_RADIUS - 1.]);
        assert!(net.tick(a) && net.holding());
        assert_eq!(a.foes[0].net, HOLD);
        assert_eq!(a.foes[0].hit_count, 1);
        a.foes[0].p = goal;
        assert!(!net.tick(a));
        assert_eq!(a.foes[0].net, 0.);
        assert_eq!(a.foes[0].tag_left, 0.);
    }
}
