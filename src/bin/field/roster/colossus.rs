//! Frost Fists, movable cover, charge, directional leap, Skyfall and Fault Line.
use super::*;
mod weather;
use weather::Blizzard;
#[derive(Default, Copy, Clone, PartialEq)]
enum IceAction {
    #[default]
    Free,
    Punch(usize),
    Hurl,
    Shoulder,
    Bomb,
    Wall,
    Storm,
    Fault,
    Rolling,
}
use IceAction::*;
#[derive(Clone)]
struct Cover {
    at: V,
    d: V,
    age: f32,
    hp: f32,
    launched: bool,
    travel: f32,
}
#[derive(Clone)]
struct Glacier {
    p: V,
    d: V,
    flight: f32,
    start: f32,
}
#[derive(Clone)]
struct Drop {
    goal: V,
    from: V,
    height: f32,
    t: f32,
    duration: f32,
}
mod rupture;
use rupture::Crack;
#[derive(Clone, Default)]
pub(super) struct Ice {
    action: IceAction,
    time: f32,
    axis: V,
    mask: crate::HitMask,
    next: usize,
    chain: f32,
    drive_scale: f32,
    queued: bool,
    buffer: f32,
    bounce: f32,
    load: Option<f32>,
    // Granted only by a launch that actually spends Charged Leap. Neither
    // altitude nor the remaining cooldown identifies the current jump.
    charged_leap: bool,
    dive: Option<Drop>,
    cover: Option<Cover>,
    snow: Option<Blizzard>,
    blast: Option<Glacier>,
    pub(super) surface: crate::strike::Surface,
    fault: Option<Crack>,
    left: Option<(V, f32)>,
    pub(super) landing_preview: Option<V>,
    launch_view: Option<(V, f32)>,
    pub(super) peak: f32,
    pub(super) landings: usize,
    pub(super) launched: usize,
}
const PUNCH: [&str; 3] = ["ice-jab", "ice-hook", "ice-finish"];
// Section links occur before recovery. Durations and strike windows are
// source ticks at 60 Hz, after the kit and segment rates cancel each other.
const LINK: [f32; 3] = [27. / 60., 33. / 60., 76. / 60.];
const LENGTH: [f32; 3] = [45. / 60., 51. / 60., 76. / 60.];
const REACH: [f32; 3] = [22., 23.5, 26.5];
const SHOULDER: f32 = tempo::court(3150.);
const ROLL_SPEED: f32 = tempo::court(2240.);
const WALL_SPEED: f32 = tempo::court(3650.);
const BOMB_SPEED: f32 = tempo::court(3000.);
const BOMB_RADIUS: f32 = tempo::court(400.);
const STORM_RADIUS: f32 = tempo::area(2200.);

fn skyfall_radius(power: f32) -> f32 {
    tempo::area(1100. + 900. * power)
}

fn steer_air(velocity: V, mv: V) -> V {
    if mv == O {
        return velocity;
    }
    // Keep a fully charged launch fast while allowing an actual air turn.
    let speed = len(velocity).max(RUN * 0.9);
    limited(velocity, mul(mv, speed), STEP * 915.)
}
// Colossus' hands land 48–60 px ahead of the feet in the pixel model.
// Apply one consistent shoulder offset to the body, aim, reach and pin.
// This preserves the source step lengths without swallowing the dummy.
pub(super) const ARM_OFFSET: f32 = 22.;

impl Ice {
    pub(super) fn leap_view(&self, p: V) -> Option<V> {
        self.landing_preview.or_else(|| {
            self.launch_view
                .map(|(end, t)| mix(end, p, smooth(t / 0.63)))
        })
    }

    pub(super) fn fault_view(&self) -> Option<(V, f32, f32)> {
        self.fault.as_ref().map(Crack::view)
    }

