//! Short-lived secondary effects. Owned by the room's Arena, never the run.
//! They enter the usual contact path without casting another ability.
use super::*;

#[derive(Default, Clone)]
pub(super) struct EffectsState {
    pub(super) shield_time: f32,
    pub(super) void_charge: f32,
    pub(super) rampage: Vec<f32>,
    pub(super) war_cry_capacity: f32,
    pub(super) vault_from: V,
    pub(super) storm_hits: u8,
    pub(super) extra_hits: Vec<(usize, u16)>,
    blasts: Vec<Blast>,
    limits: Vec<HitLimit>,
    trails: Vec<Trail>,
    darts: Vec<Dart>,
    next_burst: u32,
}
#[derive(Clone)]
struct Blast {
    at: V,
    follow: Option<usize>,
    radius: f32,
    damage: f32,
    delay: f32,
    color: Tint,
    group: Option<(u32, u8)>,
}
// Per-cast hit masks survive staggered detonations, even if their centers overlap.
#[derive(Clone, Default)]
struct HitLimit {
    cast: u32,
    first: u128,
    second: u128,
}
impl HitLimit {
    fn accepts(&mut self, i: usize, cap: u8) -> bool {
        let bit = 1 << i;
        if self.first & bit == 0 {
            self.first |= bit;
            true
        } else if cap > 1 && self.second & bit == 0 {
            self.second |= bit;
            true
        } else {
            false
        }
    }
}
#[derive(Clone)]
struct Trail {
    path: Vec<V>,
    width: f32,
    damage: f32,
    life: f32,
    tick: f32,
    hit: u128,
    burn: bool,
    ignite: bool,
    color: Tint,
}
impl Trail {
    fn covers(&self, at: V) -> bool {
        self.path
            .windows(2)
            .any(|sides| near_segment(sides[0], sides[1], at) < self.width + 15.)
    }
}
#[derive(Clone)]
struct Dart {
    p: V,
    velocity: V,
    origin: V,
    left: f32,
    damage: f32,
    color: Tint,
    burst: u32,
    hit: u128,
}
impl Roster {
    pub(super) fn apply_upgrades(&mut self) {
        // Charge pools must already be full when the next room opens.
        if self.a.hero == Elder {
            self.a.charges[C] = Some(self.a.value(C) as usize);
        }
        if self.a.hero == Bekonto {
            self.hunter.rolls = self.a.value(SHIFT) as usize;
            self.a.charges[SHIFT] = Some(self.hunter.rolls);
        }
    }
}
impl Arena {
    pub(super) fn storm_hit(&mut self, i: usize) {
        if self.relics.storm_hits > 0 && self.enemy(i) {
            self.relics.storm_hits -= 1;
            self.extra_hit(i, 14., 0.06, LILAC);
        }
    }
    pub(super) fn enemy(&self, i: usize) -> bool {
        self.foes
            .get(i)
            .is_some_and(|t| !t.hidden && !t.structure && t.p != duel::ABSENT)
    }
    pub(super) fn nearest_enemy(&self, origin: V, range: f32, exclude: u128) -> Option<usize> {
        (0..self.foes.len())
            .filter(|&i| {
                self.enemy(i)
                    && exclude & (1 << i) == 0
                    && dist(origin, self.foes[i].p) <= range
                    && self.clear(origin, self.foes[i].p)
            })
            .min_by(|&i, &j| dist(origin, self.foes[i].p).total_cmp(&dist(origin, self.foes[j].p)))
    }
    pub(super) fn arc_to(&mut self, from: V, i: usize, damage: f32, color: Tint) {
        if self.enemy(i) {
            let at = self.foes[i].p;
            self.fx.streak(pt(from, 44.), pt(at, 32.), 2.5, color, 0.96);
            self.strike(i, damage, color, Strike::touch(sub(at, from)).from(from));
        }
    }
    pub(super) fn blast(&mut self, at: V, radius: f32, damage: f32, delay: f32, color: Tint) {
        self.relics.blasts.push(Blast {
            at,
            follow: None,
            radius,
            damage,
            delay,
            color,
            group: None,
        });
    }
    pub(super) fn grouped_blast(
        &mut self,
        at: V,
        radius: f32,
        damage: f32,
        delay: f32,
        group: u32,
        cap: u8,
    ) {
        if !self.relics.limits.iter().any(|g| g.cast == group) {
            self.relics.limits.push(HitLimit {
                cast: group,
                ..Default::default()
            });
        }
        self.blast(at, radius, damage, delay, self.hero.color());
        self.relics.blasts.last_mut().unwrap().group = Some((group, cap));
    }
    pub(super) fn extra_hit(&mut self, i: usize, damage: f32, delay: f32, color: Tint) {
        if !self.enemy(i) {
            return;
        }
        self.blast(self.foes[i].p, 0., damage, delay, color);
        self.relics.blasts.last_mut().unwrap().follow = Some(i);
    }
    pub(super) fn leave_trail(
        &mut self,
        from: V,
        to: V,
        width: f32,
        damage: f32,
        life: f32,
        burn: bool,
    ) {
        self.leave_path(vec![from, to], width, damage, life, burn);
    }
    pub(super) fn leave_path(
        &mut self,
        path: Vec<V>,
        width: f32,
        damage: f32,
        life: f32,
        burn: bool,
    ) {
        if path.len() < 2 {
            return;
        }
        self.relics.trails.push(Trail {
            path,
            width,
            damage,
            life,
            tick: 0.,
            hit: 0,
            burn,
            ignite: burn && self.special(R),
            color: self.hero.color(),
        });
    }
    pub(super) fn on_fire_trail(&self, at: V) -> bool {
        self.relics.trails.iter().any(|t| t.burn && t.covers(at))
    }
    pub(super) fn fire_upgrade(&mut self, e: combat::FireEffect) {
        use combat::FireEffect::*;
        match e {
            Burst(at) => self.blast(at, 102., 20., 0., AMBER),
            Ring(at) => self.leave_trail(at, at, 86., 10., 2., true),
            Sparks(at, d) => self.scatter_darts(at, d, 6, TAU, 8.),
            Fist(from, to) => self.leave_trail(from, to, 35., 12., 3., true),
            Trail(from, to, life) => self.leave_trail(from, to, 24., 8., life, true),
        }
    }
    pub(super) fn scatter_darts(&mut self, at: V, axis: V, n: usize, spread: f32, damage: f32) {
        let start = facing(axis);
        let ring = spread >= 2. * PI;
        let steps = (if ring { n } else { n - 1 }).max(1) as f32;
        let burst = self.relics.next_burst;
        self.relics.next_burst = burst.wrapping_add(1);
        for j in 0..n {
            let v = polar(start + spread * (j as f32 / steps - 0.5));
            self.relics.darts.push(Dart {
                p: at,
                velocity: mul(v, 590.),
                origin: at,
                left: 0.43,
                damage,
                color: self.hero.color(),
                burst,
                hit: 0,
            });
        }
    }
    pub(super) fn advance_upgrades(&mut self) {
        if self.relics.shield_time > 0. {
            dec(&mut self.relics.shield_time);
            if self.relics.shield_time <= 0. {
                self.shield = 0.;
            }
        }
        let mut blasts = std::mem::take(&mut self.relics.blasts);
        blasts.retain_mut(|pulse| {
            pulse.delay -= STEP;
            if let Some(i) = pulse.follow {
                if !self.enemy(i) {
                    return false;
                }
                pulse.at = self.foes[i].p;
            }
            if pulse.delay > 0. {
                if pulse.radius > 0. {
                    self.fx.ring(pulse.at, pulse.radius, pulse.color, 0.27);
                } else if self.hero == Bekonto && self.special(R) && pulse.delay < 0.22 {
                    let z = 38. + pulse.delay * 750.;
                    self.fx.streak(
                        pt(pulse.at, z + 26.),
                        pt(pulse.at, z),
                        3.,
                        pulse.color,
                        0.97,
                    );
                    self.fx.glow(pt(pulse.at, z), pulse.color, 0.6);
                }
                return true;
            }
            if let Some(i) = pulse.follow {
                self.arc_to(
                    offset(pulse.at, [0., -1.], 24.),
                    i,
                    pulse.damage,
                    pulse.color,
                );
            } else {
                self.fx.shock(pulse.at, pulse.radius, pulse.color, 0.24);
                self.fx
                    .flash(pt(pulse.at, 12.), pulse.radius * 0.52, pulse.color);
                for i in 0..self.foes.len() {
                    let at = self.foes[i].p;
                    if !self.enemy(i)
                        || dist(pulse.at, at) > pulse.radius + 15.
                        || !self.clear(pulse.at, at)
                    {
                        continue;
                    }
                    if let Some((group, max)) = pulse.group {
                        let limit = self
                            .relics
                            .limits
                            .iter_mut()
                            .find(|g| g.cast == group)
                            .unwrap();
                        if !limit.accepts(i, max) {
                            continue;
                        }
                    }
                    self.strike(
                        i,
                        pulse.damage,
                        pulse.color,
                        Strike::touch(sub(at, pulse.at)).from(pulse.at),
                    );
                }
            }
            false
        });
        // Keep the latest cast while it can still create new waves.
        let latest = self.relics.limits.last().map(|g| g.cast);
        self.relics.limits.retain(|g| {
            Some(g.cast) == latest
                || blasts
                    .iter()
                    .any(|b| b.group.is_some_and(|(id, _)| id == g.cast))
        });
        self.relics.blasts = blasts;
        let mut trails = std::mem::take(&mut self.relics.trails);
        trails.retain_mut(|s| {
            let alpha = (s.life * 5.).min(1.);
            if s.path.len() == 2 && s.path[0] == s.path[1] {
                self.fx.ring(s.path[0], s.width, s.color, 0.72 * alpha);
                if pulse(self.time, 0.08) {
                    for k in 0..10 {
                        let p = offset(
                            s.path[0],
                            polar(TAU * k as f32 / 10. + self.time),
                            s.width * 0.86,
                        );
                        self.fx.burst(pt(p, 6.), 2, s.color, 44.);
                    }
                }
            } else {
                for segment in s.path.windows(2) {
                    let (from, to) = (segment[0], segment[1]);
                    self.fx.streak(
                        pt(from, 4.),
                        pt(to, 4.),
                        s.width * 0.72,
                        s.color,
                        0.52 * alpha,
                    );
                    let n = (dist(from, to) / 36.).ceil().max(1.) as usize;
                    for k in 0..n {
                        let p = mix(from, to, (k as f32 + 0.5) / n as f32);
                        if s.burn {
                            if pulse(self.time, 0.06) {
                                self.fx.burst(pt(p, 6.), 2, s.color, 48.);
                            }
                        } else if self.hero == Elder {
                            self.fx.piece(
                                "grove-thorn",
                                pt(p, 0.),
                                0.36,
                                facing(sub(to, from)),
                                WHITE,
                                alpha,
                            );
                        } else {
                            let lift = 12. + (self.time * 32. + k as f32 * 2.7).sin() * 7.;
                            let left = mix(from, to, k as f32 / n as f32);
                            let right = mix(from, to, (k + 1) as f32 / n as f32);
                            self.fx
                                .streak(pt(left, 9.), pt(p, lift), 2., WHITE, alpha * 0.8);
                            self.fx
                                .streak(pt(p, lift), pt(right, 9.), 2., WHITE, alpha * 0.8);
                        }
                    }
                }
            }
            if !s.burn || s.tick <= 0.0001 {
                for i in 0..self.foes.len() {
                    let at = self.foes[i].p;
                    if self.enemy(i) && s.hit & (1 << i) == 0 && s.covers(at) {
                        if s.burn {
                            if s.ignite {
                                self.foes[i].burn.refresh();
                            }
                            self.strike(
                                i,
                                s.damage,
                                s.color,
                                Strike::touch(sub(at, s.path[0])).sounding(HitSound::BurnTick),
                            );
                        } else {
                            self.hit(i, s.damage, s.color);
                            s.hit |= 1 << i;
                        }
                    }
                }
                if s.burn {
                    s.tick += 1.;
                }
            }
            s.tick -= STEP;
            s.life -= STEP;
            s.life > 0.0001
        });
        self.relics.trails = trails;
        let mut darts = std::mem::take(&mut self.relics.darts);
        for j in 0..darts.len() {
            let d = &darts[j];
            if d.left <= 0. {
                continue;
            }
            let a = d.p;
            let b = offset(a, d.velocity, STEP);
            if !self.clear(a, b) {
                darts[j].left = 0.;
                continue;
            }
            let tint = d.color;
            self.fx.streak(pt(a, 24.), pt(b, 24.), 3., tint, 0.9);
            self.fx.glow(pt(b, 24.), tint, 0.54);
            for i in 0..self.foes.len() {
                let bit = 1 << i;
                if !self.enemy(i)
                    || darts[j].hit & bit != 0
                    || near_segment(a, b, self.foes[i].p) > 19.
                {
                    continue;
                }
                if darts
                    .iter()
                    .filter(|v| v.burst == darts[j].burst && v.hit & bit != 0)
                    .count()
                    >= 2
                {
                    continue;
                }
                let d = &mut darts[j];
                self.strike(i, d.damage, tint, Strike::touch(d.velocity).from(d.origin));
                d.hit |= bit;
                d.left = 0.;
                break;
            }
            darts[j].p = b;
            darts[j].left -= STEP;
        }
        // Keep spent dart masks until the entire burst expires.
        let live: Vec<_> = darts
            .iter()
            .filter(|d| d.left > 0.)
            .map(|d| d.burst)
            .collect();
        darts.retain(|d| live.contains(&d.burst));
        self.relics.darts = darts;
    }
}
