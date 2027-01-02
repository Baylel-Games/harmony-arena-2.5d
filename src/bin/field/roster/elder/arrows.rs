use super::*;
use susuki::{assets::Solid, collide::Collider};

const KINDS: [&str; 4] = ["grove-stone", "grove-moss", "grove-fruit", "grove-spear"];
const COLORS: [Tint; 4] = [[231, 183, 118], LEAF, THORN, SAP];
const BRANCHES: usize = 9;
const ORDER: [usize; BRANCHES] = [4, 3, 5, 2, 6, 1, 7, 0, 8];
const ARC: f32 = 115. * PI / 180.;
pub(in crate::roster) const BARK: usize = usize::MAX - 2;

// Only the trunk between the source and the victim can screen a hit.
// Neither the canopy nor the empty arc between spent branches is cover.
fn screens(branch: &Collider, from: V, to: V) -> bool {
    let ray = sub(to, from);
    let along = dot(sub(branch.pos, from), ray);
    let length2 = dot(ray, ray);
    along > 0. && along < length2 && branch.distance(offset(from, ray, along / length2)) <= 0.
}

impl Arena {
    pub(in crate::roster) fn branch_cover(&self, from: V, to: V) -> bool {
        // Growth::sync appends only hostile trunks from the current snapshot.
        self.walls
            .colliders
            .iter()
            .rev()
            .take_while(|c| c.tag == BARK)
            .any(|c| screens(c, from, to))
    }
}

#[derive(Clone)]
pub(super) struct Wall {
    age: f32,
    base: V,
    axis: f32,
    mask: u16,
}
impl Wall {
    fn slot(&self, i: usize) -> (V, f32) {
        let yaw = self.axis + ARC * (i as f32 / (BRANCHES - 1) as f32 - 0.5);
        (offset(self.base, polar(yaw), tempo::body(230.)), yaw)
    }
    fn height(&self, i: usize) -> f32 {
        if self.mask & (1 << i) == 0 {
            return 0.;
        }
        let since = self.age - (i as f32 - 4.).abs() * 0.06;
        smooth(since / 0.25) * smooth((8.5 - self.age) / 0.24)
    }
}
#[derive(Clone)]
pub(super) struct Seed {
    origin: V,
    range: f32,
    from: Point,
    to: Point,
    age: f32,
    time: f32,
    kind: usize,
    thorns: u8,
}

