//! An opt-in strip of masonry between spawn and the right dummy.
//! Intact panels share their collider with aim, movement and projectiles.
//! Chunks lose collision immediately and are drawn only as ballistic debris.
use super::*;
use susuki::{assets::Solid, collide::Collider};

const TAG: usize = usize::MAX - 1;
const PANELS: usize = 5;
pub(super) const FULL: u8 = (1 << PANELS) - 1;
const TRIM: Tint = [225, 171, 109];
const TURN: f32 = -0.42;
fn panel(i: usize) -> Collider {
    let p = offset(add(HOME, [90., -13.]), polar(TURN), (i as f32 - 2.) * 32.);
    Collider::new(Solid::Box([10., 16.]), p, TURN, 1., [0., 70.], TAG)
}
fn panels(mask: u8) -> impl Iterator<Item = (usize, Collider)> {
    (0..PANELS)
        .filter(move |&i| mask & (1 << i) != 0)
        .map(|i| (i, panel(i)))
}
fn rebuild(world: &mut World, mask: u8) {
    let mut list = std::mem::take(&mut world.colliders);
    list.retain(|c| c.tag != TAG);
    list.extend(panels(mask).map(|(_, c)| c));
    *world = World::new(list)
}
impl Field {
    pub(crate) fn cover_mask(&self) -> u8 {
        self.roster.a.masonry
    }
    pub(super) fn remove_cover(&mut self) {
        if self.cover_mask() != 0 {
            rebuild(&mut self.world, 0)
        }
    }
    pub(crate) fn sync_cover(&mut self) {
        let a = &self.roster.a;
        rebuild(&mut self.world, a.masonry);
        self.ward.sync_terrain(&a.walls);
    }
    pub(crate) fn toggle_cover(&mut self) {
        if self.hero != 0 || self.roster.knocked_out() {
            return;
        }
        let a = &mut self.roster.a;
        if a.masonry == FULL {
            a.masonry = 0;
        } else if panels(FULL).any(|(_, c)| {
            c.distance(self.position) < RADIUS + 2.
                || a.foes.iter().any(|f| c.distance(f.p) < 17.)
                || a.ice_wall.standing().any(|(_, p, _)| c.distance(p) < 27.)
        }) {
            a.say("CLEAR THE WALL AREA");
            return;
        } else {
            a.masonry = FULL;
        }
        rebuild(&mut a.walls, a.masonry);
        self.sync_cover();
    }
}

impl Arena {
    pub(super) fn flush(&self, fire: &mut fire::Fire) {
        if self.hero == Varek {
            self.carry_varek(&mut fire.pieces);
        }
        if self.hero.new_kit() && self.knock.is_none() {
            if let Some(pair) = self.aimed_stride(self.current()) {
                fire.pieces.push(pair.legs);
            }
        }
        if self.masonry != 0 {
            for (_, c) in panels(self.masonry) {
                fire.pieces
                    .push(self.fx.obj("masonry", pt(c.pos, 0.), 1., TURN, WHITE, 1.));
            }
        }
        self.fx.flush(fire)
    }
    /// Stop at the first blocker, so a fist cannot destroy a panel behind a
    /// solid wall, an ice shield or an opponent. Never open an entire lane.
    pub(super) fn drive_breach(&mut self, axis: V, distance: f32, radius: f32) {
        if self.masonry == 0 {
            return;
        }
        let steps = (distance / 2.).ceil() as usize;
        for i in 0..=steps {
            let at = offset(self.p, axis, (i as f32 * 2.).min(distance));
            if self.foes.iter().any(|f| dist(f.p, at) < radius + 15.)
                || self
                    .ice_wall
                    .standing()
                    .any(|(_, b, _)| dist(b, at) < radius + 19.)
            {
                return;
            }
            if !self.free(at, radius) {
                if self
                    .walls
                    .colliders
                    .iter()
                    .any(|c| c.tag != TAG && c.distance(at) < radius)
                {
                    return;
                }
                self.breach(at, axis, radius, 20.5);
                return;
            }
        }
    }
    pub(super) fn breach(&mut self, at: V, axis: V, probe: f32, spread: f32) {
        let mask = self.masonry;
        if !panels(mask).any(|(_, c)| c.distance(at) <= probe + 0.02) {
            return;
        }
        for (i, c) in panels(mask) {
            if dot(sub(at, c.pos), polar(TURN)).abs() > spread && c.distance(at) > probe {
                continue;
            }
            self.masonry &= !(1 << i);
            let center = pt(c.pos, 34.);
            self.fx.flash(center, 21., TRIM);
            self.fx.shock(c.pos, 39., TRIM, 0.22);
            self.fx.burst(center, 9, TRIM, 101.);
            for j in 0..12 {
                let scatter = self.fx.rand() * 1.7 - 0.85;
                let spin = if j % 2 == 0 { -1. } else { 1. };
                let start = pt(
                    offset(c.pos, side(axis), scatter * 15.),
                    8. + (j % 4) as f32 * 15.,
                );
                let mut piece = self.fx.obj(
                    "rubble",
                    start,
                    0.53 + 0.37 * (j % 3) as f32,
                    scatter,
                    WHITE,
                    1.,
                );
                piece.tilt_at = 3.;
                piece.pitch = scatter;
                let v = offset(
                    mul(axis, 53. + self.fx.rand() * 68.),
                    side(axis),
                    scatter * 109.,
                );
                let vz = self.fx.rand() * 118. + 29.;
                // Land on the paving, then dissolve the last pixels.
                let life = (vz + (vz * vz + 2. * G * start[2]).sqrt()) / G;
                self.fx.fade(piece, 0.22, pt(v, vz), G, spin * 6., life);
            }
        }
        if self.masonry != mask {
            rebuild(&mut self.walls, self.masonry)
        }
    }
}
