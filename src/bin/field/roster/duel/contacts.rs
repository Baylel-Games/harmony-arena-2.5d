//! All combatants see the same start-of-tick body positions. Projectiles,
//! channelled spells and debuffs keep the same target index until they end.
use super::*;

pub(super) fn arena_spawn<const N: usize>(seat: usize) -> V {
    if N == 3 {
        // Equilateral triangle with the same distance to the centre for everyone.
        let half_side = 90. * 3_f32.sqrt();
        return add(
            HOME,
            [[-half_side, 90.], [half_side, 90.], [0., -180.]][seat],
        );
    }
    let x = if seat & 1 == 0 { -1. } else { 1. };
    let y = if seat < 2 { -1. } else { 1. };
    add(
        HOME,
        if N == 2 {
            [x * 171., 0.]
        } else {
            [x * 142., y * 142.]
        },
    )
}

// In Twin Gates even seats defend the west and odd seats the east.
// The interior slots belong to structures, soldiers and jungle camps.
pub(super) fn enemy_slot(attacker: usize, victim: usize, siege: bool) -> Option<usize> {
    if siege {
        ((victim ^ attacker) & 1 != 0).then_some(if victim < 2 { 0 } else { MATCH_TARGETS - 1 })
    } else {
        (attacker ^ victim).checked_sub(1)
    }
}

#[derive(Clone, Copy)]
pub(super) struct Body {
    pub p: V,
    pub z: f32,
    pub scale: f32,
    pub hidden: bool,
    pub alive: bool,
    pub hero: Option<Hero>,
}

