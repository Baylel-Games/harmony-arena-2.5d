//! Visual-only world-space chain. The simulation owns the points and
//! snapshots clone them. Rendering never advances time or changes combat.
use super::*;
#[cfg(test)]
#[path = "chain_tests.rs"]
mod tests;

const LINKS: usize = BALL;
const STEP_LEN: f32 = 7.5;
const FREE: usize = 3;
const SHORT: f32 = 6.4;
type Rope = [Point; LINKS + 1];

#[derive(Clone)]
pub(in crate::roster) struct Chain {
    p: Rope,
    loose: [Point; FREE + 1],
    older: [Point; FREE + 1],
    entry: Rope,
    feet: Point,
    last: Option<(Move, f32)>,
    blend: f32,
    spin: f32,
    roll: f32,
    idle: f32,
    reel: f32,
}

fn distance(a: Point, b: Point) -> f32 {
    let [x, y, z] = minus(a, b);
    (x * x + y * y + z * z).sqrt()
}
fn plus(a: Point, b: Point) -> Point {
    std::array::from_fn(|i| a[i] + b[i])
}
fn minus(a: Point, b: Point) -> Point {
    std::array::from_fn(|i| a[i] - b[i])
}
fn times(p: Point, n: f32) -> Point {
    p.map(|v| v * n)
}
fn weight(j: usize) -> f32 {
    j as f32 / BALL as f32
}
fn floor(j: usize) -> f32 {
    if j == BALL {
        10.45
    } else {
        1.83
    }
}

fn gear(a: &Arena) -> Option<(&'static str, usize, &'static [Point; 27])> {
    let Pose { id, u } = a.current();
    let rig = RIGS.get(id)?;
    let cyclic = matches!(id, "varek-walk" | "varek-run" | "varek-idle");
    let n = rig.keys.len();
    let index = (sat(u) * (if cyclic { n } else { n - 1 }) as f32).round() as usize % n;
    let frame = rig.keys[index];
    Some((id, frame, &rig.parts[frame]))
}
impl Chain {
    fn new(p: Rope, feet: Point) -> Self {
        let loose = std::array::from_fn(|i| mix3(p[0], p[BALL], i as f32 / FREE as f32));
        Self {
            p,
            loose,
            older: loose,
            entry: p,
            feet,
            last: None,
            blend: 0.,
            spin: 0.,
            roll: 0.,
            idle: 0.,
            reel: 1.,
        }
    }
    pub(super) fn takeoff(&self, c: &Cast, rest: Point) -> Point {
        if dist(c.start, xy(self.feet)) > 500. {
            return rest;
        }
        if self.last.is_some_and(|(m, t)| m == c.kind && t <= c.f) {
            self.entry[BALL]
        } else {
            self.p[BALL]
        }
    }
    pub(in crate::roster::varek) fn head(&self) -> Point {
        self.p[BALL]
    }

    // Only three links hang below the glove. Integrate them in world space
    // even during an attack so they already have the wrist's momentum as
    // the last loop winds back onto the hand. The free tip is never tied to
    // a walking animation, a particular direction or a screen-space offset.
    fn pendulum(&mut self, a: &Arena, anchor: Point) -> Rope {
        let old = self.loose;
        let dir = polar(a.yaw);
        let side = side(dir);
        let speed = sat(len(a.vel) / 230.);
        let travel = dist(xy(self.feet), a.p);
        let moving = speed > 0.06 || travel > 0.28 || a.z > 0.;
        self.idle = if moving { 0. } else { self.idle + STEP };
        let settle = smooth((self.idle - 0.07) / 0.43);
        let kick = a.vz > 80. && self.feet[2] <= 1.5 && a.z > 1.5;
        let landing = self.feet[2] > 0. && a.z == 0.;
        let end = hanging(anchor, dir);
        let mut p = old;
        p[0] = anchor;
        for i in 1..=FREE {
            let t = i as f32 / FREE as f32;
            let mut v = minus(old[i], self.older[i]);
            let speed3 = distance(v, [0.; 3]);
            v = times(v, (6.2 / speed3.max(6.2)) * (0.979 - settle * 0.058));
            let beat = (a.cycle * TAU - 1.2 * t).sin();
            let swing = 0.028 * speed * beat - 0.028 - if kick { 1.53 * t } else { 0. };
            let gust = add(mul(a.vel, -0.00042 * t), mul(side, swing));
            let impulse = if landing { 1.23 * t } else { 0. };
            let mut q = plus(plus(old[i], v), pt(gust, impulse - 1410. * STEP * STEP));
            let rest = mix3(anchor, end, t);
            q = mix3(q, rest, 0.0016 + settle * 0.006);
            p[i] = q;
        }
        let boots = [a.socket(2), a.socket(3)];
        for pass in 0..12 {
            for j in 1..=FREE {
                let i = if pass % 2 == 0 { FREE + 1 - j } else { j };
                let delta = minus(p[i], p[i - 1]);
                let d = distance(p[i], p[i - 1]).max(0.00001);
                let error = times(delta, (d - SHORT * a.scale) / d);
                let share = if i == 1 {
                    0.
                } else if i == FREE {
                    0.72
                } else {
                    0.5
                };
                p[i - 1] = plus(p[i - 1], times(error, share));
                p[i] = minus(p[i], times(error, 1. - share));
                p[i][2] = p[i][2].max(if i == FREE { floor(BALL) } else { floor(1) });
            }
            if pass % 3 == 2 {
                let head = &mut p[FREE];
                for boot in boots {
                    if (boot[2] - head[2]).abs() < 17. {
                        let d = dist(xy(*head), xy(boot));
                        if d < 14. && d > 0.01 {
                            *head =
                                pt(offset(xy(boot), towards(xy(boot), xy(*head)), 14.), head[2]);
                        }
                    }
                }
            }
        }
        let h = p[FREE];
        let last = xy(old[FREE]);
        let pos = a
            .walls
            .move_circle(last, sub(xy(h), last), 7., [h[2] - 7., h[2] + 7.])
            .pos;
        if dist(pos, xy(anchor)) < FREE as f32 * SHORT + 3. {
            p[FREE] = pt(pos, h[2]);
        }
        self.older = old;
        self.loose = p;
        std::array::from_fn(|i| {
            let pos = weight(i) * FREE as f32;
            let k = (pos as usize).min(FREE - 1);
            mix3(p[k], p[k + 1], pos - k as f32)
        })
    }

