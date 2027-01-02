//! Local movement only. The bot uses the same fixed shores and groves as
//! walking heroes. A clear path costs one segment test. When a bank blocks
//! the way, follow the shortest visible route round it, even from a pocket
//! between two overlapping rocks. No target information enters this graph.
use super::*;
use std::sync::OnceLock;

// A direct link reaches the next crossing, even from the far bank.
const LINK_RANGE: f32 = CROSS + BANK + 45.;

struct Paths {
    walls: Vec<(V, f32)>,
    nodes: Vec<V>,
    links: Vec<Vec<(usize, f32)>>,
}

impl Paths {
    fn open(&self, from: V, to: V) -> bool {
        let v = sub(to, from);
        let inv = 1. / dot(v, v).max(0.001);
        self.walls.iter().all(|&(center, r)| {
            let w = sub(center, from);
            let d = sub(w, mul(v, sat(dot(v, w) * inv)));
            // A hero already touching the shore must be able to walk out.
            dot(d, d) >= r * r
        })
    }

    fn new(radius: f32) -> Self {
        let mut paths = Self {
            walls: islands()
                .chain(groves())
                .map(|(p, r)| (p, r + radius - 0.25))
                .collect(),
            nodes: Vec::new(),
            links: Vec::new(),
        };
        // The extra clearance keeps chords outside the inflated circle.
        // The outer walls form a convex hull, so only check vertices there.
        for &(center, r) in &paths.walls {
            for j in 0..8 {
                let p = offset(center, polar(j as f32 * TAU / 8.), r * 1.10 + 7.);
                let [x, y] = sub(p, HOME).map(f32::abs);
                if x < HALF[0] - radius
                    && y < HALF[1] - radius
                    && x + y < CORNER - 2. * radius
                    && paths.open(p, p)
                {
                    paths.nodes.push(p);
                }
            }
        }
        paths.links.resize_with(paths.nodes.len(), Vec::new);
        for (i, &p) in paths.nodes.iter().enumerate() {
            for (j, &q) in paths.nodes[..i].iter().enumerate() {
                let cost = dist(p, q);
                if cost < LINK_RANGE && paths.open(p, q) {
                    paths.links[i].push((j, cost));
                    paths.links[j].push((i, cost));
                }
            }
        }
        paths
    }

    fn next(&self, from: V, to: V) -> V {
        if self.open(from, to) || !self.open(to, to) {
            return to;
        }
        // A* from a temporary start. Store just the first turn of each path.
        let mut costs: Vec<_> = self
            .nodes
            .iter()
            .map(|&p| {
                let d = dist(from, p);
                let g = if d > 3. && d < LINK_RANGE && self.open(from, p) {
                    d
                } else {
                    f32::INFINITY
                };
                (g, dist(p, to), p, false)
            })
            .collect();
        while let Some((i, &(g, _, first, _))) = costs
            .iter()
            .enumerate()
            .filter(|(_, c)| !c.3 && c.0.is_finite())
            .min_by(|(_, a), (_, b)| (a.0 + a.1).total_cmp(&(b.0 + b.1)))
        {
            if self.open(self.nodes[i], to) {
                return first;
            }
            costs[i].3 = true;
            for &(j, d) in &self.links[i] {
                if g + d < costs[j].0 {
                    costs[j].0 = g + d;
                    costs[j].2 = first;
                }
            }
        }
        to
    }
}

pub(in crate::roster::duel::siege) fn waypoint(from: V, to: V) -> V {
    static PATHS: OnceLock<Paths> = OnceLock::new();
    PATHS.get_or_init(|| Paths::new(RADIUS)).next(from, to)
}

impl Arena {
    // Twin Gates has a second collision map for faults. Its shores and
    // groves need wider clearance for Frostbone than for a walking hero.
    pub(in crate::roster) fn frostbone_waypoint(&self, from: V, to: V) -> V {
        if self.fault_walls.is_none() {
            return to;
        }
        use crate::ghoul_kit::PET_RADIUS;
        static PATHS: OnceLock<Paths> = OnceLock::new();
        let goal = self.walls.push_out(to, PET_RADIUS, HEIGHT);
        PATHS.get_or_init(|| Paths::new(PET_RADIUS)).next(from, goal)
    }
}

#[test]
fn heroes_can_walk_out_of_either_shore_pocket_and_cross() {
    let terrain = terrain();
    for x in [-1., 1.] {
        for y in [-1., 1.] {
            for (px, py, gate) in [
                (885., -219., CROSS),
                (637.5, -415.5, 0.),
                (2212.5, -331.5, CROSS),
                (2670., -270., FORK + 160.),
            ] {
                let mut p = terrain.push_out(at(x * px, y * py), RADIUS, HEIGHT);
                let goal = at(x * gate, y * (BANK + 159.));
                for _ in 0..750 {
                    if dist(p, goal) < 9. {
                        break;
                    }
                    let mv = mul(towards(p, waypoint(p, goal)), 4.);
                    p = terrain.move_circle(p, mv, RADIUS, HEIGHT).pos;
                }
                assert!(
                    dist(p, goal) < 9.,
                    "{px} {py} via {gate} stuck at {:?}",
                    sub(p, HOME)
                );
            }
        }
    }
}
