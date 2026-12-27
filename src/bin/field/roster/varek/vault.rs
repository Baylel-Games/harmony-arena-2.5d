//! Vault is one aerial attempt per landing. Only the contact can supply
//! lift. A missed downward lash keeps exactly the original jump parabola.
use super::*;

const WIDTH: f32 = 52.;
const STRIKE: f32 = 8.;

#[derive(Clone, Copy, Default)]
pub(super) struct Flight {
    pub(super) from: Point,
    pub(super) feet: Point,
    pub(super) strike_z: f32,
}

impl Hunter {
    pub(super) fn begin_vault(&mut self, a: &mut Arena) {
        let axis = a.aim;
        let from = a
            .whip
            .as_ref()
            .map_or_else(|| raise(a.feet(), 18.), |w| w.head());
        self.cast = Some(Cast {
            kind: Vault,
            f: 0.,
            start: a.p,
            axis,
            goal: a.reach(a.p, axis, VAULT_REACH, 3.),
            target: None,
            regrip: false,
            hit: false,
            flight: Flight {
                from,
                feet: a.feet(),
                strike_z: 10.65,
            },
        });
        self.paused = None;
        self.buffered = 0.;
        a.jump_used = true;
        a.casts.clear();
        a.uses[JUMP] += 1;
        a.say("VAULT");
    }

    pub(super) fn advance_vault(&self, a: &mut Arena, c: &mut Cast) -> f32 {
        a.walk(1., false);
        if c.f <= STRIKE {
            // Fixed heading, live contact. A target that dodges before the
            // snap is safe. Passing straight over one also gives purchase.
            let contact = a
                .foes
                .iter()
                .enumerate()
                .filter(|(_, b)| {
                    if b.hidden || b.structure || b.p == duel::ABSENT || b.z > a.z + 15. {
                        return false;
                    }
                    let to = sub(b.p, a.p);
                    let d = len(to);
                    d <= VAULT_REACH + 0.001
                        && (d <= WIDTH
                            || dot(to, c.axis) >= 0. && dot(to, side(c.axis)).abs() <= WIDTH)
                        && a.clear(a.p, b.p)
                })
                .min_by(|(_, p), (_, q)| dist(a.p, p.p).total_cmp(&dist(a.p, q.p)));
            if let Some((_, b)) = contact {
                c.goal = b.p;
                c.flight.strike_z = (b.z + 31.).min(a.z + 18.);
                if c.f == STRIKE {
                    // This is a mobility interaction only. Do not mark the
                    // foe for a strike, stun, grab or a hit-stop event.
                    c.hit = true;
                    a.vz = 340.;
                    a.air_time = 0.;
                    a.land = 0.;
                    a.say("VAULT   REBOUND");
                }
            } else {
                c.goal = a.reach(a.p, c.axis, VAULT_REACH, 3.);
                c.flight.strike_z = 10.65;
            }
        }
        if c.hit && c.f < 17. {
            a.crossing = true;
        }
        26.
    }
}
