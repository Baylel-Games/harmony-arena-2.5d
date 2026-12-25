//! Shared routes for soldiers, navigation, the tactical view and bots.
//! Distances are in world units relative to the centre ford.
use super::*;

pub(in crate::roster::duel) const HALF: V = [3100., 1250.];
pub(in crate::roster::duel) const ROAD: f32 = 600.;
pub(in crate::roster::duel) const CROSS: f32 = 948.;
pub(in crate::roster::duel) const BRIDGE: f32 = 126.;
pub(in crate::roster::duel) const BANK: f32 = 222.;
pub(in crate::roster::duel) const FORK: f32 = 2160.;
pub(in crate::roster::duel) const SPAWN: f32 = 2890.;
pub(super) const HEART: f32 = 2680.;
pub(super) const ROWS: [f32; 3] = [640., 1400., FORK];
pub(super) const CORNER: f32 = 3540.;
pub(super) const CAMP_Y: f32 = 338.;
pub(super) const BEND: f32 = 570.;
pub(super) const END: f32 = FORK + BEND * PI * 0.5;
const SHORE: [(f32, f32, f32); 6] = [
    (303., -8., 166.),
    (490., 30., 191.),
    (655., -24., 128.),
    (1270., 16., 159.),
    (1448., -23., 185.),
    (1615., 19., 136.),
];

pub(in crate::roster::duel) fn lane_y(x: f32) -> f32 {
    let a = x.abs();
    ROAD + 238. * smooth(sat((a - 40.) / 1160.)) - 218. * smooth(sat((a - 1470.) / 690.))
}

// Beyond the last tower each lane bends into the core at a tangent.
// The parameter is signed horizontal distance followed by arc length.
pub(super) fn lane_at(lane: usize, s: f32, flank: f32) -> V {
    let rail = sign(lane);
    if s.abs() <= FORK {
        return at(s, rail * (lane_y(s) + flank));
    }
    let t = (s.abs().min(END) - FORK) / BEND;
    at(
        s.signum() * (FORK + (HEART - FORK + flank) * t.sin()),
        rail * (620. + flank) * t.cos(),
    )
}

pub(super) fn lane_progress(p: V) -> f32 {
    let [x, y] = sub(p, HOME);
    if x.abs() <= FORK {
        return x;
    }
    let turn = ((x.abs() - FORK) / (HEART - FORK)).atan2(y.abs() / 620.);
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
        let single = std::iter::once((at(1881. * s, 0.), 161.));
        single.chain([-1., 1.].into_iter().flat_map(move |a| {
            [
                (503., 349., 90.),
                (1503., 365., 108.),
                (1662., 331., 90.),
                (227., 1060., 121.),
                (1915., 1080., 126.),
                (2280., 970., 99.),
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
                at(s * (2680. + inset), a * (CORNER - 2680. + inset)),
                Solid::Box([120., 860.]),
                a * s * PI * 0.25,
            );
        }
    }
    for (p, r) in islands().chain(groves().filter(|_| include_groves)) {
        wall(p, Solid::Round(r), 0.);
    }
    World::new(colliders)
}
