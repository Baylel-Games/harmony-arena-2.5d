//! Reactive camera in the court's orthographic projection. The original
//! movement and hit envelopes drive magnification only, so a kick never
//! changes the world angle used by WASD and ground targeting.
use super::*;

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub(crate) enum MotionLevel {
    #[default]
    Standard,
    Reduced,
    Off,
}
impl MotionLevel {
    pub fn next(self) -> Self {
        match self {
            Self::Standard => Self::Reduced,
            Self::Reduced => Self::Off,
            Self::Off => Self::Standard,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Standard => "STANDARD",
            Self::Reduced => "REDUCED",
            Self::Off => "OFF",
        }
    }
    fn gains(self) -> (f32, f32) {
        match self {
            Self::Standard => (1., 1.),
            Self::Reduced => (0.35, 0.2),
            Self::Off => (0., 0.),
        }
    }
}
#[derive(Clone, Default)]
struct Beat {
    age: f32,
    force: f32,
}
impl Beat {
    fn strike(&mut self, force: f32) {
        if self.age < 0.105 && force <= self.force + 0.06 {
            return;
        }
        self.force = force;
        self.age = 0.;
    }
    fn value(&self, delay: f32, rise: f32, hold: f32, end: f32) -> f32 {
        let t = self.age - delay;
        self.force * smooth(t / rise) * (1. - smooth((t - rise - hold) / (end - rise - hold)))
    }
}
#[derive(Clone, Default)]
pub(super) struct BattleView {
    last: Option<Point>,
    speed: f32,
    vertical: f32,
    opening: f32,
    thrust: f32,
    rushing: bool,
    lift: Beat,
    burst: Beat,
    land: Beat,
    hit: Beat,
    strike: Beat,
    pass: Beat,
    pub(super) notice: f32,
}
impl BattleView {
    pub(super) fn impact(&mut self, damage: f32, near: bool) {
        let force =
            (0.15 + 0.46 * sat(damage / 38.) + 0.29 * smooth((damage - 8.) / 24.)).clamp(0.24, 1.);
        self.strike.strike(force * if near { 1. } else { 0.66 });
    }
    pub(super) fn hurt(&mut self, guard: bool) {
        self.hit.strike(if guard { 0.31 } else { 0.63 });
        self.pass.force = 0.
    }
    pub(super) fn close_call(&mut self, dodge: bool) {
        if self.hit.force > 0. && self.hit.age < 0.23 {
            return;
        }
        if self.pass.force > 0. && self.pass.age < 0.54 {
            return;
        }
        self.pass.strike(if dodge { 1. } else { 0.42 })
    }
    pub(super) fn step(&mut self, h: Hero, p: V, z: f32) {
        dec(&mut self.notice);
        for b in [
            &mut self.lift,
            &mut self.burst,
            &mut self.land,
            &mut self.hit,
            &mut self.strike,
            &mut self.pass,
        ] {
            b.age += STEP
        }
        let (momentum, weight) = match h {
            Kumbaba => (1.04, 1.09),
            Scorch => (1.17, 0.93),
            Abaraku => (1.07, 0.61),
            Colossus => (0.85, 1.42),
            Bekonto => (0.76, 0.78),
            StarBoy => (1.10, 0.67),
            Elder => (0.95, 0.99),
            Saya => (1., 1.),
            Varek => (1.03, 0.94),
            Ghoul => (1.09, 0.96),
            Boran => (0.91, 1.36),
            WindDancer => (1.02, 0.71),
        };
        let Some(old) = self.last.replace(pt(p, z)) else {
            return;
        };
        let travel = dist(p, xy(old));
        if travel.hypot(z - old[2]) > 35. + STEP * 650. {
            // A teleport has no launch velocity.
            self.speed = 0.;
            self.vertical = 0.;
            self.opening = 0.;
            self.rushing = false;
            self.thrust = 0.;
            return;
        }
        let v = travel / STEP;
        let vz = (z - old[2]) / STEP;
        let fast = smooth((v - RUN * 0.63) / (RUN * 1.12));
        let run = smooth((v - 12.) / 59.);
        let fall = smooth((-vz - 41.) / 145.);
        let rush = v > RUN * 1.28;
        if z > 0. && vz > 37. && (old[2] <= 0. || vz - self.vertical > 44.) {
            self.lift.strike((vz / 100.).clamp(0.44, 1.))
        }
        if old[2] > 0. && z == 0. && self.vertical < -28. {
            self.land
                .strike(smooth((-self.vertical - 24.) / 120.) * weight);
        }
        if rush && !self.rushing {
            self.burst.strike(momentum)
        }
        let goal = ((run * 1.65 + fast * 4.5 + if z > 0. { 2.45 * fall } else { 0. }) * momentum)
            .max(if rush { 5.3 * momentum } else { 0. });
        let hz = if goal > self.opening {
            if rush {
                20.
            } else {
                8.
            }
        } else {
            6.7
        };
        self.opening = goal + (self.opening - goal) * (-hz * STEP).exp();
        let accel = ((v - self.speed) / (480. * STEP)).clamp(-1., 1.);
        self.thrust = accel + (self.thrust - accel) * (-14. * STEP).exp();
        self.vertical = vz;
        self.speed = v;
        self.rushing = rush;
    }
    pub(super) fn zoom(&self, level: MotionLevel) -> f32 {
        let (motion, shake) = level.gains();
        let rolloff = |b: &Beat, duration: f32| b.value(0.037, 0.06, 0., duration);
        let width = self.opening
            + 1.25 * self.thrust
            + 1.1 * self.lift.value(0., 0.055, 0.018, 0.29)
            + 2.25 * self.burst.value(0., 0.052, 0.025, 0.32);
        let pass = self.pass.value(0., 0.036, 0.084, 0.425) * (1.55 + 3.1 * self.pass.force);
        let kick = 3.25 * self.hit.value(0., 0.021, 0.014, 0.15)
            - 1.42 * rolloff(&self.hit, 0.305)
            - 2.36 * self.strike.value(0., 0.021, 0.014, 0.15)
            + 0.95 * rolloff(&self.strike, 0.215)
            - 1.86 * self.land.value(0., 0.036, 0.012, 0.28);
        let delta = ((width + pass) * motion + kick * shake).clamp(-4. * motion, 9. * motion);
        // Keep individual pixels stable during small movements.
        1. - delta * 0.008
    }
}

