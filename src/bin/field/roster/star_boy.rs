//! Lightpath, both hands, Cannon, Barrage and Flicker have independent clocks.
//! A held RMB can cross a transfer. The shot level freezes on release.
use super::*;
#[cfg(test)]
mod skill_tests;
mod sunlight;
// Lightpath climbs after a floor hit. Use its projected distance for
// the two legs and the full horizontal range for straight lock-on skills.
const PATH_RANGE: f32 = tempo::air(4680.);
const PATH_SPEED: f32 = tempo::air(13050.);
const LOCK_RANGE: f32 = tempo::SKILL_REACH;
// C and R share the opening beam. With a 15-unit target radius the
// lateral tolerance is now 25 units. Follow-up strikes are unchanged.
const ASSAULT_RADIUS: f32 = 10.;
const CANNON_COMMIT: f32 = 0.125;
const CANNON_WIDTH: f32 = 6.;
const CANNON_RANGE: f32 = tempo::SKILL_REACH;
const CANNON_DAMAGE: [f32; 5] = [25., 35., 47., 53., 60.];
const CANNON_SHOVE_CM: f32 = 160.;
const SHOT_SPEED: f32 = tempo::court(14500.);
const FLICKER: f32 = tempo::court(900.);
fn splash_radius(level: usize) -> f32 {
    // Keep the blast and its warning independent of the direct-hit balance.
    tempo::area(450.) * [35., 41., 47., 53., 60.][level] / 35.
}
const TRANSFER: f32 = 0.1;
const TWIN: f32 = 7. / 30. / 0.9;
#[cfg(test)]
const BARRAGE_COUNT: usize = 10;
const PATH_WINDUP: f32 = 0.18;
const VOLLEY_RELEASE: f32 = 5. / 30.;
const VOLLEY_TRANSFER: f32 = VOLLEY_RELEASE + 1. / 12.;
const VOLLEY_HIT: f32 = VOLLEY_TRANSFER + 7. / 30.;
const DIVINE_RELEASE: f32 = 11. / 60.;
// Launch and impact frames on the 60 Hz Divine Punishment clip.
const DIVINE: [(f32, f32); 4] = [(17., 30.), (42., 54.), (66., 81.), (92., 120.)];
const BEAM_LIFE: f32 = 0.21;
fn launch_time(index: usize) -> f32 {
    0.3 + 0.15 * (index + 1) as f32
}

#[derive(Clone)]
struct Pulse {
    origin: V,
    range: f32,
    from: Point,
    to: Point,
    t: f32,
    duration: f32,
    pair: bool,
    marked: Option<usize>,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Ray {
    Lock,
    Transfer,
    Cannon,
    Finale,
}
#[derive(Clone)]
struct Beam {
    from: Point,
    to: Point,
    life: f32,
    width: f32,
    ray: Ray,
}
impl Beam {
    fn new(from: Point, to: Point, width: f32, ray: Ray) -> Self {
        Self {
            from,
            to,
            width,
            ray,
            life: BEAM_LIFE,
        }
    }
}
#[derive(Clone)]
struct Warp {
    age: f32,
    from: Point,
    to: Point,
    up: bool,
}
#[derive(Clone, Default)]
struct Cannon {
    time: f32,
    released: Option<f32>,
    // Store a world point, never a foe slot. Movement changes the ray's
    // origin but neither the cursor nor a moving target can steer the shot.
    fixed_point: Option<V>,
    fired: bool,
    level: usize,
}
#[derive(Clone, Default)]
struct Path {
    age: f32,
    origin: Point,
    knee: Point,
    end: Point,
    first: f32,
    second: f32,
    hit: crate::HitMask,
    arrived: bool,
}
impl Path {
    // Both simulation and rendering use the actual bend, including a
    // truncated first leg or a reflection off cover.
    fn distance(&self) -> f32 {
        ((self.age - PATH_WINDUP) * PATH_SPEED).max(0.)
    }
    fn tips(&self, travel: f32) -> (Point, Point) {
        (
            mix3(self.origin, self.knee, sat(travel / self.first)),
            mix3(
                self.knee,
                self.end,
                sat((travel - self.first) / self.second.max(0.01)),
            ),
        )
    }
}
#[derive(Clone, Default)]
struct Assault {
    age: f32,
    target: Option<usize>,
    axis: V,
    hit: bool,
}
#[derive(Clone, Default)]
pub(super) struct Light {
    shots: Vec<Pulse>,
    combo: Option<(usize, u8)>,
    mark: Option<(usize, u8, f32)>,
    echo: Option<(Point, f32)>,
    meteor: bool,
    hovering: Option<(f32, u8)>,
    nova: Option<V>,
    embers: Vec<sunlight::Afterglow>,
    beams: Vec<Beam>,
    flares: Vec<sunlight::Flare>,
    chain: Vec<u32>,
    hand: usize,
    twin: f32,
    cannon: Option<Cannon>,
    barrage: Option<(f32, usize)>,
    path: Option<Path>,
    warp: Option<Warp>,
    volley: Option<Assault>,
    divine: Option<Assault>,
    pub(super) spent: usize,
    pub(super) refill: f32,
    buffer: bool,
    wait_release: bool,
    framing: f32,
    pub(super) pulses: usize,
    pub(super) orbs: usize,
    pub(super) cannon_level: usize,
    pub(super) aim_path: Option<(Point, Point, usize)>,
}
impl Light {
    pub(super) fn retire_target(&mut self, slot: usize) {
        if self.combo.is_some_and(|(i, _)| i == slot) {
            self.combo = None;
        }
        if self.mark.is_some_and(|(i, _, _)| i == slot) {
            self.mark = None;
        }
        if let Some(chain) = self.chain.get_mut(slot) {
            *chain = 0;
        }
        if self.held_target() == Some(slot) {
            self.miss_assault();
        }
    }

    // The ray connects before the first damaging hit. The cast itself
    // owns the hold, so an interrupted attack cannot leave a stale timer.
    pub(super) fn held_target(&self) -> Option<usize> {
        self.volley
            .as_ref()
            .or(self.divine.as_ref())
            .filter(|s| !s.hit)
            .and_then(|s| s.target)
    }
    pub(super) fn miss_assault(&mut self) {
        if let Some(s) = self.volley.as_mut().or(self.divine.as_mut()) {
            s.target = None;
        }
    }
    pub(super) fn action_detail(&self) -> [u32; 3] {
        let c = self
            .cannon
            .as_ref()
            .filter(|c| !c.fired && c.released.is_none());
        [
            c.is_some_and(|c| c.time > 0.125) as u32,
            c.map_or(0, |c| c.level as u32),
            self.divine
                .as_ref()
                .is_some_and(|v| v.age >= 2. && v.target.is_some()) as u32,
        ]
    }
    pub(super) fn bright_beam(&self) -> Option<(Point, Point, f32)> {
        self.beams
            .iter()
            .filter(|b| b.width >= 7.)
            .max_by(|a, b| a.width.total_cmp(&b.width))
            .map(|b| (b.from, b.to, (b.width * sat(b.life / 0.18)).min(15.)))
    }
    pub(super) fn frame_weight(&self) -> f32 {
        smooth(self.framing / 0.31)
    }

