//! Contact, ballistic knockback, ground contact and standing up are timed
//! on the simulation clock. Rendering never advances a throw.
use super::*;

pub(super) const DOWN: [&str; STOCK_HEROES.len()] = [
    "sand-knock",
    "fire-knock",
    "shadow-knock",
    "ice-knock",
    "hunt-knock",
    "star-knock",
    "elder-knock",
    "saya-knock",
    "varek-knock",
    "gh-sink",
    "wind-knock",
];
const RISE: [&str; STOCK_HEROES.len()] = [
    "sand-getup",
    "fire-getup",
    "shadow-getup",
    "ice-getup",
    "hunt-getup",
    "star-getup",
    "elder-getup",
    "saya-getup",
    "varek-getup",
    "gh-rise",
    "wind-getup",
];
const STAND: f32 = 0.375;
const STONE: Tint = [224, 193, 149];

// Practice posts and live defenders share the impact pause and flight arc.
pub(in crate::roster) struct LaunchArc {
    pub distance: f32,
    weight: f32,
    hold: f32,
    duration: f32,
    apex: f32,
}

impl LaunchArc {
    pub fn new(cm: f32) -> Self {
        let range = cm.clamp(200., 7800.);
        let weight = (0.20 + range / 3000.).clamp(0.30, 1.);
        Self {
            distance: tempo::court(range),
            weight,
            hold: 0.035 + 0.022 * weight,
            duration: 0.55 + 0.16 * weight - 0.08,
            apex: 34. + 59. * weight,
        }
    }

    pub fn time(&self) -> f32 {
        self.hold + self.duration
    }

    pub fn height(&self, left: f32) -> f32 {
        let u = sat(left / self.duration);
        4. * self.apex * u * (1. - u)
    }
}

#[derive(Clone, Copy)]
pub(super) struct Flight {
    pub leap_owner: Option<usize>,
    pub age: f32,
    pub velocity: V,
    pub along: V,
    pub height: f32,
    pub apex: f32,
    pub hold: f32,
    pub duration: f32,
    pub weight: f32,
    pub yaw: f32,
    pub wall: bool,
}
impl Flight {
    pub fn new(a: &Arena, along: V, cm: f32) -> Self {
        let arc = LaunchArc::new(cm);
        Self {
            leap_owner: None,
            age: 0.,
            velocity: mul(along, arc.distance / arc.duration),
            along,
            height: a.z.max(0.),
            apex: arc.apex,
            duration: arc.duration,
            weight: arc.weight,
            hold: arc.hold,
            yaw: a.yaw,
            wall: false,
        }
    }

    fn rest(&self) -> f32 {
        0.12 + 0.08 * self.weight
    }

    fn landed(&self) -> f32 {
        self.age - self.hold - self.duration
    }

    fn move_body(&mut self, a: &mut Arena, dt: f32) {
        if dt <= 0. {
            return;
        }
        let moved = a
            .walls
            .move_circle(a.p, mul(self.velocity, dt), RADIUS, HEIGHT);
        a.p = moved.pos;
        if let Some(normal) = moved.hit {
            let speed = -dot(self.velocity, normal);
            if speed > 1. {
                // Remove the normal component, then give back a little of
                // the impact. Never reapply the initial velocity at a wall.
                let tangent = add(self.velocity, mul(normal, speed));
                self.velocity = mul(tangent, 0.48);
                if !self.wall && speed > 85. && self.landed() < 0. {
                    self.wall = true;
                    self.velocity = offset(self.velocity, normal, (speed * 0.22).min(188.));
                    let contact = pt(offset(a.p, normal, -9.), a.z + 27.);
                    a.fx.burst(contact, 17, STONE, 141.);
                    a.fx.flash(contact, 22., SUN);
                    a.lens.hurt(false);
                }
            }
        }
    }