impl Command {
    pub(super) fn lock(self, i: usize, p: V, bodies: &[Body], siege: bool) -> Option<usize> {
        if self.buttons & LOCK == 0 {
            return None;
        }
        let at = if self.buttons & AIM != 0 {
            add(HOME, self.point.map(|d| d as f32 / POINT_SCALE))
        } else {
            p
        };
        bodies
            .iter()
            .enumerate()
            .filter_map(|(j, b)| {
                let slot = enemy_slot(i, j, siege)?;
                (b.alive && !b.hidden).then_some((slot, dist(at, b.p)))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|pair| pair.0)
    }
}

// Summons follow the fixed hero and lane slots. A projectile in flight
// must never be rebound to a different owner when somebody dies or swaps.
fn base_slots<const N: usize>(siege: bool) -> usize {
    if siege {
        siege::Battlefield::<N>::SLOTS
    } else if N == 2 {
        2
    } else {
        3
    }
}
fn pet_id(attacker: usize, extra: usize, siege: bool) -> (usize, usize) {
    let group = extra / elder::PETS;
    let owner = if siege {
        1 - (attacker & 1) + 2 * group
    } else {
        attacker ^ (group + 1)
    };
    (owner, extra % elder::PETS)
}

struct Growth<const N: usize> {
    pets: [[Option<Body>; elder::PETS]; N],
    sapling_ids: [u32; N],
    walls: [Vec<Collider>; N],
}
impl<const N: usize> Growth<N> {
    fn sample(players: &[Box<Field>; N]) -> Self {
        let pets = std::array::from_fn(|i| {
            std::array::from_fn(|k| {
                let f = &players[i];
                if f.roster.a.hp <= 0. {
                    return None;
                }
                let (p, _, scale) = f.roster.grove.pet(k)?;
                Some(Body {
                    p,
                    z: 0.,
                    scale,
                    hidden: false,
                    alive: true,
                    hero: None,
                })
            })
        });
        let walls = std::array::from_fn(|i| players[i].roster.grove.obstacles().collect());
        let sapling_ids = players.each_ref().map(|f| f.roster.grove.sapling_id);
        Self {
            pets,
            sapling_ids,
            walls,
        }
    }
    fn sync(&self, f: &mut Field, i: usize, siege: bool) {
        let enemy = |j| enemy_slot(i, j, siege).is_some();
        let a = &mut f.roster.a;
        // Temporary branches are always appended after the static arena.
        // Look only at that tail, even on a large Twin Gates terrain.
        let old = a
            .walls
            .colliders
            .iter()
            .rev()
            .take_while(|c| c.tag == elder::BARK);
        let fresh = self
            .walls
            .iter()
            .enumerate()
            .filter(|(j, _)| enemy(*j))
            .flat_map(|(_, walls)| walls);
        if !old.map(|c| c.pos).eq(fresh.clone().rev().map(|c| c.pos)) {
            let mut list = std::mem::take(&mut a.walls.colliders);
            list.retain(|c| c.tag != elder::BARK);
            list.extend(fresh.cloned());
            a.walls = World::new(list);
            f.ward.sync_terrain(&a.walls);
        }
        let base = base_slots::<N>(siege);
        let mut count = a.foes.len();
        for (j, pets) in self.pets.iter().enumerate() {
            if enemy(j) && pets.iter().any(Option::is_some) {
                let group = if siege { j / 2 } else { (i ^ j) - 1 };
                count = count.max(base + (group + 1) * elder::PETS);
            }
        }
        debug_assert!(count <= MAX_TARGETS);
        // Keep inactive slots, including during a swap, so lingering dots,
        // crowd control and travel masks remain indexed to the same body.
        a.foes.resize(
            count,
            Dummy {
                p: ABSENT,
                hidden: true,
                ..Default::default()
            },
        );
        f.ward.targets.resize(count, ABSENT);
        f.combat.fire.targets.resize(count, ABSENT);
    }
}

fn bind<const N: usize>(
    f: &mut Field,
    i: usize,
    bodies: &[Body; N],
    map: Option<&siege::Battlefield<N>>,
    growth: &Growth<N>,
) {
    growth.sync(f, i, map.is_some());
    if f.roster.hero() == Elder {
        let grove = &mut f.roster.grove;
        grove.lane = map.and_then(|m| {
            let (p, _, _) = grove.pet(elder::SAPLING)?;
            Some(m.sapling_order(i, p))
        });
    }
    let a = &mut f.roster.a;
    let legacy = !a.hero.new_kit();
    let mut solids = if legacy {
        a.walls.colliders.clone()
    } else {
        Vec::new()
    };
    f.ward.hidden_targets = 0;
    f.ward.hero_targets = 0;
    f.combat.lane_targets = 0;
    let base = base_slots::<N>(map.is_some());
    for (slot, target) in a.foes.iter_mut().enumerate() {
        let pet = slot >= base;
        let (body, structure) = if pet {
            let (j, k) = pet_id(i, slot - base, map.is_some());
            let body = growth.pets.get(j).and_then(|row| row[k]);
            if k == elder::SAPLING {
                let cast = body.map(|_| growth.sapling_ids[j]);
                if target.sapling_id.is_some() && target.sapling_id != cast {
                    // Recasting Q can skip the vacant slot normally used to
                    // release tracking, debuffs and per-target combo state.
                    *target = Dummy::default();
                    f.roster.hunter.retire_target(slot);
                    f.roster.voids.retire_target(slot);
                    f.roster.light.retire_target(slot);
                    f.ward.stunned[slot] = 0.;
                    f.combat.fire.retire_target(slot, ABSENT);
                    if f.combat.target == Some(slot) {
                        f.combat.target = None;
                    }
                }
                target.sapling_id = cast;
            }
            (body, false)
        } else if let Some(map) = map {
            map.occupant(i, slot, bodies)
        } else {
            (
                bodies.get(i ^ (slot + 1)).copied().filter(|b| b.alive),
                false,
            )
        };
        let Some(b) = body else {
            *target = Dummy {
                p: ABSENT,
                hidden: true,
                ..Default::default()
            };
            f.ward.targets[slot] = ABSENT;
            f.ward.stunned[slot] = 0.;
            f.ward.hidden_targets |= 1 << slot;
            f.combat.fire.retire_target(slot, ABSENT);
            continue;
        };
        target.p = b.p;
        target.z = b.z;
        target.scale = b.scale;
        target.hidden = b.hidden;
        target.structure = structure;
        let minion = pet || (map.is_some() && slot > siege::PER_SIDE && slot < MATCH_TARGETS - 1);
        target.lane_unit = !pet && minion && slot <= siege::PER_SIDE + siege::TROOPS;
        if structure || minion {
            target.snare_blocked = structure;
            target.form = None;
        } else {
            target.form = b.hero;
            if b.hero.is_some() {
                f.ward.hero_targets |= 1 << slot;
            }
        }
        if b.hidden {
            f.ward.hidden_targets |= 1 << slot;
        }
        f.combat.fire.aim_height[slot] = b.z + if minion { 30. } else { b.scale * 42. };
        f.combat.fire.targets[slot] = b.p;
        f.ward.targets[slot] = b.p;
        if target.lane_unit {
            f.combat.lane_targets |= 1 << slot;
        } else if legacy {
            solids.push(Collider::new(
                Solid::Round(15.),
                b.p,
                0.,
                1.,
                [b.z, b.z + b.scale * 68.],
                usize::MAX,
            ));
        }
    }
    if legacy {
        f.world = World::new(solids);
    }
    if f.combat.target.is_some_and(|id| a.foes[id].hidden) {
        f.combat.target = None;
    }
}

impl Field {
    fn blocks_from(&self, from: V) -> (bool, bool) {
        let b = &self.roster.a;
        let wall = b.block.is_some_and(|(p, r)| {
            near_segment(from, b.p, p) < r && dot(sub(p, b.p), sub(from, b.p)) > 0.
        });
        let guard = self.ward.guarding() && dot(towards(b.p, from), polar(b.yaw)) > 0.05;
        (wall, guard)
    }

