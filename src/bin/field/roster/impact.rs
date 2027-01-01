//! Susuki uses an authored knockdown stack sampled from AS_Knock_Launch_F.
//! The actor's velocity continues independently until a ground or wall hit.
//! No skeletal-physics solver is needed in the runtime.
use super::*;
mod motion;
mod recoil;
pub(super) use motion::LaunchArc;
use motion::{Flight, DOWN};
use recoil::Recoil;
const RETURN: f32 = 3.;
#[derive(Clone)]
pub(super) struct Knock {
    age: f32,
    velocity: V,
    vertical: f32,
    landing: Option<f32>,
    yaw: f32,
    scale: f32,
}
impl Arena {
    pub(super) fn down_age(&self) -> Option<f32> {
        self.knock.as_ref().map(|k| k.age)
    }
}
impl Roster {
    pub(crate) fn knocked_out(&self) -> bool {
        self.a.knock.is_some()
    }
    pub(crate) fn was_sparring(&self) -> bool {
        self.a.spar
    }
    pub(crate) fn spar_on(&mut self) {
        self.a.spar = true
    }
    pub(crate) fn return_due(&self) -> bool {
        self.a.down_age().is_some_and(|t| t + 0.00005 >= RETURN)
    }
    pub(crate) fn check_impact(&mut self, old: V, old_z: f32) {
        let a = &mut self.a;
        if a.hp > 0. || a.knock.is_some() {
            return;
        }
        let delta = sub(a.p, old);
        // Ignore a teleport delta and preserve actual dash, run and jump speed.
        let carried = if len(delta) > 35. {
            O
        } else {
            limited(O, mul(delta, 1. / STEP), 440.)
        };
        let force = if a.hero == Colossus { 70. } else { 104. };
        let flight = a.response.flight.take();
        a.response.lift = None;
        let launch = if let Some(f) = flight {
            limited(O, f.velocity, 1150.)
        } else {
            add(carried, mul(a.last_hit, force))
        };
        let vz = ((a.z - old_z) / STEP).clamp(-450., 550.);
        let yaw = if a.last_hit == O {
            a.yaw
        } else {
            facing(mul(a.last_hit, -1.))
        };
        a.knock = Some(Knock {
            age: 0.,
            velocity: launch,
            vertical: if let Some(f) = flight {
                if f.age <= f.hold {
                    205. + 80. * f.weight
                } else {
                    a.vz.clamp(-450., 395.)
                }
            } else if old_z <= 0. {
                96.
            } else {
                vz + 30.
            },
            landing: None,
            yaw,
            scale: a.scale,
        });
        a.hp = 0.;
        a.shield = 0.;
        if a.hero == Boran {
            self.boran.interrupt();
        }
        if a.hero == Saya {
            self.swallow = Default::default();
        }
        if a.hero == Varek {
            self.varek = Default::default();
        }
        if a.hero == Abaraku {
            self.voids.end_eclipse();
        }
        if a.hero == Elder {
            self.grove = Default::default();
        }
        if a.hero == Colossus {
            self.ice = Default::default();
            a.ice_wall = Default::default();
            a.channeling = false;
            for foe in &mut a.foes {
                foe.clear_frost();
            }
        }
        a.hostile.clear();
        a.vel = O;
        a.immune = true;
        a.alpha = 1.;
        a.fx.burst(a.chest(), 18, a.hero.color(), 123.);
    }
    pub(crate) fn draw_impact(&self, o: &mut Object, tilt: f32) -> Option<Object> {
        let a = &self.a;
        let Some(k) = &a.knock else {
            if let Some(lift) = a.response.lift {
                // Recoil, then right the body before the feet touch down.
                let pose = 0.08 + 0.19 * (lift.fraction() * PI).sin();
                if a.hero == Boran {
                    o.pitch = -1.42 * pose;
                    o.alt = a.z * tilt.to_radians().cos();
                } else {
                    *o = a.fx.pose(DOWN[a.hero.stock_index()], pose, a.feet(), a.yaw, a.scale);
                    o.alt *= tilt.to_radians().cos();
                }
                o.flash = a.hurt * 2.7;
                return None;
            }
            if let Some(f) = a.response.flight {
                f.draw(a, o, tilt);
                return None;
            }
            o.flash = o.flash.max(a.hurt * 2.7);
            return a.response.recoil.and_then(|r| r.draw(a, o, tilt));
        };
        let t = if let Some(touch) = k.landing {
            let contact = (touch / 1.274).min(0.39);
            sat(contact + (k.age - touch) / 1.21)
        } else {
            (k.age / 1.274).min(0.39)
        };
        if a.hero == Boran {
            // His local trial has its own stacks, outside the roster's baked falls.
            o.turn = k.yaw;
            o.pitch = -1.42 * smooth(sat(t * 2.15));
            o.roll = 0.0001 + 0.19 * (PI * t).sin();
            o.alt = a.z * tilt.to_radians().cos();
        } else {
            *o = a.fx.pose(DOWN[a.hero.stock_index()], t, a.feet(), k.yaw, a.scale);
            o.alt *= tilt.to_radians().cos();
        }
        o.flash = 0.84 * (1. - sat(k.age / 0.18));
        o.opacity = sat((RETURN - k.age) / 0.37);
        None
    }
}
impl Field {
    pub(crate) fn stay_down(&mut self) {
        let a = &mut self.roster.a;
        let mut k = a.knock.take().unwrap();
        k.age += STEP;
        a.time += STEP;
        a.fx.tick();
        self.combat.fire.tick();
        for foe in &mut a.foes {
            foe.tick()
        }
        dec(&mut a.hurt);
        a.pan = mix(a.pan, O, STEP * 6.5);
        a.scale = 1. + (k.scale - 1.) * (1. - smooth(k.age / 0.8));
        let contact = self
            .world
            .move_circle(a.p, mul(k.velocity, STEP), RADIUS, HEIGHT);
        let covered = sub(contact.pos, a.p);
        if len(covered) < len(k.velocity) * STEP * 0.8 {
            k.velocity = mul(covered, 0.72 / STEP)
        }
        a.p = contact.pos;
        if k.landing.is_none() {
            a.z += STEP * (k.vertical - 0.5 * G * STEP);
            k.vertical -= G * STEP;
            if a.z <= 0. {
                a.finish_vault();
                a.z = 0.;
                k.landing = Some(k.age);
                let force = sat(k.vertical.abs() / 290.);
                a.fx.shock(a.p, 29. + 41. * force, a.hero.color(), 0.25);
                a.fx.burst(a.feet(), 22, a.hero.color(), 72. + 60. * force);
                k.velocity = mul(k.velocity, 0.55);
            }
        } else {
            k.velocity = mul(k.velocity, (-7. * STEP).exp());
        }
        a.lens.step(a.hero, a.p, a.z);
        a.flush(&mut self.combat.fire);
        self.position = a.p;
        self.yaw = k.yaw;
        a.knock = Some(k);
    }
}