    fn open_punch(&mut self, a: &mut Arena, i: usize) {
        self.begin(a, Punch(i), L, LINK[i], "FROST FISTS");
        self.chain = LENGTH[i] - 0.065 / 1.08;
        self.next = (i + 1) % PUNCH.len();
        self.drive_scale = 1.;
        self.queued = false;
        // Match BeginSwingAim. Favour the opponent closest to the reticle,
        // break ties by distance, and fit each individual strike to the gap.
        let travel = Self::root(a, i, LENGTH[i]);
        let assist = REACH[i] + ARM_OFFSET + travel;
        let mut best = f32::NEG_INFINITY;
        for f in &a.foes {
            let d = dist(a.p, f.p);
            let dir = towards(a.p, f.p);
            let cosine = dot(a.aim, dir);
            if d > assist || cosine < 34.0f32.to_radians().cos() || !a.clear(a.p, f.p) {
                continue;
            }
            let score = cosine - 0.25 * d / assist;
            if score > best {
                best = score;
                if !a.unassisted {
                    self.axis = dir;
                }
                self.drive_scale = sat((d - 15. - 11. - ARM_OFFSET) / travel.max(0.01));
            }
        }
        a.face(self.axis);
    }
    fn slam(&mut self, a: &mut Arena, beat: usize) {
        let last = beat == 2;
        let hand = if last {
            mix3(a.socket(0), a.socket(1), 0.5)
        } else {
            a.socket(beat)
        };
        let radius = [15., 16.5, 21.][beat];
        let lateral = [4.4, -4.4, 0.][beat];
        let fallback = offset(
            offset(a.p, self.axis, 11.7 + ARM_OFFSET),
            side(self.axis),
            lateral,
        );
        let pin = if dist(fallback, xy(hand)) < 18. {
            xy(hand)
        } else {
            fallback
        };
        let center = a.reach(a.p, towards(a.p, pin), dist(a.p, pin), 1.);
        let visual = center;
        a.fx.shock(visual, radius * 1.65, SNOW, if last { 0.24 } else { 0.17 });
        a.fx.flash(pt(visual, 7.), if last { 29. } else { 16. }, ICE);
        a.fx.debris(
            "shard",
            pt(visual, 2.),
            if last { 17 } else { 7 },
            ICE,
            if last { 123. } else { 72. },
        );
        for j in 0..a.foes.len() {
            let q = a.foes[j].p;
            if dist(center, q) <= radius + 15. && a.clear(center, q) && a.clear(a.p, q) {
                let knock = if last {
                    Strike::blow(self.axis, 1, 150., 950.)
                } else {
                    Strike::touch(self.axis)
                };
                a.strike(j, if last { 11. } else { 6. }, SNOW, knock);
                if last {
                    a.push(j, self.axis, 95.);
                    a.foes[j].tag("LAUNCH", 0.48)
                }
            }
        }
        a.drive_breach(self.axis, dist(a.p, pin), 3.);
    }
    fn root(a: &Arena, i: usize, time: f32) -> f32 {
        // The intermediate track is in decimetres, not display pixels.
        tempo::court(10. * a.fx.drive(PUNCH[i], time))
    }
    fn punch(&mut self, a: &mut Arena, i: usize) {
        let t = self.time;
        let id = PUNCH[i];
        a.set(id, t / LENGTH[i]);
        let delta = (Self::root(a, i, t) - Self::root(a, i, t - STEP)) * self.drive_scale;
        if delta > 0. {
            a.drive_breach(self.axis, delta, RADIUS);
            let prev = a.p;
            a.move_by(mul(self.axis, delta));
            if dist(a.p, prev) > 0.12 && pulse(t, 0.055) {
                a.fx.debris("shard", a.feet(), 2, ICE, 34.);
            }
        }
        if i == 2 {
            for (beat, frame) in [19., 32., 49.].into_iter().enumerate() {
                if cross_at(t, frame / 60.) {
                    self.slam(a, beat)
                }
            }
        } else {
            let center = [15., 18.][i] / 60.;
            let hand = a.socket(i);
            let phase = (t - center).abs();
            if phase < 0.124 {
                let sign = if i == 0 { 1. } else { -1. };
                a.fx.piece(
                    "sweep",
                    raise(hand, -8.),
                    0.44,
                    a.yaw + sign * t * 7.,
                    ICE,
                    0.84 * smooth((0.124 - phase) / 0.07),
                );
                a.fx.glow(hand, ICE, 0.6)
            }
            if phase <= 3. / 60. + 0.00001 {
                a.drive_breach(self.axis, REACH[i] + ARM_OFFSET, 4.);
                let cosine = [82.0f32, 94.][i].to_radians().cos();
                for j in 0..a.foes.len() {
                    let p = a.foes[j].p;
                    if self.mask & (1 << j) == 0
                        && dot(towards(a.p, p), self.axis) >= cosine
                        && dist(p, a.p) <= REACH[i] + ARM_OFFSET + 15.
                        && a.clear(a.p, p)
                    {
                        self.mask |= 1 << j;
                        a.strike(
                            j,
                            [13., 16.][i],
                            SNOW,
                            Strike::blow(self.axis, 1, [14., 21.][i], 0.),
                        );
                        a.push(j, self.axis, [1.4, 2.1][i]);
                        a.fx.flash(pt(p, 42.), 24., SNOW);
                    }
                }
            }
        }
        if t >= LENGTH[i] - 0.00001 {
            self.action = Free
        }
    }
    fn begin(&mut self, a: &mut Arena, m: IceAction, i: usize, cd: f32, name: &'static str) {
        self.time = 0.;
        self.mask = 0;
        self.axis = a.aim;
        self.action = m;
        if !matches!(m, Punch(_)) {
            self.queued = false;
            self.chain = 0.;
        }
        a.vel = O;
        a.face(self.axis);
        a.start(i, cd, name);
    }
    fn block(&mut self, a: &mut Arena) {
        let Some(mut wall) = self.cover.take() else {
            return;
        };
        wall.age += STEP;
        wall.hp -= std::mem::take(&mut a.block_hit);
        let mut done = wall.hp <= 0.;
        if wall.launched {
            let last = wall.at;
            wall.at = offset(wall.at, wall.d, WALL_SPEED * STEP);
            wall.travel += WALL_SPEED * STEP;
            if let Some(i) = a.contact(last, wall.at, 34.) {
                a.strike(i, 36., SNOW, Strike::blow(wall.d, 3, 260., 1700.));
                a.push(i, wall.d, 135.);
                done = true
            }
            if wall.travel > tempo::court(3900.) || !a.free(wall.at, 21.) {
                done = true
            }
            if pulse(wall.age, 0.033) {
                a.fx.debris("shard", pt(wall.at, 19.), 3, ICE, 83.)
            }
            for sign in [-1., 1.] {
                let edge = offset(wall.at, side(wall.d), sign * 36.);
                a.fx.streak(
                    pt(edge, 25.),
                    pt(offset(edge, wall.d, -87.), 11.),
                    4.,
                    ICE,
                    0.77,
                );
            }
        } else {
            done |= wall.age >= 6.;
            a.block = Some((wall.at, 43.));
            if a.z < 65. {
                let v = sub(a.p, wall.at);
                let lateral = dot(v, side(wall.d));
                let depth = dot(v, wall.d);
                if lateral.abs() < 48. && depth.abs() < 30. {
                    a.move_by(mul(
                        wall.d,
                        (30. - depth.abs()) * if depth > 0. { 1. } else { -1. },
                    ))
                }
            }
        }
        if done {
            a.block = None;
            a.fx.debris("shard", pt(wall.at, 39.), 23, WHITE, 180.);
            a.fx.shock(wall.at, 68., ICE, 0.27);
            a.fx.flash(pt(wall.at, 37.), 38., ICE);
        } else {
            let base = if wall.launched {
                9. + 6. * (wall.age * 18.).sin()
            } else {
                -74. * (1. - smooth(wall.age / 0.25))
            };
            a.fx.piece("block", pt(wall.at, base), 0.97, facing(wall.d), WHITE, 1.);
            if !wall.launched {
                let s = side(wall.d);
                let p = pt(wall.at, 92.);
                let end = pt(offset(wall.at, s, 32.), 92.);
                a.fx.streak(
                    pt(offset(wall.at, s, -32.), 92.),
                    mix3(pt(offset(wall.at, s, -32.), 92.), end, wall.hp / 70.),
                    1.8,
                    ICE,
                    0.94,
                );
                if dist(a.p, wall.at) < 77. && dot(towards(a.p, wall.at), a.aim) > 0.54 {
                    a.fx.sight(wall.at, 54., SNOW, a.time);
                    a.fx.glow(p, ICE, 0.64)
                }
            }
            self.cover = Some(wall)
        }
    }
    fn glacier(&mut self, a: &mut Arena) {
        if let Some(g) = self.blast.as_mut() {
            let last = g.p;
            g.flight += STEP * BOMB_SPEED;
            g.p = offset(g.p, g.d, STEP * BOMB_SPEED);
            let z = 39. + g.start * (1. - sat(g.flight / 157.));
            let hit = if z < 75. {
                a.contact(last, g.p, tempo::court(67.))
            } else {
                None
            };
            if g.flight >= BOMB_SPEED * 1.4 || !a.free(g.p, tempo::court(67.)) || hit.is_some() {
                let mut landed = hit.is_some();
                if let Some(i) = hit {
                    a.strike(i, 32., ICE, Strike::blow(g.d, 2, 124., 1030.));
                    a.push(i, g.d, 46.)
                }
                for i in 0..a.foes.len() {
                    let q = a.foes[i].p;
                    let d = dist(q, g.p);
                    if Some(i) != hit && d <= BOMB_RADIUS + 15. && a.clear(g.p, q) {
                        landed = true;
                        let power = 1. - 0.55 * sat((d - 15.) / BOMB_RADIUS);
                        a.strike(
                            i,
                            23. * power,
                            SNOW,
                            Strike::blow(sub(q, g.p), 2, 205. * power, 1180. * power),
                        )
                    }
                }
                if !landed {
                    self.surface.burst(g.p, HitSound::Heavy);
                }
                a.fx.debris("shard", pt(g.p, 24.), 24, WHITE, 239.);
                a.fx.flash(pt(g.p, 33.), 58., SNOW);
                a.fx.shock(g.p, BOMB_RADIUS, ICE, 0.17);
                self.left = Some((g.p, 0.));
                self.blast = None
            } else {
                let mut o =
                    a.fx.obj("boulder", pt(g.p, z - 21.), 0.46, facing(g.d), ICE, 1.);
                o.pitch = g.flight * 0.068;
                o.tilt_at = 30.;
                a.fx.still.push(o);
                a.fx.rim(pt(g.p, z), 25., facing(g.d), PI * 0.5, SNOW, 0.86);
                a.fx.streak(
                    pt(g.p, z),
                    pt(offset(g.p, g.d, -g.flight.min(93.)), z),
                    9.,
                    ICE,
                    0.78,
                );
                if pulse(a.time, 0.022) {
                    a.fx.debris("shard", pt(last, z), 3, WHITE, 73.)
                }
                a.fx.glow(pt(g.p, z), ICE, 0.92)
            }
        }
        if let Some((p, t)) = self.left {
            let u = smooth(t / 0.16) * sat((1.61 - t) / 0.52);
            for j in -1..=1 {
                let q = offset(p, [1., 0.], j as f32 * 19.);
                a.fx.piece(
                    "icicle",
                    pt(q, 0.),
                    u * if j == 0 { 0.69 } else { 0.38 },
                    j as f32,
                    WHITE,
                    0.76 * u,
                )
            }
            self.left = (t < 1.6).then_some((p, t + STEP));
        }
    }
    // Forecast the landing with the exact launch speed and air steering
    // used below. A short press at rest and a full running leap differ.
    fn projected_landing(a: &Arena, mut velocity: V, vz: f32) -> V {
        let steps = ((vz + (vz * vz + 0.2 * G).sqrt()) / (G * STEP)).ceil() as usize;
        let mut delta = O;
        for _ in 0..steps {
            velocity = steer_air(velocity, a.mv);
            delta = offset(delta, velocity, STEP);
        }
        a.walls.move_circle(a.p, delta, RADIUS, HEIGHT).pos
    }
    fn leap(&mut self, a: &mut Arena) {
        let held = self.load.unwrap() + if a.buttons.space { STEP } else { 0. };
        self.load = Some(held);
        a.vel = O;
        let u = sat((held - 0.09) / 0.81);
        let d = a.steer();
        a.face(d);
        a.set("ice-load", 0.22 + 0.78 * u);
        a.meter("CHARGED LEAP", u);
        a.fx.sight(a.p, 33. + 26. * u, ICE, a.time);
        let power = if a.ready(JUMP) { u } else { 0. };
        let carry = if a.mv != O { 1. } else { smooth(power / 0.48) };
        let launch = mul(d, tempo::court(740. + 1210. * power) * carry);
        let vz = 280. + ((440. * G).sqrt() - 280.) * power;
        if power > 0. {
            let end = Self::projected_landing(a, launch, vz);
            self.landing_preview = Some(end);
            if dist(end, a.p) > 40. {
                let n = (dist(end, a.p) / 17.).ceil() as usize;
                for j in 1..n {
                    let u = j as f32 / n as f32;
                    let size = 0.62 + 0.24 * (a.time * 10. - u * TAU).cos();
                    a.fx.piece("mote", pt(mix(a.p, end, u), 2.), size, a.yaw, ICE, 0.8);
                }
                a.fx.sight(end, 24., ICE, -a.time * 2.);
                a.fx.piece("snow", pt(end, 1.8), 0.65, -a.time, WHITE, 0.9)
            }
            if pulse(held, 0.09) {
                a.fx.debris("shard", pt(a.p, 2.), 2, ICE, 65.)
            }
        }
        if !a.buttons.space {
            self.launch_view = self.landing_preview.take().map(|end| (end, 0.));
            self.charged_leap = power > 0.;
            if self.charged_leap {
                a.start(JUMP, 7., "CHARGED LEAP")
            } else {
                a.uses[JUMP] += 1
            }
            a.vel = launch;
            a.jump(vz);
            a.fx.debris("shard", pt(a.p, 5.), (power * 16.) as usize + 4, ICE, 91.);
            self.load = None
        }
    }
    pub(super) fn can_skyfall(&self, a: &Arena) -> bool {
        self.charged_leap && a.z > 0. && self.action == Free && a.ready(L)
    }

