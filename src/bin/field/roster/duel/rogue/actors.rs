//! Timed enemy actions. Capture the geometry once at wind-up. The ground
//! shader reads the same endpoints as the contact test, including encores.
use super::*;

pub(super) const CHARGE_RADIUS: f32 = 34.;
pub(super) const ARROW_RADIUS: f32 = 17.;
pub(super) const DIVE_RADIUS: f32 = 72.;
pub(super) const PALM_RADIUS: f32 = 89.;
pub(super) const CLAP_RADIUS: f32 = 42.;
pub(super) const NEEDLE_RADIUS: f32 = 13.;
pub(super) const WAVE_START: f32 = 88.;
pub(super) const WAVE_EDGE: f32 = 306.;
pub(super) const WAVE_HALF: f32 = 13.;
pub(super) const FIRE_ANGLE: f32 = 0.46;
const RUN_SPEED: f32 = 914.;
pub(super) fn lanes(c: Cast) -> [(V, V); 2] {
    let across = side(towards(c.from, c.to));
    [-55., 55.].map(|s| (offset(c.from, across, s), offset(c.to, across, s)))
}
pub(super) fn cross_clap(c: Cast) -> Cast {
    let p = mix(c.from, c.to, 0.5);
    let u = side(towards(c.from, c.to));
    Cast::new(Clap, offset(p, u, -460.), offset(p, u, 460.), 0.9, true)
}
pub(super) fn cuts_gold(c: Cast, link: V) -> bool {
    let axis = sub(c.to, c.from);
    let dr = dot(sub(link, c.from), axis);
    dist(c.from, c.to) > 48.
        && dr > 0.
        && dr < dot(axis, axis)
        && near_segment(c.from, c.to, link) <= BELL_SPAN
}
// The warned orbit, the damage check, and the locked A/B hint all share
// one decision. A snapped chain silences the dial for the rest of its phase.
pub(super) fn ringing_orbit(m: &Actor, c: Cast) -> Option<f32> {
    (m.kind == Bell && c.act == Seal && !m.broken && (c.age < 1.2 || !cuts_gold(c, m.link)))
        .then_some(if m.phase2 {
            road::DIAL_OUTER
        } else {
            road::DIAL_INNER
        })
}
fn ray_end(p: V, d: V, max: f32) -> V {
    let mut distance = max;
    for i in [0, 1] {
        if d[i].abs() > 0.0001 {
            let goal = HOME[i] + d[i].signum() * (EDGE - 26.);
            distance = distance.min(((goal - p[i]) / d[i]).max(0.));
        }
    }
    offset(p, d, distance)
}
fn tilt_to(yaw: f32, to: V) -> f32 {
    if to == O {
        return yaw;
    }
    let change = (facing(to) - yaw + PI).rem_euclid(TAU) - PI;
    yaw + change.clamp(-0.105, 0.105)
}
impl Run {
    fn candidate(&self, p: V) -> Option<usize> {
        self.monsters
            .iter()
            .enumerate()
            .filter(|(_, o)| {
                o.dead_once
                    && !o.alive()
                    && !o.elite
                    && !o.spent
                    && !o.kind.boss()
                    && o.kind != Keeper
            })
            .min_by(|a, b| dist(a.1.p, p).total_cmp(&dist(b.1.p, p)))
            .map(|(i, _)| i)
    }
    fn plan(&mut self, i: usize) {
        let player = self.f.position;
        let m = &self.monsters[i];
        let p = m.p;
        let mut d = towards(p, player);
        if d == O {
            d = polar(m.yaw);
        }
        let mut reviving = [None, None];
        let (c, sound) = match m.kind {
            Ram => {
                let end = if let Some(map) = road::get(self.stage) {
                    map.trace(p, offset(p, d, 478.), m.kind.radius() + 2.)
                } else {
                    ray_end(p, d, 478.)
                };
                (Cast::new(Charge, p, end, 0.8, false), Cue::ArmouredStep)
            }
            Ibis => (
                Cast::new(Arrows, p, offset(p, d, 750.), 0.9, false),
                Cue::Nock,
            ),
            Spider => {
                let mv = dir(screen_to_world(self.f.input.mv, self.f.angle));
                let at = if mv == O {
                    mix(player, p, 0.38)
                } else {
                    offset(player, mv, 104.)
                };
                let axis = side(if mv == O { d } else { mv });
                let [a, b] = if let Some(map) = road::get(self.stage) {
                    if self.stage == road::STITCH && i == 0 && m.attacks == 0 {
                        road::TRAP
                    } else if self.stage == road::LOOM && i == 0 && m.attacks == 0 {
                        let [a, b] = mechanics::GATES;
                        let mid = mix(a, b, 0.54);
                        map.thread(mid, mid, side(towards(a, b)))
                    } else {
                        map.thread(player, at, axis)
                    }
                } else {
                    [-148., 148.].map(|s| safe(offset(at, axis, s), 22.))
                };
                (Cast::new(Thread, a, b, 1., false), Cue::CastNet)
            }
            Maul => (Cast::new(Slam, p, p, 1.1, false), Cue::HammerEnd),
            Moth => {
                let to = road::get(self.stage)
                    .map_or(player, |l| l.landing(p, player, Moth.radius() + 2.));
                (Cast::new(Dive, p, to, 0.85, false), Cue::SpreadWings)
            }
            Keeper => {
                let count = if m.elite { 2 } else { 1 };
                for dest in &mut reviving[..count] {
                    if let Some(j) = self
                        .candidate(p)
                        .filter(|&j| dist(self.monsters[j].p, p) < 303.)
                    {
                        *dest = Some(j);
                        self.monsters[j].spent = true;
                    }
                }
                if let Some(j) = reviving[0] {
                    (
                        Cast::new(Kindle, p, self.monsters[j].p, 2.4, false),
                        Cue::PlantBud,
                    )
                } else {
                    (
                        Cast::new(Fire, p, offset(p, d, 233.), 0.8, false),
                        Cue::EmberStep,
                    )
                }
            }
            Dancer => {
                let axis = if m.attacks % 2 == 0 { side(d) } else { d };
                (
                    Cast::new(
                        Clap,
                        offset(player, axis, -460.),
                        offset(player, axis, 460.),
                        0.9,
                        false,
                    ),
                    Cue::BellDraw,
                )
            }
            Bell if m.attacks % 2 == 0 => (Cast::new(Palm, p, player, 1., false), Cue::ChainDraw),
            Bell => (Cast::new(Seal, player, player, 2.2, false), Cue::BellMark),
        };
        let m = &mut self.monsters[i];
        m.yaw = facing(d);
        m.begin(c);
        m.attacks += 1;
        m.clipped = false;
        m.reviving = reviving;
        m.zig *= -1.;
        self.throttle = if self.stage < 4 { 0.54 } else { 0.36 };
        self.sound_at(sound, p, 0.31, if c.act == Clap { 1.28 } else { 1. });
    }
    fn walking(&mut self, i: usize) {
        let player = self.f.position;
        let layout = road::get(self.stage);
        if let Some(map) = layout {
            let m = &mut self.monsters[i];
            // Set the first strand across the causeway during the opening
            // approach. All subsequent strands react to the hero's movement.
            if matches!(self.stage, road::STITCH | road::LOOM)
                && i == 0
                && m.kind == Spider
                && m.attacks == 0
                && self.throttle <= 0.
            {
                self.plan(i);
                return;
            }
            dec(&mut m.steer_in);
            if m.steer_in <= 0. || m.detour.is_some_and(|p| dist(m.p, p) < 10.) {
                m.steer_in = 0.15;
                let r = m.kind.radius() + 2.;
                let end = map.trace(m.p, player, r);
                m.detour = if dist(end, player) > r + 6. {
                    Some(map.waypoint(m.p, player, r))
                } else {
                    None
                };
            }
        }
        let m = &self.monsters[i];
        let p = m.p;
        let kind = m.kind;
        let t = &self.f.roster.a.foes[i];
        let target = if kind == Keeper {
            self.candidate(p)
                .map(|j| self.monsters[j].p)
                .unwrap_or(player)
        } else {
            player
        };
        let gap = dist(target, p);
        let reach = if kind == Keeper && target != player {
            295.
        } else {
            kind.reach()
        };
        let threaded = kind == Spider
            && self
                .danger
                .iter()
                .any(|d| d.owner == i && matches!(d.what, Hazard::Thread { .. }));
        let busy = self.monsters.iter().filter(|a| a.cast.is_some()).count();
        let can_rush =
            if let Some(map) = layout.filter(|_| kind == Ram && gap <= reach && m.delay <= 0.) {
                let r = kind.radius() + 2.;
                let end = map.trace(p, player, r);
                dist(end, player) <= CHARGE_RADIUS || (map.column(end, r) && dist(end, p) > 75.)
            } else {
                true
            };
        let can_shoot = kind != Ibis || layout.is_none_or(|map| map.arrow(p, player) == player);
        let immobile = t.net > 0.;
        let stride = if t.chill > 0. {
            (1. - t.slow).clamp(0.17, 1.)
        } else {
            1.
        };
        if m.delay <= 0.
            && self.throttle <= 0.
            && gap <= reach
            && can_rush
            && can_shoot
            && !threaded
            && !self.f.ward.concealed()
            && (!immobile || !matches!(kind, Ram | Moth))
            && busy < if self.stage < 4 { 2 } else { 3 }
        {
            self.plan(i);
            return;
        }
        let d = towards(p, m.detour.unwrap_or(target));
        let mut v = if m.detour.is_some() || gap > reach * 0.76 {
            d
        } else if matches!(kind, Ibis | Spider | Keeper) && gap < 122. {
            mul(d, -0.67)
        } else if kind == Bell {
            O
        } else {
            mul(side(d), m.zig * 0.43)
        };
        if kind == Bell && gap > reach {
            v = d;
        }
        // Soft separation keeps an escape route between bodies. Body pushes
        // never change a committed telegraph.
        if gap < kind.radius() + 18. {
            v = add(v, mul(d, -1.));
        }
        let mut repel = O;
        for (j, other) in self.monsters.iter().enumerate() {
            if j == i || !other.targetable() {
                continue;
            }
            let delta = sub(p, other.p);
            let min = kind.radius() + other.kind.radius() + 24.;
            if len(delta) < min {
                let axis = if len(delta) < 0.01 {
                    polar(i as f32 * 2.39)
                } else {
                    dir(delta)
                };
                repel = add(repel, mul(axis, (min - len(delta)) * 4.));
            }
        }
        let wish = add(mul(v, kind.speed() * stride), repel);
        let m = &mut self.monsters[i];
        m.yaw = tilt_to(m.yaw, d);
        let was = m.p;
        if !immobile {
            let next = offset(p, wish, STEP);
            m.p = if let Some(map) = layout {
                map.slide(p, next, kind.radius() + 2.)
            } else {
                safe(next, kind.radius() + 2.)
            };
        }
        let step = dist(m.p, was);
        m.move_cycle += step / if kind.boss() { 90. } else { 66. };
        m.walking = step > 0.05;
        if kind == Bell && !m.broken {
            if let Some(map) = layout {
                m.link = map.link(m.p, m.phase2);
            }
        }
    }
    // A thrown monster is itself a swept hit volume. A 120 Hz sweep avoids
    // skipping thin targets and lets a newly raised ice wall stop the body.
    fn displace(&mut self, i: usize) {
        let m = &self.monsters[i];
        let old = m.p;
        let next = offset(old, m.flight, STEP);
        let end = if let Some(map) = road::get(self.stage) {
            map.slide(old, next, m.kind.radius() + 2.)
        } else {
            safe(next, 22.)
        };
        let throw = m.thrown;
        let launching = m.fly > 0.;
        let strong = launching && matches!(throw, Group::PrimalThrow | Group::Bicycle);
        let axis = dir(m.flight);
        let ice =
            self.f.roster.a.ice_wall.standing().any(|(_, p, r)| {
                dot(sub(p, old), axis) > 0. && near_segment(old, end, p) < r + 12.
            });
        let wall = ice || dist(next, end) > 0.001;
        let other = if strong {
            self.monsters
                .iter()
                .enumerate()
                .filter(|(j, o)| {
                    *j != i
                        && o.targetable()
                        && near_segment(old, end, o.p) <= o.kind.radius() + 15.
                        && (self.f.roster.a.foes[i].z - self.f.roster.a.foes[*j].z).abs()
                            < boran_kit::grab::HIT_HEIGHT
                        && dot(sub(o.p, old), axis) > 0.
                })
                .min_by(|a, b| dist(old, a.1.p).total_cmp(&dist(old, b.1.p)))
                .map(|(j, _)| j)
        } else {
            None
        };
        let m = &mut self.monsters[i];
        if !ice {
            m.p = end;
        }
        if !launching {
            m.flight = if wall {
                O
            } else {
                mul(m.flight, 1. - STEP * 8.)
            };
            return;
        }
        dec(&mut m.fly);
        let t = 1. - m.fly / m.launch;
        let z = m.launch_z * (1. - t * t)
            + if strong {
                317. * t * (1. - t)
            } else {
                72. * (PI * t).sin()
            };
        self.f.roster.a.foes[i].z = if m.fly > 0. { z.max(0.) } else { 0. };
        if !wall && other.is_none() {
            if m.fly <= 0. {
                m.flight = O;
                m.thrown = Group::Single;
                if throw == Group::PrimalThrow && self.build.skills.has(E) {
                    self.f.roster.a.blast(end, 115., 28., 0., LILAC);
                }
                self.flare(end, 46., ORANGE, 0.23);
            } else if strong && pulse(m.fly, 0.04) {
                self.flare(end, 17., LILAC, 0.16);
            }
            return;
        }
        m.fly = 0.;
        m.flight = O;
        m.thrown = Group::Single;
        m.stun(0.62);
        self.f.roster.a.foes[i].z = 0.;
        if throw == Group::PrimalThrow {
            boran_kit::grab_fx::impact(&mut self.f.roster.a, pt(end, z + 26.));
            self.f.roster.boran.grab.impact();
        }
        self.flare(
            end,
            66.,
            if throw == Group::PrimalThrow {
                LILAC
            } else {
                ORANGE
            },
            0.33,
        );
        self.sound_at(Cue::Wall, end, 0.44, 0.92);
        match throw {
            Group::PrimalThrow if self.build.skills.has(E) => {
                self.f.roster.a.blast(end, 115., 28., 0., LILAC)
            }
            Group::Bicycle if self.build.skills.has(R) => {
                self.f.roster.a.blast(end, 110., 24., 0., ORANGE)
            }
            _ => {}
        }
        let (self_hit, collateral) = match throw {
            Group::PrimalThrow => (
                if other.is_some() {
                    boran_kit::grab::COLLISION
                } else {
                    0.
                },
                boran_kit::grab::COLLISION,
            ),
            Group::Bicycle => (24., 40.),
            _ => (15., 0.),
        };
        let bonus = self.build.damage();
        if let Some(j) = other {
            if !self.monsters[j].kind.boss() {
                self.monsters[j].flight = mul(axis, 220.);
                self.monsters[j].stun(0.42);
            }
            self.damage_enemy(j, collateral * bonus, true);
        }
        self.damage_enemy(i, self_hit * bonus, true);
    }
    pub(super) fn advance_actors(&mut self) {
        for i in 0..self.monsters.len() {
            let m = &mut self.monsters[i];
            m.walking = false;
            if !m.alive() {
                m.death += STEP;
                continue;
            }
            dec(&mut m.hit);
            dec(&mut m.cc_gate);
            m.strike_age += STEP;
            if m.spawn > 0. {
                dec(&mut m.spawn);
                if m.spawn == 0. {
                    let p = m.p;
                    let c = m.kind.tint();
                    self.flare(p, 40., c, 0.25);
                }
                continue;
            }
            if m.carried {
                continue;
            }
            if m.fly > 0. || len(m.flight) > 1. {
                self.displace(i);
            }
            let m = &mut self.monsters[i];
            if !m.alive() {
                continue;
            }
            if m.stagger > 0. {
                dec(&mut m.stagger);
                continue;
            }
            if m.last.is_some_and(|c| c.act == Charge)
                && m.strike_age < 0.7
                && m.rest <= 0.
                && m.cast.is_none()
            {
                self.rush(i);
                continue;
            }
            if m.rest > 0. {
                dec(&mut m.rest);
                continue;
            }
            if let Some(c) = &mut m.cast {
                c.age += STEP;
                let c = *c;
                if c.act == Seal && cross_at(c.age, 1.2) {
                    m.cast.as_mut().unwrap().to = self.f.position;
                    self.sound_at(Cue::BellLock, self.f.position, 0.55, 0.92);
                } else if c.act == Dive {
                    let q = m.body();
                    if road::get(self.stage).is_none_or(|map| map.free(q, m.kind.radius() + 1.95)) {
                        m.p = q;
                    }
                } else if c.act == Kindle && (cross_at(c.age, 0.8) || cross_at(c.age, 1.6)) {
                    self.sound_at(Cue::WingChime, c.to, 0.33, 1. + c.progress() * 0.43);
                }
                if c.age + 1e-5 >= c.span {
                    self.release(i, c);
                }
            } else {
                dec(&mut m.delay);
                self.walking(i);
            }
        }
    }
    fn send_wave(&mut self, i: usize, p: V, again: bool, wait: f32, bell: bool) {
        self.danger.push(Danger {
            owner: i,
            what: Hazard::Wave {
                p,
                r: WAVE_START,
                speed: 303.,
                wait,
                again,
                spent: false,
                bell,
            },
        });
    }
    fn release(&mut self, i: usize, c: Cast) {
        let player = self.f.position;
        let m = &mut self.monsters[i];
        let p = m.p;
        let elite = m.elite && !c.second;
        let phase = m.phase2;
        let revive = m.reviving;
        let col = m.kind.tint();

        match c.act {
            Charge => {
                m.finish(c, 0.);
                self.sound_at(Cue::Tackle, p, 0.43, 0.83);
                self.flare(p, 46., ORANGE, 0.22);
            }
            Arrows => {
                m.finish(c, 1.);
                if elite {
                    m.begin(Cast::new(Arrows, c.from, c.to, 0.8, true));
                }
                for (a, b) in if c.second {
                    vec![(c.from, c.to)]
                } else {
                    lanes(c).to_vec()
                } {
                    self.danger.push(Danger {
                        owner: i,
                        what: Hazard::Bolt {
                            p: a,
                            d: towards(a, b),
                            from: a,
                            ttl: 1.55,
                            single: c.second,
                        },
                    });
                    self.beam(p, a, 2., col, 0.15);
                }
                self.sound_at(Cue::Broadhead, p, 0.43, if c.second { 1.3 } else { 0.96 });
            }
            Thread => {
                m.finish(c, 1.15);
                self.danger.push(Danger {
                    owner: i,
                    what: Hazard::Thread {
                        a: c.from,
                        b: c.to,
                        ttl: 2.4,
                        again: elite,
                    },
                });
                self.sound_at(Cue::ArmTrap, c.to, 0.4, 0.89);
                for at in [c.from, c.to] {
                    self.flare(at, 38., PINK, 0.28);
                }
            }
            Slam => {
                m.finish(c, 1.3);
                self.flare(c.from, 89., ORANGE, 0.42);
                self.send_wave(i, c.from, elite, 0., false);
                self.sound_at(Cue::Fault, c.from, 0.57, 0.88);
            }
            Dive => {
                m.finish(c, if c.second { 1.6 } else { 1.1 });
                if elite {
                    m.rest = 0.;
                    let to = road::get(self.stage)
                        .map_or(player, |l| l.landing(m.p, player, Moth.radius() + 2.));
                    m.begin(Cast::new(Dive, m.p, to, 0.85, true));
                }
                self.flare(c.to, DIVE_RADIUS, col, 0.35);
                self.sound_at(Cue::Backflip, p, 0.51, 0.71);
                for j in 0..self.monsters.len() {
                    let k = &mut self.monsters[j];
                    if k.kind == Keeper
                        && k.targetable()
                        && dist(k.p, c.to) < DIVE_RADIUS + k.kind.radius()
                    {
                        k.stun(1.3);
                        let kp = k.p;
                        self.pop(kp, 86., "LANTERN OUT", AQUA);
                    }
                }
                if dist(c.to, player) <= DIVE_RADIUS && self.f.roster.height() < 94. {
                    self.hurt(i, c.from, 15., false);
                }
            }
            Kindle => {
                m.finish(c, 1.55);
                for j in revive.into_iter().flatten() {
                    let k = &mut self.monsters[j];
                    if !k.alive() {
                        k.hp = (k.cap * 0.35).ceil();
                        k.spawn = 0.46;
                        k.death = 0.;
                        k.rest = 0.;
                        k.stagger = 0.;
                        k.delay = 0.62;
                        k.fly = 0.;
                        k.flight = O;
                        k.strike_age = 10.;
                        k.last = None;
                        let kp = k.p;
                        self.flare(kp, 65., AMBER, 0.35);
                        self.pop(kp, 82., "REVIVED", SUN);
                        self.sound_at(Cue::SaplingRise, kp, 0.4, 1.25);
                    }
                }
            }
            Fire => {
                m.finish(c, 1.45);
                let d = towards(c.from, c.to);
                for j in -3..=3 {
                    self.beam(
                        c.from,
                        offset(c.from, polar(facing(d) + j as f32 * FIRE_ANGLE / 3.), 233.),
                        4.,
                        ORANGE,
                        0.32,
                    );
                }
                self.sound_at(Cue::Burn, c.from, 0.44, 0.82);
                if (dist(player, c.from) < 27.
                    || dot(d, towards(c.from, player)) > FIRE_ANGLE.cos())
                    && dist(player, c.from) <= 233.
                    && self.f.roster.height() < 59.
                {
                    self.hurt(i, c.from, 11., true);
                }
            }
            Clap => {
                let in_strip = near_segment(c.from, c.to, player) <= CLAP_RADIUS
                    && self.f.roster.height() < 99.;
                let clipped = m.clipped || in_strip;
                m.clipped = clipped;
                m.finish(c, if clipped { 0.62 } else { 1.6 });
                if phase && !c.second {
                    m.rest = 0.;
                    m.begin(cross_clap(c));
                } else if clipped {
                    m.flight = mul(towards(player, m.p), 275.);
                }
                let middle = mix(c.from, c.to, 0.5);
                self.beam(c.from, c.to, 10., ORANGE, 0.34);
                self.flare(middle, 83., DANGER, 0.42);
                self.sound_at(
                    Cue::BellSweep,
                    middle,
                    0.59,
                    if c.second { 1.08 } else { 0.85 },
                );
                if in_strip {
                    self.hurt(i, p, 18., false);
                } else if self.stage == road::DANCER {
                    self.counter_chime(i, c);
                }
            }
            Palm => {
                m.finish(c, 1.27);
                self.sound_at(Cue::IceLand, c.to, 0.56, 0.77);
                self.flare(c.to, PALM_RADIUS, ORANGE, 0.43);
                self.send_wave(i, c.to, false, 0.23, true);
                if dist(c.to, player) <= PALM_RADIUS && self.f.roster.height() < 112. {
                    self.hurt(i, p, 23., false);
                }
            }
            Seal => {
                let link = m.link;
                let broken = !m.broken && cuts_gold(c, link);
                m.finish(c, 1.);
                let dial = ringing_orbit(m, c);
                if broken {
                    m.broken = true;
                    m.stun(2.2);
                    m.rest = 0.;
                    self.break_resonance(link);
                    self.flash(
                        link,
                        477.,
                        AQUA,
                        0.93,
                        FlashShape::BrokenChain {
                            bell: p,
                            right: phase,
                        },
                    );
                    self.pop(p, 180., "CHAIN BROKEN", AQUA);
                    self.sound_at(Cue::ChainSnap, p, 0.66, 0.85);
                }
                if let Some(radius) = dial {
                    self.flash(HOME, radius, DANGER, 0.46, FlashShape::Toll);
                    if phase {
                        self.send_wave(i, c.to, false, 1., true);
                    }
                }
                self.sound_at(Cue::BellJudgment, p, 0.62, 0.82);
                self.beam(c.from, c.to, 16., ORANGE, 0.56);
                for at in [c.from, c.to] {
                    self.flare(at, 70., DANGER, 0.53);
                }
                if near_segment(c.from, c.to, player) <= BELL_SPAN && self.f.roster.height() < 120.
                {
                    self.hurt(i, p, 26., false);
                } else if dial.is_some_and(|r| (dist(player, HOME) - r).abs() <= road::DIAL_HALF)
                    && self.f.roster.height() < ABOVE
                {
                    self.hurt(i, HOME, 16., false);
                }
            }
        }
    }
    fn rush(&mut self, i: usize) {
        let m = &self.monsters[i];
        let c = m.last.unwrap();
        let from = m.p;
        let advance = limited(from, c.to, RUN_SPEED * STEP);
        let r = m.kind.radius() + 2.;
        let layout = road::get(self.stage);
        let to = if let Some(map) = layout {
            map.trace(from, advance, r)
        } else {
            advance
        };
        let stone = layout.is_some()
            && (dist(to, advance) > 0.01 || (dist(to, c.to) < 0.02 && dist(c.from, c.to) < 477.95));
        let elite = m.elite && !c.second;
        let needle = self.danger.iter().find_map(|d| match d.what {
            Hazard::Thread { a, b, .. } if near_segment(a, b, to) < 28. => Some(d.owner),
            _ => None,
        });
        let obstacle = self
            .monsters
            .iter()
            .enumerate()
            .find(|(j, o)| {
                *j != i
                    && o.targetable()
                    && dist(o.p, to) < o.kind.radius() + 21.
                    && self.f.roster.a.foes[*j].z < 40.
            })
            .map(|(j, _)| j);
        let on_player = dist(to, self.f.position) <= CHARGE_RADIUS && self.f.roster.height() < 46.;
        let wall = self.f.roster.a.ice_wall.intercept(from, to);
        let hit = on_player || obstacle.is_some() || needle.is_some() || wall.is_some() || stone;
        let m = &mut self.monsters[i];
        m.p = to;
        m.move_cycle += dist(from, to) / 50.;
        if pulse(m.strike_age, 0.058) {
            self.flare(from, 26., [226, 168, 101], 0.19);
        }
        if hit {
            self.monsters[i].last = None;
            self.monsters[i].stun(if on_player { 0.65 } else { 1.2 });
            self.flare(to, 66., ORANGE, 0.31);
            self.sound_at(Cue::Crush, to, 0.45, 0.82);
            if let Some(owner) = needle {
                self.cut_thread(owner);
            } else if let Some(slot) = wall {
                self.f.roster.a.ice_wall.hit(slot, 20.);
            } else if let Some(j) = obstacle {
                if !self.monsters[j].kind.boss() {
                    self.monsters[j].stun(1.2);
                }
                self.damage_enemy(j, 12., false);
            } else if on_player {
                self.hurt(i, c.from, 17., false);
            } else if stone {
                self.f
                    .roster
                    .a
                    .fx
                    .burst(pt(to, 17.), 10, [185, 199, 164], 113.);
                self.sound_at(Cue::Wall, to, 0.5, 0.86);
            }
        } else if dist(to, c.to) < 0.01 {
            let m = &mut self.monsters[i];
            m.last = None;
            if elite {
                m.yaw = facing(towards(to, c.from));
                m.begin(Cast::new(Charge, to, c.from, 0.8, true));
            } else {
                m.rest = 0.9;
            }
        }
    }
    pub(super) fn advance_dangers(&mut self) {
        if self.danger.is_empty() {
            return;
        }
        let mut old = std::mem::take(&mut self.danger);
        let player = self.f.position;
        let height = self.f.roster.height();
        let mut cut = Vec::new();
        for d in old.drain(..) {
            let i = d.owner;
            let next = match d.what {
                Hazard::Bolt {
                    p,
                    d,
                    from,
                    ttl,
                    single,
                } => {
                    let q = offset(p, d, STEP * if single { 539. } else { 484. });
                    if ttl <= 0. {
                        continue;
                    }
                    if let Some(map) = road::get(self.stage) {
                        if map.arrow(p, q) != q || !map.within_rim(q) {
                            self.flare(p, 19., SUN, 0.12);
                            continue;
                        }
                    } else if dist(q, safe(q, -3.)) > 0. {
                        continue;
                    }
                    if near_segment(p, q, player) < ARROW_RADIUS && height < 52. {
                        self.hurt(i, from, if single { 16. } else { 12. }, true);
                        continue;
                    }
                    if let Some(slot) = self.f.roster.a.ice_wall.intercept(p, q) {
                        self.f.roster.a.ice_wall.hit(slot, 12.);
                        self.flare(q, 33., ICE, 0.3);
                        continue;
                    }
                    if self
                        .f
                        .roster
                        .grove
                        .block_shot(p, q, self.build.skills.has(B))
                    {
                        self.flare(q, 30., GREEN, 0.25);
                        continue;
                    }
                    Hazard::Bolt {
                        p: q,
                        d,
                        from,
                        ttl: ttl - STEP,
                        single,
                    }
                }
                Hazard::Thread { a, b, ttl, again } => {
                    if !self.monsters[i].alive() {
                        continue;
                    }
                    if height < ABOVE && near_segment(a, b, player) <= NEEDLE_RADIUS {
                        self.hurt(i, a, 11., false);
                        self.sound_at(Cue::Snap, a, 0.39, 1.2);
                        self.flare(player, 39., PINK, 0.27);
                        continue;
                    }
                    if ttl <= STEP {
                        let m = &mut self.monsters[i];
                        if again && m.stagger <= 0. && m.cast.is_none() {
                            let p = mix(a, b, 0.5);
                            let u = side(towards(a, b));
                            m.rest = 0.;
                            let [a, b] = road::get(self.stage).map_or_else(
                                || [-148., 148.].map(|s| safe(offset(p, u, s), 22.)),
                                |map| map.thread(p, p, u),
                            );
                            m.begin(Cast::new(Thread, a, b, 1., true));
                        }
                        continue;
                    }
                    Hazard::Thread {
                        a,
                        b,
                        ttl: ttl - STEP,
                        again,
                    }
                }
                Hazard::Wave {
                    p,
                    r,
                    speed,
                    wait,
                    again,
                    spent,
                    bell,
                } => {
                    if wait > 0. {
                        Hazard::Wave {
                            p,
                            r,
                            speed,
                            wait: wait - STEP,
                            again,
                            spent,
                            bell,
                        }
                    } else {
                        let new_r = r + speed * STEP;
                        let hit = !spent
                            && height < ABOVE
                            && (dist(p, player) - new_r).abs() <= WAVE_HALF;
                        if hit {
                            self.hurt(i, p, if bell { 18. } else { 20. }, false);
                        }
                        cut.push((p, new_r));
                        if new_r > WAVE_EDGE && again {
                            Hazard::Wave {
                                p,
                                r: WAVE_EDGE,
                                speed: -speed,
                                wait: 0.9,
                                again: false,
                                spent: false,
                                bell,
                            }
                        } else if new_r > WAVE_EDGE || new_r < WAVE_START {
                            continue;
                        } else {
                            Hazard::Wave {
                                p,
                                r: new_r,
                                speed,
                                wait: 0.,
                                again,
                                spent: spent || hit,
                                bell,
                            }
                        }
                    }
                }
            };
            self.danger.push(Danger {
                owner: i,
                what: next,
            });
        }
        if !cut.is_empty() {
            let mut torn = [false; SLOTS];
            for d in &self.danger {
                if let Hazard::Thread { a, b, .. } = d.what {
                    torn[d.owner] = cut.iter().any(|&(p, r)| {
                        (dist(a, p) - r).abs() < WAVE_HALF || (dist(b, p) - r).abs() < WAVE_HALF
                    });
                }
            }
            for (i, breaks) in torn.into_iter().enumerate() {
                if breaks {
                    self.cut_thread(i);
                }
            }
        }
    }
}