/// Knock straight up, without the horizontal slide, prone time or get-up
/// animation of a knockdown. Dummies and live fighters use the same arc.
#[derive(Clone, Copy)]
pub(super) struct Lift {
    start: f32,
    tick: u8,
}
impl Lift {
    const TICKS: u8 = 96;
    pub(super) const TIME: f32 = Self::TICKS as f32 * STEP;
    pub(super) fn new(z: f32) -> Self {
        Self {
            start: z.max(0.),
            tick: 0,
        }
    }
    fn fraction(self) -> f32 {
        self.tick as f32 / Self::TICKS as f32
    }
    pub(super) fn advance(&mut self, z: &mut f32) -> bool {
        self.tick += 1;
        let u = self.fraction();
        *z = self.start * (1. - u * u) + 4. * 84. * u * (1. - u);
        self.tick == Self::TICKS
    }
    pub(super) fn display(self, fx: &mut Effects, p: V, z: f32) {
        fx.ring(p, 19., wind::ROSE, 0.77);
        // Brief crosswinds trail the lifted body as the main front passes.
        for sign in [-1., 1.] {
            let q = add(p, [sign * 7., 0.]);
            let u = self.fraction();
            let height = z * (0.58 + 0.16 * sign * (u * TAU).cos());
            fx.piece(
                "wind-wisp",
                pt(q, height),
                0.51,
                sign * 1.35,
                WHITE,
                0.82 * (u * PI).sin(),
            );
        }
        if self.tick == Self::TICKS - 1 {
            fx.shock(p, 36., wind::ROSE, 0.18);
        }
    }
}

/// Gameplay state is part of every predicted / confirmed Duel checkpoint.
/// No wall clock, draw call or additional network packet is involved.
#[derive(Clone, Default)]
pub(super) struct Response {
    points: u8,
    window: f32,
    group: Group,
    group_time: f32,
    immunity: f32,
    slide: V,
    slide_is_pull: bool,
    recoil: Option<Recoil>,
    flight: Option<Flight>,
    pub(super) kick_owner: Option<usize>,
    lift: Option<Lift>,
}

impl Response {
    // Forced pulls travel after the victim's walk has been slowed or frozen.
    // Other recoil still uses the normal movement phase.
    pub(super) fn slide_step(&mut self, pull: bool) -> V {
        if self.slide == O || self.slide_is_pull != pull {
            return O;
        }
        let displacement = mul(self.slide, STEP);
        if len(self.slide) < 1. {
            self.slide = O;
            self.slide_is_pull = false;
        } else {
            self.slide = mul(self.slide, 1. - STEP * 13.);
        }
        displacement
    }