    // Slot numbers belong to the caster. In 2v2 the other enemy hero is
    // in the last slot, beyond the towers and both waves of soldiers.
    pub(super) fn combo_holds(&self) -> crate::HitMask {
        if self.roster.a.hp <= 0. {
            return 0;
        }
        match self.roster.hero() {
            StarBoy => self.roster.light.held_target().map_or(0, |slot| 1 << slot),
            Kumbaba => self.ward.flurry_holds(),
            Elder => self.roster.grove.held_target().map_or(0, |slot| 1 << slot),
            _ => 0,
        }
    }
}

pub(super) fn control(players: &[&Field], victim: usize, siege: bool) -> Dummy {
    let mut cc = Dummy::default();
    for (i, p) in players.iter().enumerate() {
        if let Some(slot) = enemy_slot(i, victim, siege) {
            let t = p.roster.a.foes[slot];
            cc.stun = cc.stun.max(t.stun);
            if p.combo_holds() & (1 << slot) != 0 {
                cc.stun = cc.stun.max(STEP);
            }
            cc.freeze = cc.freeze.max(t.freeze);
            cc.net = cc.net.max(t.net);
            cc.slow = cc.slow.max(t.slow);
            cc.chill = cc.chill.max(t.chill);
        }
    }
    cc
}

impl<const N: usize> Contest<N> {
    pub(super) fn snapshot(&self) -> [Body; N] {
        std::array::from_fn(|i| {
            let f = &self.players[i];
            Body {
                p: f.position,
                z: f.roster.height(),
                scale: f.roster.a.scale.max(1.),
                hidden: f.ward.concealed() || f.ward.phasing(),
                // A duel keeps the fallen target during its finishing camera shot.
                // Live free-for-all and lane opponents must lose their locks.
                alive: (N == 2 && self.siege.is_none())
                    || (f.roster.a.hp > 0. && self.siege.as_ref().is_none_or(|m| !m.down(i))),
                hero: Some(f.roster.hero()),
            }
        })
    }

    pub(super) fn control(&self, victim: usize) -> Dummy {
        control(
            &self.players.each_ref().map(Box::as_ref),
            victim,
            self.siege.is_some(),
        )
    }

    pub(super) fn captured(&self, victim: usize) -> bool {
        self.players[victim].roster.a.hp > 0.
            && self.players.iter().enumerate().any(|(i, f)| {
                enemy_slot(i, victim, self.siege.is_some())
                    .is_some_and(|slot| f.combo_holds() & (1 << slot) != 0)
            })
    }

    // None allows the hit. A stopped hit returns the amount reflected
    // towards the actual attacker, which can be a summon rather than a hero.
    fn defend(
        &mut self,
        victim: usize,
        from: V,
        damage: f32,
        evading: bool,
        blockable: bool,
    ) -> Option<f32> {
        let defender = &mut self.players[victim];
        let label = &mut self.labels[victim];
        if evading || defender.roster.a.immune {
            let b = &mut defender.roster.a;
            if damage > 0. && b.knock.is_none() {
                label.block(self.frame, "EVADE");
                b.lens.close_call(true);
            }
            return Some(0.);
        }
        if !blockable {
            return None;
        }
        let (wall, guard) = defender.blocks_from(from);
        let b = &mut defender.roster.a;
        if wall {
            b.block_hit += damage;
            label.block(self.frame, "ICE BLOCK");
            return Some(0.);
        }
        if guard {
            label.block(self.frame, "PARRY");
            b.lens.hurt(true);
            b.fx.burst(b.chest(), 8, SUN, 100.);
            return Some(if dist(from, b.p) > 80. {
                damage * 0.65
            } else {
                0.
            });
        }
        None
    }

