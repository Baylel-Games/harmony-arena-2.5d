//! Frost Fists, movable cover, charge, directional leap, Skyfall and Fault Line.
use super::*;
mod blocks;
pub(super) use blocks::IceWall;
mod fist_fx;
mod permafrost;
mod weather;
mod winter_fx;
use permafrost::Permafrost;
use weather::Heart;
pub(super) const WINTER_SHIELD: f32 = 45.;
#[derive(Default, Copy, Clone, PartialEq)]
enum IceAction {
    #[default]
    Free,
    Punch(usize),
    Hurl(usize),
    Shoulder,
    Fist,
    Wall([V; WALL_PIECES.len()]),
    Fault,
    Rolling,
}
use IceAction::*;
#[derive(Clone)]
struct Drop {
    goal: V,
    from: V,
    height: f32,
    t: f32,
    duration: f32,
    escapes: Vec<Escape>,
}
// Track only net displacement during actual rushes after the click. Running,
// a blocked dash or a knockdown must not confer immunity to the wave.
#[derive(Clone)]
struct Escape {
    slot: usize,
    last: V,
    rush: V,
}
impl Drop {
    fn track(&mut self, a: &Arena) {
        self.escapes.retain_mut(|e| {
            if !a.hero_target(e.slot) {
                return false;
            }
            let target = &a.foes[e.slot];
            if target.moving_fast && !target.forced_motion && dist(target.p, e.last) > 3.1 {
                e.rush = add(e.rush, sub(target.p, e.last));
            }
            e.last = target.p;
            true
        });
    }
    fn evaded(&self, slot: usize, height: f32, distance: f32, radius: f32) -> bool {
        if distance <= radius * CORE_FRACTION {
            return height >= CORE_HEIGHT;
        }
        height >= WAVE_HEIGHT
            || self
                .escapes
                .iter()
                .any(|e| e.slot == slot && len(e.rush) >= EVADE_TRAVEL)
    }
}
struct Slam {
    center: V,
    radius: f32,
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
    pub(super) frost_wave: Option<(V, f32, usize, f32)>,
    queued: bool,
    buffer: f32,
    bounce: f32,
    load: Option<f32>,
    // Granted only by a launch that actually spends Charged Leap. Neither
    // altitude nor the remaining cooldown identifies the current jump.
    charged_leap: bool,
    dive: Option<Drop>,
    // Consumed by the duel on this substep. No synthetic strike or parry.
    pub(super) sky_evades: crate::HitMask,
    winter: Option<Heart>,
    fist: Option<Permafrost>,
    pub(super) shatters: u32,
    pub(super) surface: crate::strike::Surface,
    fault: Option<Crack>,
    pub(super) landing_preview: Option<V>,
    launch_view: Option<(V, f32)>,
    pub(super) peak: f32,
    pub(super) landings: usize,
    pub(super) launched: usize,
}
const PUNCH: [&str; 3] = ["ice-jab", "ice-hook", "ice-finish"];
// Section links occur before recovery. Durations and strike windows are
// source ticks at 60 Hz, after the kit and segment rates cancel each other.
pub(super) const LINK: [f32; 3] = [27. / 60., 33. / 60., 76. / 60.];
const LENGTH: [f32; 3] = [45. / 60., 51. / 60., 76. / 60.];
const SLAM_FRAMES: [f32; 3] = [19., 32., 49.];
pub(super) const PUNCH_DAMAGE: [f32; 2] = [13., 16.];
pub(super) const SLAM_DAMAGE: [f32; SLAM_FRAMES.len()] = [6., 6., 11.];
pub(super) const SHOULDER: f32 = tempo::court(3150.);
pub(super) const SHOULDER_CD: f32 = 6.;
pub(super) const SHOULDER_DAMAGE: f32 = 38.;
pub(super) const SHOULDER_WINDUP: f32 = 0.25;
pub(super) const FIST_CD: f32 = 8.;
pub(super) const FIST_RANGE: f32 = 420.;
pub(super) const FIST_RADIUS: f32 = 85.;
pub(super) const FIST_DAMAGE: f32 = 26.;
pub(super) const WALL_PIECES: [f32; 3] = [-1., 0., 1.];
pub(super) const WALL_CD: f32 = 8.25;
pub(super) const WALL_RANGE: f32 = 54.;
pub(super) const BLOCK_DAMAGE: f32 = 36.;
pub(super) const BLOCK_TRAVEL: f32 = tempo::court(3900.);
pub(super) const WINTER_CD: f32 = 16.;
pub(super) const WINTER_DURATION: f32 = 4.;
pub(super) const STORM_RADIUS: f32 = 210.;
pub(super) const MAX_FROST: u8 = 3;
pub(super) const FAULT_CD: f32 = 36.;
pub(super) const FAULT_DAMAGE: f32 = 68.;
pub(super) const FAULT_WINDUP: f32 = 0.9;