impl Field {
    /// Brake the camera near the edge of the playable court, leaving
    /// most of the view on the floor when a charge reaches a wall.
    /// Always keep a margin around the player, even at a corner.
    pub(super) fn edge_pan(&self) -> V {
        let gain = self.camera_motion.gains().0;
        if gain == 0. {
            return O;
        }
        let (w, h) = (self.picture_width, self.picture_height);
        let (s, c) = self.angle.sin_cos();
        let k = self.tilt.to_radians().sin().max(0.1);
        let extent = [
            (w * c.abs() + h * s.abs() / k) * 0.5,
            (w * s.abs() + h * c.abs() / k) * 0.5,
        ];
        let at = sub(self.focus(), HOME);
        let correction = std::array::from_fn(|i| {
            let footprint = (extent[i] * 0.89).min(meadow::LIMIT * 0.68);
            let d = (at[i].abs() + footprint - meadow::LIMIT).max(0.);
            let ease = if d < 70. { d * d / 140. } else { d - 35. };
            -at[i].signum() * ease
        });
        let dx = dot(correction, [c, -s]);
        let dy = dot(correction, [s, c]) * k;
        let bottom = if !self.display_keys {
            28.
        } else if h < 295. {
            67.
        } else {
            86.
        };
        let room = (0.5 * h - bottom - 46.).max(8.);
        let tx = (w * 0.255).clamp(50., 208.);
        let ty = if dy < 0. {
            room.min(h * 0.21)
        } else {
            (h * 0.5 - 105.).max(8.).min(h * 0.21)
        };
        let x = tx * (dx / tx).tanh();
        let y = ty * (dy / ty).tanh();
        mul(screen_to_world([x, y / k], self.angle), gain)
    }

