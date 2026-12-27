//! Each clearing is a two-body encounter. Neutral and recruited bodies
//! have separate, stable combat slots, even on a capture tick.
use super::*;

pub(super) const NEUTRAL: usize = 2;
const RESPAWN_CAMP: u16 = 80 * 60;
const RESET: u16 = 6 * 60;
const AGGRO: f32 = 415.;

pub(super) fn camp_center(camp: usize) -> V {
    at(sign(camp / 2) * CROSS, sign(camp % 2) * CAMP_Y)
}
fn camp_spawn(id: usize) -> V {
    let c = id / 2;
    add(
        camp_center(c),
        [
            sign(id % 2) * sign(c / 2) * 41.,
            -sign(id % 2) * sign(c % 2) * 19.,
        ],
    )
}

impl Unit {
    pub(super) fn neutral(id: usize) -> Self {
        let mut u = Self {
            team: NEUTRAL,
            p: camp_spawn(id),
            lane: (id / 2) % 2,
            file: 1,
            bow: id % 2 == 1,
            yaw: facing(towards(camp_spawn(id), at(0., sign((id / 2) % 2) * 815.))),
            ..Default::default()
        };
        u.hp = u.max();
        u
    }
    fn recruit(id: usize, seat: usize) -> Self {
        let mut u = Self {
            owner: Some(seat),
            team: seat & 1,
            station: 3,
            yaw: facing([0., sign((id / 2) % 2)]),
            ..Self::neutral(id)
        };
        u.hp = u.max();
        u
    }
    pub(super) fn body(&self) -> Option<V> {
        self.alive().then_some(self.p)
    }
}

impl<const N: usize> Battlefield<N> {
    pub(super) fn strike_wild(
        &mut self,
        id: usize,
        i: usize,
        hero: Hero,
        damage: f32,
        strike: Strike,
    ) {
        let camp = id / 2;
        let u = &mut self.wild[id];
        if !u.alive() || damage <= 0. {
            return;
        }
        let p = u.p;
        let dealt = u.hurt(damage);
        if strike.pull {
            u.draw_in(strike);
        } else if strike.heavy {
            u.held = u.held.max(14);
        }
        if !u.alive() {
            self.progress[i].gain(self.time, if u.bow { GUARD_XP } else { ELDER_XP });
        }
        self.event(
            p,
            EventKind::Impact(hero, strike.sound.with_damage(damage)),
            i,
            dealt,
        );
        self.alert[camp] = RESET;
        self.focus[camp] = Some(i);
        if self.wild[id ^ 1].alive() || self.wild[id].alive() {
            return;
        }

        self.camp_timer[camp] = RESPAWN_CAMP;
        self.focus[camp] = None;
        self.alert[camp] = 0;
        self.claims[i] += 1;
        for body in [camp * 2, camp * 2 + 1] {
            let slot = (i & 1) * TROOPS + LINE_UNITS + body;
            debug_assert!(!self.units[slot].alive());
            self.units[slot] = Unit::recruit(body, i);
            self.wild[body].fallen = 0;
        }
        self.event(camp_center(camp), EventKind::Capture, i, 0.);
    }

    pub(super) fn jungle_turn(&mut self, players: &[Box<Field>; N]) {
        for camp in 0..CAMPS {
            let ids = [camp * 2, camp * 2 + 1];
            if self.camp_timer[camp] > 0 {
                self.camp_timer[camp] -= 1;
                if self.camp_timer[camp] == 0 {
                    // In a prolonged push, do not overwrite living allies.
                    if ids.iter().any(|&id| {
                        (0..2).any(|team| {
                            let u = self.units[team * TROOPS + LINE_UNITS + id];
                            u.alive() || u.fallen > 0
                        })
                    }) {
                        self.camp_timer[camp] = 60;
                    } else {
                        for id in ids {
                            self.wild[id] = Unit::neutral(id);
                        }
                    }
                }
                continue;
            }

            let center = camp_center(camp);
            self.alert[camp] = self.alert[camp].saturating_sub(1);
            let visible = |&i: &usize| {
                self.visible(players, i)
                    && dist(players[i].position, center) <= AGGRO
                    && Self::clear_shot(players, NEUTRAL, center, players[i].position)
            };
            let rival = if self.alert[camp] == 0 {
                None
            } else {
                self.focus[camp].filter(visible).or_else(|| {
                    (0..N).filter(visible).min_by(|&a, &b| {
                        dist(players[a].position, center)
                            .total_cmp(&dist(players[b].position, center))
                    })
                })
            };
            self.focus[camp] = rival;
            for id in ids {
                let u = &mut self.wild[id];
                if !u.alive() {
                    u.fallen = u.fallen.saturating_sub(1);
                    continue;
                }
                u.held = u.held.saturating_sub(1);
                u.cooldown = u.cooldown.saturating_sub(1);
                u.swing = u.swing.saturating_sub(1);
                u.flash = u.flash.saturating_sub(1);
                if u.push != O {
                    let delta = u.drift();
                    u.p = u.moved(players, delta);
                }
                if u.held > 0 {
                    continue;
                }
                let mut goal = camp_spawn(id);
                if let Some(i) = rival {
                    let p = players[i].position;
                    let range = if u.bow { 228. } else { 51. };
                    let distance = dist(u.p, p);
                    u.yaw = facing(towards(u.p, p));
                    if distance <= range && Self::clear_shot(players, NEUTRAL, u.p, p) {
                        if u.cooldown == 0 {
                            u.cooldown = if u.bow { 88 } else { 73 };
                            u.swing = if u.bow { 21 } else { 17 };
                            self.shots.push(Missile {
                                source: Actor::Wild(if u.bow { "SPROUT" } else { "WARDEN" }),
                                start: pt(u.p, 38.),
                                to: p,
                                team: NEUTRAL,
                                target: Target::Hero(i),
                                age: 0,
                                travel: if u.bow {
                                    (distance / 6.) as u16 + 8
                                } else {
                                    13
                                },
                                force: if u.bow { 6. } else { 8. },
                                kind: if u.bow {
                                    EventKind::Arrow
                                } else {
                                    EventKind::Sword
                                },
                            });
                        }
                        continue;
                    }
                    goal = limited(center, p, if u.bow { 137. } else { 305. });
                } else if self.alert[camp] == 0 {
                    u.hp = (u.hp + u.max() / 210.).min(u.max());
                }
                let stride = limited(
                    O,
                    sub(goal, u.p),
                    (if u.bow { 92. } else { 129. }) / 60. * (1. - u.slow.clamp(0., 0.75)),
                );
                if len(stride) > 0.01 {
                    u.yaw = facing(stride);
                    let next = u.moved(players, stride);
                    u.dist += dist(u.p, next);
                    u.p = next;
                }
            }
        }
    }
}
