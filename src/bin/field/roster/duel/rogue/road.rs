//! Campaign architecture. A single north-up plan per room drives the floor,
//! collision bodies, minimap, enemy paths, openings and spawn checks.
use super::*;
use std::fmt::Write;
use std::sync::OnceLock;
mod chapter;
mod environment;
mod layouts;
pub(super) use environment::Environment;
// The same positions drive the floating lanterns and their water reflections.
pub(super) const LANTERNS: &[(f32, f32, f32)] = &[
    (403., 256., 0.93),
    (449., 295., 0.67),
    (532., 289., 0.86),
    (367., 524., 0.72),
    (421., 499., 0.98),
    (490., 503., 0.64),
    (922., 245., 0.71),
    (985., 226., 0.94),
    (954., 311., 0.91),
    (890., 345., 0.64),
    (896., 545., 0.66),
    (967., 569., 1.02),
    (1035., 553., 0.69),
];
pub(super) const WHISTLE: usize = 0;
pub(super) const STITCH: usize = 1;
pub(super) const HOLLOW: usize = 2;
pub(super) const WATCH: usize = 3;
pub(super) const DANCER: usize = 4;
pub(super) const MARSH: usize = 5;
pub(super) const LOOM: usize = 6;
pub(super) const CLOISTER: usize = 7;
pub(super) const BASTION: usize = 8;
pub(super) const KNELL: usize = 9;
pub(super) const COUNT: usize = KNELL + 1;
pub(super) fn has_gate(stage: usize) -> bool {
    stage < KNELL && stage != DANCER
}
pub(super) const SQUASH: f32 = 0.61;
pub(super) const DIAL_INNER: f32 = 192.;
pub(super) const DIAL_OUTER: f32 = 337.;
pub(super) const DIAL_HALF: f32 = 26.;
pub(super) const GATE: V = at(720., 144.);
pub(super) const TRAP: [V; 2] = [at(610., 414.), at(830., 414.)];
pub(super) const fn at(x: f32, y: f32) -> V {
    [HOME[0] + x - 720., HOME[1] + (y - 414.) / SQUASH]
}
pub(super) fn plan(p: V) -> V {
    [p[0] - HOME[0] + 720., (p[1] - HOME[1]) * SQUASH + 414.]
}

type Vertex = [i32; 2];
pub(super) struct Layout {
    pub stage: usize,
    pub scene: &'static str,
    pub place: &'static str,
    rim: &'static [Vertex],
    holes: &'static [&'static [Vertex]],
    pub entry: V,
    pub posts: &'static [(V, f32, bool)],
    pub edges: &'static [(f32, f32, f32)],
    first: &'static [V],
    pads: &'static [V],
}
pub(super) fn get(stage: usize) -> Option<&'static Layout> {
    layouts::PLANS.get(stage)
}
pub(super) fn preview(scene: &str) -> Option<&'static Layout> {
    layouts::PLANS.iter().find(|p| p.scene == scene)
}
fn edges(poly: &[Vertex]) -> impl Iterator<Item = (V, V)> + '_ {
    let v = poly.iter().map(|&[x, y]| at(x as f32, y as f32));
    v.clone().zip(v.cycle().skip(1))
}
fn inside(poly: &[Vertex], p: V) -> bool {
    edges(poly).fold(false, |odd, (a, b)| {
        odd ^ ((a[1] > p[1]) != (b[1] > p[1])
            && p[0] < a[0] + (p[1] - a[1]) * (b[0] - a[0]) / (b[1] - a[1]))
    })
}

// Susuki sweeps circles against a ledge at boot height. A high projectile
// can pass over a pool. Upright masonry has a real body at attack height.
const BANK: V = [0., 0.75];
const STONE: V = [0., 180.];
fn solid_box(a: V, b: V, z: V) -> Collider {
    Collider::new(
        Solid::Box(mul(sub(b, a), 0.5)),
        mix(a, b, 0.5),
        0.,
        1.,
        z,
        usize::MAX,
    )
}

impl Layout {
    // Centre a row of scenery on each span, aligned to the physical bank.
    // Always leave the north gate and southern stairs unobstructed.
    pub fn border(&self, spacing: f32, pad: f32, mut draw: impl FnMut(V, f32, f32)) {
        for (a, b) in edges(self.rim) {
            let axis = towards(a, b);
            let yaw = axis[1].atan2(axis[0]);
            let length = dist(a, b);
            let count = (length / spacing).round().max(1.) as usize;
            let unit = length / count as f32;
            for j in 0..count {
                let p = offset(a, axis, unit * (j as f32 + 0.5));
                if (p[0] - HOME[0]).abs() > 109. {
                    draw(offset(p, side(axis), pad), yaw, unit);
                }
            }
        }
    }