    fn free(&mut self, a: &Arena, short: &Rope) {
        let old = self.p[BALL];
        if self.last.take().is_some() {
            self.entry = self.p;
            self.reel = 0.;
        }
        // Interrupted casts still wind in over a few frames. Pin the hand
        // immediately, roll the bend down the links and collect the head last.
        self.reel = (self.reel + DF / 10.).min(1.);
        if self.reel >= 1. {
            self.p = *short;
        } else {
            for i in 0..=BALL {
                let u = weight(i);
                let toward = smooth(1. - u * (1. - self.reel));
                self.p[i] = mix3(self.entry[i], short[i], toward);
            }
        }
        let h = self.p[BALL];
        let delta = minus(h, old);
        self.roll = self.roll * 0.84 + 0.16 * (distance(h, old) * 0.12).min(0.59);
        self.spin =
            (self.spin + (delta[0] * 0.072 + delta[1] * 0.044).clamp(-0.4, 0.4)).rem_euclid(TAU);
        self.feet = a.feet();
    }

    fn drive(&mut self, a: &Arena, c: &Cast, path: Rope) {
        let first = self.last.is_none_or(|(m, f)| {
            c.f < f
                || (m != c.kind
                    && !matches!(
                        (m, c.kind),
                        (Lash1, Lash2) | (Lash2, Lash3) | (Toss, Cut) | (Stake, Flip)
                    ))
        });
        if first {
            self.entry = self.p;
            self.blend = 0.
        }
        let span = match c.kind {
            Pursuit | Vault => 3.,
            Bell => 6.,
            Snare => 7.,
            Stake | Flip => 9.,
            Lash1 | Lash2 | Lash3 => (Hunter::lash_contact(c.kind) - c.f + DF).clamp(0.5, 8.),
            Toss | Cut => 10.,
            Judgment => 11.,
        };
        let limb = if matches!(c.kind, Lash1 | Lash2 | Lash3) && c.f >= Hunter::lash_contact(c.kind)
        {
            1.
        } else {
            0.
        };
        self.blend = (self.blend + DF / span).max(limb).min(1.);
        for i in 0..=BALL {
            // The tether tip already launches from the previous world
            // position. Only the interior links need a second blend.
            let mut fade = smooth(self.blend + (1. - weight(i)) * (1. - self.blend));
            if matches!(c.kind, Snare | Pursuit | Vault) {
                fade += (1. - fade) * weight(i).powi(3);
            }
            let mut p = mix3(self.entry[i], path[i], fade);
            if i > 0 {
                p[2] = p[2].max(floor(i))
            }
            self.p[i] = p;
        }
        let rate = match c.kind {
            Lash1 | Lash2 | Lash3 => 0.163,
            Bell => 0.25,
            Snare if c.hit && (14. ..34.).contains(&c.f) => 0.30,
            Pursuit | Snare | Vault => 0.23,
            Stake | Flip if c.f >= 22. => 0.09,
            Toss | Cut if (22. ..70.).contains(&c.f) => 0.085,
            _ => 0.,
        };
        self.spin = (self.spin + rate * DF).rem_euclid(TAU);
        self.roll = 0.8 * self.roll + 0.2 * (rate * 2.7).min(0.57);
        self.last = Some((c.kind, c.f));
        self.idle = 0.;
        self.feet = a.feet();
    }
}