    pub fn tick(&mut self, a: &mut Arena) -> bool {
        self.age += STEP;
        let t = self.age - self.hold;
        let yaw = facing(mul(self.along, -1.));
        let turn = (yaw - self.yaw + PI).rem_euclid(TAU) - PI;
        a.yaw = self.yaw + turn * smooth(self.age / 0.138);
        a.alpha = 1.;
        a.vel = O;
        if t <= 0. {
            return false;
        }
        let land = self.landed();
        let travel = t.min(self.duration) - (t - STEP).clamp(0., self.duration);
        if travel > 0. {
            self.move_body(a, travel);
            let u = sat(t / self.duration);
            let old = a.z;
            // Keep the takeoff altitude for an interrupted dive. Ease out
            // of the existing height while the added ballistic arc plays.
            a.z = self.height * (1. - u * u) + 4. * self.apex * u * (1. - u);
            a.vz = (a.z - old) / STEP;
            let speed = len(self.velocity);
            if speed > 160. && land < 0. {
                let fade = sat((1. - u) * 5.) * sat(u * 7.);
                let back = dir(self.velocity);
                for s in [-1., 1.] {
                    let p = pt(offset(a.p, side(back), 12. * s), a.z + 28. + 8. * s);
                    let q = pt(
                        offset(xy(p), back, -(speed * 0.062).min(76.)),
                        p[2] - 0.044 * a.vz.clamp(-480., 480.),
                    );
                    a.fx.streak(q, p, 2.3 + s * 0.55, a.hero.color(), 0.60 * fade);
                }
            }
        }
        if land >= 0. {
            if land < STEP {
                a.finish_vault();
                a.z = 0.;
                a.vz = 0.;
                // The kick's landing marker is the end of its travel.
                // Keep the normal skid for every other launch.
                self.velocity = if a.response.kick_owner.is_some() {
                    O
                } else {
                    limited(O, mul(self.velocity, 0.38), 265.)
                };
                a.fx.shock(a.p, 34. + 33. * self.weight, STONE, 0.23);
                a.fx.debris("shard", a.feet(), 8, STONE, 86.);
                a.fx.burst(a.feet(), 14, a.hero.color(), 92.);
                a.lens.hurt(false);
            }
            if self.weight >= 0.98 && !self.wall && land < 0.125 {
                let u = land / 0.125;
                a.z = 4. * 9. * u * (1. - u);
            } else {
                a.z = 0.;
            }
            self.move_body(a, STEP.min(land));
            self.velocity = mul(self.velocity, (-11. * STEP).exp());
            if len(self.velocity) > 40. && pulse(land, 0.031) {
                a.fx.burst(a.feet(), 3, STONE, 34.);
            }
            return land >= self.rest() + STAND;
        }
        false
    }

    pub fn draw(&self, a: &Arena, o: &mut Object, tilt: f32) {
        let land = self.landed();
        if a.hero == Boran {
            let lift = smooth(sat((self.age - self.hold) / self.duration));
            let stand = smooth(sat((land - self.rest()) / STAND));
            let weight = lift * (1. - stand);
            let front = polar(a.yaw);
            o.pitch = -1.29 * dot(self.along, front) * weight;
            o.roll = 0.0001 + 1.29 * dot(self.along, side(front)) * weight;
            o.alt = a.z * tilt.to_radians().cos();
            o.flash = (0.73 * (1. - sat(self.age / 0.12))).max(a.hurt * 1.85);
            return;
        }
        let i = a.hero.stock_index();
        let (key, u) = if land >= self.rest() {
            (RISE[i], sat((land - self.rest()) / STAND))
        } else if land >= 0. {
            (DOWN[i], 0.50 + 0.5 * sat(land / self.rest()))
        } else {
            // The authored fall reaches the ground at frame 5, followed by
            // a rebound. Stretch the airborne frames to the actual flight.
            let t = sat((self.age - self.hold) / self.duration);
            (DOWN[i], 0.09 + 0.36 * t)
        };
        *o = a.fx.pose(key, u, a.feet(), a.yaw, a.scale);
        o.alt *= tilt.to_radians().cos();
        o.flash = (0.73 * (1. - sat(self.age / 0.12))).max(a.hurt * 1.85);
    }
}