pub(super) const ROLL_CD: f32 = 9.;
pub(super) const ROLL_DAMAGE: f32 = 34.;
pub(super) const ROLL_DURATION: f32 = 3.2;
const ROLL_SPEED: f32 = tempo::court(2240.) * 1.15;
const ROLL_START: f32 = 0.045;
const ROLL_STOP: f32 = 3.11;
const ROLL_ACCEL: f32 = 0.18;
const ROLL_BRAKE: f32 = 0.2;
// Each smoothstep ramp has mean speed ROLL_SPEED / 2.
pub(super) const ROLL_RANGE: f32 =
    ROLL_SPEED * (ROLL_STOP - ROLL_START - (ROLL_ACCEL + ROLL_BRAKE) * 0.5);

pub(super) const LEAP_CD: f32 = 7.;
pub(super) const LEAP_DELAY: f32 = 0.09;
pub(super) const LEAP_CHARGE: f32 = 0.81;
pub(super) const SKYFALL_RANGE: f32 = tempo::court(3600.);

const DIRECT_DAMAGE: f32 = 0.95;
const WAVE_DAMAGE: f32 = 0.85;
const MIN_SKYFALL: f32 = 0.34;
const CORE_FRACTION: f32 = 0.30;
const CORE_HEIGHT: f32 = 85.;
const WAVE_HEIGHT: f32 = 26.;
const EVADE_TRAVEL: f32 = 80.;
const BODY_MARGIN: f32 = 15.;
const IMPACT_TINT: Tint = [255, 139, 76];

pub(super) fn shatter_damage(stacks: u8) -> f32 {
    10. + 5. * f32::from(stacks)
}

pub(super) fn skyfall_damage(power: f32, direct: bool) -> f32 {
    (27. + 19. * power) * if direct { DIRECT_DAMAGE } else { WAVE_DAMAGE }
}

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
// The shoulder still determines close-range stopping distance and collision.
// Extend the attack from the feet without enlarging either fighter's body.
pub(super) const ARM_OFFSET: f32 = 22.;
pub(super) fn punch_reach(i: usize) -> f32 {
    if i == 2 {
        brawler::OFFSET + brawler::RADIUS
    } else {
        brawler::REACH[i]
    }
}