    pub fn within_rim(&self, p: V) -> bool {
        inside(self.rim, p)
    }
    pub fn land(&self, p: V) -> bool {
        self.within_rim(p) && !self.holes.iter().any(|poly| inside(poly, p))
    }
    pub fn world(&self) -> World {
        let mut list = Vec::new();
        for (shape, depth, z) in std::iter::once((self.rim, -6., STONE))
            .chain(self.holes.iter().map(|&poly| (poly, 10., BANK)))
        {
            for (a, b) in edges(shape) {
                let d = towards(a, b);
                let p = offset(mix(a, b, 0.5), [-d[1], d[0]], depth);
                list.push(Collider::new(
                    Solid::Box([dist(a, b) * 0.5 + 1., depth.abs() + 6.]),
                    p,
                    d[1].atan2(d[0]),
                    1.,
                    z,
                    usize::MAX,
                ));
            }
        }

        // Fill the convex interiors under the swept ledges. This also covers
        // discrete placement checks for a blink, an ice wall or a summon.
        for &poly in self.holes {
            let min = poly.iter().map(|p| p[1]).min().unwrap();
            let max = poly.iter().map(|p| p[1]).max().unwrap();
            for row in (min..max).step_by(7) {
                let h = (max - row).min(7) as f32 / SQUASH;
                let y = at(720., row as f32)[1];
                let span = |v: f32| {
                    let mut range = [f32::INFINITY, f32::NEG_INFINITY];
                    for (a, b) in edges(poly) {
                        if (a[1] > v) != (b[1] > v) {
                            let x = a[0] + (b[0] - a[0]) * ((v - a[1]) / (b[1] - a[1]));
                            range = [range[0].min(x), range[1].max(x)];
                        }
                    }
                    range
                };
                let (top, bottom) = (span(y + 0.001), span(y + h - 0.001));
                let (x0, x1) = (top[0].max(bottom[0]), top[1].min(bottom[1]));
                if x1 > x0 {
                    list.push(solid_box([x0, y], [x1, y + h], BANK));
                }
            }
        }
        for &(p, r, tall) in self.posts {
            list.push(Collider::new(
                Solid::Round(r),
                p,
                0.,
                1.,
                [0., if tall { 107. } else { 74. }],
                usize::MAX,
            ));
        }
        list.push(solid_box(at(615., 57.), at(830., 134.), STONE));

        for &(x, y, r) in self.edges {
            list.push(Collider::new(
                Solid::Round(r),
                at(x, y),
                0.,
                1.,
                [0., 54.],
                usize::MAX,
            ))
        }
        World::new(list)
    }

