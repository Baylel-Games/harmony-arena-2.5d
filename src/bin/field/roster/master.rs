//! Master Ghoul uses the common match clock and the same pose tracks as the
//! original courtyard. All summon state is cloned with rollback snapshots.
use super::*;
use crate::ghoul_kit as kit;

use crate::ghoul_visuals::{fx, Burst, Imp, Kind, State, Visuals};
use kit::{GUARD_HP, POUNCE, SWARM};

const RAKE_INTERVAL: f32 = 0.58;
pub(super) const RAKE_HIT: f32 = 0.20;
pub(super) const RAKE_SPEED: f32 = 0.75;
const SHADOW_START: f32 = 0.12;
pub(super) const SHADOW_DURATION: f32 = 1.75;
pub(super) const SHADOW_SPEED: f32 = 1.40;
const SHADOW_END: f32 = SHADOW_START + SHADOW_DURATION;
pub(super) const BOLT_RANGE: f32 = tempo::RANGED_REACH;
pub(super) const BOLT_DAMAGE: f32 = 12.;
pub(super) const BOLT_INTERVAL: f32 = 1.2;
pub(super) const RESUMMON_CD: f32 = 10.;
const RETURN_DISTANCE: f32 = 500.;
const REJOIN_DISTANCE: f32 = 150.;
const SELF_ORDER_RADIUS: f32 = 64.;
const WINDUP: f32 = 0.25;
pub(super) const HUNT_TIME: f32 = 5.;
pub(super) const HUNT_CD: f32 = 8.;
pub(super) const HUNT_MULTIPLIER: f32 = 1.15;
pub(super) const GRASP_RANGE: f32 = 450.;
pub(super) const GRASP_RADIUS: f32 = 110.;
pub(super) const GRASP_DELAY_MS: u16 = 350;
pub(super) const GRASP_DELAY: f32 = GRASP_DELAY_MS as f32 / 1000.;
pub(super) const GRASP_HOLD: f32 = 1.;
pub(super) const GRASP_DAMAGE: f32 = 15.;
const GRASP_CD: f32 = 8.;
pub(super) const POUNCE_DAMAGE: f32 = 17.;
pub(super) const POUNCE_SLOW: f32 = 0.70;
pub(super) const POUNCE_SLOW_TIME: f32 = 2.;
pub(super) const SWARM_DAMAGE: f32 = 20.;
pub(super) const SWARM_DECAY: f32 = 2.;
pub(super) const SWARM_HEAL: f32 = 15.;
pub(super) const WAIL_START: f32 = 0.35;
pub(super) const FRENZY_TIME: f32 = 4.;
pub(super) const FRENZY_RATE: f32 = 1.4;
const WAIL_LOCK: f32 = 0.70;
pub(super) const WAIL_STUN: f32 = 1.75;
pub(super) const WAIL_PULSES: usize = 4;
pub(super) const WAIL_DAMAGE: f32 = 35. / WAIL_PULSES as f32;
pub(super) const AIR_JUMP_DELAY: f32 = 0.1;
pub(super) const COOLDOWN: [f32; 8] = [RAKE_INTERVAL, 0., GRASP_CD, 7., 9., 36., 6., 0.];

// Keep the authored claws, trails and sinking poses in sync with the new contacts.
impl Cast {
    fn length(self) -> f32 {
        match self.clip {
            1 | 2 => RAKE_INTERVAL,
            7 => SHADOW_END + 0.26,
            9 => WAIL_LOCK,
            _ => kit::LENGTH[self.clip],
        }
    }

    fn clip_time(self) -> f32 {
        let t = self.age;
        match self.clip {
            1 | 2 if t < RAKE_HIT => t * 0.29 / RAKE_HIT,
            1 | 2 => {
                0.29 + (t - RAKE_HIT) * (kit::LENGTH[self.clip] - 0.29) / (RAKE_INTERVAL - RAKE_HIT)
            }
            7 if t < SHADOW_START => t * 0.24 / SHADOW_START,
            7 if t < SHADOW_END => 0.24 + (t - SHADOW_START) / (SHADOW_END - SHADOW_START),
            7 => 1.24 + t - SHADOW_END,
            // Shorten the inhale only. Keep the four authored waves in sync.
            9 if t < WAIL_START => t * 0.6 / WAIL_START,
            9 => t - WAIL_START + 0.6,
            _ => t,
        }
    }
}

fn damage(mark: Option<usize>, slot: usize, base: f32) -> f32 {
    if mark == Some(slot) {
        base * HUNT_MULTIPLIER
    } else {
        base
    }
}

const SOUL: Tint = [90, 233, 239];

#[derive(Clone, Copy)]
struct Cast {
    clip: usize,
    age: f32,
    yaw: f32,
    goal: V,
    victim: Option<usize>,
}

#[derive(Clone, Copy, PartialEq)]
enum Order {
    Follow,
    Return,
    Attack(usize),
    Guard(V),
}

#[derive(Clone, Copy)]
struct Grasp {
    center: V,
    age: f32,
    pointing: bool,
}

