//! Abar'aku places voids on terrain. Shades can feed a void but cannot
//! create one. Pull fields persist independently of the caster's next action.
use super::*;

const BEAM_RANGE: f32 = tempo::RANGED_REACH;
const LASER_RANGE: f32 = tempo::SKILL_REACH;
const LASER_WIDTH: f32 = 34.;
const LASER_BLAST: f32 = 84.;
const PHASE_SPEED: f32 = tempo::court(2400.);
const PHASE_COOLDOWN: f32 = 5.;
const PULL_TIME: f32 = 2.;
const PULL_WARNING: f32 = 0.30;
const VOID_SHIELD_HP: f32 = 30.;
const VOID_LEVEL_BUDGET: u8 = 4;
const ECLIPSE_RISE: f32 = 3.4;
const ECLIPSE_DURATION: f32 = ECLIPSE_RISE + 12.;

impl Arena {
    pub(super) fn shield_fraction(&self) -> f32 {
        let capacity = match self.hero {
            Colossus if self.boons.rank[E] > 0 => self.value(E),
            Colossus => colossus::WINTER_SHIELD,
            Varek if self.boons.rank[C] > 0 => self.value(C),
            Varek => varek::STAKE_SHIELD,
            Abaraku => self.value(Q),
            Kumbaba | Elder if self.boons.rank[B] > 0 => return sat(self.shield / self.value(B)),
            StarBoy if self.boons.rank[SHIFT] > 0 => return sat(self.shield / self.value(SHIFT)),
            Saya if self.boons.rank[E] > 0 => return sat(self.shield / self.value(E)),
            _ => VOID_SHIELD_HP,
        };
        sat(self.total_shield() / self.level_bonus.apply(capacity))
    }
}

#[derive(Clone)]
struct Portal {
    p: V,
    level: u8,
    life: f32,
    pull: f32,
    spin: f32,
    temporary: bool,
    zapped: bool,
}
impl Portal {
    fn radius(&self) -> f32 {
        tempo::area(1100. + 100. * (self.level - 1) as f32)
    }
    fn blast(&self) -> f32 {
        tempo::court(402.5) * (1. + 0.25 * (self.level - 1) as f32)
    }
    fn merge_radius(&self) -> f32 {
        tempo::court(50.) * (1. + 0.50 * (self.level - 1) as f32)
    }
    fn rim(&self) -> f32 {
        self.merge_radius() * (1.4 - 0.05 * (self.level - 1) as f32)
    }
}
#[derive(Clone)]
struct Shade {
    p: V,
    age: f32,
    aim: f32,
    cast: f32,
    opened: bool,
}
#[derive(Clone)]
struct Ray {
    origin: Point,
    end: Point,
    t: f32,
    echo: bool,
}
#[derive(Clone, Default)]
struct Mark {
    count: u8,
    left: f32,
    immune: f32,
}
#[derive(Clone, Default)]
pub(super) struct Shadow {
    voids: Vec<Portal>,
    shades: Vec<Shade>,
    shade_limit: usize,
    phase_rift: bool,
    return_to: Option<(V, f32)>,
    duration_bonus: f32,
    rays: Vec<Ray>,
    marks: Vec<Mark>,
    pub(super) renew: Vec<f32>,
    shield: f32,
    hold: f32,
    phase: f32,
    bearing: V,
    spent: bool,
    pose: Option<(&'static str, f32, f32)>,
    selected: Option<usize>,
    eclipse: f32,
    laser: f32,
    pub(super) pops: usize,
    pub(super) teleports: usize,
    pub(super) phase_count: usize,
    pub(super) echoes: usize,
}
impl Shadow {
    pub(super) fn retire_target(&mut self, slot: usize) {
        if let Some(mark) = self.marks.get_mut(slot) {
            *mark = Mark::default();
        }
    }