    pub(super) fn tracks_aim(&self) -> bool {
        self.path.is_some()
            || self.buffer
            || self
                .cannon
                .as_ref()
                .is_some_and(|c| !c.fired && c.fixed_point.is_none())
    }
    fn trails(&mut self, a: &mut Arena) {
        self.beams.retain_mut(|b| {
            b.life -= STEP;
            b.life > 0.
        });
        self.flares.retain_mut(sunlight::Flare::tick);
        self.embers.retain_mut(sunlight::Afterglow::tick);
        self.shots.retain_mut(|s| {
            if let Some(i) = s.marked.filter(|&i| a.enemy(i)) {
                s.to = a.foes[i].body(36.);
            }
            let old = s.t;
            s.t += STEP;
            let b = mix3(s.from, s.to, sat(old / s.duration));
            let p = mix3(s.from, s.to, sat(s.t / s.duration));
            let (p, hit, blocked) = a.trace_toward(b, p, 3., None, Some((s.origin, s.range)));
            let hue = if s.pair { GOLD } else { SUN };
            // Only the traced tip emits world light. Its afterimage never
            // participates in another collision, even during rollback.
            a.fx.glow(p, sunlight::AURA, if s.pair { 0.94 } else { 0.81 });
            let contact = hit.is_some() || blocked;
            if contact || s.t >= s.duration {
                self.embers.push(sunlight::Afterglow::new(s, p, contact));
            }
            if let Some(i) = hit {
                let damage = if s.pair {
                    8.
                } else if s.marked == Some(i) {
                    9.
                } else {
                    5.
                };
                if a.deflections.intercept(i, damage, xy(p)) {
                    return false;
                }
                a.strike(i, damage, hue, Strike::touch(sub(xy(p), xy(b))).from(xy(b)));
                if s.pair && !a.foes[i].structure {
                    if a.special(L) {
                        let n = self
                            .combo
                            .filter(|(j, _)| *j == i)
                            .map_or(1, |(_, n)| n + 1);
                        self.combo = Some((i, n));
                        if n == 4 {
                            self.combo = None;
                            for hand in 0..2 {
                                self.beams.push(Beam::new(
                                    a.socket(hand),
                                    a.foes[i].body(36.),
                                    6.,
                                    Ray::Transfer,
                                ));
                                a.extra_hit(i, 12., 0.07 + hand as f32 * 0.04, GOLD);
                            }
                        }
                    }
                    self.chain[i] += 1;
                    if self.chain[i].is_multiple_of(3) {
                        a.foes[i].flinch = 0.24;
                        a.foes[i].tag("FLINCH", 0.44);
                    }
                }
                a.fx.glow(p, sunlight::AURA, if s.pair { 1.08 } else { 0.91 });
                return false;
            }
            if blocked || s.t >= s.duration {
                if s.pair {
                    a.fx.burst(p, 5, hue, 58.);
                }
                return false;
            }
            true
        });
    }
    fn muzzle(a: &Arena, start: Point) -> Point {
        if a.clear(a.p, xy(start)) {
            start
        } else {
            a.chest()
        }
    }
    fn shoot(&mut self, a: &mut Arena, start: Point, pair: bool) {
        let start = Self::muzzle(a, start);
        let range = if pair {
            tempo::RANGED_REACH
        } else {
            tempo::SKILL_REACH
        };
        let mut marked = None;
        if !pair {
            if let Some((i, left, until)) = self.mark.take() {
                if a.enemy(i) && until > a.time && dist(a.foes[i].p, a.p) <= range {
                    marked = Some(i);
                    if left > 1 {
                        self.mark = Some((i, left - 1, until));
                    }
                }
            }
        }
        let to = if let Some(i) = marked.or_else(|| a.first(a.p, a.aim, range, 6.)) {
            a.foes[i].body(36.)
        } else {
            pt(a.reach(a.p, a.aim, range, 2.), 34.)
        };
        let duration = dist(xy(to), xy(start)).hypot(to[2] - start[2]).max(12.) / SHOT_SPEED;
        self.shots.push(Pulse {
            origin: a.p,
            range,
            from: start,
            to,
            t: 0.,
            duration,
            pair,
            marked,
        });
        if pair {
            // The pierced star opens at the actual firing socket. It contracts
            // in place as the additive flecks peel away, without a second shot.
            let star =
                a.fx.obj("sun-spear", raise(start, -3.), 0.54, a.yaw, WHITE, 0.82);
            a.fx.fade(star, 0.08, [0.; 3], 0., 4., 0.083);
            a.fx.glow(start, sunlight::AURA, 0.56);
            self.pulses += 1;
        } else {
            a.fx.glow(start, sunlight::AURA, 0.53);
            self.orbs += 1;
        }
    }
    fn orbit(&self, a: &Arena, i: usize) -> Point {
        let d = polar(a.yaw);
        let sign = if i.is_multiple_of(2) { 1. } else { -1. };
        let angle = i as f32 * 0.30;
        let base = offset(a.p, d, -14. - angle * 7.);
        pt(
            offset(base, side(d), sign * (28. + angle * 8.)),
            a.z + 88. - angle * 20. + 3. * (a.time * 7. + angle).sin(),
        )
    }
    fn tick_orbs(&mut self, a: &mut Arena, frozen: bool) {
        let Some((mut age, mut emitted)) = self.barrage else {
            return;
        };
        if !frozen {
            age += STEP
        }
        if age < 0.30 {
            if a.pose.is_none() {
                a.set("star-snap", age / 1.2)
            }
            a.fx.glow(a.socket(0), sunlight::AURA, smooth(age / 0.22) * 0.54)
        }
        if age + 1e-5 >= launch_time(emitted) {
            self.shoot(a, self.orbit(a, emitted), false);
            emitted += 1;
            if a.special(E) && emitted.is_multiple_of(3) {
                let mut twin = self.shots.last().unwrap().clone();
                twin.from = pt(offset(xy(twin.from), side(a.aim), 14.), twin.from[2] + 9.);
                twin.duration += 0.045;
                self.shots.push(twin);
            }
        }
        self.barrage = (emitted < a.value(E) as usize).then_some((age, emitted))
    }
    fn warp(&mut self, a: &mut Arena, up: bool) {
        if self.spent == 3 || !a.ready(SHIFT) || self.warp.is_some() {
            return;
        }
        let from = a.feet();
        let d = a.steer();
        let to = if up {
            a.jump_used = true;
            pt(a.p, (a.z + tempo::air(900.)).min(240.))
        } else {
            // The transfer sweeps the capsule. Stop on the near side
            // of a body instead of snapping out of it after the blink.
            let mut travel = FLICKER;
            if a.z < 30. {
                for f in &a.foes {
                    let offset = sub(f.p, a.p);
                    let inside = 25_f32.powi(2) - dot(offset, side(d)).powi(2);
                    if inside >= 0. && dot(offset, d) > 0. {
                        travel = travel.min((dot(offset, d) - inside.sqrt()).max(0.));
                    }
                }
            }
            pt(a.reach(a.p, d, travel, RADIUS), a.z)
        };
        self.warp = Some(Warp {
            age: 0.,
            from,
            to,
            up,
        });
        if self.spent == 0 {
            self.refill = 3.5
        }
        self.spent += 1;
        if up {
            self.refill = (self.refill - a.value(JUMP)).max(0.);
            self.meteor = a.special(JUMP);
        } else {
            a.upgrade_shield(SHIFT, 2.);
            if a.special(SHIFT) {
                self.echo = Some((raise(from, 38.), a.time + 3.));
            }
        }
        a.start(SHIFT, 0.18, if up { "VERTICAL FLICKER" } else { "FLICKER" });
        if up {
            a.uses[JUMP] += 1
        }
        a.fx.glow(a.chest(), sunlight::AURA, 0.88);
    }
    fn transit(&mut self, a: &mut Arena) -> bool {
        let Some(w) = &mut self.warp else {
            return false;
        };
        w.age += STEP;
        a.set(
            if w.up {
                "star-up"
            } else if a.z > 0. {
                "star-warp"
            } else {
                "star-flicker"
            },
            w.age / 0.3,
        );
        a.immune = !w.up && w.age < TRANSFER;
        if cross_at(w.age, TRANSFER) {
            a.trail(SUN, 0.35, 0.16);
            a.p = xy(w.to);
            a.z = w.to[2];
            if w.up {
                a.vz = a.vz.max(28.)
            }
            a.fx.glow(a.chest(), sunlight::AURA, 1.16);
            self.flares.push(sunlight::Flare::arrival(a.chest()));
            if a.z < 1. {
                a.fx.shock(a.p, 34., GOLD, 0.18);
            }
        }
        a.alpha = sat((w.age - TRANSFER).abs() / 0.08);
        if w.age >= 0.18 {
            self.warp = None
        }
        true
    }
    fn charge(&mut self, a: &mut Arena, paused: bool) {
        let Some(mut c) = self.cannon.take() else {
            return;
        };
        c.time += STEP;
        if c.released.is_none() {
            if !a.buttons.guard {
                c.released = Some(c.time);
            }
            c.level = (((c.time + 0.00001) * 4. / a.value(B)) as usize).min(4);
        }
        let held = c.released.unwrap_or(c.time);
        let release = if held <= 0.1 {
            0.30
        } else if held < 0.4 {
            let f = smooth((held - 0.1) / 0.30);
            0.30 + (0.4 + 7. / 30. - 0.30) * f
        } else {
            held + 7. / 30.
        };
        // Use the shot clock for taps, partial and full charges. Flicker
        // defers firing but must not reopen an already committed aim.
        let range = dist(a.p, a.goal).clamp(20., CANNON_RANGE);
        if c.released.is_some()
            && c.fixed_point.is_none()
            && c.time + CANNON_COMMIT + 1e-5 >= release
        {
            c.fixed_point = Some(if a.target.is_some() {
                limited(a.p, a.goal, CANNON_RANGE)
            } else {
                offset(a.p, a.aim, range)
            });
        }
        let committed = c.fixed_point.filter(|_| !c.fired);
        let (axis, range) = match committed {
            Some(point) => (towards(a.p, point), dist(a.p, point).min(CANNON_RANGE)),
            _ => (a.aim, range),
        };
        // Flicker pauses the firing pose, but the world-space warning must
        // stay visible until the shot fires, including during the transfer.
        let fixed = committed.map(|_| a.reach(a.p, axis, range, 1.));
        if let Some(p) = fixed {
            a.fx.sight(p, CANNON_WIDTH + 15., GOLD, a.time);
        }
        if paused {
            self.cannon = Some(c);
            return;
        }
        let air = a.z > 0.;
        let t = c.time;
        a.face(axis);
        if c.released.is_some() && t > release - 7. / 30. {
            a.set(
                if air { "star-airfire" } else { "star-fire" },
                sat((t - release + 7. / 30.) / 0.867),
            );
        } else if t < 0.4 {
            a.set(if air { "star-airlift" } else { "star-lift" }, t / 0.4)
        } else {
            a.set(
                if air { "star-airhold" } else { "star-hold" },
                ((t - 0.4) / 1.2).fract(),
            )
        }
        let foot = a.socket(2);
        let power = c.level as f32;
        if !c.fired {
            a.meter("STAR CANNON", held / a.value(B));
            if let Some(p) = fixed {
                self.aim_path = Some((foot, pt(p, 3.), c.level));
            } else if t > 0.22 && air {
                let end = if let Some(i) = a.first(a.p, axis, CANNON_RANGE, CANNON_WIDTH) {
                    a.foes[i].body(38.)
                } else {
                    let p = a.reach(a.p, axis, range, 1.);
                    a.fx.sight(p, splash_radius(c.level), GOLD, a.time);
                    pt(p, 3.)
                };
                self.aim_path = Some((foot, end, c.level));
            }
            a.fx.glow(foot, sunlight::AURA, 0.7 + 0.18 * power);
            if let Some(p) = fixed.filter(|_| t + 1e-5 >= release) {
                c.fired = true;
                self.cannon_level = c.level;
                let dmg = CANNON_DAMAGE[c.level];
                // Check the live occupants of the fixed ray, not the hero
                // who happened to be under the cursor at commitment.
                let end = if let Some(i) = a.first(a.p, axis, CANNON_RANGE, CANNON_WIDTH) {
                    if c.level < 2 {
                        // Only the second charge pip unlocks a launch.
                        // Taps do not build or spend stagger points.
                        a.strike(i, dmg, SUN, Strike::blow(axis, 0, CANNON_SHOVE_CM, 0.));
                        a.push_post(i, axis, tempo::court(CANNON_SHOVE_CM));
                    } else {
                        a.strike(i, dmg, SUN, Strike::blow(axis, 3, 0., 1200.));
                        a.push(i, axis, 120.);
                    }
                    if c.level == 4 && a.special(B) {
                        let at = a.foes[i].body(38.);
                        for sign in [-1., 1.] {
                            let corner = pt(offset(xy(at), side(axis), sign * 92.), 58.);
                            self.beams.push(Beam::new(at, corner, 8., Ray::Transfer));
                            self.beams.push(Beam::new(corner, at, 5., Ray::Cannon));
                            a.extra_hit(i, dmg * 0.30, 0.12 + sign * 0.03, SUN);
                        }
                    }
                    a.foes[i].body(38.)
                } else {
                    let r = splash_radius(c.level);
                    for i in 0..a.foes.len() {
                        let q = a.foes[i].p;
                        if dist(q, p) < r + 15.
                            && dist(a.p, q) <= CANNON_RANGE + 0.001
                            && a.clear(p, q)
                        {
                            a.strike(
                                i,
                                dmg * 15. / 35.,
                                GOLD,
                                Strike::touch(towards(p, q)).from(p),
                            );
                            a.foes[i].flinch = 0.2;
                        }
                    }
                    a.fx.shock(p, r, GOLD, 0.27);
                    pt(p, 3.)
                };
                if let Some((origin, until)) = self.echo.take().filter(|(_, end)| *end >= a.time) {
                    let _ = until;
                    let dest = a.reach(
                        xy(origin),
                        towards(xy(origin), xy(end)),
                        dist(xy(origin), xy(end)),
                        2.,
                    );
                    self.beams
                        .push(Beam::new(origin, pt(dest, end[2]), 10., Ray::Cannon));
                    if let Some(i) = a.contact(xy(origin), dest, CANNON_WIDTH) {
                        a.extra_hit(i, dmg * 0.5, 0.04, SUN);
                    } else {
                        a.blast(
                            dest,
                            splash_radius(c.level) - 1.,
                            dmg * 7.5 / 35.,
                            0.04,
                            GOLD,
                        );
                    }
                }
                if self.meteor && a.z > 0. {
                    a.blast(xy(end), 88., 20., 0.5, SUN);
                    self.meteor = false;
                }
                self.beams
                    .push(Beam::new(foot, end, 13. + power * 4.5, Ray::Cannon));
                a.fx.glow(end, sunlight::AURA, 1.33 + power * 0.08);
                a.start(B, 2., "STAR CANNON");
            }
        }
        if c.fired && t >= release + 0.32 {
            self.cannon = None
        } else {
            self.cannon = Some(c)
        }
    }
    // A ground click selects the bounce point. On the reflected leg the
    // missing pitch input becomes height. A wall consumes the bounce instead.
    fn path(&mut self, a: &mut Arena) {
        let p = self.path.as_mut().unwrap();
        p.age += STEP;
        let t = p.age;
        a.set(
            if a.z > 0. {
                "star-airpath"
            } else {
                "star-path"
            },
            sat(t / 0.8),
        );
        // Project the pointer onto the court for the bounce (rather than
        // the raised aiming plane used by ordinary projectiles).
        if p.first <= 0. && dist(a.p, a.goal) > 0.1 {
            a.aim = towards(a.p, a.goal)
        }
        if t < PATH_WINDUP - 1e-5 {
            a.aimed();
            let b = limited(a.p, a.goal, PATH_RANGE);
            a.fx.sight(b, 19., SUN, t * 6.);
            a.fx.glow(a.socket(0), sunlight::AURA, 0.71 * smooth(t / PATH_WINDUP));
            return;
        }
        if p.first <= 0. {
            p.origin = a.chest();
            let d = dist(a.p, a.goal).clamp(27., PATH_RANGE);
            let at = a.reach(a.p, a.aim, d, 11.);
            let wall = dist(a.p, at) + 1. < d;
            let mut bend = pt(at, if wall { p.origin[2] } else { 5. });
            p.first = dist(a.p, at).hypot(bend[2] - p.origin[2]).max(0.01);
            if p.first > PATH_RANGE {
                bend = mix3(p.origin, bend, PATH_RANGE / p.first);
                p.first = PATH_RANGE
            }
            p.knee = bend;
            let n = if wall {
                let next = offset(at, a.aim, 6.);
                dir(sub(a.walls.push_out(next, 11., HEIGHT), next))
            } else {
                O
            };
            let bounce = if wall && n != O {
                dir(offset(a.aim, n, -2. * dot(a.aim, n)))
            } else {
                a.aim
            };
            let rest = (PATH_RANGE - p.first).max(0.);
            let h = if wall { 0. } else { (rest * 0.64).min(162.) };
            let run = (rest * rest - h * h).max(0.).sqrt();
            let end = a.reach(xy(bend), bounce, run, 11.);
            p.second = if run > 0.01 {
                rest * dist(end, xy(bend)) / run
            } else {
                0.
            };
            p.end = pt(end, (bend[2] + h * p.second / rest.max(0.01)).max(43.));
            if wall {
                p.end[2] = bend[2];
            }
            a.fx.glow(p.origin, sunlight::AURA, 1.04);
            a.trail(SUN, 0.6, 0.23);
        }
        let travel = p.distance();
        let prev = (travel - STEP * PATH_SPEED).max(0.);
        let (first, next) = p.tips(travel);
        let (old_first, old_next) = p.tips(prev);
        let head = if travel <= p.first { first } else { next };
        let fade = 1. - sat((travel - p.first - p.second) / (PATH_SPEED * 0.17));
        for (u, v, previous) in [(p.origin, first, old_first), (p.knee, next, old_next)] {
            if dist(xy(u), xy(v)) < 0.2 {
                continue;
            }
            if dist(xy(previous), xy(v)) < 0.01 {
                continue;
            }
            for i in 0..a.foes.len() {
                let q = a.foes[i].p;
                if p.hit & (1 << i) == 0
                    && near_segment(xy(previous), xy(v), q) < 21.
                    && a.clear(xy(previous), q)
                {
                    p.hit |= 1 << i;
                    let strike = Strike::touch(sub(xy(v), xy(previous))).from(xy(previous));
                    a.strike(i, 25., SUN, strike);
                    a.foes[i].flinch = 0.27;
                }
            }
        }
        a.alpha = 0.;
        if !p.arrived {
            a.crossing = true;
            a.immune = true;
            a.p = xy(head);
            a.z = (head[2] - 43.).max(0.);
        }
        a.fx.glow(head, sunlight::AURA, 1.35 * fade);
        if travel >= p.first {
            a.fx.ring(xy(p.knee), 36., GOLD, 0.8 * fade)
        }
        if travel >= p.first + p.second {
            if !p.arrived {
                p.arrived = true;
                if a.special(Q) {
                    self.hovering = Some((0., 0));
                }
                a.p = xy(p.end);
                a.z = (p.end[2] - 43.).max(0.);
                a.vel = O;
                a.vz = 0.;
                a.air_time = 0.;
                self.flares.push(sunlight::Flare::arrival(p.end));
            }
            let elapsed = (travel - p.first - p.second) / PATH_SPEED;
            a.alpha = sat(elapsed / 0.095);
            if elapsed > 0.12 {
                self.path = None
            }
        }
    }

