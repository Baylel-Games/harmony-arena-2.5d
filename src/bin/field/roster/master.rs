//! Master Ghoul uses the common match clock and the same pose tracks as the
//! original courtyard. All summon state is cloned with rollback snapshots.
use super::*;
use crate::ghoul_kit as kit;

use crate::ghoul_visuals::{fx, Burst, Imp, Kind, State, Visuals};
use kit::{GUARD_HP, POUNCE, SWARM};

pub(super) const DECAY_DAMAGE: f32 = 2.;
const BOLT_RANGE: f32 = 360.;

const SOUL: Tint = [90, 233, 239];

#[derive(Clone, Copy)]
struct Cast {
    clip: usize,
    age: f32,
    yaw: f32,
    goal: V,
    victim: Option<usize>,
}

#[derive(Clone, Copy)]
pub(super) struct Guardian {
    p: V,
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
    // Frostbone's attack cooldown, which also survives Recall.
    fn advance(&mut self, a: &mut Arena, bursts: &mut Vec<Burst>) -> bool {
        let start = pt(offset(self.origin, self.axis, self.distance), 39.);
        self.distance = (self.distance + 560. * STEP).min(BOLT_RANGE);
        let end = pt(offset(self.origin, self.axis, self.distance), 39.);
        let (p, hit, blocked) = a.trace_shot(start, end, 8.);
        let tail = pt(offset(xy(p), self.axis, -self.distance.min(37.)), p[2]);
        a.fx.streak(tail, p, 4., SOUL, 0.9);
        a.fx.orb(p, 9., ICE, 1.);
        a.fx.star(p, 13., SOUL, 0.8);
        a.fx.glow(p, SOUL, 0.6);
        if let Some(i) = hit {
            let strike = Strike::touch(self.axis)
                .from(self.origin)
                .sounding(HitSound::Hound);
            // Keep the summon as the source for blocks and reflected damage.
            if a.dueling && a.hero_target(i) {
                a.sapling_hit[0] = Some((i, self.origin, 12.));
                a.hit_feedback(i, 12., ICE, strike);
            } else {
                a.strike(i, 12., ICE, strike);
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
    pending_hunt: Option<usize>,
    pending_leap: Option<usize>,
    bolt: Option<Bolt>,
    wave_hits: crate::HitMask,
    mark: Option<usize>,
    hunt: f32,
    bonus: bool,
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
        Visuals {
            socket: &a.fx,
            pose: (pose.id, pose.u, false, a.z, a.yaw),
            pos: a.p,
            yaw: cast.map_or(a.yaw, |c| c.yaw),
            time: a.time,
            action: cast.map_or(0, |c| c.clip),
            elapsed: cast.map_or(0., |c| c.age),
            shadow: 1. - a.alpha,
            stride: (a.speed / 200.).clamp(0., 1.),
            goal: site,
            summon: site,
            fx: &m.bursts,
        }
    }

    pub(crate) fn ghoul_lighting(&self) -> [[f32; 4]; 7] {
        self.ghoul_visuals()
            .lighting(self.master.pet.map(|g| (g.p, g.flash)))
    }

    pub(crate) fn draw_ghoul_fx(&self, sc: &mut Scene, assets: &Assets) {
        let a = &self.a;
        let m = &self.master;
        self.ghoul_visuals().effects(sc, assets);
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
                fx::trail(sc, assets, age, 0.34, kit::CONTACT, |t| {
                    a.fx.socket("be-punch", t / kit::PUNCH, pt(g.p, 0.), g.yaw, 1., 1)
                });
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

    pub(super) fn hurt_summon(&mut self, k: usize, damage: f32) {
        if self.hero() != Ghoul || k != elder::SAPLING {
            self.grove.hurt_pet(k, damage);
            return;
        }
        if let Some(g) = &mut self.master.pet {
            g.hp -= damage;
            g.flash = 0.18;
            if g.hp <= 0. {
                self.master.bursts.push(Burst::new(g.p, 22., Kind::Blast));
                self.master.pet = None;
                self.master.bolt = None;
                self.a.cd[B] = 12.;
                self.a.total[B] = 12.;
            }
        }
    }
}

impl Master {
    pub(super) fn info(&self) -> String {
        if self.hunt > 0. {
            format!("HUNT  {:.1}S", self.hunt)
        } else if let Some(g) = self.pet {
            format!("FROSTBONE  {}", g.hp.ceil() as i32)
        } else {
            "MASTER GHOUL".into()
        }
    }

    // Resolve the hero at key-down, before recovery_input replays the
    // buffered button. Moving the cursor must never switch the victim.
    pub(super) fn aim_hunt(&mut self, a: &Arena) {
        self.pending_hunt = (0..a.foes.len())
            .filter(|&i| a.hero_target(i) && !a.foes[i].hidden)
            .min_by(|&i, &j| dist(a.goal, a.foes[i].p).total_cmp(&dist(a.goal, a.foes[j].p)));
    }

    pub(super) fn aim_leap(&mut self, a: &Arena, cursor: Option<V>) {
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
            self.bonus = false;
            self.hunt = 0.;
        }
        if self.pending_hunt == Some(slot) {
            self.pending_hunt = None;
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
        self.pending_hunt = None;
        self.cast = None;
    }

    pub(super) fn digest(&self, mut add: impl FnMut(u32)) {
        let q = |v: f32| (v * 120.).round() as i32 as u32;
        add(self.spawn);
        add(self.right as u32 | ((self.bonus as u32) << 1));
        add(q(self.hunt));
        add(self.pending_hunt.map_or(0, |i| i as u32 + 1));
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
        if a.want(JUMP) && (a.z <= 0. || (!a.jump_used && !a.basic_jump_only && a.air_time >= 0.1))
        {
            a.jump_used = a.z > 0.;
            a.start(JUMP, 0., if a.jump_used { "DOUBLE JUMP" } else { "JUMP" });
            self.bursts.push(Burst::new(a.p, a.z + 2., Kind::Dust));
            a.jump(274.);
            return;
        }
        if a.z > 0. {
            return;
        }
        let Some(slot) = [SHIFT, R, B, Q, E, C, L]
            .into_iter()
            .find(|&s| a.want(s) || (s == L && a.buttons.fire && a.ready(L)))
        else {
            return;
        };
        let mut victim = None;
        let mut goal = a.goal;
        if slot == C {
            victim = self
                .pending_hunt
                .take()
                .filter(|&i| a.hero_target(i) && !a.foes[i].hidden);
            let Some(i) = victim else {
                a.reject_cast("NO TARGET");
                return;
            };
            goal = a.foes[i].p;
        }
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
            C => 4,
            Q => POUNCE,
            E => SWARM,
            SHIFT => 7,
            R => 9,
            _ => unreachable!(),
        };
        let yaw = if matches!(slot, SHIFT | R) {
            a.yaw
        } else if matches!(slot, C | Q) && dist(goal, a.p) > 0.1 {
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
            "HUNT",
            "POUNCE",
            "GRAVE SWARM",
            "DEATH WAIL",
            "SHADOW",
        ][slot];
        a.start(slot, [0.64, 0., 4., 7., 12., 36., 6.][slot], label);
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
        dec(&mut self.hunt);
        if self.hunt <= 0.
            || self
                .mark
                .is_some_and(|i| !a.hero_target(i) || a.foes[i].hidden)
        {
            self.mark = None;
            self.bonus = false;
            self.hunt = 0.;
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
                if c.age + 0.00001 < kit::LENGTH[c.clip] {
                    self.cast = Some(c);
                }
            } else {
                a.walk(1., true);
                a.fall(G);
            }
        }
        if let Some(g) = &mut self.pet {
            g.step(a, self.mark, &mut self.bolt);
        }
        if let Some(bolt) = &mut self.bolt {
            if !bolt.advance(a, &mut self.bursts) {
                self.bolt = None;
            }
        }
        self.swarm(a);
    }

    fn animate(&mut self, a: &mut Arena, c: Cast) {
        let t = c.age;
        let u = sat(t / kit::LENGTH[c.clip]);
        a.set(kit::CLIPS[c.clip], u);
        if c.clip != 7 {
            a.vel = O;
        }
        match c.clip {
            1 | 2 => {
                if cross_at(t, 0.29) {
                    for i in 0..a.foes.len() {
                        let f = a.foes[i];
                        let delta = sub(f.p, a.p);
                        if len(delta) <= 110.
                            && f.z <= 71.
                            && dot(delta, polar(c.yaw)) >= 0.258819 * len(delta)
                            && a.clear(a.p, f.p)
                        {
                            let marked = self.mark == Some(i) && self.bonus;
                            if marked {
                                self.bonus = false;
                            }
                            a.hit(i, kit::rake_damage(marked), SOUL);
                            self.bursts.push(Burst::new(f.p, 44., Kind::Hit));
                        }
                    }
                }
            }
            3 if cross_at(t, 0.32) && a.ready(B) => {
                if self.pet.is_none() {
                    self.spawn = self.spawn.wrapping_add(1);
                }
                let old = self.pet;
                self.pet = Some(Guardian {
                    p: c.goal,
                    yaw: c.yaw,
                    hp: old.map_or(GUARD_HP, |g| g.hp),
                    cooldown: old.map_or(0., |g| g.cooldown),
                    swing: None,
                    phase: 0.,
                    rise: kit::RISE,
                    flash: 0.,
                });
                self.bursts.push(Burst::new(c.goal, 2., Kind::Summon));
            }
            4 if cross_at(t, 0.27) => {
                if let Some(i) = c.victim.filter(|&i| a.hero_target(i) && !a.foes[i].hidden) {
                    self.mark = Some(i);
                    self.hunt = 4.;
                    self.bonus = true;
                    a.fx.streak(a.socket(1), a.foes[i].body(37.), 2., SOUL, 0.9);
                }
            }
            POUNCE => self.pounce(a, c),
            SWARM if cross_at(t, 0.13) => {
                self.bursts.push(Burst::new(a.p, 2., Kind::Eruption));
                self.send_swarm(a, c.yaw);
            }
            7 => {
                let sink = kit::smooth(0.05, 0.24, t) * (1. - kit::smooth(1.24, 1.47, t));
                a.alpha = 1. - sink;
                a.immune = (0.24..1.24).contains(&t);
                a.crossing = a.immune;
                a.walk(if a.immune { 1.25 } else { 0. }, true);
                if t >= 1.24 {
                    a.set("gh-rise", sat((t - 1.24) / 0.26));
                } else {
                    a.set("gh-sink", sat(t / 0.24));
                }
                if cross_at(t, 1.24) {
                    self.bursts.push(Burst::new(a.p, 3., Kind::Summon));
                }
            }
            9 => {
                let mouth = a.socket(5);
                if (0..4).any(|j| cross_at(t, 0.6 + j as f32 * 0.4125)) {
                    self.bursts
                        .push(Burst::new(xy(mouth), mouth[2], Kind::Voice));
                    for i in 0..a.foes.len() {
                        let f = a.foes[i];
                        if !f.structure
                            && !f.above(tempo::MELEE_HEIGHT)
                            && dist(f.p, a.p) <= kit::WAIL_RADIUS
                            && a.clear(a.p, f.p)
                        {
                            a.foes[i].stun = f.stun.max(2.25 - t);
                            a.hit(i, 4., SOUL);
                        }
                    }
                }
            }
            _ => {}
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
                a.foes[i].hinder(0.70, 2.);
                a.hit(i, 17., SOUL);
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
                a.foes[i].burn.refresh();
                a.strike(
                    i,
                    20.,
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
        if self.runners.is_empty() {
            self.wave_hits = 0;
        }
    }
}

impl Guardian {
    fn step(&mut self, a: &mut Arena, mark: Option<usize>, bolt: &mut Option<Bolt>) {
        dec(&mut self.cooldown);
        dec(&mut self.flash);
        dec(&mut self.rise);
        let mut pose = ("be-idle", (a.time / 2.4).fract());
        let mut z = 0.;
        if self.rise > 0. {
            pose = ("be-emerge", 1. - self.rise / kit::RISE);
            z = -96. * (1. - kit::smooth(0., 0.38, kit::RISE - self.rise));
        } else if let Some((i, age)) = self.swing {
            let t = age + STEP;
            pose = ("be-punch", sat(t / kit::PUNCH));
            if cross_at(t, kit::CONTACT) {
                let f = a.foes[i];
                if !f.hidden && f.p != duel::ABSENT && a.clear(self.p, f.p) {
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
            self.swing = (t < kit::PUNCH).then_some((i, t));
        } else {
            let target = mark.or_else(|| {
                a.foes
                    .iter()
                    .enumerate()
                    .filter(|(_, f)| !f.hidden && dist(f.p, a.p) <= 420.)
                    .min_by(|(_, x), (_, y)| dist(x.p, self.p).total_cmp(&dist(y.p, self.p)))
                    .map(|(i, _)| i)
            });
            let mut goal = offset(a.p, polar(a.yaw + 1.82), 90.);
            if let Some(i) = target {
                let p = a.foes[i].p;
                let axis = towards(self.p, p);
                let d = dist(p, self.p);
                if len(axis) > 0. {
                    self.yaw = facing(axis);
                }
                if d <= 320. && a.clear(self.p, p) {
                    if self.cooldown <= 0. {
                        self.cooldown = 1.5;
                        self.swing = Some((i, 0.));
                    }
                    goal = self.p;
                } else {
                    goal = p;
                }
            }
            let d = dist(self.p, goal);
            if d > 4. {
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
        40..=115 => [1., -0.08],
        576..=596 => [0., 1.],
        _ => O,
    };
    k.skills[2] = n == 116;
    k.hero.giant = n == 166;
    k.skills[0] = n == 206;
    k.skills[1] = n == 259;
    k.secondary = n == 396;
    k.hero.dash = n == 562;
    k.hero.jump = matches!(n, 660 | 677);
    k.hero.attack_held = (756..916).contains(&n);
}