    fn airborne(&mut self, a: &mut Arena) {
        if self.dive.is_none() && a.buttons.tap[JUMP] && !a.jump_used && a.air_time > STEP {
            a.jump_used = true;
            a.jump(a.vz.max(300.));
            a.uses[JUMP] += 1;
            a.say("DOUBLE JUMP")
        }
        if self.can_skyfall(a) {
            let delta = sub(a.goal, a.p);
            let range = (a.z * 3.6).min(tempo::court(3600.));
            let d = dir(delta);
            let goal = a.reach(a.p, d, range.min(len(delta)), 11.);
            a.fx.sight(goal, 26., SNOW, a.time * 2.);
            a.fx.piece("snow", pt(goal, 2.), 0.81, -a.time, ICE, 0.98);
            a.fx.ring(goal, skyfall_radius(sat(a.z / 140.)), ICE, 0.57);
            if a.buttons.tap[L] {
                self.charged_leap = false;
                let duration = (a.z / tempo::court(3950.))
                    .max(dist(a.p, goal) / tempo::court(6700.))
                    .max(0.14);
                self.dive = Some(Drop {
                    from: a.p,
                    height: a.z,
                    t: 0.,
                    goal,
                    duration,
                });
                a.face(d);
                a.start(L, 0.45, "SKYFALL");
                a.vel = O
            }
        }
        if let Some(drop) = &mut self.dive {
            a.crossing = true;
            drop.t += STEP;
            let u = sat(drop.t / drop.duration);
            a.set("ice-dive", (0.23 + 0.53 * u).min(1.));
            a.p = mix(drop.from, drop.goal, u);
            a.z = drop.height * (1. - u);
            a.fx.sight(drop.goal, 39., ICE, -a.time * 2.);
            if pulse(a.time, 0.05) {
                a.trail(ICE, 0.48, 0.21)
            }
            a.fx.streak(a.chest(), pt(drop.goal, 1.), 3., SNOW, 0.5);
            if u >= 1. {
                let power = sat(drop.height / 140.);
                let r = skyfall_radius(power);
                a.land_now();
                a.vel = O;
                a.crossing = false;
                for i in 0..a.foes.len() {
                    let q = a.foes[i].p;
                    let dist = (dist(a.p, q) - 15.).max(0.);
                    if dist <= r && a.clear(a.p, q) {
                        let force = 1. - 0.32 * smooth((dist / r - 0.48) / 0.52);
                        a.strike(
                            i,
                            (27. + 19. * power) * force,
                            ICE,
                            Strike::blow(
                                sub(q, a.p),
                                3,
                                200. * force,
                                (1550. + 1100. * power) * force,
                            ),
                        );
                        a.push(i, towards(a.p, q), (155. + 110. * power) * force)
                    }
                }
                a.fx.flash(pt(a.p, 16.), 48. + power * 41., ICE);
                a.fx.shock(a.p, r, SNOW, 0.26);
                a.fx.shock(a.p, r * 0.73, ICE, 0.18);
                a.fx.debris("shard", a.feet(), 31, WHITE, r * 1.64);
                for n in 0..18 {
                    let theta = n as f32 * TAU / 18.;
                    let axis = polar(theta);
                    let h = 0.5 + 0.5 * (theta * 7.).cos();
                    let at = offset(a.p, axis, r * (0.25 + 0.22 * h));
                    let radius = r * (0.89 - h * 0.12);
                    let end = a.reach(a.p, axis, radius, 3.);
                    if dist(a.p, end) < dist(a.p, at) {
                        continue;
                    }
                    let mut o =
                        a.fx.obj("icicle", pt(at, 0.), 0.58 + 0.45 * h, theta, WHITE, 1.);
                    o.pitch = 0.65 + 0.3 * h;
                    a.fx.fade(
                        o,
                        0.13,
                        pt(mul(sub(end, at), 2.45), 56. + 33. * h),
                        298.,
                        1.8,
                        0.41,
                    );
                    let ray = a.fx.obj(
                        "rift",
                        pt(mix(at, end, 0.5), 1.6),
                        dist(at, end) / 86.,
                        facing(axis),
                        ICE,
                        0.88,
                    );
                    a.fx.fade(ray, 0.15, [0.; 3], 0., 0., 0.37)
                }
                self.dive = None;
                self.landings += 1;
            }
        } else {
            a.vel = steer_air(a.vel, a.mv);
            a.move_by(mul(a.vel, STEP));
            a.fall(G);
            if a.z <= 0. {
                self.charged_leap = false;
            }
            self.peak = self.peak.max(a.z)
        }
    }

