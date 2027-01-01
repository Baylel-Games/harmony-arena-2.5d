//! Local grappling trial. A fired claw travels to the first solid along
//! the aim ray. Once taut, integrate in polar coordinates about that pin.
use super::*;
use susuki::{assets::Solid, collide::Collider};
pub(super) const REACH_E: f32 = 380.;
pub(super) const SWING: usize = 10;
const CAST_SPEED: f32 = 1550.;
const TAP: f32 = 0.13;
const LIMIT: f32 = 2.15;
pub(super) const SLIDE: f32 = 0.42;
const ROX: usize = 0;
const TREE: usize = 1;

#[derive(Clone, Copy, Debug)]
pub(super) struct Pin {
    pub at: V,
    pub radius: f32,
    pub height: f32,
    pub object: usize,
}
const fn tree(x: f32, y: f32) -> Pin {
    Pin {
        at: [x, y],
        radius: 12.,
        height: 42.,
        object: TREE,
    }
}
const fn rock(x: f32, y: f32) -> Pin {
    Pin {
        at: [x, y],
        radius: 22.,
        height: 26.,
        object: ROX,
    }
}
pub(super) const TERRAIN: [Pin; 8] = [
    tree(1180., 847.),
    rock(817., 1138.),
    rock(813., 829.),
    tree(1195., 1175.),
    rock(1430., 1040.),
    tree(561., 982.),
    tree(991., 637.),
    rock(1010., 1375.),
];