    /// Open up along the *released* direction. During aim the cursor and
    /// camera stay put. Never follow a projectile all the way off screen,
    /// and never let this push the caster behind the skill bar.
    pub(super) fn attack_frame(&self, base: f32, shift: V) -> (f32, V) {
        let hero = self.roster.hero();
        if hero == Kumbaba && !self.roster.knocked_out() {
            if let Some((open, pan)) = self.ward.flurry_view(self.position) {
                let gain = self.camera_motion.gains().0;
                let pull = (800. / self.picture_width.max(1.)).clamp(0.35, 1.35);
                return (
                    base * (1. - 0.16 * open * gain * pull),
                    add(shift, mul(pan, gain)),
                );
            }
        }
        let follow = match hero {
            Scorch => self.combat.skills.fist_view(),
            Colossus => self.roster.ice.fault_view(),
            _ => None,
        };
        let Some((axis, flight, rest)) = follow else {
            return (base, shift);
        };
        let motion = self.camera_motion.gains().0;
        if motion == 0. || self.roster.knocked_out() {
            return (base, shift);
        }
        let reverse = 1. - smooth((rest - 0.035) / 0.44);
        let weight =
            motion * smooth(flight / 0.26) * reverse * (1. - smooth(self.roster.height() / 64.));
        if weight <= 0.0001 {
            return (base, shift);
        }
        let (w, h) = (self.picture_width, self.picture_height);
        // A wide manual zoom is already enough to see the attack.
        let amount = if hero == Colossus { 0.29 } else { 0.215 };
        let scale = base * (1. - amount * (800. / w.max(1.)).clamp(0.15, 1.28));
        // The ground ends at the outer lip. Never lead an attack into the
        // empty background when the caster is pressed against that lip.
        let mut lane = if hero == Scorch {
            tempo::inferno::RANGE
        } else {
            tempo::court(2400.)
        };
        for i in 0..2 {
            if axis[i].abs() > 1e-4 {
                let edge = HOME[i] + meadow::LIMIT * axis[i].signum();
                lane = lane.min(((edge - self.position[i]) / axis[i]).max(0.));
            }
        }
        let lead = (w * 0.26).min(212.).min(lane * 0.42) * smooth(flight / 0.41);
        let (s, c) = self.angle.sin_cos();
        let (squash, rise) = self.tilt.to_radians().sin_cos();
        let forward = [dot(axis, [c, -s]), dot(axis, [s, c]) * squash];
        // Frame the released lane regardless of which dummy the cursor
        // is now over. A down-screen cast needs more lead to
        // keep the target on the far side of the impact above the key bar.
        let center = self.focus();
        let origin = sub(self.position, center);
        let here = [dot(origin, [c, -s]), dot(origin, [s, c]) * squash];
        let there = offset(here, forward, lane);
        let x0 = here[0].min(there[0]) - 42.;
        let x1 = here[0].max(there[0]) + 42.;
        let y0 = here[1].min(there[1]) - 116. * rise;
        let y1 = here[1].max(there[1]) + 16.;
        let top = if self.display_keys { 16. } else { 9. };
        let bottom = if !self.display_keys {
            9.
        } else if h < 295. {
            67.
        } else {
            84.
        };
        let horizontal = (0.5 * w - 10.).max(40.);
        let width = (2. * horizontal) / (x1 - x0);
        let height = (h - top - bottom).max(85.) / (y1 - y0);
        let zoom = scale.min(width).min(height).max(0.22);
        let fit = |lo: f32, hi: f32, v: f32| v.max(lo).min(hi);
        let x = fit(
            x1 - horizontal / zoom,
            x0 + horizontal / zoom,
            forward[0] * lead,
        );
        let y = fit(
            y1 - (0.5 * h - bottom) / zoom,
            y0 + (0.5 * h - top) / zoom,
            forward[1] * lead,
        );
        let pan = screen_to_world([x, y / squash.max(0.1)], self.angle);
        (base + weight * (zoom - base), add(shift, mul(pan, weight)))
    }

