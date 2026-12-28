//! Shared routes for soldiers, navigation, the tactical view and bots.
//! Distances are in world units relative to the centre ford.
use super::*;

// Keep in sync with field/siege.wgsl. Distances between landmarks grow,
// while the playable road width, combat ranges and unit sizes stay local.
pub(in crate::roster::duel) const HALF: V = [4650., 2075.];
pub(in crate::roster::duel) const ROAD: f32 = 1100.;
pub(in crate::roster::duel) const CROSS: f32 = 1422.;
pub(in crate::roster::duel) const BRIDGE: f32 = 189.;
pub(in crate::roster::duel) const BANK: f32 = 333.;
pub(in crate::roster::duel) const FORK: f32 = 3240.;
pub(in crate::roster::duel) const SPAWN: f32 = 4335.;
pub(super) const HEART: f32 = 4020.;
pub(super) const ROWS: [f32; 3] = [960., 2100., FORK];
pub(super) const CORNER: f32 = 5510.;
pub(in crate::roster::duel) const CAMP_Y: f32 = 607.;
pub(in crate::roster::duel) const OUTER_CAMP: V = [1550., 1835.];
pub(in crate::roster::duel) const OLD_GATE: f32 = 2821.5;
const FORK_Y: f32 = 930.;
pub(super) const BEND: f32 = 855.;
pub(super) const END: f32 = FORK + BEND * PI * 0.5;
const SHORE: [(f32, f32, f32); 6] = [
    (454.5, -12., 249.),
    (735., 45., 286.5),
    (982.5, -36., 192.),
    (1905., 24., 238.5),
    (2172., -34.5, 277.5),
    (2422.5, 28.5, 204.),
];

pub(in crate::roster::duel) fn lane_y(x: f32) -> f32 {
    let a = x.abs();
    // Both lanes sit 200 units farther from the river at all three crossings.
    // Ease back to the original base entrances without moving the cores.
    ROAD + 357. * smooth(sat((a - 60.) / 1740.))
        - (ROAD + 357. - FORK_Y) * smooth(sat((a - 1800.) / (FORK - 1800.)))
}

// The world origin is offset from the middle bridge. Keep X on a common
// subpixel grid before adding HOME so mirrored troops round identically,
// even on the outer bends where only one side crosses a power of two.
pub(super) fn lane_x(x: f32) -> f32 {
    (x * 1024.).round() / 1024.
}

// Beyond the last tower each lane bends into the core at a tangent.
// The parameter is signed horizontal distance followed by arc length.
pub(super) fn lane_at(lane: usize, s: f32, flank: f32) -> V {
    let rail = sign(lane);
    if s.abs() <= FORK {
        return at(lane_x(s), rail * (lane_y(s) + flank));
    }
    let t = (s.abs().min(END) - FORK) / BEND;
    at(
        lane_x(s.signum() * (FORK + (HEART - FORK + flank) * t.sin())),
        rail * (FORK_Y + flank) * t.cos(),
    )
}

pub(super) fn lane_progress(p: V) -> f32 {
    let [x, y] = sub(p, HOME);
    if x.abs() <= FORK {
        return x;
    }
    let turn = ((x.abs() - FORK) / (HEART - FORK)).atan2(y.abs() / FORK_Y);
    x.signum() * (FORK + BEND * turn)
}

pub(super) fn islands() -> impl Iterator<Item = (V, f32)> {
    [-1., 1.]
        .into_iter()
        .flat_map(|s| SHORE.map(|(x, y, r)| (at(x * s, y), r)))
}
pub(in crate::roster::duel) fn shore_distance(p: V) -> f32 {
    islands()
        .map(|(c, r)| dist(c, p) - r)
        .fold(f32::INFINITY, f32::min)
}
pub(super) fn groves() -> impl Iterator<Item = (V, f32)> {
    [-1., 1.].into_iter().flat_map(|s| {
        let single = std::iter::once((at(OLD_GATE * s, 0.), 241.5));
        single.chain([-1., 1.].into_iter().flat_map(move |a| {
            [
                (754.5, 607.5, 135.),
                (2254.5, 631.5, 162.),
                (2493., 580.5, 135.),
                (340.5, 1790., 181.5),
                (2872.5, 1820., 189.),
                (3420., 1655., 148.5),
            ]
            .map(|(x, y, r)| (at(x * s, y * a), r))
        }))
    })
}

pub(super) fn terrain() -> World {
    build_terrain(true)
}

// Fault Line travels under trees and posts, but stops at water and the playable edge.
pub(super) fn fault_walls() -> Arc<World> {
    static WALLS: std::sync::OnceLock<Arc<World>> = std::sync::OnceLock::new();
    WALLS.get_or_init(|| Arc::new(build_terrain(false))).clone()
}

fn build_terrain(include_groves: bool) -> World {
    let mut colliders = Vec::new();
    let mut wall = |p: V, shape: Solid, turn: f32| {
        colliders.push(Collider::new(shape, p, turn, 1., [0., 480.], usize::MAX));
    };
    for s in [-1., 1.] {
        wall(
            at(s * (HALF[0] + 90.), 0.),
            Solid::Box([90., HALF[1] + 204.]),
            0.,
        );
        wall(
            at(0., s * (HALF[1] + 90.)),
            Solid::Box([HALF[0] + 204., 90.]),
            0.,
        );
        for a in [-1., 1.] {
            let inset = 120. / 2.0_f32.sqrt();
            wall(
                at(s * (HEART + inset), a * (CORNER - HEART + inset)),
                Solid::Box([120., 1290.]),
                a * s * PI * 0.25,
            );
        }
    }
    for (p, r) in islands().chain(groves().filter(|_| include_groves)) {
        wall(p, Solid::Round(r), 0.);
    }
    World::new(colliders)
}