    pub(super) fn primal_throw(&self) -> bool {
        self.group == Group::PrimalThrow
    }

    pub(super) fn mark_leap(&mut self, caster: usize) {
        if let Some(f) = &mut self.flight {
            f.leap_owner = Some(caster);
        }
    }

    // Include the brief impact pause when aiming, but require actual
    // flight when the hand makes contact.
    pub(super) fn leap_window(&self) -> Option<(usize, f32)> {
        let f = self.flight?;
        let left = f.hold + f.duration - f.age;
        (left > 0.).then_some((f.leap_owner?, left))
    }

    pub(super) fn can_catch_leap(&self, caster: usize) -> bool {
        self.leap_window().is_some_and(|(owner, _)| owner == caster)
            && self.flight.is_some_and(|f| f.age > f.hold)
    }

    pub(super) fn catch_leap(&mut self, caster: usize) {
        if self.can_catch_leap(caster) {
            self.flight = None;
        }
    }

    fn qualifies(&mut self, hit: Strike) -> bool {
        if hit.points == 0 {
            return false;
        }
        if self.window <= 0. {
            self.points = 0;
        }
        if hit.group == Group::Single || hit.group != self.group || self.group_time <= 0. {
            self.points = (self.points + hit.points).min(3);
        }
        self.group = hit.group;
        self.group_time = 1.;
        self.window = 3.;
        if self.points == 3 && hit.launch > 0. {
            self.points = 0;
            self.window = 0.;
            return true;
        }
        false
    }

    pub(super) fn digest(&self, mut add: impl FnMut(u32)) {
        add(self.points as u32);
        add(self.kick_owner.map_or(0, |v| v as u32 + 1));
        add(self.group as u32);
        add(self.slide_is_pull as u32);
        for x in [
            self.window,
            self.group_time,
            self.immunity,
            self.slide[0],
            self.slide[1],
        ] {
            add((x * 120.).round() as i32 as u32);
        }
        if let Some(lift) = self.lift {
            add(3);
            add(lift.tick as u32);
            add(lift.start.to_bits());
        } else if let Some(f) = self.flight {
            add(1 + f.wall as u32);
            add(f.leap_owner.map_or(0, |v| v as u32 + 1));
            for v in [
                f.age,
                f.duration,
                f.hold,
                f.velocity[0],
                f.velocity[1],
                f.height,
                f.apex,
            ] {
                add((v * 120.).round() as i32 as u32)
            }
        } else {
            add(0);
        }
    }
}

impl Arena {
    pub(super) fn tumbling(&self) -> bool {
        self.response.flight.is_some() || self.response.lift.is_some()
    }

    /// Must be called with the part that reached health, after all defenses.
    pub(super) fn react(&mut self, damage: f32, hit: Strike, fallback: V) {
        if damage <= 0. {
            return;
        }
        let mut d = dir(hit.along);
        if d == O {
            d = dir(fallback)
        }
        if d == O {
            d = mul(polar(self.yaw), -1.)
        }
        self.last_hit = d;
        self.hurt = 0.18;
        if self.armored || self.response.immunity > 0. || self.tumbling() {
            return;
        }
        // Fault Line and Charged Leap still take damage. A deliberate pull
        // or a knock-up that launches on its own can break the wind-up.
        // Chip damage must neither cash in nor build a stagger stack here.
        let hard_control = hit.pull || hit.knock_up || (hit.points >= 3 && hit.launch > 0.);
        if self.channeling && !hard_control {
            return;
        }
        if hit.knock_up || self.response.qualifies(hit) {
            // Damage has already landed. Only a hit that would actually
            // launch the caster spends the brace, including a combo finisher.
            if self.tempest_brace > 0 && self.hp > 0. {
                self.tempest_brace = 0;
                self.say("BRACED");
                self.meter.title = "BRACED";
                self.fx.shock(self.p, 57., wind::ROSE, 0.22);
                self.fx.burst(self.chest(), 16, WHITE, 165.);
                return;
            }
            self.response.slide = O;
            self.response.slide_is_pull = false;
            self.response.recoil = None;
            if hit.knock_up {
                self.response.lift = Some(Lift::new(self.z));
                self.fx.shock(self.p, 35., wind::ROSE, 0.16);
            } else {
                self.response.flight = Some(Flight::new(self, d, hit.launch));
                self.fx.burst(self.chest(), 14, SUN, 169.);
                self.fx.shock(self.p, 34., self.hero.color(), 0.16);
            }
            return;
        }
        if hit.push > 0. {
            self.response.slide = mul(d, tempo::court(hit.push) * 13.);
            self.response.slide_is_pull = hit.pull && self.dueling;
        }
        let mut next = Recoil::from_hit(self.yaw, d, damage, hit.heavy || damage >= 14.);
        // A heavy grounded blow puts the weight into the torso reaction
        // without moving the feet or taking control away from the player.
        if hit.heavy && hit.launch == 0. {
            next.strength += 0.14;
        }
        // Group nearly simultaneous contacts. A beam or poison tick should
        // never pin the fighter to the first frame of a flinch.
        if self.response.recoil.is_none_or(|r| {
            next.strength > r.strength || r.age > if damage <= 4. { 0.17 } else { 0.073 }
        }) {
            self.response.recoil = Some(next);
        }
    }