fn strafe_velocity(a: &Arena) -> V {
    let speed = if a.speed < 100. {
        brawler::WALK_SPEED
    } else {
        brawler::RUN_SPEED
    };
    mul(a.mv, brawler::SPEED * speed / len(a.mv).max(1.))
}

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
        let assist = punch_reach(i) + travel;
        let mut best = f32::NEG_INFINITY;
        for f in &a.foes {
            if f.hidden {
                continue;
            }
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
    fn slam_area(&self, a: &Arena, when: f32) -> Slam {
        // Include both the authored step and held strafe in the forecast.
        let remaining =
            (Self::root(a, 2, when) - Self::root(a, 2, self.time)).max(0.) * self.drive_scale;
        let travel = offset(
            mul(self.axis, remaining),
            strafe_velocity(a),
            (when - self.time).max(0.),
        );
        let feet = a.walls.move_circle(a.p, travel, RADIUS, HEIGHT).pos;
        Slam {
            center: offset(feet, self.axis, brawler::OFFSET),
            radius: brawler::RADIUS,
        }
    }
    fn slam(&mut self, a: &mut Arena, beat: usize, area: Slam) {
        let Slam { center, radius } = area;
        let last = beat == 2;
        fist_fx::slam(a, center, radius, last);
        for j in 0..a.foes.len() {
            let q = a.foes[j].p;
            if !a.foes[j].ground_immune
                && !a.foes[j].above(tempo::MELEE_HEIGHT)
                && brawler::includes(2, sub(q, a.p), self.axis, 1.)
                && a.clear(a.p, q)
            {
                let knock = if last {
                    Strike::blow(self.axis, 1, 150., 950.)
                } else {
                    Strike::touch(self.axis)
                };
                a.strike(j, SLAM_DAMAGE[beat], SNOW, knock.from(center));
                self.add_frost(a, j);
                if last {
                    a.push(j, self.axis, 95.);
                    a.foes[j].tag("LAUNCH", 0.48)
                }
            }
        }
        a.drive_breach(self.axis, brawler::OFFSET, 3.);
    }
    fn root(a: &Arena, i: usize, time: f32) -> f32 {
        // Keep the original weight transfer, normalized to the shared stride.
        brawler::ADVANCE[i] * a.fx.drive(PUNCH[i], time) / a.fx.drive(PUNCH[i], LENGTH[i]).max(0.01)
    }
    fn punch(&mut self, a: &mut Arena, i: usize) {
        let t = self.time;
        let id = PUNCH[i];
        a.set(id, t / LENGTH[i]);
        let delta = (Self::root(a, i, t) - Self::root(a, i, t - STEP)) * self.drive_scale;
        let prev = a.p;
        if delta > 0. {
            a.drive_breach(self.axis, delta, RADIUS);
        }
        a.move_by(offset(mul(self.axis, delta), strafe_velocity(a), STEP));
        if delta > 0. && dist(a.p, prev) > 0.12 && pulse(t, 0.055) {
            a.fx.debris("shard", a.feet(), 2, ICE, 34.);
        }
        if i == 2 {
            for (beat, frame) in SLAM_FRAMES.into_iter().enumerate() {
                let when = frame / 60.;
                let hit = cross_at(t, when);
                if hit || (t + 0.12 >= when && t < when) {
                    let area = self.slam_area(a, when);
                    a.fx.ring(
                        area.center,
                        area.radius,
                        SNOW,
                        0.75 * smooth(1. - (when - t) / 0.12),
                    );
                    if hit {
                        self.slam(a, beat, area)
                    }
                }
            }
        } else {
            let reach = punch_reach(i);
            let center = [15., 18.][i] / 60.;
            let phase = (t - center).abs();
            let contact = t - (center - 3. / 60.);
            if cross_at(contact, 0.) {
                self.frost_wave = Some((a.p, facing(self.axis), i, 0.));
            }
            fist_fx::punch(a, i, self.axis, contact);
            if phase <= 3. / 60. + 0.00001 {
                a.drive_breach(self.axis, reach, 4.);
                for j in 0..a.foes.len() {
                    let p = a.foes[j].p;
                    if self.mask & (1 << j) == 0
                        && a.foes[j].overlaps_height(a.z, a.z + tempo::MELEE_HEIGHT)
                        && brawler::includes(i, sub(p, a.p), self.axis, 1.)
                        && a.clear(a.p, p)
                    {
                        self.mask |= 1 << j;
                        a.strike(
                            j,
                            PUNCH_DAMAGE[i],
                            SNOW,
                            Strike::blow(self.axis, 1, [14., 21.][i], 0.).from(a.p),
                        );
                        self.add_frost(a, j);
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
    pub(super) fn charging_leap(&self) -> Option<f32> {
        self.load
    }
    pub(super) fn winter_live(&self) -> bool {
        self.winter.is_some()
    }
    pub(super) fn digest(&self, a: &Arena, add: &mut impl FnMut(u32)) {
        a.ice_wall.digest(add);
        add(self.load.map_or(0, |t| (t * 1024.).round() as u32 + 1));
        match self.action {
            Hurl(slot) => add(1 + slot as u32),
            Wall(row) => {
                add(4);
                for v in row.into_iter().flatten() {
                    add((v * 1024.).round() as i32 as u32);
                }
            }
            Fault => {
                add(5);
                for v in self.axis.into_iter().chain([self.time]) {
                    add((v * 1024.).round() as i32 as u32);
                }
            }
            _ => add(0),
        }
        add(self.winter.as_ref().map_or(0, |w| u32::from(w.ticks) + 1));
        for target in &a.foes {
            add(u32::from(target.frost));
            add(target.frost_swing);
        }
        add(self.dive.is_some() as u32);
        if let Some(drop) = &self.dive {
            let scalar = |x: f32| (x * 1024.).round() as i32 as u32;
            for x in [drop.height, drop.t, drop.duration]
                .into_iter()
                .chain(drop.from)
                .chain(drop.goal)
            {
                add(scalar(x));
            }
            add(drop.escapes.len() as u32);
            for e in &drop.escapes {
                add(e.slot as u32);
                if let Some(target) = a.foes.get(e.slot) {
                    add(u32::from(target.forced_motion));
                    add(u32::from(target.moving_fast));
                }
                for x in e.last.into_iter().chain(e.rush) {
                    add(scalar(x));
                }
            }
        }
        add(self.fist.is_some() as u32);
        if let Some(fist) = &self.fist {
            fist.digest(add);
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
        let u = sat((held - LEAP_DELAY) / LEAP_CHARGE);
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
                let preview = a.fx.still.len();
                let n = (dist(end, a.p) / 17.).ceil() as usize;
                for j in 1..n {
                    let u = j as f32 / n as f32;
                    let size = 0.62 + 0.24 * (a.time * 10. - u * TAU).cos();
                    a.fx.piece("mote", pt(mix(a.p, end, u), 2.), size, a.yaw, ICE, 0.8);
                }
                a.fx.sight(end, 24., ICE, -a.time * 2.);
                a.fx.piece("snow", pt(end, 1.8), 0.65, -a.time, WHITE, 0.9);
                a.aim_for_owner(preview);
            }
            if pulse(held, 0.09) {
                a.fx.debris("shard", pt(a.p, 2.), 2, ICE, 65.)
            }
        }
        if !a.buttons.space {
            self.launch_view = self.landing_preview.take().map(|end| (end, 0.));
            self.charged_leap = power > 0.;
            if self.charged_leap {
                a.start(JUMP, LEAP_CD, "CHARGED LEAP")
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
            let range = (a.z * 3.6).min(SKYFALL_RANGE);
            let d = dir(delta);
            let goal = a.reach(a.p, d, range.min(len(delta)), 11.);
            let preview = a.fx.still.len();
            a.fx.sight(goal, 26., SNOW, a.time * 2.);
            a.fx.piece("snow", pt(goal, 2.), 0.81, -a.time, ICE, 0.98);
            let r = skyfall_radius(sat(a.z / 140.));
            if !a.buttons.tap[L] {
                a.fx.ring(goal, r + BODY_MARGIN, ICE, 0.57);
                a.fx.ring(goal, r * CORE_FRACTION, IMPACT_TINT, 0.64);
            }
            a.aim_for_owner(preview);
            if a.buttons.tap[L] {
                self.charged_leap = false;
                let duration = (a.z / tempo::court(3950.))
                    .max(dist(a.p, goal) / tempo::court(6700.))
                    .max(MIN_SKYFALL);
                self.dive = Some(Drop {
                    from: a.p,
                    height: a.z,
                    t: 0.,
                    goal,
                    duration,
                    escapes: (0..a.foes.len())
                        .filter(|&i| a.hero_target(i))
                        .map(|slot| Escape {
                            slot,
                            last: a.foes[slot].p,
                            rush: O,
                        })
                        .collect(),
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
            let power = sat(drop.height / 140.);
            let r = skyfall_radius(power);
            let edge = r + BODY_MARGIN;
            let core = r * CORE_FRACTION;
            drop.track(a);
            // Share the locked impact area from the first dive tick.
            // Only the white countdown ring contracts as impact approaches.
            a.fx.ring(drop.goal, edge, ICE, 0.94);
            a.fx.ring(drop.goal, core, IMPACT_TINT, 1.);
            a.fx.ring(drop.goal, core + (edge - core) * (1. - u), SNOW, 0.8);
            a.fx.sight(drop.goal, core * 0.56, IMPACT_TINT, -a.time * 2.);
            let guide = a.fx.still.len();
            a.fx.streak(a.chest(), pt(drop.goal, 1.), 3., SNOW, 0.5);
            a.aim_for_owner(guide);
            if pulse(a.time, 0.05) {
                a.trail(ICE, 0.48, 0.21)
            }
            if u >= 1. {
                a.land_now();
                a.vel = O;
                a.crossing = false;
                for i in 0..a.foes.len() {
                    let q = a.foes[i].p;
                    let distance = dist(a.p, q);
                    if !a.foes[i].ground_immune && distance <= edge && a.clear(a.p, q) {
                        if a.hero_target(i)
                            && !a.foes[i].forced_motion
                            && drop.evaded(i, a.foes[i].z, distance, r)
                        {
                            if !a.foes[i].hidden {
                                a.foes[i].tag("EVADE", 0.48);
                                if a.dueling {
                                    self.sky_evades |= 1 << i;
                                }
                            }
                            continue;
                        }
                        let dist = (distance - BODY_MARGIN).max(0.);
                        let force = 1. - 0.32 * smooth((dist / r - 0.48) / 0.52);
                        a.strike(
                            i,
                            skyfall_damage(power, distance <= core) * force,
                            ICE,
                            Strike::blow(
                                sub(q, a.p),
                                3,
                                200. * force,
                                (1550. + 1100. * power) * force,
                            )
                            .from(a.p),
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
            a.meter("BOULDER ROLL", 1. - t / ROLL_DURATION);
        } else {
            a.set("ice-charge", t * 0.5);
            if t < SHOULDER_WINDUP {
                a.fx.sight(offset(a.p, self.axis, 51.), 19., SNOW, t);
                return;
            }
            a.meter("SHOULDER CHARGE", 1. - (t - SHOULDER_WINDUP) / 1.04);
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
            ROLL_SPEED * smooth((t - ROLL_START) / ROLL_ACCEL) * smooth((ROLL_STOP - t) / ROLL_BRAKE)
        } else {
            // Integral of the shoulder's authored 1.3 to 0.7 drive.
            let curve = |time: f32| {
                let u = sat((time - SHOULDER_WINDUP) / 1.04);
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
                && a.foes[i].overlaps_height(a.z, a.z + tempo::MELEE_HEIGHT)
                && dist(a.foes[i].p, a.p) < if rolling { 55. } else { 46. }
                && a.clear(a.p, a.foes[i].p)
            {
                self.mask |= 1 << i;
                a.strike(
                    i,
                    if rolling { ROLL_DAMAGE } else { SHOULDER_DAMAGE },
                    SNOW,
                    Strike::blow(self.axis, 3, 180., 1550.).from(a.p),
                );
                a.push(i, self.axis, 155.);
                a.fx.flash(pt(a.foes[i].p, 41.), 43., SNOW);
            }
        }
        if t >= if rolling { ROLL_DURATION } else { 1.29 } {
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
            Wall(_) => self.time >= 1.217,
            Fault => self.time >= 1.183,
            Punch(i) => self.time >= [20., 24., 59.][i] / 60. - 0.00001,
            Fist => self.time >= 0.46,
            Hurl(_) => self.time > 0.58,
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
        } else if a.want(C) && a.z <= 0. {
            self.begin(a, Fist, C, FIST_CD, "PERMAFROST FIST");
            self.fist = Some(Permafrost::new(a));
        } else if a.z <= 0. {
            if a.want(B) {
                self.begin(a, Shoulder, B, SHOULDER_CD, "SHOULDER CHARGE")
            } else if a.want(SHIFT) {
                let d = a.steer();
                self.begin(a, Rolling, SHIFT, ROLL_CD, "BOULDER ROLL");
                self.axis = d
            } else if a.want(Q) {
                if let Some(row) = Self::wall_plan(a) {
                    self.begin(a, Wall(row), Q, WALL_CD, "ICE BLOCK")
                } else {
                    a.reject_cast("NEED CLEAR GROUND")
                }
            } else if a.want(E) {
                a.start(E, WINTER_CD, "HEART OF WINTER");
                self.winter = Some(Heart::start(a));
            } else if a.want(R) {
                self.begin(a, Fault, R, FAULT_CD, "FAULT LINE")
            } else if (self.queued || self.buffer > 0. || a.buttons.fire) && a.ready(L) {
                self.buffer = 0.;
                if let Some(slot) = a.ice_wall.target(a.p, a.aim) {
                    self.begin(a, Hurl(slot), L, 0.58, "ICE PUNCH")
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
        (self.action == Fault && self.time + 0.00001 < FAULT_WINDUP).then_some(self.axis)
    }
    pub(super) fn rolling(&self) -> bool {
        self.action == Rolling
    }
    pub(super) fn shoulder_charging(&self) -> bool {
        self.action == Shoulder && (SHOULDER_WINDUP..1.29).contains(&self.time)
    }
    // Only the two wind-ups. Takeoff and the released wave are normal play.
    pub(super) fn channeling(&self) -> bool {
        self.load.is_some() || self.fault_windup().is_some()
    }
    pub(super) fn armored(&self) -> bool {
        // Damage still reaches HP. Suppress the flinch, push and launch
        // response for the full roll, including its initial acceleration.
        self.rolling() || self.shoulder_charging()
    }
    pub(super) fn interrupt(&mut self) {
        if self.action == Fist && self.time + 0.00001 < 0.45 {
            self.fist = None;
        }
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
        if let Some((_, _, _, age)) = self.frost_wave.as_mut() {
            *age += STEP;
            if *age >= 0.23 {
                self.frost_wave = None;
            }
        }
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
        // Releasing the shield is an instant second press, not another cast.
        // Never eat a simultaneous Skyfall click or restart the E cooldown.
        if self.winter_live() && a.buttons.tap[E] {
            self.shatter(a);
        }
        self.controls(a);
        self.time += STEP;
        let t = self.time;
        if self.load.is_some() {
            self.leap(a)
        } else if a.z > 0. || self.dive.is_some() {
            self.airborne(a)
        } else if self.action == Free {
            a.walk(1., true);
            if let Some(w) = &self.winter {
                if w.ticks < 40 && a.mv == O {
                    a.set("ice-storm", f32::from(w.ticks) / 40.);
                }
            }
        }
        match self.action {
            Free => {}
            Punch(i) => self.punch(a, i),
            Hurl(slot) => {
                a.set("ice-launch", t / 0.97);
                if cross_at(t, 0.40) {
                    self.launch_block(a, slot);
                }
                if t >= 0.97 {
                    self.action = Free
                }
            }
            Shoulder => self.drive(a, false),
            Rolling => self.drive(a, true),
            Wall(row) => {
                a.set("ice-wall", t / 1.46667);
                if t < 0.40 {
                    for at in row {
                        a.fx.sight(at, 38., ICE, t);
                    }
                }
                if cross_at(t, 0.4) {
                    self.raise_wall(a, row);
                }
                if t >= 1.466 {
                    self.action = Free
                }
            }
            Fist => {
                // Use the ground-slam contact at 60% of the Fault Line pose.
                a.set("ice-fault", t / 0.75);
                if t >= 0.75 {
                    self.action = Free
                }
            }
            Fault => {
                a.set("ice-fault", t / 1.5);
                if self.fault_windup().is_some() {
                    // A free shot commits on the first frame of the warning.
                    // A human player can still steer during the wind-up.
                    if !a.unassisted {
                        a.aimed();
                        self.axis = a.aim;
                    }
                    Crack::telegraph(a, self.axis, t);
                }
                if cross_at(t, FAULT_WINDUP) {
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
        self.blocks(a);
        self.winter_step(a);
        if let Some(fist) = &mut self.fist {
            if !fist.step(a) {
                self.fist = None;
            } else if let Some(mark) = fist.impact() {
                self.surface.burst(mark, HitSound::Heavy);
            }
        }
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
        self.winter.as_ref().map_or(0., Heart::strength)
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

    #[test]
    fn frost_fists_allow_the_same_strafe_and_forward_step_as_silver_storm() {
        for i in 0..3 {
            for (pace, speed) in [(RUN, 99.), (WALK, 30.6)] {
                let (_, mut f) = setup();
                let a = &mut f.roster.a;
                let ice = &mut f.roster.ice;
                a.aim = [0., 1.];
                a.mv = [1., 0.];
                a.speed = Colossus.move_speed(pace);
                a.foes.clear();
                let start = a.p;
                ice.open_punch(a, i);
                let ticks = (LINK[i] / STEP).round() as usize;
                for tick in 1..=ticks {
                    ice.time = tick as f32 * STEP;
                    ice.punch(a, i);
                }
                let delta = sub(a.p, start);
                assert!((delta[0] - speed * LINK[i]).abs() < 0.02, "{i} {delta:?}");
                assert!((delta[1] - brawler::ADVANCE[i]).abs() < 0.02);
            }
        }
    }

    #[test]
    fn jab_and_hook_reach_the_new_edge_once_without_extending_behind_the_fighter() {
        for (i, reach, damage) in [(0, 151.2, 13.), (1, 158.4, 16.)] {
            let (_, mut f) = setup();
            let a = &mut f.roster.a;
            let ice = &mut f.roster.ice;
            a.aim = [0., 1.];
            // Hold the feet in place to isolate the arc from root motion.
            ice.begin(a, Punch(i), L, LINK[i], "FROST FISTS");
            let edge = reach;
            let half = (brawler::ARC[i] * 0.5).to_radians();
            a.foes = [
                [0., edge - 0.1],
                [0., edge + 0.1],
                [0., -48.],
                [56., 33.],
                mul(polar(half - 0.01), 98.),
                mul(polar(half + 0.01), 98.),
            ]
            .map(|offset| Dummy {
                p: add(a.p, offset),
                ..Default::default()
            })
            .to_vec();
            for n in 1..=48 {
                ice.time = n as f32 * STEP;
                ice.punch(a, i);
            }
            assert_eq!(a.foes[0].damage, damage);
            assert_eq!(a.foes[1].hit_count, 0);
            assert_eq!(a.foes[2].hit_count, 0);
            assert_eq!(a.foes[3].damage, damage);
            assert_eq!(a.foes[4].damage, damage);
            assert_eq!(a.foes[5].hit_count, 0);
        }
    }

    #[test]
    fn each_slam_lands_on_the_extended_warning_and_uses_its_own_radius() {
        for (beat, frame) in SLAM_FRAMES.into_iter().enumerate() {
            let (_, mut f) = setup();
            let a = &mut f.roster.a;
            let ice = &mut f.roster.ice;
            a.aim = [0., 1.];
            ice.begin(a, Punch(2), L, LINK[2], "FROST FISTS");
            ice.drive_scale = 1.;
            let when = frame / 60.;
            ice.time = when - 12. * STEP;
            let preview = ice.slam_area(a, when);
            let radius = 136.8;
            assert!((preview.radius - radius).abs() < 0.01);
            a.foes = [radius - 0.1, radius + 0.1]
                .map(|range| Dummy {
                    p: add(preview.center, [range, 0.]),
                    ..Default::default()
                })
                .to_vec();
            for _ in 0..12 {
                ice.time += STEP;
                ice.punch(a, 2);
            }
            assert!(dist(ice.slam_area(a, when).center, preview.center) < 0.01);
            let forward = 48.;
            assert!((preview.center[1] - a.p[1] - forward).abs() < 0.02);
            assert_eq!(a.foes[0].damage, [6., 6., 11.][beat]);
            assert_eq!(a.foes[1].hit_count, 0);
        }
    }

    #[test]
    fn hidden_targets_cannot_turn_or_shorten_the_extended_lunge() {
        let (_, mut f) = setup();
        let a = &mut f.roster.a;
        let ice = &mut f.roster.ice;
        a.aim = [0., 1.];
        a.foes.truncate(1);
        a.foes[0].p = add(a.p, [20., 60.]);
        a.foes[0].hidden = true;
        ice.open_punch(a, 0);
        assert_eq!(ice.axis, a.aim);
        assert_eq!(ice.drive_scale, 1.);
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