    fn pose(&mut self, clip: &'static str, span: f32) {
        self.pose = Some((clip, 0., span))
    }
    fn void_levels(&self) -> u8 {
        self.voids
            .iter()
            .filter(|v| !v.temporary)
            .map(|v| v.level)
            .sum()
    }
    fn rift(&mut self, a: &mut Arena, p: V) {
        self.voids.push(Portal {
            p,
            level: 1,
            life: 4.,
            pull: 0.,
            spin: a.time,
            temporary: true,
            zapped: false,
        });
        a.fx.shock(p, 58., LILAC, 0.27);
    }
    fn feed(&mut self, a: &mut Arena, p: V, echo: bool) {
        let near = self
            .voids
            .iter()
            .enumerate()
            .filter(|(_, v)| !v.temporary && dist(v.p, p) <= v.merge_radius() + 4.)
            .min_by(|(_, x), (_, y)| dist(x.p, p).total_cmp(&dist(y.p, p)))
            .map(|(i, _)| i);
        if near.is_none() && echo {
            return;
        }
        // Move one level from the strongest other portal, oldest first on ties.
        // A single full-strength portal only refreshes its lifetime.
        if self.void_levels() >= VOID_LEVEL_BUDGET {
            if let Some((_, other)) = self
                .voids
                .iter_mut()
                .enumerate()
                .rev()
                .filter(|(i, v)| !v.temporary && Some(*i) != near)
                .max_by_key(|(_, v)| v.level)
            {
                other.level -= 1;
            }
        }
        if let Some(i) = near {
            let v = &mut self.voids[i];
            v.level = (v.level + 1).min(VOID_LEVEL_BUDGET);
            v.life = 25.;
            a.fx.shock(v.p, v.rim() * 1.75, LILAC, 0.22);
        } else {
            self.voids.push(Portal {
                p,
                level: 1,
                life: 25.,
                pull: 0.,
                spin: a.time,
                temporary: false,
                zapped: false,
            });
            a.fx.burst(pt(p, 3.), 14, VOID, 71.);
        }
        self.voids.retain(|v| v.level > 0)
    }
    fn pick(&self, a: &Arena) -> Option<usize> {
        self.voids
            .iter()
            .enumerate()
            .filter_map(|(i, v)| {
                let angle = dot(towards(a.p, v.p), a.aim);
                let d = dist(v.p, a.goal);
                let close = dist(v.p, a.p) < v.rim();
                (angle > 0.64 || d < 55. || close).then_some((i, d + (1. - angle) * 40.))
            })
            .min_by(|x, y| x.1.total_cmp(&y.1))
            .map(|(i, _)| i)
    }
    fn mark(&mut self, a: &mut Arena, i: usize, echo: bool) {
        let marks = &mut self.marks[i];
        if a.foes[i].structure || marks.immune > 0. {
            return;
        }
        let threshold = a.value(L) as u8;
        let f = &mut a.foes[i];
        if !echo {
            marks.count += 1;
            marks.left = 4.;
            if marks.count >= threshold {
                marks.count = 0;
                marks.left = 0.;
                marks.immune = 4.;
                f.stun = 1.8;
                f.tag("STUN", 1.8);
                f.chill = 0.;
                f.slow = 0.;
                let at = f.p;
                a.fx.shock(at, 42., LILAC, 0.31);
                if a.special(L) {
                    let j = a.nearest_enemy(at, 320., 1 << i).unwrap_or(i);
                    a.arc_to(at, j, 18., LILAC);
                }
                return;
            }
        }
        if marks.count > 0 {
            f.slow = 0.55 * marks.count as f32 / 6.;
            f.chill = 1.5;
            f.tag("VOID MARK", 1.5);
        }
    }
    fn fire(&mut self, a: &mut Arena) {
        if dist(a.p, a.goal) > 0.1 {
            a.aim = towards(a.p, a.goal)
        }
        a.aimed();
        a.start(L, 0.45, "VOID BEAM");
        self.pose("shadow-beam", 0.6 / 1.3);
        a.set("shadow-beam", 0.17);
        let limit = dist(a.p, a.goal).clamp(12., BEAM_RANGE);
        let first = a.first(a.p, a.aim, (limit + 2.).min(BEAM_RANGE), 3.);
        let end = if let Some(i) = first {
            a.hit(i, 6.5, LILAC);
            self.mark(a, i, false);
            a.foes[i].body(41.)
        } else {
            let at = a.reach(a.p, a.aim, limit, 2.);
            self.feed(a, at, false);
            pt(at, 2.)
        };
        let hand = a.socket(0);
        self.rays.push(Ray {
            origin: hand,
            end,
            t: 0.,
            echo: false,
        });
        a.fx.flash(hand, 23., LILAC);
        for index in 0..self.shades.len() {
            let shade = &mut self.shades[index];
            let at = shade.p;
            let d = towards(at, xy(end));
            let l = dist(at, xy(end));
            shade.aim = facing(d);
            shade.cast = 0.46;
            let max = l.min(tempo::SKILL_REACH);
            let stop = a.reach(at, d, max, 2.);
            let hit = a.first(at, d, max, 3.);
            let point = if let Some(i) = hit {
                a.strike(i, 3.25, VOID, Strike::touch(d).from(at));
                if !shade.opened && a.special(E) {
                    shade.opened = true;
                    self.rift(a, a.foes[i].p);
                }
                self.mark(a, i, true);
                a.foes[i].body(36.)
            } else {
                if first.is_none() && dist(stop, xy(end)) < 2. {
                    self.feed(a, stop, true);
                }
                pt(stop, 3.)
            };
            self.rays.push(Ray {
                origin: pt(at, 58.),
                end: point,
                t: 0.,
                echo: true,
            });
            self.echoes += 1;
        }
    }
    fn gravity(&mut self, a: &mut Arena) {
        for i in 0..self.voids.len() {
            let v = &self.voids[i];
            let skip = self
                .voids
                .iter()
                .any(|other| other.level > v.level && dist(v.p, other.p) < other.radius());
            self.voids[i].pull = if skip { 0. } else { PULL_WARNING + PULL_TIME };
        }
        a.start(C, a.value(C), "GRAVITY PULL");
        self.pose("shadow-pull", 0.58)
    }
    /// Live pull fields only. An overlapping weaker portal, an expired
    /// portal and one just detonated by the caster contribute no voice.
    pub(super) fn pulls(&self) -> impl Iterator<Item = (V, u8, f32)> + '_ {
        self.voids
            .iter()
            .filter(|v| v.pull > 0. && v.pull <= PULL_TIME)
            .map(|v| (v.p, v.level, v.pull))
    }
    fn detonate(&mut self, a: &mut Arena, id: usize) {
        let v = self.voids.remove(id);
        let over = (v.level - 1) as f32;
        let r = v.blast();
        a.start(B, 0.4, "VOID DETONATION");
        self.pose("shadow-blast", 0.45);
        self.renew.push(7.);
        self.pops += 1;
        let damage = 18. * (1. + over * 0.6) + std::mem::take(&mut a.relics.void_charge);
        if a.special(B) {
            a.blast(v.p, r, damage * 0.5, 0.6, LILAC);
        }
        a.splash(v.p, r, damage, 700. * (2. + 0.35 * over), LILAC, true);
        a.fx.shock(v.p, r, VOID, 0.29);
        a.fx.shock(v.p, r, LILAC, 0.17);
        a.fx.burst(pt(v.p, 22.), 34, LILAC, 2.45 * r);
        a.fx.debris("shard", pt(v.p, 2.), 12, VOID, 1.83 * r);
        a.fx.flash(pt(v.p, 20.), r, VOID);
        for i in 0..6 {
            let theta = i as f32 * TAU / 6.;
            a.fx.fade(
                a.fx.obj(
                    "shade",
                    pt(offset(v.p, polar(theta), r * 0.33), 7.),
                    1.08 + 0.13 * over,
                    theta,
                    WHITE,
                    0.89,
                ),
                0.01,
                pt(mul(polar(theta), r * 1.5), 158.),
                380.,
                4.,
                0.45,
            )
        }
    }
    fn portals(&mut self, a: &mut Arena) {
        for (i, v) in self.voids.iter_mut().enumerate() {
            dec(&mut v.life);
            let pulling = v.pull > 0.;
            dec(&mut v.pull);
            if pulling && v.pull == 0. && a.special(C) {
                a.grouped_blast(v.p, v.blast(), 20., 0., a.uses[C], 1);
            }
            let scale = v.rim() / 50. * smooth((25. - v.life + 0.07) / 0.19);
            let t = a.time - v.spin;
            let hot = Some(i) == self.selected;
            let alpha = sat(v.life * 2.);
            a.fx.piece("void", pt(v.p, 1.), scale, t * -2., WHITE, alpha);
            a.fx.piece(
                "sweep",
                pt(v.p, 3.),
                scale * 1.14,
                t * 3.,
                if hot { WHITE } else { LILAC },
                alpha,
            );
            if hot {
                a.fx.sight(v.p, v.rim() + 7., LILAC, -a.time * 1.45);
                a.fx.ring(v.p, v.blast(), VOID, 0.59);
            }
            for j in 0..v.level {
                let u = t * 2. + j as f32 * TAU / v.level as f32;
                a.fx.orb(
                    pt(offset(v.p, polar(u), v.rim() + 1.), 6. + u.cos() * 3.),
                    3.8,
                    LILAC,
                    alpha,
                )
            }
            if v.pull > 0. {
                let r = v.radius();
                let warning = v.pull > PULL_TIME;
                a.fx.ring(v.p, r, if warning { PINK } else { LILAC }, 0.77);
                for k in 0..4 {
                    let radius = r * (1. - (t * 1.37 + k as f32 * 0.25).fract());
                    a.fx.piece(
                        "sweep",
                        pt(v.p, 3. + k as f32 * 2.),
                        radius / 50.,
                        t * 7. + k as f32 * 1.6,
                        VOID,
                        0.68,
                    );
                }
                if !warning {
                    for j in 0..14 {
                        let phi = t * 3. + j as f32 * 2.39;
                        let radius = r * (1. - (t * 1.65 + j as f32 * 0.127).fract());
                        a.fx.streak(
                            pt(offset(v.p, polar(phi), radius), 4.),
                            pt(offset(v.p, polar(phi + 0.12), radius * 0.85), 12.),
                            1.8,
                            LILAC,
                            0.82,
                        )
                    }
                }
            }
        }
        for i in 0..a.foes.len() {
            if a.foes[i].structure || a.foes[i].ground_immune {
                continue;
            }
            let p = a.foes[i].p;
            let winner = self
                .voids
                .iter()
                .filter(|v| {
                    v.pull > 0.
                        && v.pull <= PULL_TIME
                        && dist(v.p, p) <= v.radius() + 15.
                        && a.clear(p, v.p)
                })
                .min_by(|x, y| {
                    y.level
                        .cmp(&x.level)
                        .then_with(|| dist(x.p, p).total_cmp(&dist(y.p, p)))
                });
            if let Some(v) = winner {
                let t = &mut a.foes[i];
                t.tag("GRAVITY", 0.13);
                t.p = a
                    .walls
                    .move_circle(
                        t.p,
                        mul(
                            towards(p, v.p),
                            dist(p, v.p).min(tempo::area(640. + v.level as f32 * 190.) * STEP),
                        ),
                        15.,
                        HEIGHT,
                    )
                    .pos;
            }
        }
        self.voids.retain(|v| v.life > 0.);
        self.selected = self.pick(a);
    }
    fn effects(&mut self, a: &mut Arena) {
        for (i, mark) in self.marks.iter_mut().take(a.foes.len()).enumerate() {
            if a.foes[i].p == duel::ABSENT {
                *mark = Mark::default();
                continue;
            }
            dec(&mut mark.left);
            dec(&mut mark.immune);
            if mark.left <= 0. {
                mark.count = 0
            }
            if mark.count > 0 && !a.foes[i].hidden {
                for j in 0..mark.count {
                    let angle = j as f32 * TAU / 6. + a.time;
                    a.fx.orb(
                        pt(offset(a.foes[i].p, polar(angle), 20.), 72.),
                        3.,
                        LILAC,
                        1.,
                    )
                }
            }
        }
        self.shades.retain_mut(|s| {
            s.age += STEP;
            dec(&mut s.cast);
            let (id, t) = if s.cast > 0. {
                ("shadow-beam", 1. - s.cast / 0.46)
            } else {
                ("shadow-idle", (s.age / 2.36).fract())
            };
            let mut ghost =
                a.fx.pose(id, t, pt(s.p, 6. + 2. * (s.age * 3.).sin()), s.aim, 1.);
            ghost.tint = LILAC;
            ghost.opacity = 0.65 * sat((10. - s.age) * 3.);
            a.fx.still.push(ghost);
            a.fx.piece("seal", pt(s.p, 1.), 0.44, -s.age, LILAC, 0.72);
            s.age < 10.
        });
        self.rays.retain_mut(|b| {
            b.t += STEP;
            let fade = 1. - smooth((b.t - 0.065) / 0.145);
            // The trace resolves on the input tick. Light up its whole
            // path immediately and send the bright pulse down that path.
            let head = mix3(b.origin, b.end, sat(b.t / 0.065));
            a.fx.streak(
                b.origin,
                b.end,
                if b.echo { 5. } else { 10. },
                VOID,
                fade * 0.9,
            );
            a.fx.streak(raise(b.origin, 3.), raise(b.end, 3.), 3.3, LILAC, fade);
            a.fx.star(head, 23., LILAC, fade);
            b.t < 0.21
        });
        dec(&mut self.shield);
        if self.shield == 0. {
            a.shield = 0.
        }
        if a.shield > 0. {
            let p = a.chest();
            a.fx.piece("halo", raise(p, -49.), 1.58, a.time, VOID, 0.21);
            a.fx.rim(p, 47., a.time, 0.87, LILAC, 0.95);
            a.fx.rim(p, 47., -a.time, 1.92, VOID, 0.97);
            a.meter("VOID SHIELD", a.shield_fraction());
        }
    }
    fn jet(a: &mut Arena, start: Point, end: Point) {
        let length = dist(xy(start), xy(end)).hypot(start[2] - end[2]);
        let across = side(towards(xy(start), xy(end)));
        let wave = 0.5 + 0.5 * (a.time * 19.).sin();
        a.fx.streak(start, end, LASER_WIDTH * (1.8 + wave * 0.25), VOID, 0.56);
        a.fx.streak(raise(start, 5.), raise(end, 5.), LASER_WIDTH, LILAC, 1.);
        a.fx.streak(raise(start, 9.), raise(end, 9.), 3.8, WHITE, 0.96);
        // Two moving streams and the impact flare use the clipped endpoint.
        // Keep the density bounded even when firing across the entire court.
        let count = (length / 26.).ceil().clamp(7., 27.) as usize;
        for sign in [-1., 1.] {
            let strand = |u: f32| {
                let center = mix3(start, end, u);
                let theta = u * 13. - a.time * 16.;
                let r = sign * (9. + (u * PI).sin() * 8.);
                pt(
                    offset(xy(center), across, theta.cos() * r),
                    center[2] + r * theta.sin(),
                )
            };
            for n in 0..count {
                let t = (n as f32 + (a.time * 9.).fract()) / count as f32;
                let next = (t + 0.81 / count as f32).min(1.);
                a.fx.streak(strand(t), strand(next), 2.8, LILAC, 0.77);
                if n % 4 == 0 {
                    a.fx.orb(strand(t), 4.1, WHITE, 0.95);
                }
            }
        }
        a.fx.star(start, 42. + 10. * wave, LILAC, 1.);
        a.fx.glow(start, VOID, 1.23);
        a.fx.rim(end, 23. + 9. * wave, a.time * 3., 1.24, LILAC, 0.95);
        a.fx.star(end, 35., WHITE, 0.85);
        a.fx.burst(end, 1, VOID, 184.);
    }

