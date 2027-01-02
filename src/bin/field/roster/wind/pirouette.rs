//! Every Space hops. The dodge recharges from takeoff and Tailwind from landing.
use super::*;
use susuki::scene::SLICE_THICK;

#[cfg(test)]
mod tests;

pub(in crate::roster) const REACH: f32 = tempo::court(900.);
const TURN: u8 = 42; // 0.35 s, 14 pose intervals
const HOP: f32 = 62.;
pub(in crate::roster) const TAILWIND: u8 = 180;
pub(in crate::roster) const SPEED: f32 = 1.30;
pub(in crate::roster) const DODGE_TICKS: u8 = 18;
pub(in crate::roster) const RECHARGE: u16 = 720;

#[derive(Clone, Default)]
pub(in crate::roster) struct Footwork {
    spin: Option<Spin>,
    boost: u8,
    recharge: u16,
    dodge_cd: u16,
}

#[derive(Clone)]
struct Spin {
    axis: V,
    range: f32,
    dodge: bool,
    age: u8,
    anchor: Point,
}

impl Footwork {
    pub(in crate::roster) fn turning(&self) -> bool {
        self.spin.is_some()
    }

    pub(in crate::roster) fn dodge_in(&self) -> f32 {
        self.dodge_cd as f32 * STEP
    }

    // The final frame is a landing, even if another hop is buffered.
    pub(in crate::roster) fn clears_ground(&self, a: &Arena) -> bool {
        !a.tumbling()
            && a.hp > 0.
            && match &self.spin {
                Some(spin) => spin.age + 1 < TURN,
                None => activating(a, JUMP),
            }
    }

    pub(in crate::roster) fn haste(&self) -> f32 {
        self.boost as f32 / TAILWIND as f32
    }

    pub(in crate::roster) fn ready_in(&self) -> f32 {
        self.recharge as f32 * STEP
    }

    pub(super) fn tick(&mut self) {
        self.recharge = self.recharge.saturating_sub(1);
        self.dodge_cd = self.dodge_cd.saturating_sub(1);
    }

    pub(super) fn cancel(&mut self) {
        // A knock-up cancels the movement without refunding a spent buff.
        self.spin = None;
        self.boost = 0;
    }

    fn finish_turn(&mut self, a: &mut Arena) {
        self.spin = None;
        if !a.basic_jump_only && self.recharge == 0 {
            self.boost = TAILWIND;
            self.recharge = RECHARGE;
        }
        // Stop at the cursor on release. With WASD held, hand control
        // back at the current run speed, including any unspent Tailwind.
        let speed = if self.boost > 0 && a.z <= 0. {
            a.speed * SPEED
        } else {
            a.speed
        };
        a.vel = mul(a.mv, speed);
    }

    fn tailwind(&mut self, a: &mut Arena) {
        if self.boost == 0 {
            return;
        }
        self.boost -= 1;
        // Another turn never extends the original boost.
        if self.turning() || a.z > 0. {
            return;
        }
        a.speed *= SPEED;
        if a.mv != O && self.boost % 9 == 0 {
            // Short alternating wisps at ankle height, distinct from the
            // bright, continuous double ribbon of the initial dash.
            let sign = if self.boost % 18 == 0 { 1. } else { -1. };
            let at = offset(a.p, side(a.mv), sign * 7.);
            let curl =
                a.fx.obj("wind-curl", pt(at, 4.), 0.38, facing(a.mv), ROSE, 0.56);
            a.fx.fade(curl, 0.15, pt(mul(a.mv, -62.), 32.), 0., sign * 9., 0.21);
        }
    }
}