fn tether_path(a: &Arena, c: &Cast, hand: Point) -> Rope {
    let rush = c.kind == Pursuit;
    let vault = c.kind == Vault;
    let end = if vault {
        vault_tip(c, c.f)
    } else {
        tether(a, c, c.f)
    };
    let (launch, release, finish) = if vault {
        (8., 8., 23.)
    } else if rush {
        (6., 11.5, 26.)
    } else if c.hit {
        (14., 34., 54.)
    } else {
        (14., 14., 34.)
    };
    let out = smooth(c.f / launch);
    let back = smooth((c.f - release) / (finish - release));
    let cast = out * (1. - back);
    let bend = (PI * out).sin() + (PI * back).sin();
    let tension = if rush || vault {
        0.
    } else {
        (c.f * 0.73).sin() * smooth((c.f - 16.) / 4.)
    };
    let d = distance(hand, end);
    std::array::from_fn(|i| {
        if i == 0 {
            return hand;
        }
        if i == BALL {
            return end;
        }
        let u = weight(i);
        let bell = (PI * u).sin();
        let swing = if rush {
            24.
        } else if vault {
            32.
        } else {
            41.
        };
        let p = mix3(hand, end, u);
        let sideways = bell * (bend * swing * (0.5 + u) + tension * 1.7);
        let height = bell * (bend * 25. - cast * d.min(365.) * 0.025);
        pt(
            offset(xy(p), side(c.axis), -sideways),
            (p[2] + height).max(1.86),
        )
    })
}

// Start with the short chain at rest; do not emit one frame of the former
// floor-length pose while spawning, teleporting or switching fighters.
pub(super) fn hanging(hand: Point, axis: V) -> Point {
    let at = offset(offset(xy(hand), side(axis), -6.5), axis, -1.7);
    pt(at, (hand[2] - 18.).max(floor(BALL)))
}
fn short_line(hand: Point, axis: V) -> Rope {
    let head = hanging(hand, axis);
    std::array::from_fn(|i| mix3(hand, head, weight(i)))
}

impl Arena {
    pub(in crate::roster) fn advance_whip(&mut self, cast: Option<&Cast>, water: Option<&Water>) {
        let Some((_, _, _)) = gear(self) else {
            return;
        };
        let axis = polar(self.yaw);
        let hand = self.socket(6);
        let drive = cast
            .filter(|_| self.pose.is_some() && !self.tumbling())
            .and_then(|c| {
                let (path, recover) = match c.kind {
                    Snare | Pursuit | Vault => (tether_path(self, c, hand), 0.),
                    Toss | Cut if c.f < 22. || c.f >= 94. => return None,
                    Lash1 | Lash2 | Lash3 | Toss | Cut | Bell => {
                        let (key, t) = performance(c, c.f);
                        let eye = RIGS[key].sample(t, EYE);
                        let root = self.feet();
                        let diff = minus(hand, world(root, axis, eye, self.scale));
                        let path = std::array::from_fn(|i| {
                            let local = lash_point(c, c.f, i, water);
                            let p = world(root, axis, local, self.scale);
                            plus(p, times(diff, 1. - weight(i)))
                        });
                        let reel = match c.kind {
                            Lash1 => smooth((c.f - 33.) / 20.),
                            Lash2 => smooth((c.f - 59.) / 24.),
                            Lash3 => smooth((c.f - 100.) / 23.),
                            Bell => smooth((c.f - 48.) / 10.),
                            Toss => smooth((c.f - 49.) / 18.),
                            Cut => smooth((c.f - 71.) / 22.),
                            _ => 0.,
                        };
                        (path, reel)
                    }
                    // Varek keeps the weapon coiled during the incantation
                    // and stake flip. The free tip still lags and rebounds.
                    Judgment | Stake | Flip => return None,
                };
                Some((c, path, recover))
            });
        let mut chain = self
            .whip
            .take()
            .unwrap_or_else(|| Box::new(Chain::new(short_line(hand, axis), self.feet())));
        if dist(xy(chain.feet), self.p) > 90. {
            *chain = Chain::new(short_line(hand, axis), self.feet());
        }
        let short = chain.pendulum(self, hand);
        if let Some((c, mut path, recover)) = drive {
            if recover > 0. {
                for i in 1..=BALL {
                    path[i] = mix3(path[i], short[i], recover);
                }
            }
            chain.drive(self, c, path);
        } else {
            chain.free(self, &short);
        }
        self.whip = Some(chain);
    }
    // Two turns around the actual fist and handle. The radial frame is
    // computed in character space so the far side disappears behind the
    // glove and comes back into view when the camera or the wrist turns.
    fn wrap_varek(&self, pieces: &mut Vec<Object>, eye: Point, amount: f32) {
        if amount < 0.035 {
            return;
        }
        let palm = self.socket(0);
        let unit = |v: Point| times(v, 1. / distance(v, [0.; 3]).max(0.0001));
        let cross =
            |[a, b, c]: Point, [x, y, z]: Point| [b * z - c * y, c * x - a * z, a * y - b * x];
        let axis = unit(minus(eye, palm));
        let forward = polar(self.yaw);
        let u = cross(axis, pt(forward, 0.));
        let u = unit(if distance(u, [0.; 3]) < 0.16 {
            cross(axis, pt(side(forward), 0.))
        } else {
            u
        });
        let v = cross(axis, u);
        let point = |s: f32| {
            let turn = s * 2.15 * TAU - 0.53;
            let radius = self.scale * (7.3 - s * 0.68);
            // The final half-turn runs diagonally into the outgoing eye.
            let close = 1. - smooth((s - 0.912) / 0.088);
            let spoke = plus(times(u, turn.cos()), times(v, turn.sin()));
            let core = plus(palm, times(axis, (s * 12.98 - 1.85) * self.scale));
            plus(core, times(spoke, radius * close))
        };
        let count = (amount * 16.).ceil() as usize;
        let mut start = eye;
        for i in 1..=count {
            let b = point(1. - i as f32 / 16.);
            let d = minus(b, start);
            let mut link = piece(
                &self.fx,
                if i % 2 == 0 { "iron-1" } else { "iron-0" },
                mix3(start, b, 0.5),
                2.5,
                self.scale * 0.855,
                facing(xy(d)),
                [len(xy(d)).atan2(d[2]), 0.0001],
            );
            link.opacity = self.alpha * sat(amount * 16. - (i - 1) as f32);
            link.tint = if i % 2 == 0 {
                [200, 211, 240]
            } else {
                [156, 169, 207]
            };
            pieces.push(link);
            start = b;
        }
    }