pub(super) fn court() -> World {
    let props = TERRAIN
        .iter()
        .map(|p| Collider::new(Solid::Round(p.radius), p.at, 0., 1., [0., 85.], usize::MAX))
        .collect();
    meadow::court_bounds(props, PADS)
}
pub(super) fn pins() -> impl Iterator<Item = Pin> {
    PADS.into_iter()
        .map(|at| Pin {
            at,
            radius: meadow::TARGET_RADIUS,
            height: 33.,
            object: 2,
        })
        .chain(TERRAIN)
}
pub(super) fn pin(i: usize) -> Pin {
    pins().nth(i).unwrap()
}
fn plus(a: V, b: V) -> V {
    [a[0] + b[0], a[1] + b[1]]
}
fn mul(v: V, k: f32) -> V {
    [v[0] * k, v[1] * k]
}
fn dot(a: V, b: V) -> f32 {
    a[0] * b[0] + a[1] * b[1]
}
fn normal(v: V) -> V {
    mul(v, 1. / length(v).max(0.001))
}
fn perp(v: V) -> V {
    [-v[1], v[0]]
}
fn polar(a: f32) -> V {
    [-a.sin(), a.cos()]
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Hook {
    pub index: Option<usize>,
    pub target: V,
    pub flight: f32,
    pub time: f32,
    pub side: f32,
    pub angle: f32,
    pub speed: f32,
    pub hit: bool,
    pub reel: bool,
    // A tap is a short assisted swing. Holding E gives direct control.
    pub tap: bool,
    start_radius: f32,
}
impl Hook {
    pub fn travel(self) -> f32 {
        (self.time / self.flight).min(1.)
    }
    pub fn enemy(self) -> bool {
        self.index.is_some_and(|i| i < PADS.len())
    }
    pub fn tangent(self, pos: V) -> V {
        mul(perp(normal(delta(pos, self.target))), self.side)
    }
    fn momentum(self, pos: V) -> V {
        let speed = self
            .speed
            .min(9.2 * length(delta(pos, self.target)))
            .clamp(255., 620.);
        mul(self.tangent(pos), speed)
    }
    pub fn tip(self, from: V) -> V {
        let u = if self.index.is_none() && self.time > self.flight {
            (2. - self.time / self.flight).max(0.)
        } else {
            self.travel()
        };
        plus(from, mul(delta(self.target, from), u))
    }
}

impl Fighter {
    pub(super) fn latch(&self, yaw: f32) -> Option<usize> {
        let ray = polar(yaw);
        pins()
            .enumerate()
            .filter_map(|(i, p)| {
                if i < PADS.len() && self.pads[i].hp == 0 {
                    return None;
                }
                let d = delta(p.at, self.pos);
                let along = dot(d, ray);
                let off = dot(d, perp(ray)).abs();
                let r = p.radius + 7.;
                (along > 0. && length(d) <= REACH_E && off <= r)
                    .then(|| (i, along - (r * r - off * off).sqrt()))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i)
    }
    pub(super) fn fire(&mut self, yaw: f32, dir: V) {
        let index = self.latch(yaw);
        let target = index
            .map(|i| pin(i).at)
            .unwrap_or_else(|| plus(self.pos, mul(polar(yaw), REACH_E)));
        let radial = delta(self.pos, target);
        let tangent = perp(normal(radial));
        let bias = dot(dir, tangent);
        let side = if bias.abs() > 0.1 {
            bias.signum()
        } else if dot(self.glide, tangent) < -1. {
            -1.
        } else {
            1.
        };
        let r = length(radial);
        self.hook = Some(Hook {
            index,
            target,
            flight: (r / CAST_SPEED).max(0.067),
            time: 0.,
            side,
            angle: 0.,
            speed: length(self.glide).clamp(165., 535.),
            hit: false,
            reel: false,
            tap: false,
            start_radius: r,
        });
        self.rush = 0.;
        self.glide = [0.; 2];
        self.slide = 0.;
        self.buffered = 0.;
        self.phase = 0.;
        self.yaw = facing(delta(target, self.pos));
        self.clip = SWING + usize::from(side > 0.);
    }
    pub(super) fn sail(&mut self, world: &World, k: &Keys, dir: V, dt: f32) {
        let mut h = self.hook.take().unwrap();
        h.time += dt;
        if !k.hero.e_held && h.time - dt <= TAP.max(h.flight) {
            h.tap = true;
        }
        self.phase = (self.phase + dt / LENGTH[SWING]).fract();
        let age = h.time - h.flight;
        if age <= 0. {
            let side = dot(dir, perp(normal(delta(self.pos, h.target))));
            if side.abs() > 0.15 {
                h.side = side.signum();
                self.clip = SWING + usize::from(side > 0.);
            }
            self.hook = Some(h);
            return;
        }
        let Some(id) = h.index else {
            if h.time < h.flight * 2. {
                self.hook = Some(h);
            } else {
                self.land();
            }
            return;
        };
        let radial = delta(self.pos, h.target);
        let r = length(radial);
        let tangent = h.tangent(self.pos);
        let push = dot(dir, tangent);
        let release = if h.tap { h.angle >= PI } else { !k.hero.e_held };
        if release || age >= LIMIT || k.hero.attack_held || k.primary {
            self.launch(h);
            if k.hero.attack_held || k.primary {
                self.buffered = tempo::BUFFER_TIME;
            }
            return;
        }

        // Tightening the spool increases angular speed as well as launch
        // speed. Bound it at short radii so the player can still time a cut.
        h.reel = k.hero.guard_held || k.skills[2];
        let rest = if h.enemy() {
            61.
        } else {
            h.start_radius.clamp(78., 194.)
        };
        let dest = if h.reel {
            if h.enemy() {
                45.
            } else {
                56.
            }
        } else {
            rest
        };
        let speed = if h.reel {
            565.
        } else if h.enemy() {
            383.
        } else {
            452.
        };
        let step = dt.min(age);
        let accel = step * 1640.;
        h.speed += (speed + push * 106. - h.speed).clamp(-accel, accel);
        let nr = r + (dest - r).clamp(-step * 585., step * 210.);
        let da = (h.speed / ((nr + r) * 0.5)).min(9.2) * step;
        let (sn, cs) = (da * h.side).sin_cos();
        let rot = plus(mul(radial, cs), mul(perp(radial), sn));
        let next = plus(h.target, mul(rot, nr / r));
        let moved = world.move_circle(self.pos, delta(next, self.pos), 13., [0., 78.]);
        self.pos = moved.pos;
        self.yaw = facing(delta(h.target, self.pos));
        h.angle += da;
        // A body collision or the cord winding into another obstacle breaks
        // the tether. No snapping to the far side of a trunk.
        if length(delta(next, self.pos)) > 0.04 || self.latch(self.yaw) != Some(id) {
            self.land();
            return;
        }
        if h.enemy() && !h.hit && nr <= 83. && h.angle >= 0.72 {
            self.pads[id].take_hit(18);
            h.hit = true;
        }
        self.hook = Some(h);
    }
    fn land(&mut self) {
        self.clip = 0;
        self.phase = 0.;
        self.slide = 0.;
        self.glide = [0.; 2];
    }
    fn launch(&mut self, h: Hook) {
        self.glide = h.momentum(self.pos);
        self.slide = SLIDE;
        self.yaw = facing(self.glide);
        self.clip = DASH;
        self.phase = 0.25;
    }
    pub(super) fn coast(&mut self, world: &World, dir: V, dt: f32) {
        let weight = self.slide / SLIDE;
        let velocity = plus(mul(self.glide, weight), mul(dir, 252. * (1. - weight)));
        let moved = world.move_circle(self.pos, mul(velocity, dt), 13., [0., 78.]);
        self.pos = moved.pos;
        self.slide -= dt;
        self.phase = 0.25 + 0.74 * (1. - weight);
        if moved.hit.is_some() || self.slide <= 0. {
            self.land();
        }
    }
}

impl Practice {
    pub(super) fn draw_cable(&self, fx: &mut [[f32; 4]]) {
        fx[7..10].fill([0.; 4]);
        let a = &self.actor;
        if let Some(h) = a.hook {
            let forward = polar(a.yaw);
            let hand = plus(
                a.pos,
                plus(mul(forward, 21.), mul(perp(forward), -7. * h.side)),
            );
            let start = self.project(hand, 34. + a.height());
            let end = self.project(h.tip(a.pos), h.index.map_or(33., |i| pin(i).height));
            fx[7] = [start[0], start[1], end[0], end[1]];
            fx[8] = [
                if h.reel { 2. } else { 1. },
                h.time,
                h.travel(),
                if h.hit {
                    (1. - a.pads[h.index.unwrap()].age / 0.23).max(0.)
                } else {
                    0.
                },
            ];
            if h.travel() >= 1. && h.index.is_some() {
                let target = plus(a.pos, mul(h.momentum(a.pos), SLIDE * 0.5));
                let guide = self.project(target, 0.);
                fx[9] = [guide[0], guide[1], 1., 0.];
            }
        } else if self.mode == Mode::Practice {
            if let Some(i) = self
                .pointer
                .and_then(|p| self.aim(p))
                .and_then(|yaw| a.latch(yaw))
            {
                let p = pin(i);
                let [x, y] = self.project(p.at, p.height);
                fx[8] = [-1., x, y, 0.];
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn swing(at: V, side: V, reel: bool, frames: usize, fps: f32) -> Fighter {
        let mut a = Fighter::default();
        let world = court();
        let mut k = Keys::default();
        k.hero.e_held = true;
        k.hero.guard_held = reel;
        let aim = Some(facing(delta(at, a.pos)));
        for frame in 0..frames {
            k.skills[1] = frame == 0;
            k.mv = if frame == 0 { side } else { [0.; 2] };
            a.update(&world, &k, aim, 1. / fps);
        }
        a
    }

    #[test]
    fn either_bank_hits_just_once_even_after_a_full_turn() {
        for fps in [30, 60, 120] {
            for y in [-1., 1.] {
                let a = swing(PADS[0], [0., y], false, fps / 3, fps as f32);
                assert!((a.pos[1] - PADS[0][1]) * y > 35.);
                let a = swing(PADS[0], [0., y], false, fps * 3 / 2, fps as f32);
                assert!(a.hook.unwrap().angle > TAU);
                assert_eq!(a.pads.map(|p| p.hp), [HP - 18, HP]);
                assert_eq!(a.pads[0].hits, 1);
            }
        }
    }

    #[test]
    fn tree_reel_shortens_and_speeds_up_then_release_is_tangential() {
        let p = TERRAIN[0].at;
        let wide = swing(p, [0.; 2], false, 27, 60.);
        let mut tight = swing(p, [0.; 2], true, 27, 60.);
        assert!(length(delta(wide.pos, p)) > length(delta(tight.pos, p)) + 60.);
        assert!(tight.hook.unwrap().speed > wide.hook.unwrap().speed);
        let start = tight.pos;
        let world = court();
        tight.update(&world, &Keys::default(), None, STEP);
        assert!(tight.hook.is_none() && tight.slide > 0.);
        assert!(dot(normal(delta(start, p)), normal(tight.glide)).abs() < 0.001);
        for _ in 0..60 {
            tight.update(&world, &Keys::default(), None, 1. / 60.);
        }
        assert!(length(delta(start, tight.pos)) > 65.);
        assert_eq!(tight.slide, 0.);
        assert_eq!(tight.pads.map(|p| p.hits), [0, 0]);
    }

    #[test]
    fn tap_swings_halfway_then_coasts_and_can_be_reset() {
        let mut a = swing(PADS[0], [0.; 2], false, 1, 60.);
        let world = court();
        for _ in 0..100 {
            a.update(&world, &Keys::default(), None, 1. / 60.);
            if a.hook.is_none() {
                break;
            }
        }
        assert!(a.slide > 0. && a.pos[0] > PADS[0][0] + 55.);
        assert_eq!(a.pads[0].hits, 1);
        let mut k = Keys::default();
        k.hero.reset = true;
        a.update(&world, &k, None, STEP);
        assert_eq!((a.slide, a.pos, a.pads[0].hits), (0., HOME, 0));
    }

    #[test]
    fn claw_stops_at_first_live_pin_or_retracts_on_miss() {
        let mut a = Fighter::default();
        let yaw = facing(delta(TERRAIN[4].at, HOME));
        assert_eq!(a.latch(yaw), Some(0));
        a.pads[0].hp = 0;
        assert_eq!(a.latch(yaw), None); // boulder beyond reach
        a.pos = [1055., 1006.];
        assert_eq!(a.latch(yaw), Some(PADS.len() + 4));
        a.pads[0].hp = HP;
        assert_eq!(a.latch(yaw), Some(0));
        let miss = swing([1080., 1190.], [0.; 2], false, 40, 60.);
        assert!(miss.hook.is_none() && miss.slide == 0. && miss.pos == HOME);
    }

    #[test]
    fn collision_breaks_cable_and_stops_glide() {
        let rock = TERRAIN[1].at;
        let world = court();
        let mut a = Fighter::default();
        a.pos = plus(rock, [-50., 0.]);
        a.slide = SLIDE;
        a.glide = [600., 0.];
        for _ in 0..15 {
            a.update(&world, &Keys::default(), None, STEP);
        }
        assert!(a.pos[0] <= rock[0] - 34.9 && a.slide == 0.);
        // Swing towards a boulder next to the tree.
        let obstacle_at = plus(HOME, [16., -49.]);
        let obstacle = Collider::new(
            Solid::Round(15.),
            obstacle_at,
            0.,
            1.,
            [0., 85.],
            usize::MAX,
        );
        let wall = meadow::court_bounds(vec![obstacle], PADS);
        a = Fighter::default();
        a.fire(facing(delta(TERRAIN[0].at, HOME)), [0.; 2]);
        let mut k = Keys::default();
        k.hero.e_held = true;
        for _ in 0..50 {
            a.update(&wall, &k, None, STEP);
        }
        assert!(a.hook.is_none() && length(delta(a.pos, obstacle_at)) >= 27.9);
    }
}