impl Dancer {
    pub(super) fn pirouette(&mut self, a: &mut Arena, cursor: Option<V>) -> bool {
        if a.want(JUMP) && !self.footwork.turning() {
            // The pointer is unprojected onto the floor. Do not snap to
            // the basic attack's target, or redirect the dash with WASD.
            let v = cursor.map_or(mul(a.aim, REACH), |p| sub(p, a.p));
            let axis = if len(v) > 0.1 { dir(v) } else { a.aim };
            let dodge = !a.basic_jump_only && self.footwork.dodge_cd == 0;
            if dodge {
                self.footwork.dodge_cd = RECHARGE;
                let echo =
                    a.fx.pose("wind-pirouette", 0., a.feet(), facing(axis), a.scale);
                a.fx.ghost(echo, ROSE, 0.58, 0.22);
                a.fx.shock(a.p, 36., PEARL, 0.18);
            }
            self.footwork.spin = Some(Spin {
                axis,
                dodge,
                // Twin Gates grants a plain hop until Space is learned.
                range: if a.basic_jump_only {
                    0.
                } else {
                    len(v).min(REACH)
                },
                age: 0,
                anchor: a.feet(),
            });
            // A fired blast keeps moving. Cancel the wind-up of an
            // unfired one without releasing a stray shot on landing.
            if let Some(t) = self.age.take() {
                self.follow_up = if t > BEATS[self.beat].release {
                    FOLLOW_UP
                } else {
                    0
                };
            }
            self.buffer = 0;
            self.returning = 0;
            self.tip = None;
            a.vel = O;
            a.start(JUMP, 0., if dodge { "WIND DODGE" } else { "PIROUETTE" });
        }
        let z = self.footwork.spin.as_ref().map_or(0., |spin| {
            let u = (spin.age + 1) as f32 / TURN as f32;
            4. * HOP * u * (1. - u)
        });
        if z > 0. {
            a.air_time += STEP;
            a.land = 0.;
            a.vz = (z - a.z) / STEP;
            a.z = z;
        } else if a.z > 0. {
            a.land_now();
            a.fx.burst(a.feet(), 8, ROSE, 73.);
        }
        self.footwork.tailwind(a);
        let Some(spin) = &mut self.footwork.spin else {
            return false;
        };
        self.follow_up = self.follow_up.saturating_sub(1);
        if a.buttons.tap[L] && TURN - spin.age <= BUFFER {
            self.buffer = BUFFER;
        }
        let u = spin.advance(a);
        let tip = a.socket(6);
        // The stack rotates every tick, but its arms update every third
        // tick. Interpolate the trail socket so each new pose doesn't
        // deposit one thick stroke between two thin ones.
        let frame = spin.age as f32 / 3.;
        let sample = |i: f32| {
            a.fx.socket(
                "wind-pirouette",
                i * 3. / TURN as f32,
                a.feet(),
                a.yaw,
                a.scale,
                6,
            )
        };
        let trail = mix3(sample(frame.floor()), sample(frame.ceil()), frame.fract());
        wand_trail(a, &mut self.tip, trail, (0.12..0.87).contains(&u));
        a.fx.orb(tip, 3.8, BLOOM, 1.);
        a.fx.orb(raise(tip, 1.), 2.2, PEARL, 1.);
        if spin.age == TURN {
            self.tip = None;
            self.footwork.finish_turn(a);
            a.fx.burst(raise(a.feet(), 8.), 6, ROSE, 56.);
        }
        true
    }
}

impl Spin {
    fn advance(&mut self, a: &mut Arena) -> f32 {
        let travel = |t: f32| t + 0.55 * t * (1. - t);
        if self.dodge && self.age < DODGE_TICKS {
            a.immune = true;
            a.crossing = true;
            a.alpha = 0.48;
            a.tint = PEARL;
        }
        let prev = self.age as f32 / TURN as f32;
        self.age += 1;
        let u = self.age as f32 / TURN as f32;
        // Sweep short increments through normal arena collision. A wall
        // or a knockback never causes a later snap to the intended end.
        a.move_by(mul(self.axis, self.range * (travel(u) - travel(prev))));
        a.yaw = facing(self.axis) + TAU * (0.25 * u + 0.75 * smooth(u));
        a.set("wind-pirouette", u);
        if self.age % 3 == 0 {
            self.wake(a, u);
            self.anchor = a.feet();
        }
        let curl =
            a.fx.obj("wind-curl", raise(a.feet(), 5.), 1.45, a.yaw, WHITE, 0.82);
        a.fx.still.push(curl);
        u
    }

    // Two strands wind around the actual path, in opposite phases.
    // Each piece stays where she left it and drifts up as it dissipates.
    fn wake(&self, a: &mut Arena, u: f32) {
        if dist(a.p, xy(self.anchor)) < 0.5 {
            return;
        }
        let width = (self.range / 105.).min(1.);
        for sign in [-1., 1.] {
            let point = |p: Point, t: f32| {
                let r = sign * width * (0.45 + 0.55 * (PI * t).sin());
                let angle = 1.25 * TAU * t;
                pt(
                    offset(xy(p), side(self.axis), 19. * r * angle.cos()),
                    p[2] + 22. + 13. * r * angle.sin(),
                )
            };
            let from = point(self.anchor, u - 3. / TURN as f32);
            let to = point(a.feet(), u);
            let d = sub(xy(to), xy(from));
            let dz = to[2] - from[2];
            let scale = len(d).hypot(dz) / 24.;
            let at = raise(mix3(from, to, 0.5), -4. * SLICE_THICK * scale);
            let mut o = a.fx.obj(
                "wind-ribbon",
                at,
                scale,
                facing(d),
                WHITE,
                if sign > 0. { 0.95 } else { 0.72 },
            );
            o.tilt_at = 4.;
            o.pitch = -dz.atan2(len(d));
            a.fx.fade(o, scale * 0.92, [0., 0., 18.], 0., 0., 0.42);
        }
    }
}