    fn terrain(&self) -> &'static World {
        static MAPS: [OnceLock<World>; COUNT] = [const { OnceLock::new() }; COUNT];
        MAPS[self.stage].get_or_init(|| self.world())
    }
    pub fn free(&self, p: V, r: f32) -> bool {
        self.land(p) && self.terrain().depth(p, r, HEIGHT) < 0.02
    }
    pub fn slide(&self, p: V, want: V, r: f32) -> V {
        let q = self.terrain().move_circle(p, sub(want, p), r, HEIGHT).pos;
        if self.land(q) {
            q
        } else {
            p
        }
    }
    // Keep an aerial attack's landing on a bank wide enough for the
    // attacker, even when the smaller player stands against a ledge.
    pub fn landing(&self, from: V, goal: V, r: f32) -> V {
        let q = self.terrain().push_out(goal, r + 0.5, HEIGHT);
        if self.free(q, r) {
            q
        } else {
            self.trace(from, goal, r)
        }
    }
    // Leave room for a player to stand on either side of the gold link.
    pub fn link(&self, p: V, second: bool) -> V {
        let sign = if second { 1. } else { -1. };
        let aim = [104. * sign, 42.];
        [
            aim,
            [aim[0], -51.],
            [sign * 36., -109.],
            [sign * 36., 109.],
            [-aim[0], 42.],
            [-aim[0], -51.],
        ]
        .into_iter()
        .map(|d| add(p, d))
        .find(|&q| self.free(q, 57.))
        .unwrap_or_else(|| self.landing(p, add(p, aim), 28.))
    }
    pub fn column(&self, p: V, r: f32) -> bool {
        self.posts
            .iter()
            .any(|&(a, rad, _)| dist(a, p) <= rad + r + 1.25)
    }
    // Trace an unbending attack. Use the same endpoint for telegraph, contact
    // and impact. Sampling is finer than the narrowest bank.
    pub fn trace(&self, a: V, b: V, r: f32) -> V {
        self.trace_at(a, b, r, HEIGHT)
    }
    pub fn arrow(&self, a: V, b: V) -> V {
        self.trace_at(a, b, 3., [25., 41.])
    }
    fn trace_at(&self, a: V, b: V, r: f32, z: V) -> V {
        let w = self.terrain();
        let n = (dist(a, b) / 5.).ceil().max(1.);
        for i in 1..=n as usize {
            if w.depth(mix(a, b, i as f32 / n), r, z) > 0.02 {
                let (mut lo, mut hi) = ((i - 1) as f32 / n, i as f32 / n);
                for _ in 0..6 {
                    let u = (lo + hi) * 0.5;
                    if w.depth(mix(a, b, u), r, z) > 0. {
                        hi = u
                    } else {
                        lo = u
                    }
                }
                return mix(a, b, lo);
            }
        }
        b
    }
    // A needle belongs on the same stretch of paving as its partner. A short
    // bank clips a strand, never pushes its far end across a pool or a pillar.
    pub fn thread(&self, player: V, want: V, axis: V) -> [V; 2] {
        let center = self.trace(player, want, 9.);
        let ends = |d: V| [-148., 148.].map(|s| self.trace(center, offset(center, d, s), 9.));
        let pair = ends(axis);
        if dist(pair[0], pair[1]) > 76. {
            pair
        } else {
            ends(side(axis))
        }
    }

    pub fn waypoint(&self, from: V, to: V, r: f32) -> V {
        static PATHS: [OnceLock<Routes>; COUNT] = [const { OnceLock::new() }; COUNT];
        PATHS[self.stage]
            .get_or_init(|| Routes::new(self))
            .guide(self, from, to, r)
    }
    pub fn spawn(&self, wave: usize, i: usize, player: V, monsters: &[Actor]) -> V {
        if wave == 0 {
            return self.first[i];
        }
        let pads = self.pads;
        // Keep the new wave spread out and off the hero. The last wave
        // in the keep comes in from a different pair of ramparts.
        (0..pads.len())
            .map(|j| pads[(i + j + 3 * (wave - 1)) % pads.len()])
            .find(|&p| {
                self.free(p, 34.)
                    && dist(p, player) > 245.
                    && monsters.iter().all(|m| !m.alive() || dist(m.p, p) > 163.)
            })
            .expect("independent spawn pads")
    }
}

const BODY: f32 = 30.;
// A small visibility graph for the walkable surface.
// Cache all pairs once. Only the two moving endpoints need fresh visibility.
struct Routes {
    nodes: Vec<V>,
    cost: Vec<Vec<f32>>,
}
impl Routes {
    fn new(map: &Layout) -> Self {
        let mut nodes = Vec::new();
        for y in [202., 255., 345., 411., 486., 551., 613., 659.] {
            for x in [
                166., 251., 379., 447., 590., 720., 850., 1018., 1076., 1200., 1283.,
            ] {
                let p = at(x, y);
                if map.free(p, BODY + 4.) {
                    nodes.push(p)
                }
            }
        }
        let n = nodes.len();
        let mut cost = vec![vec![f32::INFINITY; n]; n];
        // Static colliders give the same clearance both ways. Test each
        // candidate pair once before the first moving enemy requests a path.
        for (i, &a) in nodes.iter().enumerate() {
            cost[i][i] = 0.;
            for (j, &b) in nodes[..i].iter().enumerate() {
                if map.trace(a, b, BODY) == b {
                    let d = dist(a, b);
                    cost[i][j] = d;
                    cost[j][i] = d;
                }
            }
        }
        for k in 0..n {
            for i in 0..n {
                for j in 0..n {
                    cost[i][j] = cost[i][j].min(cost[i][k] + cost[k][j]);
                }
            }
        }
        Self { nodes, cost }
    }
    fn closest(&self, p: V) -> usize {
        self.nodes
            .iter()
            .enumerate()
            .min_by(|(_, a), (_, b)| dist(**a, p).total_cmp(&dist(**b, p)))
            .unwrap()
            .0
    }
    fn guide(&self, map: &Layout, from: V, to: V, r: f32) -> V {
        let end = map.terrain().push_out(to, r + 1., HEIGHT);
        if map.trace(from, end, r) == end {
            return end;
        }
        let mut goal = self.closest(end);
        let mut best = f32::INFINITY;
        for (i, &node) in self.nodes.iter().enumerate() {
            let d = dist(end, node);
            if d < best && map.trace(end, node, r) == node {
                goal = i;
                best = d
            }
        }
        let mut pick = self.nodes[self.closest(from)];
        best = f32::INFINITY;
        for (i, &node) in self.nodes.iter().enumerate() {
            let d = dist(from, node) + self.cost[i][goal];
            if d < best && dist(from, node) > 9. && map.trace(from, node, r) == node {
                pick = node;
                best = d
            }
        }
        pick
    }
}