impl Grasp {
    // Phase 1 is impact. Only stretch the warning, keeping the authored
    // claw burst and fade on their original quarter-second time scale.
    fn phase(self) -> f32 {
        if self.age < GRASP_DELAY {
            self.age / GRASP_DELAY
        } else {
            1. + (self.age - GRASP_DELAY) / 0.25
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Guardian {
    order: Order,
    // Keep tracking Ghoul's own hits even during a separate manual order.
    focus: Option<usize>,
    p: V,
    pub(super) elevation: f32,
    hp: f32,
    yaw: f32,
    rise: f32,
    flash: f32,
    cooldown: f32,
    phase: f32,
    swing: Option<(usize, f32)>,
}

#[derive(Clone, Copy)]
struct Bolt {
    origin: V,
    axis: V,
    distance: f32,
}

impl Bolt {
    // At most one bolt can be in flight. Its lifetime is shorter than
    // Frostbone's attack cooldown, including during Death Wail.
    fn advance(&mut self, a: &mut Arena, bursts: &mut Vec<Burst>, mark: Option<usize>) -> bool {
        let start = pt(offset(self.origin, self.axis, self.distance), 39.);
        self.distance = (self.distance + 560. * STEP).min(BOLT_RANGE);
        let end = pt(offset(self.origin, self.axis, self.distance), 39.);
        let (p, hit, blocked) =
            a.trace_toward(start, end, 8., None, Some((self.origin, BOLT_RANGE)));
        let tail = pt(offset(xy(p), self.axis, -self.distance.min(37.)), p[2]);
        a.fx.streak(tail, p, 4., SOUL, 0.9);
        a.fx.orb(p, 9., ICE, 1.);
        a.fx.star(p, 13., SOUL, 0.8);
        a.fx.glow(p, SOUL, 0.6);
        if let Some(i) = hit {
            let power = damage(mark, i, BOLT_DAMAGE);
            let strike = Strike::touch(self.axis)
                .from(self.origin)
                .sounding(HitSound::Hound);
            // Keep the summon as the source for blocks and reflected damage.
            if a.dueling && a.hero_target(i) {
                a.sapling_hit[0] = Some((i, self.origin, power));
                a.hit_feedback(i, power, ICE, strike);
            } else {
                a.strike(i, power, ICE, strike);
            }
            bursts.push(Burst::new(xy(p), p[2], Kind::Punch));
            return false;
        }
        if blocked || self.distance >= BOLT_RANGE {
            bursts.push(Burst::new(xy(p), p[2], Kind::Fizzle));
            return false;
        }
        true
    }
}

#[derive(Clone, Default)]
pub(super) struct Master {
    cast: Option<Cast>,
    right: bool,
    grasp: Option<Grasp>,
    hunt_cd: f32,
    pending_leap: Option<usize>,
    bolt: Option<Bolt>,
    wave_hits: crate::HitMask,
    mark: Option<usize>,
    hunt: f32,
    wail: Option<(V, f32)>,
    frenzy: f32,
    swarm_contacts: crate::HitMask,
    // Scratch data for one combat step, resolved after dodges and blocks.
    assist_hits: crate::HitMask,
    assist_aim: V,
    spawn: u32,
    pub(super) pet: Option<Guardian>,
    runners: Vec<Imp>,
    bursts: Vec<Burst>,
}

impl crate::ghoul_visuals::Sockets for Effects {
    fn joint(&self, id: &str, u: f32, looping: bool, slot: usize, p: V, z: f32, yaw: f32) -> Point {
        let u = if looping { u.rem_euclid(1.) } else { u };
        self.socket(id, u, pt(p, z), yaw, 1., slot)
    }
}

impl Roster {
    fn ghoul_visuals(&self) -> Visuals<'_> {
        let a = &self.a;
        let m = &self.master;
        let pose = a.current();
        let cast = m.cast;
        let site = cast.map_or(a.p, |c| c.goal);
        let pointing = m.grasp.filter(|g| g.pointing);
        Visuals {
            socket: &a.fx,
            pose: (pose.id, pose.u, false, a.ghoul_step_height(pose), a.yaw),
            pos: a.p,
            yaw: cast.filter(|c| c.clip != 7).map_or(a.yaw, |c| c.yaw),
            time: a.time,
            action: cast.map_or(if pointing.is_some() { 4 } else { 0 }, |c| c.clip),
            elapsed: cast.map_or(pointing.map_or(0., |g| g.age), Cast::clip_time),
            shadow: 1. - a.alpha,
            stride: (a.speed / 200.).clamp(0., 1.),
            goal: site,
            summon: site,
            fx: &m.bursts,
        }
    }

    pub(crate) fn ghoul_lighting(&self) -> [[f32; 4]; 7] {
        let mut lights = self
            .ghoul_visuals()
            .lighting(self.master.pet.map(|g| (g.p, g.flash)));
        // The seal and the summon may overlap. The claw light is idle
        // throughout Call, so its xy can carry the summon point then.
        if let Some(call) = self.master.cast.filter(|c| c.clip == 3) {
            lights[5] = [call.goal[0], call.goal[1], 0., 0.];
        }
        lights[2] = self.master.grasp.map_or([0.; 4], |g| {
            [g.center[0], g.center[1], g.phase(), GRASP_RADIUS]
        });
        lights
    }

    pub(crate) fn draw_ghoul_fx(&self, sc: &mut Scene, assets: &Assets) {
        let a = &self.a;
        let m = &self.master;
        self.ghoul_visuals().effects(sc, assets);
        if let Some(g) = m.grasp {
            fx::grasp(sc, assets, g.center, GRASP_RADIUS, g.phase());
        }
        for (i, foe) in a.foes.iter().enumerate() {
            if foe.p == duel::ABSENT || foe.hidden {
                continue;
            }
            if foe.burn.signature() != 0 {
                for j in 0..3 {
                    let t = (a.time * 2.2 + j as f32 / 3.).fract();
                    let p = offset(foe.p, polar(4. * a.time + 2.1 * j as f32), 20.);
                    fx::particle(
                        sc,
                        assets,
                        "fx-mote",
                        p,
                        foe.z + 7. + t * 43.,
                        0.,
                        1.25 - t * 0.6,
                        SOUL,
                        1. - t,
                    );
                }
            }
            if !foe.structure {
                // The roster already draws shared stun stars.
                fx::target(sc, assets, foe.p, foe.net, 0., m.mark == Some(i), a.time);
            }
        }
        if let Some(g) = m.pet {
            if let Some((_, age)) = g.swing {
                fx::trail(
                    sc,
                    assets,
                    Guardian::punch_time(age),
                    0.34,
                    kit::CONTACT,
                    |t| {
                        a.fx.socket("be-punch", t / kit::PUNCH, pt(g.p, 0.), g.yaw, 1., 1)
                    },
                );
            }
        }
        for r in &m.runners {
            if r.age < 0. {
                continue;
            }
            let start = sc.objects.len();
            r.draw(sc, assets, &a.fx, kit::SWARM_SPEED);
            if matches!(r.state, State::Running) {
                let rise = kit::smooth(0., 0.15, r.age);
                for body in &mut sc.objects[start..] {
                    body.alt -= 38. * (1. - rise);
                }
                fx::particle(
                    sc,
                    assets,
                    "fx-seal",
                    r.pos,
                    1.,
                    r.yaw + a.time * 2.,
                    0.44 + 0.32 * (1. - rise),
                    SOUL,
                    0.66 - 0.35 * rise,
                );
            }
        }
    }

    // Frostbone can occupy the first mobile summon slot. A player can never
    // own both kits, and swapping heroes already retires the old summons.
    pub(super) fn summon(&self, k: usize) -> Option<(V, f32, f32)> {
        if self.hero() == Ghoul && k == elder::SAPLING {
            let g = self.master.pet?;
            return Some((g.p, g.hp / GUARD_HP, 1.25));
        }
        self.grove.pet(k)
    }

    pub(super) fn summon_id(&self) -> u32 {
        if self.hero() == Ghoul {
            self.master.spawn
        } else {
            self.grove.sapling_id
        }
    }

    pub(super) fn summon_hp_after_hit(hp: f32, damage: f32) -> f32 {
        // Repeated scaled hits can leave a rounding residue on a lethal hit.
        let left = hp - damage;
        if left <= 0.0001 {
            0.
        } else {
            left
        }
    }

    pub(super) fn hurt_summon(&mut self, k: usize, damage: f32) {
        // Summons store HP in level-one units. Convert incoming damage once
        // using the owner's current bonus, so leveling preserves the fraction
        // left on every live summon, including a commanded Frostbone.
        let damage = damage / self.a.level_bonus.apply(1.);
        if self.hero() != Ghoul || k != elder::SAPLING {
            self.grove.hurt_pet(k, damage);
            return;
        }
        if let Some(g) = &mut self.master.pet {
            g.hp = Self::summon_hp_after_hit(g.hp, damage);
            g.flash = 0.18;
            if g.hp <= 0. {
                self.master.bursts.push(Burst::new(g.p, 22., Kind::Blast));
                self.master.pet = None;
                self.master.bolt = None;
                self.a.cd[B] = RESUMMON_CD;
                self.a.total[B] = RESUMMON_CD;
            }
        }
    }
}

impl Master {
    pub(super) fn info(&self, a: &Arena) -> String {
        if let Some(g) = self.pet {
            format!("FROSTBONE  {}", a.level_bonus.apply(g.hp).ceil() as i32)
        } else {
            "MASTER GHOUL".into()
        }
    }

    // Orders are free even while Hunt recharges. Neither clock should
    // dim the order button or replace the companion's health readout.
    pub(super) fn hunt_meter(&self) -> Meter {
        if self.hunt > 0. {
            Meter {
                title: "HUNT",
                value: self.hunt / HUNT_TIME,
            }
        } else if self.hunt_cd > 0. && self.pet.is_some() {
            Meter {
                title: "HUNT RECHARGE",
                value: 1. - self.hunt_cd / HUNT_CD,
            }
        } else {
            Meter::default()
        }
    }

    pub(super) fn prepare(&mut self, a: &mut Arena, combat: &combat::Combat) {
        let cursor = combat.skills.ground;
        dec(&mut self.hunt_cd);
        dec(&mut self.hunt);
        if self.hunt <= 0.
            || self
                .mark
                .is_some_and(|i| !a.hero_target(i) || a.foes[i].hidden)
        {
            self.mark = None;
            self.hunt = 0.;
        }
        if a.tumbling() {
            return;
        }
        let follow = if a.dueling {
            cursor.is_none()
        } else {
            combat.over_self
        };
        self.command(a, follow);
        if a.buttons.tap[C] {
            a.goal = cursor.unwrap_or(a.goal);
        }
        if a.buttons.tap[Q] {
            self.aim_leap(a, cursor);
        }
        if a.buttons.tap[E] && a.target.is_none() {
            if let Some(p) = cursor.filter(|&p| dist(p, a.p) > 0.1) {
                a.aim = towards(a.p, p);
            }
        }
    }

    pub(super) fn hunt_ready(&self) -> bool {
        self.hunt_cd <= 0.
    }

    // Only the initial summon uses a body animation. A live order is
    // consumed before input buffering so it cannot cancel a queued attack.
    fn command(&mut self, a: &mut Arena, follow: bool) {
        let Some(g) = &mut self.pet else { return };
        if !a.want(B) {
            return;
        }
        a.buttons.tap[B] = false;
        let goal = a.goal;
        let target = a
            .foes
            .iter()
            .enumerate()
            .filter(|(_, f)| f.p != duel::ABSENT && !f.hidden && dist(f.p, goal) <= 42.)
            .min_by(|(_, x), (_, y)| dist(x.p, goal).total_cmp(&dist(y.p, goal)))
            .map(|(i, _)| i);
        a.uses[B] += 1;
        let on_owner = follow
            || (dist(goal, a.p) < SELF_ORDER_RADIUS
                && target.is_none_or(|i| dist(goal, a.p) < dist(goal, a.foes[i].p)));
        if on_owner {
            if dist(g.p, a.p) > REJOIN_DISTANCE {
                g.order = Order::Return;
                g.swing = None;
            } else {
                g.order = Order::Follow;
            }
            a.say("FOLLOW");
            a.fx.shock(a.p, 32., SOUL, 0.32);
        } else if let Some(i) = target {
            g.order = Order::Attack(i);
            let f = a.foes[i];
            a.fx.streak(pt(g.p, 36.), f.body(32.), 1.5, SOUL, 0.75);
            a.fx.shock(f.p, 36., SOUL, 0.30);
            if a.hero_target(i) && self.hunt_cd <= 0. {
                self.mark = Some(i);
                self.hunt = HUNT_TIME;
                self.hunt_cd = HUNT_CD;
                a.say("HUNT");
            } else {
                a.say("ATTACK");
            }
        } else {
            // Moving away can cancel a windup, never refund the shot timer.
            g.swing = None;
            // Show the reachable destination, including when a wall cuts the path short.
            let site = a.reach(g.p, towards(g.p, goal), dist(g.p, goal), kit::PET_RADIUS);
            g.order = Order::Guard(site);
            a.say("GUARD");
            a.fx.shock(site, 32., SOUL, 0.32);
        }
    }

    fn aim_leap(&mut self, a: &Arena, cursor: Option<V>) {
        if a.target.is_none() && cursor.is_none() {
            self.pending_leap = None;
            return;
        }
        self.pending_leap = a
            .foes
            .iter()
            .enumerate()
            .filter(|(_, f)| {
                f.p != duel::ABSENT && !f.hidden && !f.structure && dist(a.goal, f.p) <= 48.
            })
            .min_by(|(_, x), (_, y)| dist(a.goal, x.p).total_cmp(&dist(a.goal, y.p)))
            .map(|(i, _)| i);
    }

    pub(super) fn retire_target(&mut self, slot: usize) {
        self.wave_hits &= !(1 << slot);
        if self.mark == Some(slot) {
            self.mark = None;
            self.hunt = 0.;
        }
        if self.pending_leap == Some(slot) {
            self.pending_leap = None;
        }
        if let Some(c) = &mut self.cast {
            if c.victim == Some(slot) {
                c.victim = None;
            }
        }
        if let Some(g) = &mut self.pet {
            if g.focus == Some(slot) {
                g.focus = None;
            }
            if g.order == Order::Attack(slot) {
                g.order = Order::Follow;
            }
            if g.swing.is_some_and(|(i, _)| i == slot) {
                g.swing = None;
            }
        }
    }

    pub(super) fn cancel_leap(&mut self) {
        self.pending_leap = None;
        if self
            .cast
            .is_some_and(|c| c.clip == POUNCE && c.age < kit::LAND)
        {
            self.cast = None;
        }
    }

    pub(super) fn interrupt(&mut self) {
        self.pending_leap = None;
        self.cast = None;
    }

    pub(super) fn digest(&self, mut add: impl FnMut(u32)) {
        let q = |v: f32| (v * 120.).round() as i32 as u32;
        add(self.spawn);
        add(self.right as u32);
        add(q(self.frenzy));
        if let Some((origin, t)) = self.wail {
            add(q(origin[0]));
            add(q(origin[1]));
            add(q(t));
        }
        add(q(self.hunt));
        add(q(self.hunt_cd));
        if let Some(g) = self.grasp {
            add(q(g.center[0]));
            add(q(g.center[1]));
            add(q(g.age));
            add(g.pointing as u32);
        }
        add(self.pending_leap.map_or(0, |i| i as u32 + 1));
        for shift in [0, 32, 64, 96] {
            add((self.wave_hits >> shift) as u32);
        }
        if let Some(b) = self.bolt {
            for v in [b.origin[0], b.origin[1], b.axis[0], b.axis[1], b.distance] {
                add(q(v));
            }
        }
        add(self.mark.map_or(0, |i| i as u32 + 1));
        if let Some(c) = self.cast {
            add(c.clip as u32);
            add(q(c.age));
            add(q(c.yaw));
            add(q(c.goal[0]));
            add(q(c.goal[1]));
            add(c.victim.map_or(0, |i| i as u32 + 1));
        }
        if let Some(g) = self.pet {
            add(g.focus.map_or(0, |i| i as u32 + 1));
            match g.order {
                Order::Follow => add(0),
                Order::Return => add(u32::MAX),
                Order::Attack(i) => add(2 + i as u32),
                Order::Guard(p) => {
                    add(1);
                    add(q(p[0]));
                    add(q(p[1]));
                }
            }
            for v in [g.p[0], g.p[1], g.hp, g.yaw, g.rise, g.cooldown] {
                add(q(v));
            }
            if let Some((id, age)) = g.swing {
                add(id as u32);
                add(q(age));
            }
        }
        for r in &self.runners {
            for v in [r.pos[0], r.pos[1], r.goal[0], r.goal[1], r.age] {
                add(q(v));
            }
            add(matches!(r.state, State::Running) as u32);
        }
    }

    fn decide(&mut self, a: &mut Arena) {
        if a.want(JUMP)
            && (a.z <= 0. || (!a.jump_used && !a.basic_jump_only && a.air_time >= AIR_JUMP_DELAY))
        {
            a.jump_used = a.z > 0.;
            a.start(JUMP, COOLDOWN[JUMP], if a.jump_used { "DOUBLE JUMP" } else { "JUMP" });
            self.bursts.push(Burst::new(a.p, a.z + 2., Kind::Dust));
            a.jump(274.);
            return;
        }
        if a.z > 0. {
            return;
        }
        let Some(slot) = [SHIFT, R, B, Q, E, L]
            .into_iter()
            .find(|&s| a.want(s) || (s == L && a.buttons.fire && a.ready(L)))
        else {
            return;
        };
        let mut victim = None;
        let mut goal = a.goal;
        if slot == Q {
            victim = self.pending_leap.take().filter(|&i| {
                let f = a.foes[i];
                f.p != duel::ABSENT && !f.hidden && !f.structure
            });
            let Some(i) = victim else {
                a.reject_cast("NO TARGET");
                return;
            };
            goal = a.foes[i].p;
            if dist(a.p, goal) > kit::POUNCE_RANGE {
                a.reject_cast("OUT OF RANGE");
                return;
            }
            if !a.clear(a.p, goal) {
                a.reject_cast("BLOCKED");
                return;
            }
            self.bursts.push(Burst::new(a.p, 2., Kind::Dust));
        }
        let clip = match slot {
            L => {
                self.right = !self.right;
                if self.right {
                    1
                } else {
                    2
                }
            }
            B => 3,
            Q => POUNCE,
            E => SWARM,
            SHIFT => 7,
            R => 9,
            _ => unreachable!(),
        };
        let yaw = if matches!(slot, SHIFT | R) {
            a.yaw
        } else if slot == Q && dist(goal, a.p) > 0.1 {
            facing(sub(goal, a.p))
        } else {
            facing(a.aim)
        };
        if slot == B {
            goal = a
                .walls
                .move_circle(
                    a.p,
                    mul(polar(yaw + PI * 0.5), 82.),
                    kit::PET_RADIUS,
                    HEIGHT,
                )
                .pos;
        }
        let label = [
            "RAKE",
            "FROSTBONE",
            "BLACK GRASP",
            "POUNCE",
            "GRAVE SWARM",
            "DEATH WAIL",
            "SHADOW",
        ][slot];
        a.start(slot, COOLDOWN[slot], label);
        self.cast = Some(Cast {
            clip,
            age: 0.,
            yaw,
            goal,
            victim,
        });
    }

    pub(super) fn step(&mut self, a: &mut Arena) {
        self.bursts.retain_mut(|burst| {
            burst.age += STEP;
            burst.age < 0.65
        });
        self.swarm_contacts = 0;
        self.assist_hits = 0;
        dec(&mut self.frenzy);
        if !a.tumbling()
            && a.want(C)
            && !self.cast.is_some_and(|c| matches!(c.clip, 7 | 9 | POUNCE))
        {
            let center = a.goal;
            if dist(a.p, center) > GRASP_RANGE {
                a.reject_cast("OUT OF RANGE");
            } else if !a.clear(a.p, center) {
                a.reject_cast("BLOCKED");
            } else {
                a.start(C, GRASP_CD, "BLACK GRASP");
                self.grasp = Some(Grasp {
                    center,
                    age: 0.,
                    pointing: true,
                });
            }
        }
        self.grasp(a);
        // Resolve decay on the same clock as other burns, including Hunt at impact.
        for i in 0..a.foes.len() {
            if a.foes[i].p != duel::ABSENT && a.foes[i].burn.pulsed() {
                a.strike(
                    i,
                    damage(self.mark, i, SWARM_DECAY),
                    SOUL,
                    Strike::touch(O).sounding(HitSound::BurnTick),
                );
            }
        }
        if !a.tumbling() {
            if self.cast.is_none() {
                self.decide(a);
            }
            if let Some(mut c) = self.cast.take() {
                let left = (0.145 - c.age).max(STEP);
                c.age += STEP;
                if c.clip != 7 && c.age <= 0.15 {
                    let d = c.yaw - a.yaw;
                    a.yaw += d.sin().atan2(d.cos()) * STEP / left;
                }
                self.animate(a, c);
                if c.age + 0.00001 < c.length() {
                    self.cast = Some(c);
                }
            } else {
                a.walk(self.pursuit(a), true);
                a.fall(G);
            }
        }
        // Moving or attacking interrupts only the pointing gesture.
        if let Some(g) = &mut self.grasp {
            g.pointing &= g.age < kit::LENGTH[4]
                && a.pose.is_none()
                && !a.tumbling()
                && a.z <= 0.
                && a.mv == O
                && len(a.vel) < 1.;
            if g.pointing {
                a.face(sub(g.center, a.p));
                a.set(kit::CLIPS[4], g.age / kit::LENGTH[4]);
            }
        }
        self.pulse_wail(a);
        if let Some(g) = &mut self.pet {
            let leap = self.cast.filter(|c| {
                c.clip == POUNCE
                    && c.age < kit::LAND
                    && c.victim.is_some()
                    && c.victim == self.mark
                    && (g.order == Order::Follow
                        || c.victim.is_some_and(|i| g.order == Order::Attack(i)))
            });
            g.step(a, &mut self.bolt, self.frenzy > 0., leap);
        }
        if let Some(bolt) = &mut self.bolt {
            if !bolt.advance(a, &mut self.bursts, self.mark) {
                self.bolt = None;
            }
        }
        self.swarm(a);
        if !a.dueling {
            self.resolve_assist(a, 0);
        }
    }

    // Only direct attacks can change the shared target. Frostbone's own
    // bolts, burn ticks and subsequent Wail pulses never steal focus.
    pub(super) fn resolve_assist(&mut self, a: &Arena, confirmed: crate::HitMask) {
        let mut hits = std::mem::take(&mut self.assist_hits);
        let Some(g) = &mut self.pet else { return };
        let mut best = f32::INFINITY;
        while hits != 0 {
            let i = hits.trailing_zeros() as usize;
            hits &= hits - 1;
            let f = a.foes[i];
            if f.hidden
                || f.p == duel::ABSENT
                || (a.dueling && a.hero_target(i) && confirmed & (1 << i) == 0)
            {
                continue;
            }
            let score = dist(f.p, self.assist_aim);
            if score < best {
                g.focus = Some(i);
                best = score;
            }
        }
    }

    fn pursuit(&self, a: &Arena) -> f32 {
        if self
            .mark
            .is_some_and(|i| dot(a.mv, towards(a.p, a.foes[i].p)) > 0.)
        {
            HUNT_MULTIPLIER
        } else {
            1.
        }
    }

    fn animate(&mut self, a: &mut Arena, c: Cast) {
        let t = c.age;
        let u = sat(c.clip_time() / kit::LENGTH[c.clip]);
        a.set(kit::CLIPS[c.clip], u);
        if !matches!(c.clip, 1 | 2 | 7) {
            a.vel = O;
        }
        match c.clip {
            1 | 2 => {
                a.walk(RAKE_SPEED * self.pursuit(a), false);
                if cross_at(t, RAKE_HIT) {
                    for i in 0..a.foes.len() {
                        let f = a.foes[i];
                        if !f.hidden
                            && f.z <= tempo::MELEE_HEIGHT
                            && brawler::includes(c.clip - 1, sub(f.p, a.p), polar(c.yaw), 1.)
                            && a.clear(a.p, f.p)
                        {
                            self.assist_hits |= 1 << i;
                            self.assist_aim = c.goal;
                            a.hit(i, damage(self.mark, i, kit::RAKE_DAMAGE), SOUL);
                            self.bursts.push(Burst::new(f.p, 44., Kind::Hit));
                        }
                    }
                }
            }
            3 if cross_at(t, 0.32) && a.ready(B) && self.pet.is_none() => {
                self.spawn = self.spawn.wrapping_add(1);
                self.pet = Some(Guardian {
                    order: Order::Follow,
                    focus: None,
                    p: c.goal,
                    elevation: 0.,
                    yaw: c.yaw,
                    hp: GUARD_HP,
                    cooldown: 0.,
                    swing: None,
                    phase: 0.,
                    rise: kit::RISE,
                    flash: 0.,
                });
                self.bursts.push(Burst::new(c.goal, 2., Kind::Summon));
            }
            POUNCE => self.pounce(a, c),
            SWARM if cross_at(t, 0.13) => {
                self.bursts.push(Burst::new(a.p, 2., Kind::Eruption));
                self.send_swarm(a, c.yaw);
            }
            7 => {
                // Keep the full recharge reserved through the last rise frame.
                // An interruption releases it to the same timer as a normal exit.
                a.cd[SHIFT] = a.total[SHIFT];
                let elapsed = c.clip_time();
                let sink =
                    kit::smooth(0.05, 0.24, elapsed) * (1. - kit::smooth(1.24, 1.47, elapsed));
                a.alpha = 1. - sink;
                a.immune = (SHADOW_START..SHADOW_END).contains(&t);
                a.crossing = a.immune;
                a.walk(if a.immune { SHADOW_SPEED } else { 0. }, true);
                if t >= SHADOW_END {
                    a.set("gh-rise", sat((t - SHADOW_END) / 0.26));
                } else {
                    a.set("gh-sink", sat(t / SHADOW_START));
                }
                if cross_at(t, SHADOW_END) {
                    self.bursts.push(Burst::new(a.p, 3., Kind::Summon));
                }
            }
            9 if cross_at(t, WAIL_START) => {
                self.wail = Some((a.p, t - STEP));
                self.frenzy = FRENZY_TIME;
            }
            _ => {}
        }
    }

    // One snapshot at eruption, never a lingering trap. Only grounded
    // enemies at the original cursor position can take damage or be rooted.
    fn grasp(&mut self, a: &mut Arena) {
        let Some(g) = &mut self.grasp else { return };
        g.age += STEP;
        if g.age >= GRASP_DELAY + 0.45 {
            self.grasp = None;
            return;
        }
        // Shared rings, like Varek's Judgment. The edge stays at the true
        // hit radius while the second ring closes with the floor shader.
        if g.age < GRASP_DELAY - 1e-5 {
            let remaining = 1. - g.phase();
            a.fx.ring(g.center, GRASP_RADIUS, SOUL, 0.94);
            a.fx.ring(
                g.center,
                (GRASP_RADIUS - 17.) * remaining,
                [210, 170, 255],
                0.9,
            );
            return;
        }
        if !cross_at(g.age, GRASP_DELAY) {
            return;
        }
        let center = g.center;
        for i in 0..a.foes.len() {
            let f = a.foes[i];
            if f.p == duel::ABSENT
                || f.hidden
                || f.structure
                || f.ground_immune
                || f.above(tempo::FLOOR_HEIGHT)
                || dist(center, f.p) > GRASP_RADIUS
                || !a.clear(center, f.p)
            {
                continue;
            }
            if !f.snare_blocked {
                a.foes[i].net = f.net.max(GRASP_HOLD);
                a.foes[i].tag("ROOTED", GRASP_HOLD);
            }
            self.assist_hits |= 1 << i;
            self.assist_aim = center;
            a.strike(
                i,
                damage(self.mark, i, GRASP_DAMAGE),
                SOUL,
                Strike::touch(sub(f.p, center)).from(center),
            );
        }
    }

    // After the first cry, all four waves belong to the same point in the world.
    fn pulse_wail(&mut self, a: &mut Arena) {
        let Some((origin, age)) = self.wail else {
            return;
        };
        let t = age + STEP;
        let end = WAIL_START + WAIL_STUN;
        self.wail = (t < end).then_some((origin, t));
        if !(0..WAIL_PULSES)
            .any(|j| cross_at(t, WAIL_START + j as f32 * WAIL_STUN / WAIL_PULSES as f32))
        {
            return;
        }
        self.bursts.push(Burst::new(origin, 52., Kind::Voice));
        for i in 0..a.foes.len() {
            let f = a.foes[i];
            if !f.structure
                && !f.hidden
                && !f.above(tempo::MELEE_HEIGHT)
                && dist(f.p, origin) <= kit::WAIL_RADIUS
                && a.clear(origin, f.p)
            {
                if cross_at(t, WAIL_START) {
                    self.assist_hits |= 1 << i;
                    self.assist_aim = origin;
                }
                a.foes[i].stun = f.stun.max(end - t);
                a.strike(
                    i,
                    damage(self.mark, i, WAIL_DAMAGE),
                    SOUL,
                    Strike::touch(sub(f.p, origin)).from(origin),
                );
            }
        }
    }

    fn pounce(&mut self, a: &mut Arena, c: Cast) {
        if c.age >= kit::LAND + STEP {
            a.set(
                "gh-left",
                0.46 + 0.54 * sat((c.age - kit::LAND) / (kit::LENGTH[POUNCE] - kit::LAND)),
            );
            return;
        }
        let u = sat(c.age / kit::LAND);
        let victim = c.victim.filter(|&i| {
            let f = a.foes[i];
            !f.hidden && f.p != duel::ABSENT && !f.structure
        });
        let goal = victim.map_or(c.goal, |i| a.foes[i].p);
        let axis = towards(a.p, goal);
        let before = a.p;
        // Recompute the landing point while the victim moves, but never
        // follow a teleport across the map or phase through solid terrain.
        let remaining = (kit::LAND + STEP - c.age).max(STEP);
        let step = (dist(before, goal) - 42.).max(0.) * STEP / remaining;
        a.move_by(mul(axis, step.min(1800. * STEP)));
        a.vz = 0.;
        a.z = 4. * 62. * u * (1. - u);
        a.set("gh-jump", u);
        a.fx.streak(
            pt(offset(before, axis, -24.), a.z + 27.),
            pt(a.p, a.z + 34.),
            4.,
            SOUL,
            0.8,
        );
        if let Some(i) = victim {
            a.fx.ring(goal, 28. + 16. * (1. - u), SOUL, 0.85);
            if cross_at(c.age, kit::LAND)
                && dist(a.p, goal) <= 77.
                && a.foes[i].z < 82.
                && a.clear(a.p, goal)
            {
                self.assist_hits |= 1 << i;
                self.assist_aim = goal;
                a.foes[i].hinder(POUNCE_SLOW, POUNCE_SLOW_TIME);
                a.hit(i, damage(self.mark, i, POUNCE_DAMAGE), SOUL);
                self.bursts.push(Burst::new(goal, 35., Kind::Hit));
            }
        }
        if cross_at(c.age, kit::LAND) {
            a.land_now();
            self.bursts.push(Burst::new(a.p, 2., Kind::Dust));
        }
    }

    fn send_swarm(&mut self, a: &Arena, yaw: f32) {
        self.wave_hits = 0;
        self.runners.clear();
        let forward = polar(yaw);
        // Two staggered ranks. Only the emergence line belongs to the
        // caster. Once released each lane travels independently of the hero.
        for rank in 0..2 {
            for lane in -3..=3 {
                let lateral = lane as f32 * 33. + (rank as f32 - 0.5) * 13.;
                let pos = offset(a.p, side(forward), lateral);
                if !a.free(pos, 2.) || !a.clear(a.p, pos) {
                    continue;
                }
                self.runners.push(Imp {
                    pos,
                    goal: offset(pos, forward, kit::SWARM_RANGE),
                    yaw,
                    state: State::Running,
                    phase: ((lane + 3 + rank * 7) as f32 * 0.382).fract(),
                    age: -0.16 * rank as f32,
                });
            }
        }
    }

    // In a match the contact resolver confirms after evasion and blocking.
    pub(super) fn confirm_swarm(&mut self, slot: usize) {
        if self.swarm_contacts & (1 << slot) != 0 {
            self.swarm_contacts &= !(1 << slot);
            if let Some(g) = &mut self.pet {
                g.hp = (g.hp + SWARM_HEAL).min(GUARD_HP);
            }
        }
    }

    fn swarm(&mut self, a: &mut Arena) {
        for r in &mut self.runners {
            r.age += STEP;
            if r.age < 0. || !matches!(r.state, State::Running) {
                continue;
            }
            let forward = polar(r.yaw);
            let left = dist(r.pos, r.goal);
            let step = (kit::SWARM_SPEED * STEP).min(left);
            let next = offset(r.pos, forward, step);
            let blocked = !a.free(next, 2.);
            for i in 0..a.foes.len() {
                let f = a.foes[i];
                if f.p == duel::ABSENT || self.wave_hits & (1 << i) != 0 || f.z >= 60. {
                    continue;
                }
                let radius = kit::IMP_RADIUS + 15. * f.scale.max(1.);
                let Some(d) = kit::contact(r.pos, forward, step, f.p, radius) else {
                    continue;
                };
                let p = offset(r.pos, forward, d);
                if dot(sub(r.goal, f.p), forward) > kit::SWARM_RANGE || !a.clear(p, f.p) {
                    continue;
                }
                // A wave pierces the entire pack, but overlapping lanes and
                // the trailing rank share a single hit and three decay ticks.
                self.wave_hits |= 1 << i;
                if self.assist_hits == 0 {
                    self.assist_aim = a.p;
                }
                self.assist_hits |= 1 << i;
                if a.hero_target(i) {
                    self.swarm_contacts |= 1 << i;
                }
                a.foes[i].burn.refresh();
                a.strike(
                    i,
                    damage(self.mark, i, SWARM_DAMAGE),
                    SOUL,
                    Strike::touch(forward).from(p).sounding(HitSound::Meteor),
                );
                self.bursts.push(Burst::new(f.p, 24., Kind::Blast));
            }
            if blocked || left <= step {
                r.state = State::Fading;
                r.age = STEP;
                self.bursts.push(Burst::new(r.pos, 7., Kind::Fizzle));
            } else {
                r.pos = next;
                r.phase = (r.phase + step / kit::IMP_STRIDE).fract();
            }
        }
        self.runners.retain(|r| !r.finished());
        if !a.dueling {
            while self.swarm_contacts != 0 {
                self.confirm_swarm(self.swarm_contacts.trailing_zeros() as usize);
            }
        }
        if self.runners.is_empty() {
            self.wave_hits = 0;
        }
    }
}

impl Guardian {
    fn punch_time(age: f32) -> f32 {
        if age < WINDUP {
            age * kit::CONTACT / WINDUP
        } else {
            kit::CONTACT + age - WINDUP
        }
    }

    fn target(&self, a: &Arena) -> Option<usize> {
        match self.order {
            Order::Return => return None,
            Order::Attack(i) => return Some(i),
            Order::Follow if self.focus.is_some() => return self.focus,
            Order::Guard(p) if dist(self.p, p) > 4. => return None,
            _ => {}
        }
        let follow = self.order == Order::Follow;
        a.foes
            .iter()
            .enumerate()
            .filter(|(_, f)| {
                !f.hidden
                    && f.p != duel::ABSENT
                    && ((follow && dist(f.p, a.p) <= BOLT_RANGE)
                        || (dist(f.p, self.p) <= BOLT_RANGE && (follow || a.clear(self.p, f.p))))
            })
            .min_by(|(i, x), (j, y)| {
                let rank = |slot, p| (!a.hero_target(slot), dist(p, self.p) > BOLT_RANGE);
                rank(*i, x.p)
                    .cmp(&rank(*j, y.p))
                    .then_with(|| dist(x.p, self.p).total_cmp(&dist(y.p, self.p)))
            })
            .map(|(i, _)| i)
    }

    fn step(&mut self, a: &mut Arena, bolt: &mut Option<Bolt>, frenzy: bool, leap: Option<Cast>) {
        // A distant order expires. Ignore nearby enemies on the run back,
        // or a shot just inside the leash would pin Frostbone there again.
        if self.focus.is_some_and(|i| {
            let f = a.foes[i];
            f.hidden || f.p == duel::ABSENT || dist(a.p, f.p) > RETURN_DISTANCE
        }) {
            self.focus = None;
        }
        let distance = dist(self.p, a.p);
        if distance > RETURN_DISTANCE {
            self.order = Order::Return;
            self.swing = None;
        } else if self.order == Order::Return && distance <= REJOIN_DISTANCE {
            self.order = Order::Follow;
        }
        if let Order::Attack(i) = self.order {
            if a.foes[i].p == duel::ABSENT || a.foes[i].hidden {
                self.order = Order::Follow;
                self.swing = None;
            }
        }
        self.cooldown = (self.cooldown - STEP * if frenzy { FRENZY_RATE } else { 1. }).max(0.);
        dec(&mut self.flash);
        dec(&mut self.rise);
        let mut pose = ("be-idle", (a.time / 2.4).fract());
        let mut z = 0.;
        if let Some(c) = leap {
            // Join a marked Pounce without firing an extra shot or resetting the cooldown.
            self.rise = 0.;
            self.swing = None;
            let goal = a.foes[c.victim.unwrap()].p;
            let axis = towards(self.p, goal);
            let remaining = (kit::LAND - c.age).max(STEP);
            let step = (dist(self.p, goal) - 70.).max(0.) * STEP / remaining;
            let delta = mul(axis, step.min(1800. * STEP));
            self.p = a
                .walls
                .move_circle(self.p, delta, kit::PET_RADIUS, [0., 92.])
                .pos;
            self.yaw = facing(axis);
            let u = sat(c.age / kit::LAND);
            z = 4. * 52. * u * (1. - u);
            pose = ("be-run", u);
        } else if self.rise > 0. {
            pose = ("be-emerge", 1. - self.rise / kit::RISE);
            z = -96. * (1. - kit::smooth(0., 0.38, kit::RISE - self.rise));
        } else if let Some((i, age)) = self.swing {
            let t = age + STEP;
            let clip_time = Self::punch_time(t);
            pose = ("be-punch", sat(clip_time / kit::PUNCH));
            if cross_at(t, WINDUP) {
                let next = if matches!(self.order, Order::Attack(_))
                    || self.focus.is_some()
                    || !a.hero_target(i)
                {
                    self.target(a).unwrap_or(i)
                } else {
                    i
                };
                let f = a.foes[next];
                if !f.hidden && dist(self.p, f.p) <= BOLT_RANGE && a.clear(self.p, f.p) {
                    let axis = towards(self.p, f.p);
                    if axis != O {
                        self.yaw = facing(axis);
                    }
                    *bolt = Some(Bolt {
                        origin: self.p,
                        axis: polar(self.yaw),
                        distance: 0.,
                    });
                }
            }
            self.swing = (clip_time < kit::PUNCH).then_some((i, t));
        } else {
            let target = self.target(a);
            let mut goal = match self.order {
                Order::Return => a.frostbone_waypoint(self.p, a.p),
                Order::Guard(p) => p,
                _ => offset(a.p, polar(a.yaw + 1.82), 90.),
            };
            if let Some(i) = target {
                let p = a.foes[i].p;
                let axis = towards(self.p, p);
                let d = dist(p, self.p);
                if len(axis) > 0. {
                    self.yaw = facing(axis);
                }
                if d <= BOLT_RANGE && a.clear(self.p, p) {
                    if self.cooldown <= 0.00005 {
                        self.cooldown = BOLT_INTERVAL;
                        self.swing = Some((i, 0.));
                    }
                    // Stay with a moving owner between shots, even when
                    // the previous enemy is still in bolt range.
                    if self.order != Order::Follow
                        || distance <= REJOIN_DISTANCE
                        || self.swing.is_some()
                    {
                        goal = self.p;
                    } else {
                        goal = a.frostbone_waypoint(self.p, a.p);
                    }
                } else {
                    goal = p;
                }
            }
            let d = dist(self.p, goal);
            // Navigation can keep a turn as close as three units. Walk
            // all the way to it before the next route is selected.
            let stop = if self.order == Order::Return { 0.1 } else { 4. };
            if d > stop {
                let speed = 260. + (d - 105.).clamp(0., 100.);
                let delta = mul(towards(self.p, goal), (speed * STEP).min(d));
                if target.is_none() {
                    self.yaw = facing(delta);
                }
                let next = a
                    .walls
                    .move_circle(self.p, delta, kit::PET_RADIUS, [0., 92.])
                    .pos;
                self.phase = (self.phase + dist(self.p, next) / kit::STRIDE).fract();
                self.p = next;
                pose = ("be-run", self.phase);
            }
        }
        self.elevation = z.max(0.);
        let mut obj = a.fx.pose(pose.0, pose.1, pt(self.p, z), self.yaw, 1.);
        obj.flash = self.flash * 4.;
        if dist(a.p, self.p) < 70. {
            obj.opacity = 0.65;
        }
        a.fx.still.push(obj);
        a.fx.ring(self.p, 26., SOUL, 0.64);
    }
}

pub(super) fn demo(k: &mut Keys, n: u32) {
    k.mv = match n {
        0..=39 => [-1., 0.],
        40..=63 => [1., -0.08],
        576..=596 => [0., 1.],
        597..=616 => [1., 0.],
        617..=636 => [-1., 0.],
        786..=826 => [-1., 0.],
        827..=867 => [1., 0.],
        _ => O,
    };
    k.hero.giant = n == 70;
    k.skills[2] = matches!(n, 116 | 166);
    k.skills[0] = n == 206;
    k.skills[1] = n == 259;
    k.secondary = n == 396;
    k.hero.dash = n == 562;
    k.hero.jump = matches!(n, 700 | 717);
    k.hero.attack_held = (756..916).contains(&n);
}