    /// Fit the rising hero, their ground marker and nearby targets together.
    /// A fixed target offset can hide one behind the skill bar after the
    /// player rotates the camera. Solve only for the extra pan needed to
    /// stay inside the usable screen rectangle at this angle and tilt.
    pub(super) fn aerial_frame(&self, base: f32) -> (f32, V) {
        let a = &self.roster.a;
        let landing = self
            .roster
            .ice
            .leap_view(a.p)
            .filter(|_| a.hero == Colossus);
        let charged = landing.map_or(0., |p| dist(a.p, p) / 115.);
        let light = if a.hero == StarBoy {
            self.roster.light.frame_weight()
        } else {
            0.
        };
        let weight = smooth(((a.z - 8.) / 53.).max((a.scale - 1.) / 0.75).max(charged)).max(light);
        if weight == 0. || !a.hero.new_kit() {
            return (base, O);
        }
        let [w, h] = [self.picture_width, self.picture_height];
        let (s, c) = self.angle.sin_cos();
        let (squash, rise) = self.tilt.to_radians().sin_cos();
        let center = self.focus();
        let project = |p: V| {
            let d = sub(p, center);
            [dot(d, [c, -s]), dot(d, [s, c]) * squash]
        };
        let [x, y] = project(a.p);
        // Include the raised hand at the apex of Eclipse.
        let head = match a.hero {
            Colossus => 126.,
            Abaraku => 131.,
            _ => 102.,
        };
        let radius = if a.hero == Colossus { 66. } else { 43. } * a.scale;
        let mut low = [x - radius, y - (a.z + head * a.scale) * rise];
        let mut high = [x + radius, y + 13. * a.scale];
        if let Some(end) = landing {
            let [lx, ly] = project(end);
            low[0] = low[0].min(lx - 30.);
            high[0] = high[0].max(lx + 30.);
            low[1] = low[1].min(ly - 25.);
            high[1] = high[1].max(ly + 25.);
        }
        // Ease very distant targets out of the bounds. Changing a lock never
        // changes the projection of two dummies in the same part of the arena.
        for f in &a.foes {
            let distance = dist(a.p, f.p);
            let nearby = smooth((670. - distance) / 170.);
            let farther = smooth((1030. - distance) / 180.);
            let active = if a.hero == Bekonto {
                smooth(a.z / 96.)
            } else {
                light
            };
            let include = nearby + active * (farther - nearby);
            let [fx, fy] = project(mix(a.p, f.p, include));
            low[0] = low[0].min(fx - 39.);
            high[0] = high[0].max(fx + 39.);
            low[1] = low[1].min(fy - 87. * rise);
            high[1] = high[1].max(fy + 13.);
        }
        let tight = h < 295. || w < 490.;
        let (top, bottom) = if !self.display_keys {
            (9., 9.)
        } else if tight {
            (17., 67.)
        } else {
            (22., 84.)
        };
        let room = [(w - 24.).max(95.), (h - top - bottom).max(95.)];
        let span = sub(high, low);
        let zoom = base.min(room[0] / span[0]).min(room[1] / span[1]).max(0.24);
        let horizontal = w * 0.5 - 12.;
        let closest = |low: f32, high: f32| low.max(0.) + high.min(0.);
        let dx = closest(high[0] - horizontal / zoom, low[0] + horizontal / zoom);
        let dy = closest(
            high[1] - (h * 0.5 - bottom) / zoom,
            low[1] + (h * 0.5 - top) / zoom,
        );
        let shift = screen_to_world([dx, dy / squash.max(0.1)], self.angle);
        (base + weight * (zoom - base), mul(shift, weight))
    }
}