    pub(super) fn substep(&mut self, boards: &mut Stages<N>, live: bool) {
        let old = self.snapshot();
        let siege = self.siege.is_some();
        let slots: [[Option<usize>; N]; N] =
            std::array::from_fn(|i| std::array::from_fn(|j| enemy_slot(i, j, siege)));
        let status: [[Dummy; N]; N] = std::array::from_fn(|i| {
            std::array::from_fn(|j| {
                slots[i][j].map_or_else(Dummy::default, |s| self.players[i].roster.a.foes[s])
            })
        });
        let previous = self.players.each_ref().map(|f| f.combo_holds());
        // A pad can launch without input. Sample control before either
        // player ticks, including a catch made on the preceding half-frame.
        let spring_blocked: [_; N] = std::array::from_fn(|i| {
            self.players[i].roster.hero() == Elder && self.control(i).held()
        });
        let growth = Growth::sample(&self.players);
        let base = base_slots::<N>(siege);
        let mut pet_damage = [[0.; elder::PETS]; N];
        let mut outgoing = [[Contact::default(); N]; N];
        for (i, f) in self.players.iter_mut().enumerate() {
            bind(f, i, &old, self.siege.as_deref(), &growth);
            f.roster.grove.spring_blocked = spring_blocked[i];
            let keys = f.input;
            f.tick(&mut boards.boards[i], &keys);
            let a = &mut f.roster.a;
            // A trio's third player has no slot-zero opponent. Both of
            // their hits travel through the secondary contact list below.
            let primary = std::mem::take(&mut a.dealt);
            if let Some(victim) = slots[i].iter().position(|slot| *slot == Some(0)) {
                outgoing[i][victim] = primary;
            }
            // The lane simulation consumes only non-player contacts.
            a.collateral.retain(|&(slot, damage, strike)| {
                if let Some(victim) = slots[i].iter().position(|v| *v == Some(slot)) {
                    outgoing[i][victim].add(damage, strike);
                    return false;
                }
                if slot >= base {
                    let (owner, k) = pet_id(i, slot - base, siege);
                    if old[i].alive && live && owner < N && growth.pets[owner][k].is_some() {
                        pet_damage[owner][k] += damage;
                    }
                    return false;
                }
                old[i].alive && siege && live
            });
        }
        let openings: [_; N] =
            std::array::from_fn(|i| self.players[i].combo_holds() & !previous[i]);
        let evading: [_; N] = std::array::from_fn(|i| {
            let f = &self.players[i];
            f.ward.phasing()
                || f.roster.a.knock.is_some()
                || self
                    .siege
                    .as_ref()
                    .is_some_and(|m| m.safe[i] > 0 || m.down(i))
        });
        // A new Star Boy lock is provisional. Check all openers against the
        // same snapshot before discarding hits from a third player.
        let mut rejected = [0 as crate::HitMask; N];
        for (i, f) in self.players.iter().enumerate() {
            if openings[i] == 0 || f.roster.hero() != StarBoy {
                continue;
            }
            for (j, &slot) in slots[i].iter().enumerate() {
                let Some(slot) = slot else { continue };
                if openings[i] & (1 << slot) == 0 {
                    continue;
                }
                let target = &self.players[j];
                let (wall, guard) = target.blocks_from(f.roster.a.p);
                if !live
                    || !old[i].alive
                    || !old[j].alive
                    || evading[j]
                    || target.roster.a.immune
                    || wall
                    || guard
                {
                    rejected[i] |= 1 << slot;
                }
            }
        }
        for (i, f) in self.players.iter_mut().enumerate() {
            if rejected[i] != 0 {
                f.roster.a.immune = false;
            }
        }
        let mut caught = [false; N];
        let mut contacts = [Contact::default(); N];
        let mut source = [0; N];
        let mut loudest = [0.; N];
        let mut pull = [O; N];
        let mut grounded = [false; N];
        let mut record = |attacker: usize, victim: usize, damage: f32, strike: Strike| {
            contacts[victim].add(damage, strike);
            if damage > loudest[victim] {
                source[victim] = attacker;
                loudest[victim] = damage;
            }
        };
        for (i, row) in slots.iter().enumerate() {
            let swing = self.players[i].roster.a.sapling_hit.take();
            for (j, &slot) in row.iter().enumerate() {
                let Some(slot) = slot else { continue };
                if !old[j].alive {
                    continue;
                }
                let active = live && old[i].alive;
                if let Some((_, from, damage)) = swing.filter(|&(s, _, _)| active && s == slot) {
                    if let Some(reflected) = self.defend(j, from, damage, evading[j], true) {
                        pet_damage[i][elder::SAPLING] += reflected;
                    } else {
                        record(i, j, damage, Strike::touch(sub(old[j].p, from)));
                    }
                }
                let contact = outgoing[i][j];
                let incoming = contact.damage;
                let a = &self.players[i].roster.a;
                let from = a.p;
                let moved = sub(a.foes[slot].p, old[j].p);
                let catching = openings[i] & (1 << slot) != 0;
                // A fire already on the victim is not a new projectile to parry.
                let blockable =
                    (incoming > 0. && contact.strike.sound != HitSound::BurnTick) || catching;
                let stopped = if active {
                    self.defend(j, from, incoming, evading[j], blockable)
                } else {
                    Some(0.)
                };
                if stopped.is_some() || rejected[i] & (1 << slot) != 0 {
                    if catching {
                        rejected[i] |= 1 << slot;
                    }
                    let target = &mut self.players[i].roster.a.foes[slot];
                    // The old seed's timer already advanced this substep.
                    // Restoring an expired warning would detonate it again.
                    *target = Dummy {
                        parasite: target.parasite,
                        ..status[i][j]
                    };
                    target.tick();
                    if let Some(damage) = stopped.filter(|&d| d > 0.) {
                        let delta = sub(from, self.players[j].roster.a.p);
                        record(j, i, damage, Strike::touch(delta));
                    }
                    continue;
                }
                let target = &mut self.players[i].roster.a.foes[slot];
                grounded[j] |= target.pull_down && incoming > 0.;
                if target.seed_hit {
                    target.parasite = elder::Parasite::apply();
                }
                caught[j] |= catching;
                record(i, j, incoming, contact.strike);
                // Overlapping pulls use the stronger displacement, never
                // two full steps in one tick or the last caster in the loop.
                if len(moved) > len(pull[j]) {
                    pull[j] = moved;
                }
            }
        }
        // Q may have replaced the opening snapshot during f.tick(). This
        // check covers both enemy hits and reflected swings in that substep.
        for (i, row) in pet_damage.into_iter().enumerate() {
            let grove = &mut self.players[i].roster.grove;
            for (k, damage) in row.into_iter().enumerate() {
                if damage > 0. && (k != elder::SAPLING || grove.sapling_id == growth.sapling_ids[i])
                {
                    grove.hurt_pet(k, damage);
                }
            }
        }
        // Resolve all attempts together. An evasion already active on
        // contact can avoid the ray, but a pending roll cannot start later.
        for (i, f) in self.players.iter_mut().enumerate() {
            if rejected[i] != 0 {
                match f.roster.hero() {
                    Elder => f.roster.grove.missed(),
                    StarBoy => {
                        f.roster.light.miss_assault();
                    }
                    Kumbaba => {
                        for slot in slots[i].iter().flatten() {
                            if rejected[i] & (1 << slot) != 0 {
                                f.ward.miss_flurry(*slot);
                            }
                        }
                    }
                    _ => unreachable!(),
                }
            }
            if grounded[i] && !f.roster.a.armored && f.roster.a.z > 0. {
                f.interrupt_launch();
                f.roster.a.land_now();
            }
            if caught[i] {
                // Cancel the current cast and any buffered action on the
                // very first 120 Hz substep, including a roll in startup.
                f.interrupt_launch();
            }
        }
        let now = self.players.each_ref().map(|f| f.position);
        let mut absorbed = [false; N];
        for (i, &hit) in contacts.iter().enumerate() {
            let slow = self.control(i);
            let pinned = self.captured(i);
            let f = &mut self.players[i];
            // Rolling drives itself even with neutral input, so stun and
            // freeze must actually end it after evades and blocks resolve.
            if f.roster.ice.rolling() && (slow.stun > 0. || slow.freeze > 0.) {
                f.interrupt_launch();
            }
            let a = &mut f.roster.a;
            if a.knock.is_some() || !old[i].alive {
                continue;
            }
            let movement = sub(f.position, old[i].p);
            if pinned {
                f.position = old[i].p;
            } else if len(movement) < 8. && a.z < 1. && !a.immune && !a.crossing && !a.tumbling() {
                let rate = if slow.held() {
                    0.
                } else {
                    1. - slow.slow.clamp(0., 0.8)
                };
                f.position = offset(old[i].p, movement, rate);
            }
            if pull[i] != O && !pinned && !a.tumbling() {
                f.position = a.walls.move_circle(f.position, pull[i], RADIUS, HEIGHT).pos;
            }
            a.p = f.position;
            if hit.damage > 0. && !a.immune {
                let j = source[i];
                if let Some(map) = &mut self.siege {
                    map.attacked(i, a.p, j, now[j]);
                }
                let amount = hit.damage * a.reduction;
                let absorb = amount.min(a.shield);
                let label = &mut self.labels[i];
                if label.at != self.frame || !hit.strike.sound.periodic() {
                    label.source = Some(j);
                }
                label.strike(
                    self.frame,
                    (amount - absorb).min(a.hp),
                    absorb,
                    hit.strike.sound,
                );
                if label.source.is_none() {
                    label.source = Some(j);
                }
                a.shield -= absorb;
                let was_alive = a.hp > 0.;
                a.hp = (a.hp - (amount - absorb)).max(0.);
                if was_alive && a.hp == 0. {
                    self.feed.record(
                        self.frame,
                        feed::Actor::Hero(j, old[j].hero.unwrap()),
                        feed::Actor::Hero(i, a.hero),
                    );
                    if let Some(map) = self.siege.as_mut() {
                        map.credit_hero(j);
                    }
                }
                a.lens.hurt(absorb > 0.);
                let flying = a.tumbling();
                if absorb >= amount {
                    absorbed[i] = true;
                    a.hurt = 0.03;
                } else {
                    a.react(amount - absorb, hit.strike, sub(a.p, now[j]));
                }
                a.fx.burst(a.chest(), 9, if absorb > 0. { LILAC } else { PINK }, 104.);
                if !flying && a.tumbling() && a.hp > 0. {
                    f.interrupt_launch();
                }
                f.roster.check_impact(old[i].p, old[i].z);
            }
        }
        // Pose offsets are presentation only. Nets, armour and visibility
        // belong to a specific victim even when two heroes share a kit.
        for (j, &blocked) in absorbed.iter().enumerate() {
            let f = &self.players[j];
            let a = &f.roster.a;
            let (p, z, scale, hero) = (a.p, a.z, a.scale, a.hero);
            let down = a.tumbling() || a.knock.is_some();
            // Roll protects against hit reactions only. Keep the existing
            // net immunity specific to Shoulder Charge.
            let snare_blocked = down || f.roster.ice.shoulder_charging();
            let (hips, chest) = if self.control(j).net > 0. && hero.new_kit() && !down {
                let hips = limited(O, sub(xy(a.socket(5)), p), 7. * scale);
                let head = limited(O, sub(xy(a.socket(4)), p), 12. * scale);
                (hips, mix(hips, head, 0.65))
            } else {
                (O, O)
            };
            let vanished = f.ward.concealed() || f.ward.phasing() || (siege && a.knock.is_some());
            for (i, row) in slots.iter().enumerate() {
                let Some(slot) = row[j] else { continue };
                let target = &mut self.players[i].roster.a.foes[slot];
                if !old[j].alive {
                    continue;
                }
                target.p = p;
                target.z = z;
                target.scale = scale;
                target.hidden = vanished;
                target.form = Some(hero);
                target.hips = hips;
                target.chest = chest;
                target.snare_blocked = snare_blocked;
                // Unassisted running is at most 2.3 units per tick. Blinks,
                // aerial rushes and rolls are observed after collision.
                let distance = dist(p, old[j].p);
                target.moving_fast = !down && (distance > 3.1 || (vanished && distance > 0.1));
                if blocked {
                    // A fully shielded hit cannot start or refresh a burn.
                    target.burn = status[i][j].burn;
                    target.burn.tick();
                }
                if down || (blocked && status[i][j].net <= 0.) {
                    target.net = 0.;
                }
            }
        }
        if let Some(map) = &mut self.siege {
            if live {
                map.after_strikes(&mut self.players);
            }
        }
    }
}