    fn kick(&mut self, a: &mut Arena) {
        let s = self.volley.as_mut().unwrap();
        s.age += STEP;
        let t = s.age;
        let release = VOLLEY_RELEASE;
        let transfer = VOLLEY_TRANSFER;
        let hit = VOLLEY_HIT;
        a.set(
            if a.z > 0. {
                "star-airvolley"
            } else {
                "star-volley"
            },
            t / 0.867,
        );
        if t < release {
            a.aimed();
            a.fx.glow(a.socket(1), sunlight::AURA, 0.77 * smooth(t / release));
        }
        if cross_at(t, release) {
            s.axis = a.aim;
            s.target = a.first(a.p, s.axis, LOCK_RANGE, ASSAULT_RADIUS);
            let end = s
                .target
                .map(|i| a.foes[i].p)
                .unwrap_or_else(|| a.reach(a.p, s.axis, LOCK_RANGE, 1.));
            self.beams.push(Beam::new(
                a.socket(1),
                pt(end, 36.),
                ASSAULT_RADIUS * 2.,
                Ray::Lock,
            ));
        }
        s.target = s.target.filter(|&i| !a.foes[i].hidden);
        if let Some(i) = s.target {
            let goal = a.foes[i].p;
            // The target lock protects the caster through the impact tick.
            // A missed opener or the recovery animation grants no immunity.
            a.immune = !s.hit;
            if cross_at(t, transfer) {
                let destination = offset(goal, s.axis, -36.);
                if !a.free(destination, 10.) || !a.clear(a.p, destination) {
                    self.volley = None;
                    a.immune = false;
                    return;
                }
                a.trail(SUN, 0.7, 0.25);
                a.p = destination;
                a.vel = O;
                a.z = 0.;
                a.vz = 0.;
                a.fx.glow(a.chest(), sunlight::AURA, 1.03);
                self.flares.push(sunlight::Flare::arrival(a.chest()));
            }
            if t >= transfer {
                let u = t - transfer;
                a.set("star-kick", u / 0.867);
                a.z = 27. * (sat(u / 0.59) * PI).sin().max(0.);
                if !s.hit {
                    a.fx.glow(a.socket(2), sunlight::AURA, 0.84);
                }
            }
            if !s.hit && t >= hit {
                s.hit = true;
                if dist(goal, a.p) <= 68. && a.clear(a.p, goal) {
                    a.strike(i, 35., SUN, Strike::blow(s.axis, 3, 0., 1000.));
                    if a.special(C) {
                        self.mark = Some((i, 4, a.time + 3.));
                        a.foes[i].tag("LIGHT TRAP", 3.);
                    }
                    a.push(i, s.axis, 125.);
                    a.fx.glow(pt(goal, 42.), sunlight::AURA, 1.28);
                    self.flares
                        .push(sunlight::Flare::kick(pt(goal, 42.), s.axis, 1.08));
                }
            }
            if t >= transfer + 0.70 {
                a.land_now();
                self.volley = None
            }
        } else if t >= 0.36 {
            self.volley = None
        }
    }
    fn ultimate(&mut self, a: &mut Arena) {
        let s = self.divine.as_mut().unwrap();
        s.age += STEP;
        let t = s.age;
        a.set("star-divine", t / 2.5);
        if t < DIVINE_RELEASE {
            a.aimed();
            a.fx.glow(
                a.socket(0),
                sunlight::AURA,
                0.84 * smooth(t / DIVINE_RELEASE),
            )
        }
        if cross_at(t, DIVINE_RELEASE) {
            s.axis = a.aim;
            s.target = a.first(a.p, s.axis, LOCK_RANGE, ASSAULT_RADIUS);
            let goal = s
                .target
                .map(|i| a.foes[i].p)
                .unwrap_or_else(|| a.reach(a.p, s.axis, LOCK_RANGE, 1.));
            self.beams.push(Beam::new(
                a.socket(0),
                s.target
                    .map(|i| a.foes[i].body(39.))
                    .unwrap_or_else(|| pt(goal, 39.)),
                ASSAULT_RADIUS * 2.,
                Ray::Lock,
            ));
        }
        s.target = s.target.filter(|&i| !a.foes[i].hidden);
        if let Some(i) = s.target {
            // The extra impacts fit between the authored kick contacts.
            if !s.hit {
                if a.special(R) {
                    self.nova = Some(a.foes[i].p);
                }
                for n in 0..a.boons.rank[R] {
                    if cross_at(t, [1.09, 1.58][n as usize]) && a.clear(a.p, a.foes[i].p) {
                        a.hit(i, 20., SUN);
                        self.flares
                            .push(sunlight::Flare::kick(a.foes[i].body(39.), s.axis, 0.93));
                    }
                }
            }
            a.immune = !s.hit;
            let at = a.foes[i].p;
            let charge = smooth((t * 60. - 92.) / 28.);
            let fade = 1. - smooth((t - 2.) / 0.36);
            a.fx.piece(
                "seal",
                pt(at, 2.),
                1.34 + 0.59 * charge,
                -t * 2.4,
                SUN,
                0.84 * fade,
            );
            let d = s.axis;
            for (j, (damage, dir, z)) in [
                (15., d, 31.),
                (20., side(d), 35.),
                (20., mul(side(d), -1.), 79.),
                (35., mul(d, -1.), 132.),
            ]
            .into_iter()
            .enumerate()
            {
                let (depart, contact) = DIVINE[j];
                if cross_at(t, depart / 60.) {
                    let from = a.chest();
                    let goal = a.reach(at, dir, if j == 3 { 156. } else { 59. }, 11.);
                    a.trail(SUN, 0.65, 0.27);
                    a.p = goal;
                    a.z = z;
                    a.vz = 0.;
                    a.vel = O;
                    a.face(towards(goal, at));
                    self.beams
                        .push(Beam::new(from, a.chest(), 9., Ray::Transfer));
                    a.fx.glow(a.chest(), sunlight::AURA, 0.91);
                }
                let u = (t * 60. - depart) / (contact - depart);
                if (0. ..=1.).contains(&u) {
                    a.z = if j == 3 {
                        z - 17. * u
                    } else {
                        z * (1. - smooth(u))
                    };
                    a.alpha = 0.42 + 0.58 * smooth(u * 3.);
                    // The finishing charge gathers on the actual firing boot.
                    let (foot, power) = if j == 3 {
                        (2, 0.82 + u * 0.6)
                    } else {
                        (2 + j % 2, 0.84)
                    };
                    a.fx.glow(a.socket(foot), sunlight::AURA, power);
                }
                if cross_at(t, contact / 60.) {
                    s.hit = j == 3;
                    if s.hit && self.nova.take().is_some() {
                        a.blast(at, 125., 28., 0., SUN);
                    }
                    if !a.clear(a.p, at) {
                        continue;
                    }
                    if j == 3 {
                        self.beams
                            .push(Beam::new(a.socket(2), pt(at, 40.), 37., Ray::Finale));
                        self.flares.push(sunlight::Flare::nova(pt(at, 40.)));
                        a.push(i, d, 145.);
                        a.fx.shock(at, 169., SUN, 0.27);
                        a.fx.shock(at, 103., GOLD, 0.17);
                        a.fx.glow(pt(at, 40.), sunlight::AURA, 1.82);
                    } else {
                        a.fx.shock(at, 51. + 12. * j as f32, GOLD, 0.15);
                        a.fx.glow(pt(at, 39.), sunlight::AURA, 1.14);
                        self.flares.push(sunlight::Flare::kick(
                            pt(at, 39.),
                            towards(a.p, at),
                            0.77 + 0.08 * j as f32,
                        ));
                    }
                    let strike = if j == 3 {
                        Strike::blow(d, 3, 0., 1500.)
                    } else {
                        Strike::touch(d)
                    };
                    a.strike(i, damage, SUN, strike);
                }
            }
            if t > 2. {
                a.z = 115. * (1. - smooth((t - 2.) / 0.43))
            }
            if t > 2.49 {
                self.divine = None;
                a.land_now()
            }
        } else if t > 0.47 {
            self.divine = None
        }
    }
    pub(super) fn interrupt(&mut self) {
        self.warp = None;
        self.volley = None;
        self.divine = None;
        self.path = None;
        self.barrage = None;
        self.cannon = None;
        self.aim_path = None;
        self.twin = 0.;
        self.framing = 0.;
        self.buffer = false;
    }
    pub(super) fn step(&mut self, a: &mut Arena) {
        if self.divine.as_ref().is_none_or(|s| s.target.is_none()) {
            if let Some(pos) = self.nova.take() {
                a.blast(pos, 125., 28., 0., SUN);
            }
        }
        if a.z <= 0. && self.warp.is_none() {
            self.meteor = false;
            self.hovering = None;
        }
        if let Some((from, until)) = self.echo {
            if a.time >= until {
                self.echo = None;
            } else if pulse(a.time, 0.04) {
                a.fx.glow(from, GOLD, 0.85);
                a.fx.ring(xy(from), 20., GOLD, 0.6);
            }
        }
        if let Some((t, n)) = &mut self.hovering {
            if self.path.is_none() && self.cannon.is_some() && a.buttons.guard && *n < 4 {
                *t += STEP;
                if *t + 0.0001 >= 0.5 {
                    *n += 1;
                    *t = 0.;
                    self.beams
                        .push(Beam::new(a.chest(), pt(a.p, 2.), 11., Ray::Cannon));
                    a.blast(a.p, 85., 8., 0., GOLD);
                }
            }
        }
        self.chain.resize_with(a.foes.len(), u32::default);
        // A newly spawned unit must not inherit another soldier's combo.
        for (chain, f) in self.chain.iter_mut().zip(&a.foes) {
            if f.p == duel::ABSENT {
                *chain = 0;
            }
        }
        // Keep the receiver of an airborne shot framed until its beam has
        // gone, including a release during the last few frames of a fall.
        if self.path.is_some() || (a.z > 8. && self.cannon.is_some()) {
            self.framing = (self.framing + STEP * 2.8).min(0.52);
        } else {
            dec(&mut self.framing);
        }
        self.aim_path = None;
        self.trails(a);
        dec(&mut self.twin);
        if !a.buttons.guard {
            self.wait_release = false;
        }
        if self.spent > 0 {
            dec(&mut self.refill);
            if self.refill <= 0. {
                self.spent -= 1;
                self.refill = 3.5
            }
        }
        a.charges[SHIFT] = Some(3 - self.spent);
        if self.spent == 3 && a.cd[SHIFT] <= self.refill {
            a.cd[SHIFT] = self.refill;
            a.total[SHIFT] = 3.5
        }
        if a.tumbling() {
            return;
        }
        // Lightpath may queue a ready cannon. Don't turn a tap during
        // cooldown into a shot several seconds after the player let go.
        let queue_cannon = a.ready(B) && (a.buttons.tap[B] || a.buttons.guard);
        if self.path.is_some() && queue_cannon {
            self.buffer = true
        }
        if self.path.is_none()
            && self.volley.is_none()
            && self.divine.is_none()
            && self.warp.is_none()
        {
            if a.want(R) {
                self.divine = Some(Assault::default());
                self.cannon = None;
                a.start(R, 25., "DIVINE PUNISHMENT");
            } else if a.want(C) {
                self.volley = Some(Assault::default());
                self.cannon = None;
                self.wait_release = a.buttons.guard;
                self.buffer = false;
                a.start(C, a.value(C), "LIGHT VOLLEY")
            } else if a.want(Q) {
                self.path = Some(Path::default());
                self.cannon = None;
                self.buffer = queue_cannon;
                a.start(Q, a.value(Q), "LIGHTPATH");
            } else if a.want(SHIFT) {
                self.warp(a, false)
            } else if a.buttons.tap[JUMP] {
                if a.z <= 0. {
                    a.jump(294.);
                    self.flares.push(sunlight::Flare::lift(pt(a.p, 6.)));
                    a.uses[JUMP] += 1
                } else if !a.jump_used {
                    self.warp(a, true)
                }
            }
        }
        let busy = self.path.is_some() || self.volley.is_some() || self.divine.is_some();
        if a.want(E) && !busy {
            self.barrage = Some((0., 0));
            a.start(E, 10., "PHOTON BARRAGE")
        }
        if !busy
            && !self.wait_release
            && self.cannon.is_none()
            && (a.buttons.tap[B] || self.buffer || a.buttons.guard)
            && a.ready(B)
        {
            self.cannon = Some(Cannon::default());
            self.buffer = false;
        }
        if self.path.is_some() {
            self.path(a)
        } else if self.divine.is_some() {
            self.ultimate(a)
        } else if self.volley.is_some() {
            self.kick(a)
        } else {
            let active = self.transit(a);
            let charging = self.cannon.is_some();
            let fire = (a.buttons.tap[L] || a.buttons.fire) && !charging && !active && a.ready(L);
            if !active {
                // A tap and a held shot share the same movement window.
                let firing = fire || self.twin > 0.;
                let rate = if charging {
                    0.72
                } else if firing {
                    0.75
                } else {
                    1.
                };
                a.walk(rate, !firing && !charging);
                if charging && a.buttons.guard && a.z > 0. {
                    // Slow descent is only applied while charging. A previous
                    // jump or vertical Flicker can still carry us upwards.
                    if a.vz <= 0. {
                        a.vz = a.vz.max(-12.5);
                        a.fall(if a.vz <= -12.5 { 0. } else { G });
                    } else {
                        a.fall(G)
                    }
                } else {
                    a.fall(G)
                }
            }
            self.charge(a, active);
            if fire {
                self.hand ^= 1;
                a.aimed();
                self.twin = TWIN / (1. + a.value(L) / 100.);
                a.start(L, self.twin, "TWIN PULSE");
                a.set("star-twins", 0.14 + self.hand as f32 * 0.50);
                self.shoot(a, a.socket(self.hand), true)
            }
            if self.twin > 0. && !charging && !active {
                a.aimed();
                a.set(
                    "star-twins",
                    self.hand as f32 * 0.5 + 0.5 * (1. - self.twin / a.total[L].max(STEP)),
                );
            }
        }
        self.tick_orbs(a, self.warp.is_some());
        a.charges[SHIFT] = Some(3 - self.spent);
        if a.pose.is_none() && a.mv == O && a.z == 0. {
            let t = a.time;
            let p = raise(a.socket(1), 11. + 2.5 * (t * 3.).sin());
            a.fx.star(p, 7., SUN, 1.);
            a.fx.rim(p, 7., t, 0.9, GOLD, 0.95);
            a.fx.rim(p, 8., -t * 1.3, -1.1, SUN, 0.93)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{art, start};

    #[test]
    fn pulse_and_barrage_keep_their_own_boundaries_even_with_a_far_lock() {
        let (mut scene, mut f) = start();
        f.select(&mut scene, art(), StarBoy, true);
        let a = &mut f.roster.a;
        a.walls = World::new(vec![]);
        a.p = [-710., 0.];
        a.aim = [1., 0.];
        a.foes[0].p = [630., 0.];
        a.foes[1].hidden = true;
        let hand = a.chest();
        f.roster.light.shoot(a, hand, true);
        f.roster.light.shoot(a, hand, false);
        let shots = &f.roster.light.shots;
        assert_eq!(shots.len(), 2);
        for (shot, expected) in shots.iter().zip([450., 675.]) {
            assert!((dist(a.p, xy(shot.to)) - expected).abs() < 0.01);
            assert_eq!(shot.range, expected);
        }
    }

    #[test]
    fn cannon_direct_hits_require_two_pips_to_launch() {
        for (level, damage) in [25., 35., 47., 53., 60.].into_iter().enumerate() {
            let (mut scene, mut f) = start();
            f.select(&mut scene, art(), StarBoy, true);
            let a = &mut f.roster.a;
            a.walls = World::new(vec![]);
            a.p = O;
            a.aim = [1., 0.];
            a.goal = [300., 0.];
            a.foes[0].p = a.goal;
            a.foes[1].hidden = true;
            a.dueling = true;
            f.roster.light.cannon = Some(Cannon::default());
            for tick in 0..level * 72 + 40 {
                a.buttons.guard = tick < level * 72;
                f.roster.light.charge(a, false);
            }
            assert_eq!(f.roster.light.cannon_level, level);
            assert_eq!(a.dealt.damage, damage);
            let hit = a.dealt.strike;
            if level < 2 {
                assert_eq!((hit.points, hit.launch, hit.push), (0, 0., 160.));
                assert_eq!(a.foes[0].flinch, 0.);
            } else {
                assert_eq!((hit.points, hit.launch, hit.push), (3, 1200., 0.));
            }
        }
    }

    #[test]
    fn cannon_blast_keeps_the_same_footprint_at_each_charge_level() {
        for (level, radius) in [72., 84.343, 96.686, 109.029, 123.429]
            .into_iter()
            .enumerate()
        {
            assert!((splash_radius(level) - radius).abs() < 0.001);
        }
    }

    #[test]
    fn cannon_splash_cannot_reach_past_the_skill_boundary() {
        let (mut scene, mut f) = start();
        f.select(&mut scene, art(), StarBoy, true);
        let a = &mut f.roster.a;
        a.walls = World::new(vec![]);
        a.p = O;
        a.aim = [1., 0.];
        a.goal = [800., 0.];
        // Both targets are inside the blast but only the first is in range.
        a.foes[0].p = [660., 50.];
        a.foes[1].p = [675., -50.];
        f.roster.light.cannon = Some(Cannon::default());
        for _ in 0..37 {
            f.roster.light.charge(a, false);
        }
        assert_eq!(a.foes[0].damage, 25. * 15. / 35.);
        assert_eq!(a.foes[1].damage, 0.);
    }

    #[test]
    fn cannon_fixes_aim_125_ms_before_firing_at_every_release_speed() {
        for held_ticks in [0, 30, 288] {
            let (mut scene, mut f) = start();
            f.select(&mut scene, art(), StarBoy, true);
            f.combat.target = Some(1);
            let mut k = Keys::default();
            let mut fixed_at = None;
            let mut fired_at = None;
            for tick in 1..=held_ticks + 45 {
                k.skills[2] = tick == 1;
                k.hero.guard_held = tick <= held_ticks;
                f.update(&mut scene, art(), &k, 0., STEP);
                let light = &f.roster.light;
                let shot = light.cannon.as_ref().unwrap();
                if let Some(point) = shot.fixed_point {
                    assert!(tick > held_ticks);
                    assert!(dist(point, TARGETS[1]) < 0.01);
                    assert!(!light.tracks_aim());
                    assert!(dist(xy(light.aim_path.unwrap().1), point) < 0.01);
                    fixed_at.get_or_insert(tick);
                    // Both a new lock and caster movement must leave the
                    // committed world point alone.
                    f.combat.target = Some(0);
                    k.mv = [0., 1.];
                } else {
                    assert!(light.tracks_aim());
                }
                if shot.fired {
                    fired_at = Some(tick);
                    break;
                }
            }
            assert_eq!(fired_at.unwrap() - fixed_at.unwrap(), 15); // 125 ms at 120 Hz
            assert_eq!(f.roster.a.foes[0].damage, 0.);
            assert_eq!(
                f.roster.a.foes[1].damage,
                if held_ticks == 288 { 60. } else { 25. }
            );
        }
    }

    #[test]
    fn cannon_warning_stays_visible_when_flicker_spans_the_entire_commit_window() {
        let (mut scene, mut f) = start();
        f.select(&mut scene, art(), StarBoy, true);
        let mut k = Keys::default();
        let sight = f.roster.a.fx.def_for("sight");
        for tick in 1..=50 {
            k.skills[2] = tick == 1;
            k.hero.dash = tick == 18;
            k.mv = if tick == 18 { [0., 1.] } else { O };
            f.combat.target = Some(if tick <= 21 { 1 } else { 0 });
            f.update(&mut scene, art(), &k, 0., STEP);
            let a = &f.roster.a;
            if tick >= 21 && a.uses[B] == 0 {
                assert!(
                    a.fx.still.iter().any(|o| o.def == sight
                        && o.opacity > 0.8
                        && o.tint == GOLD
                        && dist(o.pos, TARGETS[1]) < 0.01),
                    "missing warning on tick {tick}"
                );
            }
            if tick == 36 {
                assert_eq!(a.uses[B], 0);
            }
        }
        assert_eq!(f.roster.a.uses[SHIFT], 1);
        assert_eq!(f.roster.a.uses[B], 1);
        assert_eq!(f.roster.a.foes[1].damage, 25.);
        assert!(!f.roster.a.fx.still.iter().any(|o| o.def == sight));
    }

    #[test]
    fn cannon_does_not_reacquire_the_cursor_after_flicker() {
        let (mut scene, mut f) = start();
        f.select(&mut scene, art(), StarBoy, true);
        let mut k = Keys::default();
        for tick in 1..=55 {
            k.skills[2] = tick == 1;
            k.hero.dash = tick == 22;
            k.mv = if tick == 22 { [0., 1.] } else { O };
            f.combat.target = Some(if tick <= 21 { 1 } else { 0 });
            f.update(&mut scene, art(), &k, 0., STEP);
        }
        assert_eq!(f.roster.a.uses[SHIFT], 1);
        assert_eq!(f.roster.a.uses[B], 1);
        assert_eq!(f.roster.a.foes[0].damage, 0.);
        assert_eq!(f.roster.a.foes[1].damage, 25.);
    }

    #[test]
    fn star_cannon_waits_two_seconds_after_a_tap_or_full_charge_fires() {
        for held_ticks in [0, 288] {
            let (mut scene, mut f) = start();
            f.select(&mut scene, art(), StarBoy, true);
            let mut k = Keys::default();
            for tick in 0..held_ticks + 40 {
                k.skills[2] = tick == 0;
                k.hero.guard_held = tick < held_ticks;
                f.update(&mut scene, art(), &k, 0., STEP);
                if f.roster.a.uses[B] > 0 {
                    break;
                }
                assert!(f.roster.a.ready(B));
            }
            assert_eq!(f.roster.a.uses[B], 1);
            assert_eq!(f.roster.light.cannon_level, held_ticks / 72);
            assert_eq!(f.recharge(B), (2., 2.));

            k.hero.guard_held = true;
            for _ in 1..240 {
                f.update(&mut scene, art(), &k, 0., STEP);
                assert!(!f.roster.a.ready(B));
                assert!(!f.roster.light.tracks_aim());
            }
            f.update(&mut scene, art(), &k, 0., STEP);
            assert!(f.roster.light.tracks_aim());
            assert_eq!(f.roster.a.uses[B], 1);
        }
    }

    #[test]
    fn lightpath_cannot_bank_a_cannon_tap_during_cooldown() {
        let (mut scene, mut f) = start();
        f.select(&mut scene, art(), StarBoy, true);
        f.combat.target = Some(1);
        for tick in 0..400 {
            let mut k = Keys::default();
            k.skills[2] = matches!(tick, 0 | 60 | 65);
            k.skills[0] = tick == 60;
            f.update(&mut scene, art(), &k, 0., STEP);
        }
        assert_eq!(f.roster.a.uses[Q], 1);
        assert_eq!(f.roster.a.uses[B], 1);
        assert!(f.roster.a.ready(B));
        assert!(!f.roster.light.tracks_aim());
    }

    #[test]
    fn twin_pulse_slow_follows_each_shot_even_on_a_tap() {
        for held in [false, true] {
            let (mut scene, mut f) = start();
            f.select(&mut scene, art(), StarBoy, true);
            f.combat.target = Some(1);
            let mut k = Keys {
                primary: true,
                mv: [-1., 0.],
                ..Default::default()
            };
            k.hero.attack_held = held;
            for step in 0..56 {
                f.update(&mut scene, art(), &k, 0., STEP);
                k.primary = false;
                if step == 20 || step == 55 {
                    let rate = if held || step == 20 { 0.75 } else { 1. };
                    assert!((len(f.roster.a.vel) - RUN * rate).abs() < 0.01);
                }
            }
            let hits = if held { 2 } else { 1 };
            assert_eq!(f.roster.a.foes[1].hit_count, hits);
            assert_eq!(f.roster.a.foes[1].damage, 8. * hits as f32);
        }
    }

    #[test]
    fn twin_pulse_slows_walking_once_across_both_hands_then_recovers() {
        let (mut scene, mut f) = start();
        f.select(&mut scene, art(), StarBoy, true);
        let mut k = Keys {
            sprint: true,
            mv: [-1., 0.],
            ..Default::default()
        };
        for tick in 0..90 {
            k.hero.attack_held = (10..52).contains(&tick);
            f.update(&mut scene, art(), &k, 0., STEP);
            if (15..70).contains(&tick) {
                assert!((len(f.roster.a.vel) - WALK * 0.75).abs() < 0.01);
            }
        }
        assert_eq!(f.roster.light.pulses, 2);
        assert!((len(f.roster.a.vel) - WALK).abs() < 0.01);
    }

    #[test]
    fn cannon_charge_keeps_its_own_movement_rate_after_a_pulse() {
        let (mut scene, mut f) = start();
        f.select(&mut scene, art(), StarBoy, true);
        let mut k = Keys {
            primary: true,
            mv: [-1., 0.],
            ..Default::default()
        };
        f.update(&mut scene, art(), &k, 0., STEP);
        k.primary = false;
        k.hero.guard_held = true;
        for _ in 0..20 {
            f.update(&mut scene, art(), &k, 0., STEP);
        }
        assert!(f.roster.light.twin > 0.);
        assert!((len(f.roster.a.vel) - RUN * 0.72).abs() < 0.01);
    }
}