#[derive(Clone, Copy, Default)]
pub(in crate::roster) struct Parasite {
    left: f32,
    moving: bool,
    warning: Option<(V, f32)>,
}
impl Parasite {
    pub(in crate::roster) fn digest(&self, add: &mut impl FnMut(u32)) {
        add((self.left * 120.).round() as u32);
        add(self.moving as u32);
        if let Some((p, t)) = self.warning {
            for x in p {
                add((x * 16.).round() as i32 as u32);
            }
            add((t * 120.).round() as u32);
        }
    }
    pub(in crate::roster) fn apply() -> Self {
        Self {
            left: 4.,
            ..Default::default()
        }
    }
    fn tick(mut self, a: &mut Arena, i: usize) -> Self {
        if self.left <= 0. && self.warning.is_none() {
            return self;
        }
        let t = a.foes[i];
        if t.p == duel::ABSENT || t.structure {
            return Self::default();
        }
        if self.warning.is_none() {
            dec(&mut self.left);
            if self.moving && !t.moving_fast && !t.hidden {
                self.warning = Some((t.p, 0.35));
            }
            self.moving = t.moving_fast || (self.moving && t.hidden);
            if !t.hidden {
                let p = t.body(80.);
                a.fx.piece("grove-fruit", p, 0.39, a.time * 2.4, WHITE, 1.);
                a.fx.glow(raise(p, 6.), THORN, 0.36);
            }
        }
        if let Some((at, mut time)) = self.warning {
            dec(&mut time);
            let radius = tempo::body(120.);
            a.fx.sight(at, radius, THORN, a.time);
            a.fx.ring(at, radius * (1. - time / 0.35), SAP, 0.9);
            if time <= 0. {
                if !t.hidden && dist(t.p, at) <= radius && t.z < 60. && a.clear(at, t.p) {
                    a.strike(i, 15., THORN, Strike::touch(sub(t.p, a.p)).from(at));
                    let t = &mut a.foes[i];
                    t.net = t.net.max(0.75);
                    t.tag("ROOTED", 0.75);
                }
                spikes(a, at, radius, THORN);
                return Self::default();
            }
            self.warning = Some((at, time));
        }
        self
    }
}
pub(super) fn spikes(a: &mut Arena, p: V, r: f32, c: Tint) {
    for k in 0..7 {
        let angle = k as f32 * TAU / 7.;
        let q = offset(p, polar(angle), r * 0.69);
        let thorn = a.fx.obj(
            "grove-thorn",
            pt(q, 0.),
            0.41 + 0.12 * (k % 2) as f32,
            angle,
            WHITE,
            1.,
        );
        a.fx.fade(thorn, 0.35, [0., 0., 40.], 220., 0., 0.38);
    }
    a.fx.shock(p, r, c, 0.24);
    a.fx.burst(pt(p, 15.), 9, c, 110.);
}
impl Grove {
    pub(super) fn digest_wall(&self, add: &mut impl FnMut(u32)) {
        add(self.wall.as_ref().map_or(0, |w| w.mask as u32));
        if let Some(w) = &self.wall {
            for x in [w.age, w.axis, w.base[0], w.base[1]] {
                add((x * 120.).round() as i32 as u32);
            }
        }
        for shot in &self.shots {
            add(shot.kind as u32);
            for x in shot
                .origin
                .into_iter()
                .chain(shot.from)
                .chain(shot.to)
                .chain([shot.age])
            {
                add((x * 120.).round() as i32 as u32);
            }
        }
    }
    pub(in crate::roster) fn obstacles(&self) -> impl Iterator<Item = Collider> + '_ {
        self.wall.iter().flat_map(|w| {
            (0..BRANCHES).filter_map(move |i| {
                let (p, _) = w.slot(i);
                (w.height(i) >= 0.31)
                    .then(|| Collider::new(Solid::Round(11.7), p, 0., 1., [0., 86.], BARK))
            })
        })
    }
    // Practice bolts have no enemy Arena from which to read hostile terrain.
    pub(in crate::roster) fn covers(&self, from: V, to: V) -> bool {
        self.obstacles().any(|c| screens(&c, from, to))
    }
    pub(in crate::roster) fn branches(&self) -> usize {
        self.wall
            .as_ref()
            .map_or(0, |w| w.mask.count_ones() as usize)
    }
    pub(super) fn plan_wall(&self, a: &mut Arena) {
        let w = Wall {
            age: 0.,
            base: a.p,
            axis: a.yaw,
            mask: 0,
        };
        for i in 0..BRANCHES {
            let (p, yaw) = w.slot(i);
            if a.free(p, 11.) {
                a.fx.piece("grove-leaf", pt(p, 1.), 0.7, yaw, WHITE, 0.9);
            }
        }
    }
    pub(in crate::roster) fn block_shot(&mut self, from: V, to: V, thorns: bool) -> bool {
        if !self.covers(from, to) {
            return false;
        }
        if thorns {
            self.thorns = (self.thorns + 1).min(5);
        }
        true
    }
    pub(super) fn plant_wall(&mut self, a: &mut Arena) {
        let mut w = Wall {
            age: 0.,
            base: a.p,
            axis: a.yaw,
            mask: 0,
        };
        for i in 0..BRANCHES {
            let p = w.slot(i).0;
            if a.free(p, 11.) && a.clear(a.p, p) && !a.foes.iter().any(|t| dist(t.p, p) < 23.) {
                w.mask |= 1 << i;
            }
        }
        if w.mask == 0 {
            a.cd[B] = 0.;
            a.say("NEED OPEN GROUND");
        } else {
            self.wall = Some(w);
            a.upgrade_shield(B, 3.);
        }
    }
    fn wall_step(&mut self, a: &mut Arena) {
        let Some(w) = &mut self.wall else { return };
        w.age += STEP;
        for i in 0..BRANCHES {
            let growth = w.height(i);
            if growth <= 0. {
                continue;
            }
            let (p, yaw) = w.slot(i);
            if cross_at(w.age, 0.08 + (i as f32 - 4.).abs() * 0.06) {
                a.fx.burst(pt(p, 7.), 5, LEAF, 75.);
            }
            a.fx.piece("grove-branch", pt(p, 0.), growth, yaw, WHITE, 1.);
        }
        if w.age >= 8.5 || w.mask == 0 {
            self.wall = None;
        }
    }
    pub(super) fn arm_branch(&mut self, a: &mut Arena) -> Option<V> {
        let w = self.wall.as_mut()?;
        let i = ORDER.into_iter().find(|&i| w.height(i) > 0.3)?;
        w.mask &= !(1 << i);
        let base = w.slot(i).0;
        a.fx.burst(pt(base, 18.), 6, LEAF, 77.);
        Some(base)
    }
    pub(super) fn lift_branch(&self, a: &mut Arena, base: V, u: f32) {
        let hand = a.socket(1);
        let p = mix3(pt(base, 26.), raise(hand, 6.), smooth(u));
        let mut o = a.fx.obj("grove-spear", p, 0.75, a.yaw, WHITE, 1.);
        o.pitch = -(1. - u) * 1.44;
        o.tilt_at = 5.;
        a.fx.still.push(o);
    }
    pub(super) fn raise_seed(&self, a: &mut Arena, k: usize, u: f32) {
        let hand = a.socket(usize::from(k != 1));
        let start = pt(
            offset(a.p, side(a.aim), if k == 1 { 25. } else { -25. }),
            a.z + 5.,
        );
        let at = mix3(start, hand, smooth(u));
        a.fx.piece(
            KINDS[k],
            raise(at, -8.),
            0.76 * smooth(u * 2.),
            a.time * 7.,
            WHITE,
            1.,
        );
        a.fx.glow(at, COLORS[k], 0.5 * u);
    }
    pub(super) fn launch(&mut self, a: &mut Arena, k: usize) {
        let spear = k == 3;
        let hand = a.socket(usize::from(k != 1));
        let speed = if spear {
            tempo::court(4700.) * BRANCH_RATE
        } else {
            tempo::court(3442.5)
        };
        let range = if spear {
            tempo::SKILL_REACH
        } else {
            tempo::RANGED_REACH
        };
        let radius = if spear { 9. } else { 11.25 };
        let aim = a.first(a.p, a.aim, range, radius);
        let mut from = if a.clear(a.p, xy(hand)) && a.free(xy(hand), radius) {
            hand
        } else {
            a.chest()
        };
        // A very close foe can be behind the casting hand by the release frame.
        if aim.is_some_and(|i| dist(a.p, a.foes[i].p) < 65.) {
            from = a.chest();
        }
        let to = aim
            .map(|i| a.foes[i].body(34.))
            .unwrap_or_else(|| pt(offset(a.p, a.aim, range), 34.));
        if spear {
            a.fx.shock(xy(from), 16., SAP, 0.16);
        }
        let time = dist(xy(from), xy(to)).hypot(from[2] - to[2]).max(4.) / speed;
        self.shots.push(Seed {
            origin: a.p,
            range,
            from,
            to,
            age: 0.,
            time,
            kind: k,
            thorns: if spear {
                std::mem::take(&mut self.thorns)
            } else {
                0
            },
        });
        a.fx.flash(from, 12., COLORS[k]);
    }
    pub(super) fn arrows(&mut self, a: &mut Arena) {
        self.wall_step(a);
        for i in 0..a.foes.len() {
            a.foes[i].parasite = a.foes[i].parasite.tick(a, i);
        }
        self.shots.retain_mut(|s| {
            let prev = mix3(s.from, s.to, sat(s.age / s.time));
            s.age += STEP;
            let intended = mix3(s.from, s.to, sat(s.age / s.time));
            let k = s.kind;
            let radius = if k == 3 { 9. } else { 11.25 };
            let (p, hit, blocked) =
                a.trace_toward(prev, intended, radius, None, Some((s.origin, s.range)));
            let tint = COLORS[k];
            let angle = facing(sub(xy(s.to), xy(s.from)));
            if let Some(i) = hit {
                let strike = Strike::touch(sub(xy(p), xy(prev))).from(xy(prev));
                a.strike(i, [10., 10., 16. + a.value(L), 12.][k], tint, strike);
                for n in 0..s.thorns {
                    a.extra_hit(i, 6., 0.033 * f32::from(n + 1), THORN);
                }
                if k < 3
                    && a.special(L)
                    && (a.foes[i].parasite.left > 0. || a.foes[i].parasite.warning.is_some())
                {
                    a.foes[i].parasite = Parasite::default();
                    self.garden.sprout(a, a.foes[i].p);
                }
                if k == 2 && a.hero_target(i) {
                    // A defended hit must not replace the existing seed.
                    // Practice has no defender pass, so plant immediately.
                    if a.dueling {
                        a.foes[i].seed_hit = true;
                    } else {
                        a.foes[i].parasite = Parasite::apply();
                    }
                    a.foes[i].tag("PARASITE", 0.69);
                }
            }
            if blocked || hit.is_some() || s.age >= s.time {
                a.fx.flash(p, 14., tint);
                a.fx.debris("grove-leaf", p, 3, WHITE, 85.);
                return false;
            }
            a.fx.piece(
                KINDS[k],
                raise(p, -8.),
                if k == 3 { 0.8 } else { 0.87 },
                if k == 3 { angle } else { angle + s.age * 12. },
                WHITE,
                1.,
            );
            for n in 0..s.thorns {
                let v = polar(a.time * 6. + TAU * f32::from(n) / f32::from(s.thorns));
                a.fx.streak(
                    raise(prev, v[1] * 12.),
                    pt(
                        offset(xy(p), side(polar(angle)), v[0] * 12.),
                        p[2] + v[1] * 12.,
                    ),
                    2.,
                    THORN,
                    0.93,
                );
            }
            a.fx.streak(prev, p, 4., tint, 0.72);
            if pulse(s.age, 0.045) {
                a.fx.debris("grove-leaf", p, 1, WHITE, 43.);
            }
            true
        });
    }
}

#[test]
fn basic_throws_and_branch_spears_keep_their_own_reach_and_speed() {
    use crate::tests::{art, start};
    let (mut scene, mut f) = start();
    f.select(&mut scene, art(), Elder, true);
    let a = &mut f.roster.a;
    a.aim = [0., -1.];
    a.aimed();
    a.foes.clear();
    for (kind, expected, range) in [
        (0, tempo::court(3442.5), 450.),
        (1, tempo::court(3442.5), 450.),
        (2, tempo::court(3442.5), 450.),
        (3, 1269., 675.),
    ] {
        f.roster.grove.launch(a, kind);
        let shot = f.roster.grove.shots.pop().unwrap();
        let length = dist(xy(shot.from), xy(shot.to)).hypot(shot.from[2] - shot.to[2]);
        assert!((length / shot.time - expected).abs() < 0.01);
        assert!((dist(a.p, xy(shot.to)) - range).abs() < 0.01);
    }
}
