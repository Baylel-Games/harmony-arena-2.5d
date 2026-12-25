//! Regeneration globes. A deterministic roll per pack makes the carrier
//! independent of rendering, prediction depth and the order of deaths.
use super::*;

pub(super) const PICKUP: f32 = 43.;
pub(super) const SHARE: f32 = 290.;
pub(super) const RESERVED: u32 = 3 * 60;
pub(super) const LIFETIME: u32 = 7 * 60;
pub(super) const REGEN: u16 = 5 * 60;
pub(super) const FRACTION: f32 = 0.08;

#[derive(Clone, Copy)]
pub(super) struct Globe {
    pub p: V,
    pub team: usize,
    pub born: u32,
}

pub(super) fn carrier(wave: u32, team: usize, lane: usize, count: usize) -> usize {
    let mut x = wave
        .wrapping_mul(4)
        .wrapping_add((2 * team + lane + 1) as u32);
    x = (x ^ (x >> 16)).wrapping_mul(0x7feb_352d);
    x = (x ^ (x >> 15)).wrapping_mul(0x846c_a68b);
    (x ^ (x >> 16)) as usize % count
}

impl<const N: usize> Battlefield<N> {
    pub(super) fn unit_fell(&mut self, id: usize, owner: Option<usize>) {
        if let Some(i) = owner {
            self.credit_minion(i);
        }
        let u = &mut self.units[id];
        if std::mem::take(&mut u.globe) {
            self.globes.push(Globe {
                p: u.p,
                team: u.team ^ 1,
                born: self.time,
            });
        }
    }

    pub(super) fn collect_globes(&mut self, players: &mut [Box<Field>; N]) {
        for (seat, f) in players.iter_mut().enumerate() {
            let a = &mut f.roster.a;
            if self.down(seat) || a.hp <= 0. {
                self.regen[seat] = 0;
            } else if self.regen[seat] > 0 {
                self.regen[seat] -= 1;
                a.hp = (a.hp + a.hero.hp() * (FRACTION / REGEN as f32)).min(a.hero.hp());
            }
        }
        let mut drops = std::mem::take(&mut self.globes);
        drops.retain(|g| {
            let age = self.time - g.born;
            if age >= LIFETIME {
                return false;
            }
            let who = (0..N)
                .filter(|&i| {
                    !self.down(i)
                        && players[i].roster.a.hp > 0.
                        && (i & 1 == g.team || age >= RESERVED)
                        && dist(players[i].position, g.p) <= PICKUP
                        && players[i].roster.a.clear(players[i].position, g.p)
                })
                .min_by(|&a, &b| {
                    dist(players[a].position, g.p).total_cmp(&dist(players[b].position, g.p))
                });
            let Some(seat) = who else {
                return true;
            };
            for i in (seat & 1..N).step_by(2) {
                if !self.down(i)
                    && players[i].roster.a.hp > 0.
                    && dist(players[i].position, players[seat].position) <= SHARE
                {
                    // Refresh one effect. Multiple pickups never stack into a burst.
                    self.regen[i] = REGEN;
                }
            }
            self.event(g.p, EventKind::Globe, seat, 0.);
            false
        });
        self.globes = drops;
    }
}