    pub(super) fn hurl(&mut self, hit: Strike) {
        if !self.tumbling() {
            self.response.slide = O;
            self.response.slide_is_pull = false;
            self.response.recoil = None;
            self.response.group = hit.group;
            self.response.flight = Some(Flight::new(self, dir(hit.along), hit.launch));
        }
    }

    pub(super) fn pulled(&self) -> bool {
        self.response.slide_is_pull && self.response.slide != O
    }

    // Inspect the actual ballistic path, including any new cover since R.
    pub(super) fn kick_flight(&self) -> Option<(usize, V, bool)> {
        let f = self.response.flight?;
        let owner = self.response.kick_owner?;
        (f.age > f.hold && f.age <= f.hold + f.duration + STEP).then_some((owner, f.along, f.wall))
    }
    pub(super) fn finish_kick(&mut self) {
        self.response.kick_owner = None;
        if let Some(f) = self.response.flight.as_mut() {
            f.velocity = O;
        }
    }

    fn advance_response(&mut self) {
        let r = &mut self.response;
        dec(&mut r.window);
        dec(&mut r.group_time);
        dec(&mut r.immunity);
        if let Some(flinch) = &mut r.recoil {
            flinch.age += STEP;
            if flinch.age >= flinch.span {
                r.recoil = None;
            }
        }
        let slide = r.slide_step(false);
        if slide != O {
            self.move_by(slide);
        }
        if let Some(lift) = &mut self.response.lift {
            let old = self.z;
            self.vel = O;
            self.alpha = 1.;
            if !lift.advance(&mut self.z) {
                self.vz = (self.z - old) / STEP;
                lift.display(&mut self.fx, self.p, self.z);
                return;
            }
            self.response.lift = None;
        } else if let Some(mut flight) = self.response.flight.take() {
            if !flight.tick(self) {
                self.response.flight = Some(flight);
                return;
            }
        } else {
            return;
        }
        self.z = 0.;
        self.vz = 0.;
        self.jump_used = false;
        self.air_time = 0.;
        self.land = 0.;
        self.response.kick_owner = None;
        self.response.immunity = 0.65;
    }
}
impl Roster {
    pub(crate) fn tumbling(&self) -> bool {
        self.a.tumbling()
    }
}
impl Field {
    pub(crate) fn interrupt_launch(&mut self) {
        match self.roster.hero() {
            Scorch => self.combat.interrupt(),
            Kumbaba => self.ward.interrupt(),
            Colossus => self.roster.ice.interrupt(),
            Bekonto => self.roster.hunter.interrupt(),
            Abaraku => self.roster.voids.interrupt(),
            StarBoy => self.roster.light.interrupt(),
            Elder => self.roster.grove.interrupt(),
            Saya => self.roster.swallow.interrupt(),
            Varek => {
                self.roster.varek.interrupt();
                self.roster.a.immune = false;
            }
            Ghoul => self.roster.master.interrupt(),
            Boran => {
                {
                    if !self.roster.a.dueling {
                        if let Some((i, _)) = self.roster.boran.carried() {
                            self.roster.a.foes[i].z = 0.;
                        }
                    }
                    self.roster.boran.interrupt();
                }
            }
            WindDancer => self.roster.wind.interrupt(),
        }
        let a = &mut self.roster.a;
        a.channeling = false;
        a.tempest_brace = 0;
        a.casts.clear();
        a.buttons = Buttons::default();
        a.meter = Meter::default();
        a.pose = None;
        a.vel = O;
        a.vz = 0.;
        a.mv = O;
        a.alpha = 1.;
        a.crossing = false;
        self.input = Keys::default();
        self.combat.held = false;
        self.pace = 0.;
        self.phase = 0.;
        self.gait = Gait::Idle;
    }

    pub(crate) fn finish_response(&mut self, was_flying: bool) {
        if self.roster.tumbling() && !was_flying {
            self.interrupt_launch();
        }
        let a = &mut self.roster.a;
        a.advance_response();
        if a.hero == WindDancer && !a.tumbling() {
            self.roster.wind.guard.display(a);
        }
        a.flush(&mut self.combat.fire);
        self.position = a.p;
        self.yaw = a.yaw;
    }
}