    pub(in crate::roster) fn carry_varek(&self, pieces: &mut Vec<Object>) {
        if gear(self).is_none() {
            return;
        }
        let axis = polar(self.yaw);
        let hand = self.socket(6);
        let (points, spin, roll): (Rope, f32, f32) = if let Some(chain) = self
            .whip
            .as_ref()
            .filter(|v| dist(xy(v.feet), self.p) < 90.)
        {
            // Resolve any late duel displacement without unpinning the grip.
            let diff = minus(hand, chain.p[0]);
            (
                std::array::from_fn(|i| plus(chain.p[i], times(diff, 1. - weight(i)))),
                chain.spin,
                chain.roll,
            )
        } else {
            (short_line(hand, axis), 0., 0.)
        };
        // Link pitch is invariant. Meter the number of unspooled links by
        // arc length rather than stretching metal when the range changes.
        let mut s = [0.; BALL + 1];
        for i in 1..=BALL {
            s[i] = s[i - 1] + distance(points[i - 1], points[i]);
        }
        let length = s[BALL];
        let wound = 1. - smooth((length / self.scale - 26.) / 94.);
        self.wrap_varek(pieces, hand, wound);
        let count = (length / (STEP_LEN * self.scale)).round().clamp(1., 72.) as usize;
        let mut start = hand;
        let mut k = 1;
        for i in 1..=count {
            let goal = length * i as f32 / count as f32;
            while k < BALL && s[k] < goal {
                k += 1
            }
            let b = if i == count {
                points[BALL]
            } else {
                mix3(
                    points[k - 1],
                    points[k],
                    sat((goal - s[k - 1]) / (s[k] - s[k - 1]).max(0.00001)),
                )
            };
            let delta = sub(xy(b), xy(start));
            let pitch = len(delta).atan2(b[2] - start[2]);
            let mut link = piece(
                &self.fx,
                if i % 2 == 0 { "iron-0" } else { "iron-1" },
                mix3(start, b, 0.5),
                2.5,
                self.scale,
                facing(delta),
                [pitch, 0.0001],
            );
            link.opacity = self.alpha;
            pieces.push(link);
            start = b;
        }
        let mut head = piece(
            &self.fx,
            "mace",
            start,
            6.5,
            self.scale,
            self.yaw - spin - 0.14,
            [-0.07 + roll * spin.sin(), 0.1 + roll * (spin * 0.5).sin()],
        );
        head.opacity = self.alpha;
        pieces.push(head);
    }
}