    fn eclipse(&mut self, a: &mut Arena) {
        let elapsed = ECLIPSE_DURATION + self.duration_bonus - self.eclipse;
        let t = smooth((elapsed - 0.64) / 2.3) * smooth(self.eclipse / 0.32);
        a.scale = 1. + 2. * t;
        let rising = elapsed < ECLIPSE_RISE;
        if rising {
            a.reduction = 0.50;
            a.meter("ARMOR 50%", elapsed / ECLIPSE_RISE);
        } else {
            a.reduction = 0.70;
            a.meter("ARMOR 30%", self.eclipse / a.value(R));
        }
        dec(&mut self.eclipse);
        a.fx.piece("void", pt(a.p, 1.), 1. + 1.36 * t, -a.time, WHITE, 0.86);
        a.fx.piece("seal", pt(a.p, 2.), 1. + 1.64 * t, a.time, LILAC, 0.9);
        // The throw owns the body's motion and pose. Eclipse keeps its
        // original deadline, size and armor, but the laser cannot fire.
        if a.tumbling() {
            dec(&mut self.laser);
            return;
        }
        if rising {
            let u = sat(elapsed / ECLIPSE_RISE);
            a.set("shadow-rise", u);
            a.z = 170.
                * if u < 0.32 {
                    smooth(u / 0.32)
                } else if u < 0.84 {
                    1.
                } else {
                    1. - ((u - 0.84) / 0.16).powi(2)
                };
            let orbit = a.chest();
            a.fx.rim(orbit, 34. + 49. * t, a.time, 1.27, LILAC, 0.95);
            for j in 0..3 {
                let angle = a.time * 2.64 + j as f32 * TAU / 3.;
                let v = a.z * (0.46 + 0.18 * (angle * 2.).cos());
                let radius = 23. + 26. * a.scale;
                let p = offset(a.p, polar(angle), radius);
                let to = offset(a.p, polar(angle + 0.52), radius * 0.94);
                a.fx.streak(pt(p, v), pt(to, v + 17.), 5., VOID, 0.84);
                a.fx.star(pt(to, v + 17.), 9. + 11. * t, LILAC, 0.95)
            }
            if pulse(a.time, 0.03) {
                a.fx.burst(pt(a.p, 5.), 4, LILAC, 217.)
            }
        } else {
            a.z = 0.;
            if cross_at(elapsed, ECLIPSE_RISE) {
                a.fx.shock(a.p, 195., VOID, 0.31);
                a.fx.shock(a.p, 146., LILAC, 0.22);
                a.fx.debris("shard", a.feet(), 22, LILAC, 268.);
                a.fx.flash(a.feet(), 94., VOID)
            }
            a.walk(0.84, true);
            if a.buttons.fire || a.buttons.tap[L] {
                a.aimed();
                a.set("shadow-laser", 0.42 + 0.14 * (a.time * 3.).sin());
                let start = mix3(a.socket(0), a.socket(1), 0.5);
                // Only terrain clips the ray. Its first contact blooms into
                // a disc, while the rest of the beam can still hit a back row.
                let end = a.reach(a.p, a.aim, LASER_RANGE, 3.);
                let span = dist(a.p, end);
                let center = a.first(a.p, a.aim, span, LASER_WIDTH).map_or(end, |i| {
                    let along = dot(sub(a.foes[i].p, a.p), a.aim).clamp(0., span);
                    offset(a.p, a.aim, along)
                });
                let q = pt(end, 28.);
                Self::jet(a, start, q);
                if a.special(R) {
                    for v in &mut self.voids {
                        if !v.zapped && near_segment(a.p, end, v.p) <= LASER_WIDTH + v.rim() {
                            if let Some(i) = a.nearest_enemy(v.p, LASER_RANGE, 0) {
                                v.zapped = true;
                                a.arc_to(v.p, i, 20., LILAC);
                            }
                        }
                    }
                }
                a.fx.streak(pt(a.p, 4.), pt(end, 4.), LASER_WIDTH * 2., VOID, 0.31);
                a.fx.rim(pt(center, 5.), LASER_BLAST, a.time * 2.8, 0.12, LILAC, 0.81);
                if self.laser <= 0. {
                    a.fx.shock(center, LASER_BLAST, VOID, 0.18);
                    for i in 0..a.foes.len() {
                        let p = a.foes[i].p;
                        if dist(a.p, p) > LASER_RANGE + 0.001 {
                            continue;
                        }
                        let beam = near_segment(a.p, end, p) <= 15. + LASER_WIDTH;
                        let splash = dist(center, p) <= LASER_BLAST + 15. && a.clear(center, p);
                        if (beam || splash) && a.clear(a.p, p) {
                            a.strike(i, 3., LILAC, Strike::touch(a.aim));
                            a.fx.flash(a.foes[i].body(47.), 27., VOID)
                        }
                    }
                    self.laser = 0.1;
                }
            }
            if len(a.vel) > 61. && pulse(a.time, 0.07) {
                a.trail(VOID, 0.30, 0.39);
            }
        }
        dec(&mut self.laser);
    }
    pub(super) fn interrupt(&mut self) {
        // Grabs and knockdowns interrupt actions while Eclipse keeps ticking.
        self.phase = 0.;
        self.hold = 0.;
        self.pose = None;
    }
    pub(super) fn end_eclipse(&mut self) {
        self.eclipse = 0.;
        self.laser = 0.;
    }
    pub(super) fn finish_phase(&mut self, a: &mut Arena) {
        if self.spent {
            a.cd[JUMP] = PHASE_COOLDOWN;
            a.total[JUMP] = PHASE_COOLDOWN;
            self.spent = false;
            self.hold = 0.;
            self.phase = 0.;
        }
    }
    pub(super) fn step(&mut self, a: &mut Arena) {
        self.marks.resize_with(a.foes.len(), Mark::default);
        self.renew.retain_mut(|t| {
            dec(t);
            *t > 0.
        });
        if self.renew.len() >= a.value(B) as usize && a.cd[B] <= self.renew[0] {
            a.cd[B] = self.renew[0];
            a.total[B] = 7.
        }
        self.shade_limit = a.value(E) as usize;
        self.move_and_cast(a);
        if self.phase_rift && self.phase <= 0. {
            self.phase_rift = false;
            self.rift(a, a.p);
        }
        // Settle on the landing tick, even during Phase or Eclipse. The next
        // input can change heroes or jump again before we get another step.
        if a.z <= 0. {
            self.finish_phase(a);
        }
        self.portals(a);
        self.effects(a);
        if !a.tumbling() {
            a.charges[B] = Some(a.value(B) as usize - self.renew.len());
        }
    }
    fn move_and_cast(&mut self, a: &mut Arena) {
        if a.tumbling() {
            if self.eclipse > 0. {
                self.eclipse(a);
            }
            return;
        }
        self.selected = self.pick(a);
        if a.want(R) && self.eclipse <= 0. {
            a.start(R, 40., "ECLIPSE");
            self.duration_bonus = a.value(R) - 12.;
            self.eclipse = ECLIPSE_DURATION + self.duration_bonus;
            self.phase = 0.;
            a.vz = 0.;
            a.vel = O;
            self.pose = None
        }
        if self.eclipse > 0. {
            self.eclipse(a)
        } else {
            if a.buttons.tap[JUMP] && a.z <= 0. {
                let charged =
                    !a.basic_jump_only && self.voids.iter().any(|v| dist(a.p, v.p) < v.rim() + 13.);
                a.jump(if charged { 408. } else { 281. });
                a.uses[JUMP] += 1;
            }
            if a.buttons.space && a.z > 0. {
                self.hold += STEP
            } else {
                self.hold = 0.
            }
            if !self.spent && a.ready(JUMP) && self.hold >= 0.18 {
                self.phase = a.value(JUMP);
                self.phase_rift = a.special(JUMP);
                self.bearing = a.steer();
                self.phase_count += 1;
                self.spent = true;
                a.say("PHASE")
            }
            if !a.buttons.space {
                self.phase = 0.
            }
            if a.buttons.tap[SHIFT] && self.can_return(a) {
                let (p, _) = self.return_to.take().unwrap();
                a.fx.flash(a.chest(), 45., VOID);
                a.p = a.walls.push_out(p, 10., HEIGHT);
                a.land_now();
                a.vel = O;
                self.phase = 0.;
                self.teleports += 1;
                a.fx.flash(a.chest(), 57., LILAC);
            } else if a.want(SHIFT) {
                if let Some(i) = self.selected {
                    if a.special(SHIFT) {
                        self.return_to = Some((a.p, a.time + 2.));
                    }
                    let to = self.voids[i].p;
                    let from = a.chest();
                    a.trail(LILAC, 0.64, 0.24);
                    a.p = a.walls.push_out(to, 10., HEIGHT);
                    a.land_now();
                    a.vel = O;
                    self.phase = 0.;
                    self.teleports += 1;
                    a.fx.flash(from, 45., VOID);
                    a.fx.flash(a.chest(), 57., LILAC);
                    a.start(SHIFT, a.value(SHIFT), "VOID STEP")
                } else {
                    a.reject_cast("AIM AT A VOID")
                }
            }
            if self.phase > 0. {
                a.immune = true;
                a.crossing = true;
                a.alpha = 0.29;
                a.tint = LILAC;
                a.set("shadow-phase", (a.time * 0.8).fract());
                // A fixed lock should not turn us around each time we
                // pass the dummy. WASD still allows steering mid-phase.
                if a.mv != O || a.target.is_none() {
                    self.bearing = a.steer();
                }
                let d = self.bearing;
                a.face(d);
                let u = smooth((a.value(JUMP) - self.phase) / 0.065);
                let speed = RUN + (PHASE_SPEED - RUN) * u;
                a.move_by(mul(d, speed * STEP));
                a.vel = mul(d, RUN);
                a.fall(if a.vz < 0. { G * 0.46 } else { G });
                if pulse(a.time, 0.042) {
                    a.trail(VOID, 0.58, 0.29)
                }
                a.fx.piece("shade", raise(a.chest(), -19.), 0.97, a.yaw, VOID, 0.72);
                for sign in [-1., 1.] {
                    let from = offset(a.p, side(d), sign * 11.);
                    let tail = offset(from, d, -speed * 0.132);
                    a.fx.streak(pt(from, a.z + 41.), pt(tail, a.z + 27.), 3.8, LILAC, 0.64);
                }
                a.meter("PHASE", self.phase / a.value(JUMP));
                dec(&mut self.phase);
            } else {
                a.walk(1., true);
                a.fall(if a.vz < 0. { G * 0.46 } else { G });
                if a.want(Q) {
                    self.shield = 4.;
                    a.shield = a.level_bonus.apply(a.value(Q));
                    a.start(Q, 12., "VOID SHIELD");
                    self.pose("shadow-ward", 0.68)
                } else if a.want(E) {
                    self.shades.clear();
                    for k in 0..self.shade_limit {
                        let p = match k {
                            0 => a.p,
                            1 => a.reach(a.p, side(a.aim), 64., 8.),
                            _ => a.reach(a.p, mul(side(a.aim), -1.), 64., 8.),
                        };
                        self.shades.push(Shade {
                            p,
                            age: 0.,
                            aim: facing(a.aim),
                            cast: 0.,
                            opened: false,
                        });
                    }
                    a.start(E, 6., "MIRROR SHADE");
                    self.pose("shadow-echo", 0.46);
                    a.fx.burst(a.chest(), 21, VOID, 111.);
                } else if a.want(B) {
                    if let Some(i) = self.selected {
                        self.detonate(a, i)
                    } else {
                        a.reject_cast("AIM AT A VOID")
                    }
                } else if a.want(C) {
                    if self.voids.is_empty() {
                        a.reject_cast("PLACE A VOID")
                    } else {
                        self.gravity(a)
                    }
                } else if (a.buttons.fire || a.buttons.tap[L]) && a.ready(L) {
                    self.fire(a)
                }
                if let Some((id, t, span)) = self.pose {
                    a.aimed();
                    a.set(id, t / span);
                    self.pose = (t + STEP < span).then_some((id, t + STEP, span));
                }
                if a.z == 0. {
                    a.fx.ring(a.p, 14., VOID, 0.67)
                }
            }
        }
    }
    pub(super) fn can_return(&self, a: &Arena) -> bool {
        self.return_to.is_some_and(|(_, until)| a.time <= until)
    }
    pub(super) fn info(&self) -> String {
        let levels = self.void_levels();
        let shade = self.shades.len();
        format!(
            "VOID {levels}/{VOID_LEVEL_BUDGET}  SHADE {shade}/{}",
            self.shade_limit.max(1)
        )
    }
    pub(super) fn eclipse_active(&self) -> bool {
        self.eclipse > 0.
    }
    pub(super) fn dark(&self) -> f32 {
        smooth((ECLIPSE_DURATION + self.duration_bonus - self.eclipse) / 2.) * sat(self.eclipse)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{art, start};
    use susuki::{assets::Solid, collide::Collider};

    #[test]
    fn void_levels_transfer_between_portals_even_for_a_shade_echo() {
        let (mut scene, mut f) = start();
        f.select(&mut scene, art(), Abaraku, true);
        let a = &mut f.roster.a;
        let shadow = &mut f.roster.voids;
        let other = add(HOME, [150., 0.]);
        for _ in 0..5 {
            shadow.feed(a, HOME, false);
        }
        assert_eq!(shadow.void_levels(), 4);
        shadow.feed(a, other, true);
        assert_eq!(shadow.voids.len(), 1);
        shadow.feed(a, other, false);
        assert_eq!([shadow.voids[0].level, shadow.voids[1].level], [3, 1]);
        shadow.feed(a, other, true);
        assert_eq!([shadow.voids[0].level, shadow.voids[1].level], [2, 2]);
        shadow.feed(a, other, false);
        shadow.feed(a, other, true);
        assert_eq!(shadow.voids.len(), 1);
        assert_eq!(shadow.voids[0].p, other);
        assert_eq!(shadow.void_levels(), 4);
    }

    #[test]
    fn shade_and_eclipse_measure_skill_reach_from_their_own_origins() {
        for (gap, in_range) in [(675., true), (676., false)] {
            let (mut scene, mut f) = start();
            f.select(&mut scene, art(), Abaraku, true);
            let a = &mut f.roster.a;
            let shadow = &mut f.roster.voids;
            a.p = HOME;
            a.aim = [1., 0.];
            a.goal = add(HOME, [gap, 0.]);
            a.foes.truncate(1);
            a.foes[0].p = a.goal;
            a.buttons.tap[E] = true;
            shadow.step(a);

            // Leave the shade behind and fire from the basic beam's limit.
            a.p = add(HOME, [gap - 450., 0.]);
            a.buttons.tap[E] = false;
            a.buttons.fire = true;
            shadow.step(a);
            assert_eq!(a.foes[0].damage, if in_range { 9.75 } else { 6.5 });

            a.p = HOME;
            shadow.eclipse = 11.9;
            shadow.eclipse(a);
            assert_eq!(a.foes[0].latest, if in_range { 3. } else { 6.5 });
        }
    }

    #[test]
    fn practice_eclipse_expires_on_time_even_mid_throw() {
        let (mut scene, mut f) = start();
        f.select(&mut scene, art(), Abaraku, true);
        let mut keys = Keys {
            secondary: true,
            ..Default::default()
        };
        for _ in 0..1800 {
            f.update(&mut scene, art(), &keys, 0., STEP);
            keys.secondary = false;
        }
        assert_eq!(f.roster.a.scale, 3.);
        let dir = [1., 0.];
        f.roster.a.react(14., Strike::blow(dir, 3, 0., 1200.), dir);
        f.interrupt_launch();
        for _ in 0..55 {
            f.update(&mut scene, art(), &keys, 0., STEP);
        }
        assert!(f.roster.tumbling());
        assert_eq!(f.roster.voids.eclipse, 0.);
        assert_eq!(f.roster.a.scale, 1.);
        assert_eq!(f.roster.a.reduction, 1.);
    }

    #[test]
    fn eclipse_blast_and_piercing_ray_stack_neither_damage_nor_hits_through_cover() {
        let (mut scene, mut f) = start();
        f.select(&mut scene, art(), Abaraku, true);
        let a = &mut f.roster.a;
        a.p = HOME;
        a.aim = [1., 0.];
        a.buttons.fire = true;
        a.walls = World::new(vec![Collider::new(
            Solid::Box([8., 160.]),
            add(HOME, [414., 0.]),
            0.,
            1.,
            [0., 480.],
            1,
        )]);
        // One on the centre of the explosion, one off-axis, one behind the
        // front row, one in cover and one beyond the splash radius.
        a.foes = [
            [164., 0.],
            [164., 79.],
            [324., 8.],
            [457., 0.],
            [164., 115.],
        ]
        .map(|v| Dummy {
            p: add(HOME, v),
            ..Default::default()
        })
        .to_vec();
        let shadow = &mut f.roster.voids;
        shadow.eclipse = 14.9;
        shadow.eclipse(a);
        assert_eq!(a.reduction, 0.5);
        assert!(a.foes.iter().all(|d| d.damage == 0.));
        shadow.eclipse = 11.9;
        shadow.eclipse(a);
        assert_eq!(a.reduction, 0.7);
        assert_eq!(
            a.foes.iter().map(|d| d.damage as i32).collect::<Vec<_>>(),
            [3, 3, 3, 0, 0]
        );
        assert_eq!(
            a.foes.iter().map(|d| d.hit_count).collect::<Vec<_>>(),
            [1, 1, 1, 0, 0]
        );
    }
}