impl Field {
    /// A large stack can hide a fighter from one yaw and sit well clear
    /// from another. Fade only the foreground pieces crossing a torso.
    /// This adjusts the rendered copy, never the active effect or hit test.
    pub(super) fn reveal_fighters(&self, scene: &mut Scene, angle: f32) {
        let fire = &self.combat.fire;
        let ice = self.roster.hero() == Colossus && self.roster.ice.fault_view().is_some();
        let flame = self.roster.hero() == Scorch && self.combat.skills.fist_view().is_some();
        if !ice && !flame {
            return;
        }
        let blade = self.roster.a.fx.def_for("fault-blade");
        let (s, c) = angle.sin_cos();
        let (squash, rise) = self.tilt.to_radians().sin_cos();
        let [left, right] = self.roster.positions();
        let foe = self.roster.a.foes[0];
        let duel = self.roster.dueling();
        let subjects = [
            (
                self.position,
                self.roster.height() + 47.,
                if flame { 0.44 } else { 0.78 },
            ),
            (
                left,
                foe.body(38.)[2],
                if duel && flame { 0.55 } else { 0.62 },
            ),
            (right, 38., 0.62),
        ];
        for o in &mut scene.objects[self.hero + 1 + POOL + 2..] {
            if o.opacity < 0.01 {
                continue;
            }
            // Cross-sections of the actual loft in art/roster_fx.mjs.
            let sections: &[[f32; 4]] = if o.def == blade {
                &[[1., -7., 24., 22.], [6., 6., 58., 16.], [9., 17., 78., 10.]]
            } else if o.def == fire.fist {
                &[[0., 11., 36., 36.]]
            } else if o.def == fire.plume {
                &[[0., 10., 14., 14.]]
            } else {
                continue;
            };
            let forward = polar(o.turn);
            let mut fade = 0_f32;
            for &[x, y, z, r] in sections {
                let p = add(
                    o.pos,
                    mul(add(mul(forward, y), mul(side(forward), x)), o.scale),
                );
                let alt = o.alt + rise * z * o.scale;
                let width = r * o.scale;
                for (i, &(anchor, chest, strength)) in subjects.iter().enumerate() {
                    if i != 0 && (if duel { i == 2 || foe.hidden } else { flame }) {
                        continue;
                    }
                    let d = sub(p, anchor);
                    let depth = dot(d, [s, c]);
                    let across = dot(d, [c, -s]).abs();
                    let vertical = (alt - depth * squash - chest * rise).abs();
                    let mask = smooth((width + 18. - across) / 20.)
                        * smooth((depth + width * 0.68) / 24.)
                        * smooth((width + 20. - vertical) / 23.);
                    fade = fade.max(mask * strength);
                }
            }
            o.opacity *= 1. - fade;
        }
    }
}

impl Field {
    // Tall allies can stand between the camera and a fighter even when their
    // feet are far apart. Fade just the obstructing model in the render copy.
    pub(crate) fn reveal_grove(
        &self,
        scene: &mut Scene,
        assets: &Assets,
        angle: f32,
        subjects: &[(V, f32)],
    ) {
        if self.roster.hero() != Elder {
            return;
        }
        let (s, c) = angle.sin_cos();
        let (squash, rise) = self.tilt.to_radians().sin_cos();
        for o in &mut scene.objects[self.hero + 1 + POOL + 2..] {
            if o.opacity < 0.01 {
                continue;
            }
            let (width, height, fade) = match assets.defs[o.def].id.as_str() {
                "fx-grove-tree" => (42., 110., 0.76),
                "fx-grove-branch" => (13., 82., 0.73),
                "fx-grove-bloom" | "fx-grove-maw" | "fx-grove-bud" => (24., 42., 0.58),
                "treant-rise" | "treant-idle" | "treant-run" | "treant-swing" => (43., 98., 0.82),
                _ => continue,
            };
            let mut mask = 0.0_f32;
            for &(p, chest) in subjects {
                let d = sub(o.pos, p);
                let lateral = dot(d, [c, -s]).abs();
                let depth = dot(d, [s, c]);
                let bottom = o.alt - depth * squash - chest * rise;
                let top = bottom + height * rise * o.scale;
                let overlap = smooth((width * o.scale + 24. - lateral) / 23.)
                    * smooth((depth + width * o.scale * 0.68 + 12.) / 23.)
                    * smooth((top + 23.) / 21.)
                    * smooth((29. - bottom) / 19.);
                mask = mask.max(overlap);
            }
            o.opacity *= 1. - fade * mask;
        }
    }
}