// Emit the exact plan into the game's ground pass. No external texture,
// duplicate outline or camera-relative approximation of bank collision.
pub(super) fn shader(environment: Environment) -> String {
    let mut source = String::new();
    writeln!(
        source,
        "const weeping_grove = {};",
        environment == Environment::Grove
    )
    .unwrap();
    for (name, shape) in [
        ("shore", layouts::PLANS[STITCH].rim),
        ("west", layouts::PLANS[STITCH].holes[0]),
        ("east", layouts::PLANS[STITCH].holes[1]),
        ("terrace", layouts::PLANS[WHISTLE].rim),
        ("cavern", layouts::PLANS[HOLLOW].rim),
        ("rift", layouts::PLANS[HOLLOW].holes[0]),
        ("keep", layouts::PLANS[WATCH].rim),
        ("court", layouts::PLANS[DANCER].rim),
        ("marsh", layouts::PLANS[MARSH].rim),
        ("inlet", layouts::PLANS[MARSH].holes[0]),
        ("outlet", layouts::PLANS[MARSH].holes[1]),
        ("creek", layouts::PLANS[MARSH].holes[2]),
        ("delta", layouts::PLANS[MARSH].holes[3]),
        ("loom", layouts::PLANS[LOOM].rim),
        ("shaft", layouts::PLANS[LOOM].holes[0]),
        ("shuttle", layouts::PLANS[LOOM].holes[1]),
        ("cloister", layouts::PLANS[CLOISTER].rim),
        ("bastion", layouts::PLANS[BASTION].rim),
        ("knell", layouts::PLANS[KNELL].rim),
    ] {
        let n = shape.len();
        writeln!(source, "const cw_{name}_points=array<vec2<f32>,{n}>(").unwrap();
        for &[x, y] in shape {
            writeln!(source, "vec2<f32>({x}.,{y}.),").unwrap();
        }
        writeln!(source, ");").unwrap();
        writeln!(
            source,
            "fn cw_{name}(p:vec2<f32>)->f32 {{
          var d=1e9;
          var odd=false;
          var a=cw_{name}_points[{n}u-1u];
          for(var i=0u;i<{n}u;i++){{
            let b=cw_{name}_points[i];
            let e=b-a;
            let f=p-a;
            let q=f-e*clamp(dot(f,e)/dot(e,e),0.,1.);
            d=min(d,dot(q,q));
            if((a.y>p.y)!=(b.y>p.y) && f.x<e.x*f.y/e.y){{odd=!odd;}}
            a=b;
          }}
          return select(-sqrt(d),sqrt(d),odd);
        }}"
        )
        .unwrap();
    }
    writeln!(source, "const cw_squash = {SQUASH};").unwrap();
    writeln!(
        source,
        "const cw_inner = {DIAL_INNER:.1}; const cw_outer = {DIAL_OUTER:.1};"
    )
    .unwrap();
    // Tall obstacles cast wider shadows than the point lights. Export
    // both tables from the layout so moving a prop also moves its light.
    fn instances(out: &mut String, id: &str, mut list: impl FnMut(&Layout) -> Vec<[f32; 3]>) {
        let mut points = Vec::new();
        writeln!(out, "const {id}_start=array<u32,{}>(", COUNT + 1).unwrap();
        for plan in &layouts::PLANS {
            write!(out, "{}u,", points.len()).unwrap();
            points.extend(list(plan));
        }
        writeln!(out, "{}u);", points.len()).unwrap();
        writeln!(out, "const {id}=array<vec3<f32>,{}>(", points.len()).unwrap();
        for [x, y, r] in points {
            writeln!(out, "vec3<f32>({x},{y},{r}),").unwrap();
        }
        writeln!(out, ");").unwrap();
    }
    instances(&mut source, "road_posts", |map| {
        map.posts.iter().map(|&([x, y], r, _)| [x, y, r]).collect()
    });
    instances(&mut source, "road_lights", |map| {
        map.edges.iter().map(|&(x, y, r)| [x, y, r]).collect()
    });
    writeln!(source, "const grove_lights_count={}u;", LANTERNS.len()).unwrap();
    writeln!(
        source,
        "const grove_lights=array<vec3<f32>,{}>(",
        LANTERNS.len()
    )
    .unwrap();
    for &(x, y, s) in LANTERNS {
        writeln!(source, "vec3<f32>({x},{y},{s}),").unwrap();
    }
    writeln!(source, ");").unwrap();
    source.push_str(include_str!("causeway.wgsl"));
    source.push_str(include_str!("devices.wgsl"));
    source.push_str(include_str!("road.wgsl"));
    source.push_str(include_str!("chapter.wgsl"));
    source.push_str(include_str!("grove.wgsl"));
    source
}