    fn drive(&mut self, a: &mut Arena, rolling: bool) {
        let t = self.time;
        if rolling {
            if t > 0.16 && self.bounce <= 0. {
                let target = if a.mv != O { a.mv } else { a.aim };
                let delta = (facing(target) - facing(self.axis) + PI).rem_euclid(TAU) - PI;
                self.axis = polar(facing(self.axis) + delta.clamp(-2.705 * STEP, 2.705 * STEP));
            }
            a.face(self.axis);
            let mut o = a.fx.obj("boulder", a.feet(), 1., a.yaw, WHITE, 1.);
            o.pitch = t * ROLL_SPEED / 43.;
            o.tilt_at = 30.;
            a.fx.still.push(o);
            a.alpha = 0.;
            a.meter("BOULDER ROLL", 1. - t / 3.2);
        } else {
            a.set("ice-charge", t * 0.5);
            if t < 0.25 {
                a.fx.sight(offset(a.p, self.axis, 51.), 19., SNOW, t);
                return;
            }
            a.meter("SHOULDER CHARGE", 1. - (t - 0.25) / 1.04);
            for s in [-1., 1.] {
                let p = pt(offset(a.p, side(self.axis), 22. * s), 51.);
                a.fx.streak(p, pt(offset(xy(p), self.axis, -56.), 37.), 2.6, SNOW, 0.88);
            }
            if pulse(t, 0.065) {
                a.trail(ICE, 0.36, 0.15)
            }
        }
        a.crossing = true;
        let v = if rolling {
            ROLL_SPEED * smooth((t - 0.045) / 0.18) * smooth((3.11 - t) / 0.2)
        } else {
            // Integral of the shoulder's authored 1.3 to 0.7 drive.
            let curve = |time: f32| {
                let u = sat((time - 0.25) / 1.04);
                SHOULDER * u * (1.3 - 0.3 * u)
            };
            (curve(t) - curve(t - STEP)) / STEP
        };
        let prev = a.p;
        let goal = offset(prev, self.axis, v * STEP);
        if v > 0. {
            a.drive_breach(self.axis, v * STEP, RADIUS);
        }
        a.move_by(sub(goal, prev));
        if dist(goal, a.p) > 0.06 {
            if rolling {
                let n = towards(goal, a.p);
                self.axis = dir(offset(self.axis, n, -2. * dot(self.axis, n)));
                self.bounce = 0.22;
                a.fx.debris("shard", a.chest(), 11, ICE, 112.);
            } else {
                self.action = Free
            }
        }
        if pulse(t, 0.034) {
            a.fx.debris("shard", pt(prev, 3.), 3, ICE, 106.)
        }
        if rolling && v > 74. && pulse(t, 0.048) {
            let mark = a.fx.obj("snow", pt(prev, 1.6), 1.75, a.yaw, SNOW, 0.82);
            a.fx.fade(mark, 0.55, [0.; 3], 0., 0., 0.39);
        }
        for i in 0..a.foes.len() {
            if self.mask & (1 << i) == 0
                && dist(a.foes[i].p, a.p) < if rolling { 55. } else { 46. }
                && a.clear(a.p, a.foes[i].p)
            {
                self.mask |= 1 << i;
                a.strike(
                    i,
                    if rolling { 34. } else { 38. },
                    SNOW,
                    Strike::blow(self.axis, 3, 180., 1550.),
                );
                a.push(i, self.axis, 155.);
                a.fx.flash(pt(a.foes[i].p, 41.), 43., SNOW);
            }
        }
        if t >= if rolling { 3.2 } else { 1.29 } {
            self.action = Free
        }
    }
    fn controls(&mut self, a: &mut Arena) {
        // A midair click requests Skyfall only. Don't queue it as a ground
        // punch when an ordinary jump lands a few ticks later.
        if a.buttons.tap[L] && a.z <= 0. && self.load.is_none() {
            self.buffer = 0.25
        }
        if let Punch(i @ 0..=1) = self.action {
            if self.time >= [10., 13.][i] / 60. - 0.00001 && self.buffer > 0. && self.chain > 0. {
                self.queued = true;
            }
        }
        if self.action == Rolling && (a.buttons.tap[SHIFT] || a.buttons.tap[JUMP]) {
            self.action = Free;
        }
        if self.load.is_some() || self.dive.is_some() {
            return;
        }
        let can_cancel = match self.action {
            Free => true,
            Wall => self.time >= 1.217,
            Storm => self.time >= 0.7,
            Fault => self.time >= 1.183,
            Punch(i) => self.time >= [20., 24., 59.][i] / 60. - 0.00001,
            Bomb => self.time >= 0.46,
            Hurl => self.time > 0.58,
            _ => false,
        };
        if !can_cancel {
            return;
        }
        if a.buttons.tap[JUMP] && a.z <= 0. {
            a.casts.clear();
            self.action = Free;
            self.charged_leap = false;
            self.buffer = 0.;
            self.queued = false;
            self.chain = 0.;
            if !a.basic_jump_only && a.ready(JUMP) {
                self.load = Some(0.)
            } else {
                a.jump(280.);
                a.uses[JUMP] += 1
            }
        } else if a.want(C) {
            self.begin(a, Bomb, C, 5., "GLACIER BOMB")
        } else if a.z <= 0. {
            if a.want(B) {
                self.begin(a, Shoulder, B, 6., "SHOULDER CHARGE")
            } else if a.want(SHIFT) {
                let d = a.steer();
                self.begin(a, Rolling, SHIFT, 9., "BOULDER ROLL");
                self.axis = d
            } else if a.want(Q) {
                let at = a.reach(a.p, a.aim, 54., 22.);
                if dist(at, a.p) >= 32. && !a.foes.iter().any(|f| dist(f.p, at) < 27.) {
                    self.begin(a, Wall, Q, 7., "ICE BLOCK")
                } else {
                    a.reject_cast("NEED CLEAR GROUND")
                }
            } else if a.want(E) {
                self.begin(a, Storm, E, 16., "SNOWSTORM");
                self.snow = Some(Blizzard::default())
            } else if a.want(R) {
                self.begin(a, Fault, R, 36., "FAULT LINE")
            } else if (self.queued || self.buffer > 0. || a.buttons.fire) && a.ready(L) {
                self.buffer = 0.;
                if self.cover.as_ref().is_some_and(|w| {
                    !w.launched && dist(a.p, w.at) < 77. && dot(towards(a.p, w.at), a.aim) > 0.54
                }) {
                    self.begin(a, Hurl, L, 0.58, "ICE PUNCH")
                } else {
                    let n = if self.chain > 0. { self.next } else { 0 };
                    self.open_punch(a, n)
                }
            } else if a.mv != O && !self.queued && !a.buttons.fire {
                // This point is past the source cancel notify. A run can
                // interrupt the recovery without erasing a released wave.
                self.action = Free
            }
        }
    }
    pub(super) fn punch_step(&self) -> usize {
        match self.action {
            Punch(i) => i,
            _ => 0,
        }
    }
    /// During the telegraph, the CPU keeps the initial bearing of the crack.
    pub(super) fn fault_windup(&self) -> Option<V> {
        (self.action == Fault && self.time < 0.9).then_some(self.axis)
    }
    pub(super) fn rolling(&self) -> bool {
        self.action == Rolling
    }
    pub(super) fn shoulder_charging(&self) -> bool {
        self.action == Shoulder && (0.25..1.29).contains(&self.time)
    }
    pub(super) fn armored(&self) -> bool {
        // Damage still reaches HP. Suppress the flinch, push and launch
        // response for the full roll, including its initial acceleration.
        self.rolling() || self.shoulder_charging()
    }
    pub(super) fn interrupt(&mut self) {
        self.action = Free;
        self.queued = false;
        self.next = 0;
        self.buffer = 0.;
        self.chain = 0.;
        self.load = None;
        self.charged_leap = false;
        self.dive = None;
        self.launch_view = None;
        self.landing_preview = None;
    }
    pub(super) fn step(&mut self, a: &mut Arena) {
        if a.tumbling() {
            self.effects(a);
            return;
        }
        if let Some((point, t)) = self.launch_view {
            self.launch_view = (a.z > 0. && t < 0.63).then_some((point, t + STEP));
        }
        for t in [&mut self.buffer, &mut self.chain, &mut self.bounce] {
            dec(t)
        }
        self.controls(a);
        self.time += STEP;
        let t = self.time;
        if self.load.is_some() {
            self.leap(a)
        } else if a.z > 0. || self.dive.is_some() {
            self.airborne(a)
        } else if self.action == Free {
            a.walk(
                if self.snow.as_ref().is_some_and(Blizzard::live) {
                    0.85
                } else {
                    1.
                },
                true,
            )
        }
        match self.action {
            Free => {}
            Punch(i) => self.punch(a, i),
            Hurl => {
                a.set("ice-launch", t / 0.97);
                if cross_at(t, 0.40) {
                    if let Some(w) = &mut self.cover {
                        w.launched = true;
                        w.d = a.aim;
                        self.launched += 1;
                        a.fx.flash(pt(w.at, 37.), 38., SNOW);
                    }
                }
                if t >= 0.97 {
                    self.action = Free
                }
            }
            Shoulder => self.drive(a, false),
            Rolling => self.drive(a, true),
            Wall => {
                a.set("ice-wall", t / 1.46667);
                let at = a.reach(a.p, self.axis, 54., 22.);
                if t < 0.40 {
                    a.fx.sight(at, 38., ICE, t)
                }
                if cross_at(t, 0.4) {
                    self.cover = Some(Cover {
                        at,
                        d: self.axis,
                        age: 0.,
                        hp: 70.,
                        launched: false,
                        travel: 0.,
                    });
                    a.fx.shock(at, 66., SNOW, 0.27);
                    a.fx.debris("shard", pt(at, 3.), 19, ICE, 121.);
                }
                if t >= 1.466 {
                    self.action = Free
                }
            }
            Storm => {
                a.set("ice-storm", t / 0.98);
                if cross_at(t, 0.5) {
                    a.fx.shock(a.p, STORM_RADIUS, ICE, 0.27);
                    a.fx.debris("shard", a.feet(), 26, WHITE, 153.);
                }
                if t > 0.98 {
                    self.action = Free
                }
            }
            Bomb => {
                a.set("ice-bomb", t / 0.667);
                if t < 0.32 {
                    a.aimed();
                    self.axis = a.aim;
                    if a.z <= 0. {
                        a.move_by(mul(self.axis, STEP * 5.4 / 0.32))
                    }
                    a.fx.orb(a.socket(0), 16. * t / 0.32, ICE, 0.84)
                }
                if cross_at(t, 0.32) {
                    self.blast = Some(Glacier {
                        p: offset(a.p, self.axis, 15.),
                        d: self.axis,
                        flight: 0.,
                        start: a.z,
                    });
                    a.fx.burst(a.socket(0), 14, ICE, 132.)
                }
                if t >= 0.667 {
                    self.action = Free
                }
            }
            Fault => {
                a.set("ice-fault", t / 1.5);
                if t < 0.9 {
                    // A free shot commits on the first frame of the warning.
                    // A human player can still steer during the wind-up.
                    if !a.unassisted {
                        a.aimed();
                        self.axis = a.aim;
                    }
                    Crack::telegraph(a, self.axis, t);
                }
                if cross_at(t, 0.9) {
                    self.fault = Some(Crack::survey(a, self.axis));
                    a.fx.flash(a.feet(), 71., SNOW);
                }
                if t >= 1.5 {
                    self.action = Free
                }
            }
        }
        self.effects(a);
    }
    fn effects(&mut self, a: &mut Arena) {
        self.block(a);
        if self.snow.as_mut().is_some_and(|storm| !storm.step(a)) {
            self.snow = None;
        }
        self.glacier(a);
        if self.fault.as_mut().is_some_and(|wave| !wave.step(a)) {
            self.fault = None;
        }
        if self.action == Free
            && a.z == 0.
            && self.load.is_none()
            && a.mv != O
            && pulse(a.time, 0.19)
        {
            a.fx.fade(
                a.fx.obj("snow", a.feet(), 1.1, a.yaw, ICE, 0.74),
                0.68,
                [0.; 3],
                0.,
                0.,
                0.66,
            )
        }
    }
    pub(super) fn whiteout(&self) -> f32 {
        self.snow.as_ref().map_or(0., Blizzard::strength)
    }
    pub(super) fn frost_pulses(&self) -> u32 {
        self.snow.as_ref().map_or(0, |storm| storm.pulses)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{art, start};

    fn setup() -> (Scene, Field) {
        let (mut scene, mut f) = start();
        f.select(&mut scene, art(), Colossus, true);
        f.roster.a.foes[0].p = add(f.position, [60., 0.]);
        f.combat.target = Some(0);
        (scene, f)
    }

    fn launch(scene: &mut Scene, f: &mut Field, hold: usize) {
        for n in 0..=hold {
            let mut k = Keys::default();
            k.hero.jump = n == 0;
            k.hero.space_held = n < hold;
            f.update(scene, art(), &k, 0., STEP);
        }
        assert!(f.roster.height() > 0.);
    }

    fn click_and_land(scene: &mut Scene, f: &mut Field) {
        for n in 0..250 {
            let k = Keys {
                primary: n == 0,
                ..Default::default()
            };
            f.update(scene, art(), &k, 0., STEP);
        }
        assert_eq!(f.roster.height(), 0.);
        assert!(!f.roster.ice.can_skyfall(&f.roster.a));
    }

    #[test]
    fn ordinary_and_double_jumps_never_turn_midair_clicks_into_landing_hits() {
        for double in [false, true] {
            let (mut scene, mut f) = setup();
            launch(&mut scene, &mut f, 6);
            for n in 0..92 {
                let mut k = Keys::default();
                k.hero.jump = double && n == 32;
                f.update(&mut scene, art(), &k, 0., STEP);
            }
            assert!(f.roster.height() > 0.);
            assert_eq!(f.roster.a.jump_used, double);
            assert!(!f.roster.ice.can_skyfall(&f.roster.a));
            click_and_land(&mut scene, &mut f);
            assert_eq!(f.roster.ice.landings, 0);
            assert_eq!(f.roster.a.uses[L], 0);
            assert_eq!(f.roster.a.foes[0].damage, 0.);
            assert_eq!(f.roster.a.foes[0].vel, O);
        }
    }

    #[test]
    fn a_partial_charge_grants_one_dive_and_cooldown_jumps_cannot_reuse_it() {
        let (mut scene, mut f) = setup();
        launch(&mut scene, &mut f, 18);
        for _ in 0..31 {
            f.update(&mut scene, art(), &Keys::default(), 0., STEP);
        }
        assert!(f.roster.ice.can_skyfall(&f.roster.a));
        click_and_land(&mut scene, &mut f);
        assert_eq!(f.roster.ice.landings, 1);
        assert!(f.roster.a.foes[0].damage > 0.);
        assert!(!f.roster.a.ready(JUMP));
        launch(&mut scene, &mut f, 0);
        click_and_land(&mut scene, &mut f);
        assert_eq!(f.roster.ice.landings, 1);
        assert_eq!(f.roster.a.uses[L], 1);
    }

    #[test]
    fn interruption_disarms_a_charged_leap_even_while_airborne() {
        let (mut scene, mut f) = setup();
        launch(&mut scene, &mut f, 111);
        assert!(f.roster.ice.can_skyfall(&f.roster.a));
        f.roster.ice.interrupt();
        assert!(!f.roster.ice.can_skyfall(&f.roster.a));
        click_and_land(&mut scene, &mut f);
        assert_eq!(f.roster.a.uses[L], 0);
    }
}
