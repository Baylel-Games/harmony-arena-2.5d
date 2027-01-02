//! All combatants see the same start-of-tick body positions. Projectiles,
//! channelled spells and debuffs keep the same target index until they end.
use super::*;

#[cfg(test)]
mod bell_tests;
#[cfg(test)]
mod branch_tests;
#[cfg(test)]
mod grip_tests;
#[cfg(test)]
mod lash_tests;
#[cfg(test)]
mod stake_push_tests;
#[cfg(test)]
mod varek_tests;
#[cfg(test)]
mod vault_tests;

impl Arena {
    // Test the segment that delivered the hit, not the caster's position
    // after a blink. Older attacks may only supply an incoming direction.
    fn branch_stops(&self, caster: V, target: V, strike: Strike) -> bool {
        if strike.sound.periodic()
            || self
                .walls
                .colliders
                .last()
                .is_none_or(|c| c.tag != elder::BARK)
        {
            return false;
        }
        let from = strike.origin.unwrap_or_else(|| {
            if strike.along == O || strike.pull {
                caster
            } else {
                offset(target, dir(strike.along), -dist(caster, target))
            }
        });
        self.branch_cover(from, target)
    }
}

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
        ((victim ^ attacker) & 1 != 0).then_some(siege::Target::Hero(victim).slot())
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
    // Body separation only. Aim, damage and defenses still see this body.
    pub pass_through: bool,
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
                let (p, _, scale) = f.roster.summon(k)?;
                Some(Body {
                    p,
                    z: 0.,
                    scale,
                    hidden: false,
                    alive: true,
                    hero: None,
                    pass_through: false,
                })
            })
        });
        let walls = std::array::from_fn(|i| {
            let r = &players[i].roster;
            if r.a.hp > 0. {
                r.grove.obstacles().collect()
            } else {
                Vec::new()
            }
        });
        Self {
            pets,
            sapling_ids: players.each_ref().map(|f| f.roster.summon_id()),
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
        grove.lane = std::array::from_fn(|index| {
            let map = map?;
            let (p, _, _) = grove.pet(elder::SAPLING + index)?;
            Some(map.sapling_order(i, p))
        });
    }
    let a = &mut f.roster.a;
    let legacy = !a.hero.new_kit();
    let in_flight = a.kick_flight().is_some();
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
            if k >= elder::SAPLING {
                let cast = body.map(|_| growth.sapling_ids[j]);
                if target.sapling_id.is_some() && target.sapling_id != cast {
                    // Recasting Q can skip the vacant slot normally used to
                    // release tracking, debuffs and per-target combo state.
                    *target = Dummy::default();
                    f.roster.hunter.retire_target(slot);
                    f.roster.voids.retire_target(slot);
                    f.roster.light.retire_target(slot);
                    f.roster.varek.retire_target(slot);
                    f.roster.master.retire_target(slot);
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
            f.roster.varek.retire_target(slot);
            f.roster.master.retire_target(slot);
            continue;
        };
        target.p = b.p;
        target.z = b.z;
        target.scale = b.scale;
        target.hidden = b.hidden;
        target.structure = structure;
        target.pass_through = b.pass_through;
        let minion = !structure && b.hero.is_none();
        target.lane_unit = !pet && minion && slot <= siege::PER_SIDE + siege::TROOPS;
        target.camp_unit = !pet && minion && !target.lane_unit;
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
        let bounds = [b.z, b.z + b.scale * 68.];
        f.combat.fire.target_z[slot] = bounds;
        f.combat.fire.aim_height[slot] = b.z + if minion { 30. } else { b.scale * 42. };
        f.combat.fire.targets[slot] = b.p;
        f.ward.targets[slot] = b.p;
        if target.lane_unit {
            f.combat.lane_targets |= 1 << slot;
        } else if legacy && !b.pass_through && !in_flight {
            solids.push(Collider::new(
                Solid::Round(15.),
                b.p,
                0.,
                1.,
                bounds,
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
    fn deflections(&mut self) -> &mut crate::strike::Deflections {
        if self.roster.hero().new_kit() {
            &mut self.roster.a.deflections
        } else {
            &mut self.combat.fire.deflections
        }
    }

    // Slot numbers belong to the caster. Additional enemy heroes follow
    // the towers, troops, neutral units and fountains.
    pub(super) fn combo_holds(&self) -> crate::HitMask {
        if self.roster.a.hp <= 0. {
            return 0;
        }
        match self.roster.hero() {
            Saya => self
                .roster
                .swallow
                .held_target()
                .map_or(0, |slot| 1 << slot),
            StarBoy => self.roster.light.held_target().map_or(0, |slot| 1 << slot),
            Kumbaba => self.ward.flurry_holds(),
            Boran => self.roster.boran.carried().map_or(0, |(slot, _)| 1 << slot),
            Elder => self.roster.grove.held_target().map_or(0, |slot| 1 << slot),
            _ => 0,
        }
    }
}

pub(super) fn control(players: &[&Field], victim: usize, siege: bool) -> Dummy {
    let mut cc = Dummy::default();
    if players[victim].roster.a.resists_control() {
        return cc;
    }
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
            let passing = match f.roster.hero() {
                Saya | Varek | Ghoul | WindDancer => f.roster.a.crossing,
                Boran => f.roster.boran.rushing(),
                _ => false,
            };
            Body {
                p: f.position,
                z: f.roster.height(),
                scale: f.roster.a.scale.max(1.),
                hidden: f.ward.concealed() || f.ward.phasing()
                    || (f.roster.hero() == WindDancer && f.roster.wind.jete.ascending()),
                // A duel keeps the fallen target during its finishing camera shot.
                // Live free-for-all and lane opponents must lose their locks.
                alive: (N == 2 && self.siege.is_none())
                    || (f.roster.a.hp > 0. && self.siege.as_ref().is_none_or(|m| !m.down(i))),
                hero: Some(f.roster.hero()),
                pass_through: passing || f.roster.a.kick_flight().is_some(),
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

    fn parry_projectile(&mut self, victim: usize, from: V, damage: f32) -> f32 {
        let b = &mut self.players[victim].roster.a;
        self.labels[victim].block(self.frame, "PARRY");
        b.lens.hurt(true);
        b.fx.burst(b.chest(), 8, SUN, 100.);
        if dist(from, b.p) > kumbaba::PARRY_DISTANCE && !b.branch_cover(b.p, from) {
            damage * kumbaba::PARRY_RETURN
        } else {
            0.
        }
    }

    // Sandstorm Guard intercepts projectiles before on-hit effects.
    // These checks apply to ordinary contacts, including melee and grabs.
    fn defend(
        &mut self,
        attacker: usize,
        victim: usize,
        from: V,
        damage: f32,
        evading: bool,
        blockable: bool,
    ) -> bool {
        let bonus = self.players[attacker].roster.a.level_bonus;
        let b = &mut self.players[victim].roster.a;
        if evading || b.immune {
            if damage > 0. && b.knock.is_none() {
                self.labels[victim].block(self.frame, "EVADE");
                b.lens.close_call(true);
            }
            return true;
        }
        if blockable {
            if let Some(slot) = b.ice_wall.intercept(from, b.p) {
                b.ice_wall.hit(slot, bonus.apply(damage));
                self.labels[victim].block(self.frame, "ICE BLOCK");
                return true;
            }
        }
        false
    }

    // The target follows the normal ballistic solver. A wall or another
    // enemy can spend the single bonus, including cover that appeared
    // after release. Both contacts still pass through normal defenses.
    fn resolve_thrown_contacts(
        &mut self,
        old: &[Body; N],
        slots: &[[Option<usize>; N]; N],
        out: &mut [[Contact; N]; N],
    ) {
        for j in 0..N {
            let victim = &self.players[j].roster.a;
            let Some((i, d, wall)) = victim.kick_flight() else {
                continue;
            };
            if !old[j].alive || !old[i].alive {
                continue;
            }
            let hit_height = 102.;
            let hit_height = if victim.response.primal_throw() {
                boran_kit::grab::HIT_HEIGHT
            } else {
                hit_height
            };
            let other = (0..N)
                .filter(|&k| {
                    k != j
                        && slots[i][k].is_some()
                        && old[k].alive
                        && (old[k].z - victim.z).abs() <= hit_height
                        && near_segment(old[j].p, victim.p, old[k].p) <= 34.
                        && victim.clear(victim.p, old[k].p)
                })
                .min_by(|&a, &b| dist(old[j].p, old[a].p).total_cmp(&dist(old[j].p, old[b].p)));
            // An upright ice block can be used as a backboard. Like the
            // arena wall, it has to be present at impact, not at release.
            let ice = self.players.iter().any(|f| {
                f.roster.a.ice_wall.standing().any(|(_, p, radius)| {
                    dot(sub(p, old[j].p), d) > 0. && near_segment(old[j].p, victim.p, p) <= radius
                })
            });
            if !wall && !ice && other.is_none() {
                continue;
            }
            let victim = &mut self.players[j].roster.a;
            victim.finish_kick();
            if victim.response.primal_throw() {
                let at = victim.chest();
                boran_kit::grab_fx::impact(victim, at);
                self.players[i].roster.boran.grab.impact();
                if let Some(other) = other {
                    use boran_kit::grab::COLLISION;
                    out[i][j].add(COLLISION, Strike::touch(d).from(old[j].p).sounding(HitSound::Heavy));
                    out[i][other].add(
                        COLLISION,
                        Strike::blow(d, 1, 145., 0.).from(old[j].p).sounding(HitSound::Heavy),
                    );
                }
                continue;
            }
            victim.fx.flash(victim.chest(), 28., SUN);
            out[i][j].add(
                saya::KICK_COLLISION,
                Strike::touch(d).from(old[j].p).sounding(HitSound::Heavy),
            );
            if let Some(other) = other {
                out[i][other].add(
                    saya::KICK_SPLASH,
                    Strike::blow(d, 1, 145., 0.)
                        .from(old[j].p)
                        .sounding(HitSound::Heavy),
                );
            }
        }
    }

    // Apply grabs after guard, knock-up and stun decisions. No actor is
    // moved speculatively, and losing the carrier always frees the victim.
    fn sync_carries(&mut self, slots: &[[Option<usize>; N]; N]) {
        let mut grips = [None; N];
        for (i, row) in slots.iter().enumerate() {
            let caster = &self.players[i].roster;
            if caster.hero() != Boran {
                continue;
            }
            let Some((slot, mut grip)) = caster.boran.carried() else { continue };
            let Some(j) = row.iter().position(|&s| s == Some(slot)) else {
                self.players[i].roster.boran.grab.reject();
                continue;
            };
            let victim = &self.players[j].roster.a;
            if caster.a.hp <= 0. || victim.hp <= 0. || victim.knock.is_some()
                || (victim.tumbling() && !victim.response.can_catch_leap(i))
            {
                self.players[i].roster.boran.grab.reject();
                continue;
            }
            let p = caster.a.p;
            // Pulls and slows can correct this tick's predicted stride.
            let reach = sub(xy(grip.hand), caster.boran.body.pos);
            let hand = caster.a.walls.move_circle(p, reach, RADIUS, HEIGHT).pos;
            grip.hand = pt(hand, grip.hand[2]);
            grips[j] = Some(grip);
            // Only a confirmed grip replaces the arc. A rejected grab
            // leaves the original flight and get-up sequence intact.
            self.players[j].roster.a.response.catch_leap(i);
        }
        for (f, grip) in self.players.iter_mut().zip(grips) {
            let a = &mut f.roster.a;
            if let Some(g) = grip {
                a.p = xy(g.hand);
                f.position = a.p;
                a.z = (g.hand[2] - trapped::grips_height(a.hero, a.scale)).max(0.);
                a.vz = 0.;
                a.vel = O;
            } else if a.carried.is_some() && !a.tumbling() && a.knock.is_none() {
                a.land_now();
            }
            a.carried = grip;
        }
    }

    pub(super) fn substep(&mut self, boards: &mut Stages<N>, live: bool) {
        let mut old = self.snapshot();
        let siege = self.siege.is_some();
        let slots: [[Option<usize>; N]; N] =
            std::array::from_fn(|i| std::array::from_fn(|j| enemy_slot(i, j, siege)));
        let status: [[Dummy; N]; N] = std::array::from_fn(|i| {
            std::array::from_fn(|j| {
                slots[i][j].map_or_else(Dummy::default, |s| self.players[i].roster.a.foes[s])
            })
        });
        let previous = self.players.each_ref().map(|f| f.combo_holds());
        // Stop Thornbound and the stake lunge on control, even on the
        // second half of a frame.
        // Sample both sides before ticking to keep this independent of seat order.
        let mobility_blocked: [_; N] = std::array::from_fn(|i| {
            matches!(self.players[i].roster.hero(), Elder | Varek) && self.control(i).held()
        });
        let growth = Growth::sample(&self.players);
        let leaps = self.players.each_ref().map(|f| f.roster.a.response.leap_window());
        let base = base_slots::<N>(siege);
        let mut pet_damage = [[0.; elder::PETS]; N];
        let guarding = self.players.each_ref().map(|f| {
            live && f.roster.hero() == WindDancer && f.roster.wind.guard.guards_step(&f.roster.a)
        });
        let sand: [Option<V>; N] = std::array::from_fn(|j| {
            let f = &self.players[j];
            let a = &f.roster.a;
            if !live || !old[j].alive || a.hero != Kumbaba || a.immune || a.tumbling()
                || !f.ward.guards_step(f.input.hero.guard_held)
                || self.siege.as_ref().is_some_and(|m| m.safe[j] > 0 || m.down(j))
            {
                return None;
            }
            let facing = f.combat.target
                .and_then(|s| slots[j].iter().position(|&slot| slot == Some(s)))
                .map(|enemy| towards(old[j].p, old[enemy].p))
                .or(f.combat.aim)
                .unwrap_or_else(|| polar(a.yaw));
            Some(facing)
        });
        // Snapshot before moving either player. Ignore only floor contacts,
        // before the attacker consumes a trap, moves a body or adds a debuff.
        let normal_jumps = self.players.each_ref().map(|f| {
            match f.roster.hero() {
                Boran => f.roster.boran.brace_ready(),
                WindDancer => f.roster.wind.footwork.turning() && !f.roster.wind.footwork.empowered(),
                _ => false,
            }
        });
        let airborne = self.players.each_ref().map(|f| {
            live && f.roster.hero() == WindDancer
                && (f.roster.wind.jete.clears_ground(&f.roster.a)
                    || (!f.roster.wind.jete.active()
                        && f.roster.wind.footwork.clears_ground(&f.roster.a)))
        });
        // Include the takeoff tick before either side acquires a target.
        for (i, f) in self.players.iter().enumerate() {
            if live && f.roster.hero() == WindDancer {
                old[i].hidden = f.ward.concealed() || f.ward.phasing()
                    || f.roster.wind.jete.evades_next(&f.roster.a);
            }
        }
        let mut returns = Vec::new();
        let mut parries = Vec::new();
        let mut outgoing = [[Contact::default(); N]; N];
        let mut screened = [[false; N]; N];
        for (i, f) in self.players.iter_mut().enumerate() {
            bind(f, i, &old, self.siege.as_deref(), &growth);
            f.roster.grove.spring_blocked = mobility_blocked[i];
            f.roster.varek.mobility_blocked = mobility_blocked[i];
            let mut above_ground = 0;
            f.roster.hunter.normal_jumps = 0;
            for (j, &slot) in slots[i].iter().enumerate() {
                let Some(s) = slot else { continue };
                f.roster.a.foes[s].leap_left = leaps[j]
                    .filter(|&(owner, _)| owner == i)
                    .map_or(0., |(_, left)| left);
                if normal_jumps[j] {
                    f.roster.hunter.normal_jumps |= 1 << s;
                }
                if airborne[j] {
                    above_ground |= 1 << s;
                }
            }
            f.combat.fire.ground_immune = above_ground;
            for (s, target) in f.roster.a.foes.iter_mut().enumerate() {
                target.ground_immune = above_ground & (1 << s) != 0;
            }
            let deflections = f.deflections();
            deflections.guarded = 0;
            deflections.sand_guard = 0;
            if old[i].alive {
                for (j, &slot) in slots[i].iter().enumerate() {
                    let Some(s) = slot else { continue };
                    if guarding[j] {
                        deflections.guarded |= 1 << s;
                    } else if sand[j].is_some_and(|face| dot(towards(old[j].p, old[i].p), face) > 0.05) {
                        deflections.sand_guard |= 1 << s;
                    }
                }
            }
            let keys = f.input;
            f.tick(&mut boards.boards[i], &keys);
            for (slot, damage, at) in f.deflections().caught.drain(..) {
                if let Some(j) = slots[i].iter().position(|&s| s == Some(slot)) {
                    if sand[j].is_some() {
                        parries.push((j, i, damage));
                    } else if let Some(source) = slots[j][i] {
                        returns.push((j, source, damage, at));
                    }
                }
            }
            let a = &mut f.roster.a;
            // A trio's third player has no slot-zero opponent. Both of
            // their hits travel through the secondary contact list below.
            let primary = std::mem::take(&mut a.dealt);
            let mut collateral = std::mem::take(&mut a.collateral);
            let mut collect = |j: usize, damage: f32, strike: Strike| {
                if damage > 0. && a.branch_stops(old[i].p, old[j].p, strike) {
                    screened[i][j] = true;
                } else {
                    outgoing[i][j].add(damage, strike);
                }
            };
            if let Some(victim) = slots[i].iter().position(|slot| *slot == Some(0)) {
                collect(victim, primary.damage, primary.strike);
            }
            // The lane simulation consumes only non-player contacts.
            collateral.retain(|&(slot, damage, strike)| {
                if let Some(victim) = slots[i].iter().position(|v| *v == Some(slot)) {
                    collect(victim, damage, strike);
                    return false;
                }
                if a.branch_stops(old[i].p, a.foes[slot].p, strike) {
                    return false;
                }
                if slot >= base {
                    let (owner, k) = pet_id(i, slot - base, siege);
                    if old[i].alive && live && owner < N && growth.pets[owner][k].is_some() {
                        pet_damage[owner][k] += a.level_bonus.apply(damage);
                    }
                    return false;
                }
                old[i].alive && siege && live
            });
            a.collateral = collateral;
        }
        if live {
            self.resolve_thrown_contacts(&old, &slots, &mut outgoing);
        }
        // Publish only after every fighter has stepped. All returns start
        // flying on the next tick and use the defender's own target slots.
        for (j, source, damage, at) in returns {
            let defender = &mut self.players[j].roster;
            let a = &mut defender.a;
            let point = pt(limited(a.p, at, wind::INTERCEPT), a.z + 39.);
            defender.wind.guard.send_back(a, source, point, damage);
            self.labels[j].block(self.frame, "DEFLECT");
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
        let mut resisted_lock = [false; N];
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
                // Awakening prevents the lock from granting Star Boy immunity
                // this tick. Resolve any independent damage before dropping the hold.
                resisted_lock[i] |= target.roster.a.resists_control();
                let a = &target.roster.a;
                let wall = a.ice_wall.intercept(f.roster.a.p, a.p);
                if !live
                    || !old[i].alive
                    || !old[j].alive
                    || evading[j]
                    || target.roster.a.immune
                    || f.roster.a.branch_cover(old[i].p, old[j].p)
                    || wall.is_some()
                {
                    rejected[i] |= 1 << slot;
                }
            }
        }
        for (i, f) in self.players.iter_mut().enumerate() {
            if rejected[i] != 0 || resisted_lock[i] {
                f.roster.a.immune = false;
            }
        }
        let mut interrupt = [false; N];
        let mut contacts = [Contact::default(); N];
        let mut displacement_source = [0; N];
        let mut source = [0; N];
        let mut loudest = [0.; N];
        let mut pull = [O; N];
        let mut grounded = [false; N];
        // Hero contacts are still in base units, including throws, DoTs and
        // summon swings. Scale each source before merging simultaneous hits.
        // A reflected hit belongs to the defender and gets just their bonus.
        let bonuses = self.players.each_ref().map(|f| f.roster.a.level_bonus);
        let mut record = |attacker: usize, victim: usize, damage: f32, strike: Strike| {
            let damage = bonuses[attacker].apply(damage);
            if contacts[victim].add_ranked(damage, strike) {
                displacement_source[victim] = attacker;
            }
            if damage > loudest[victim] {
                source[victim] = attacker;
                loudest[victim] = damage;
            }
        };
        for (j, i, damage) in parries {
            let reflected = self.parry_projectile(j, old[i].p, damage);
            if reflected > 0. {
                record(j, i, reflected, Strike::touch(sub(old[i].p, old[j].p)));
            }
        }
        for (i, row) in slots.iter().enumerate() {
            let mut ghoul_hits = 0;
            let swings = std::mem::take(&mut self.players[i].roster.a.sapling_hit);
            let sky_evades = std::mem::take(&mut self.players[i].roster.ice.sky_evades);
            for (j, &slot) in row.iter().enumerate() {
                let Some(slot) = slot else { continue };
                if !old[j].alive {
                    continue;
                }
                let active = live && old[i].alive;
                for (index, swing) in swings.iter().enumerate() {
                    let Some((_, from, damage)) = swing.filter(|&(s, _, _)| active && s == slot)
                    else {
                        continue;
                    };
                    if self.players[i].roster.a.branch_cover(from, old[j].p) {
                        continue;
                    }
                    if self.defend(i, j, from, damage, evading[j], true) {
                        continue;
                    }
                    // Frostbone fires a bolt from its own position. Treants swing in melee.
                    let mut strike = Strike::touch(sub(old[j].p, from));
                    if self.players[i].roster.hero() == Ghoul {
                        if sand[j].is_some_and(|face| dot(towards(old[j].p, from), face) > 0.05) {
                            let reflected = self.parry_projectile(j, from, damage);
                            pet_damage[i][elder::SAPLING + index] += bonuses[j].apply(reflected);
                            continue;
                        }
                        strike = strike.sounding(HitSound::Hound);
                    }
                    record(i, j, damage, strike);
                }
                let contact = outgoing[i][j];
                let incoming = contact.damage;
                if active
                    && sky_evades & (1 << slot) != 0
                    && incoming == 0.
                    && self.labels[j].at != self.frame
                {
                    self.labels[j].block(self.frame, "EVADE");
                    self.players[j].roster.a.lens.close_call(true);
                }
                let a = &self.players[i].roster.a;
                // A fixed seal can be on the defender's side of an ice
                // wall even after Varek moves behind the opposite side.
                let from = if a.hero == Varek && self.players[j].roster.hero() == Colossus {
                    self.players[i].roster.varek.bell_origin(contact.strike.origin).unwrap_or(a.p)
                } else if a.hero == Ghoul {
                    contact.strike.origin.unwrap_or(a.p)
                } else {
                    a.p
                };
                let moved = sub(a.foes[slot].p, old[j].p);
                let catching = openings[i] & (1 << slot) != 0;
                if catching && a.hero == Boran {
                    // A body can have only one carrier. Two simultaneous
                    // grabs of the same target cancel each other.
                    let victim = &self.players[j].roster.a;
                    if (victim.tumbling() && !victim.response.can_catch_leap(i)) || (0..N).any(|k| {
                        k != i && slots[k][j].is_some_and(|s| self.players[k].combo_holds() & (1 << s) != 0)
                    }) {
                        rejected[i] |= 1 << slot;
                    }
                }
                let blocked = active
                    && ((catching && a.branch_cover(old[i].p, old[j].p))
                        || (screened[i][j] && (incoming == 0. || contact.strike.sound.periodic()))
                        || (incoming > 0. && a.branch_stops(old[i].p, old[j].p, contact.strike)));
                // A fire already on the victim is not a new projectile to parry.
                let blockable =
                    (incoming > 0. && contact.strike.sound != HitSound::BurnTick) || catching;
                let stopped = if blocked {
                    self.labels[j].block(self.frame, "BRANCH BLOCK");
                    true
                } else if active {
                    let r = &mut self.players[j].roster;
                    if blockable
                        && !evading[j]
                        && !contact.strike.sound.periodic()
                        && r.hero() == Saya
                        && r.swallow.parry(&mut r.a, old[i].p)
                    {
                        self.labels[j].block(self.frame, "PARRY");
                        true
                    } else {
                        self.defend(i, j, from, incoming, evading[j], blockable)
                    }
                } else {
                    true
                };
                if stopped || rejected[i] & (1 << slot) != 0 {
                    if self.players[i].roster.hero() == Bekonto {
                        self.players[i].roster.hunter.reject_arrows(slot);
                    }
                    if self.players[i].roster.hero() == Varek {
                        self.players[i].roster.varek.reject_stake(slot);
                        self.players[i].roster.varek.reject_bell(slot);
                    }
                    if catching {
                        rejected[i] |= 1 << slot;
                    }
                    let winter = self.players[i].roster.ice.winter_live();
                    let target = &mut self.players[i].roster.a.foes[slot];
                    // The old seed's timer already advanced this substep.
                    // Restoring an expired warning would detonate it again.
                    *target = Dummy {
                        parasite: target.parasite,
                        ..status[i][j]
                    };
                    target.tick();
                    // A parry can reject Winter's blast, not undo its release.
                    if !winter {
                        target.clear_frost();
                    }
                    if blocked {
                        // Already applied effects tick on the body. A new
                        // stopped hit cannot cancel their damage or timer.
                        let stun = target.stun;
                        if self.players[i].roster.hero() == Kumbaba {
                            self.players[i].ward.stunned[slot] = stun;
                        }
                        if incoming > 0.
                            && contact.strike.sound.periodic()
                            && !evading[j]
                            && !self.players[j].roster.a.immune
                        {
                            record(i, j, incoming, contact.strike);
                        }
                    }
                    continue;
                }
                let target = &mut self.players[i].roster.a.foes[slot];
                grounded[j] |= target.pull_down && incoming > 0.;
                if target.seed_hit {
                    target.parasite = elder::Parasite::apply();
                }
                interrupt[j] |= catching;
                record(i, j, incoming, contact.strike);
                if incoming > 0. && self.players[i].roster.hero() == Ghoul {
                    ghoul_hits |= 1 << slot;
                    self.players[i].roster.master.confirm_swarm(slot);
                }
                if incoming > 0. && self.players[i].roster.hero() == Boran {
                    self.players[i].roster.boran.confirm_fist(slot);
                }
                // Overlapping pulls use the stronger displacement, never
                // two full steps in one tick or the last caster in the loop.
                if len(moved) > len(pull[j]) {
                    pull[j] = moved;
                }
            }
            let roster = &mut self.players[i].roster;
            if roster.hero() == Ghoul {
                roster.master.resolve_assist(&roster.a, ghoul_hits);
            }
        }
        // Q may have replaced the opening snapshot during f.tick(). This
        // check prevents damage from carrying over to the replacement summon.
        for (i, row) in pet_damage.into_iter().enumerate() {
            let roster = &mut self.players[i].roster;
            for (k, damage) in row.into_iter().enumerate() {
                if damage > 0. && (k < elder::SAPLING || roster.summon_id() == growth.sapling_ids[i])
                {
                    roster.hurt_summon(k, damage);
                }
            }
        }
        // Heart of Winter lets Silver Stake and Hunter Net apply control.
        let winter = self.players.each_ref().map(|f| {
            f.roster.hero() == Colossus && f.roster.ice.winter_live()
        });
        // Elder's roots share the net timer, but not Hunter Net's shield exception.
        let net_survives_shield = |caster: usize, victim: usize| {
            status[caster][victim].net > 0.
                || (winter[victim] && old[caster].hero == Some(Bekonto))
        };
        // Grant Silver Stake's shield and stun only after parries, immunity
        // and cover have resolved. Check absorption before control can
        // interrupt a roll or a channel, using the same combined hit below.
        for (i, row) in slots.iter().enumerate() {
            let Some(slot) = self.players[i].roster.varek.pending_stake() else {
                continue;
            };
            let Some(j) = row.iter().position(|&s| s == Some(slot)) else {
                continue; // Practice targets and lane units resolve on contact.
            };
            let victim = &self.players[j].roster.a;
            if contacts[j].damage * victim.reduction > victim.total_shield() {
                varek::Hunter::confirm_stake(&mut self.players[i].roster.a, slot);
                interrupt[j] = true;
            } else {
                // A fully absorbed stake still earns no shield, shove or flip.
                if winter[j] && contacts[j].damage > 0. {
                    varek::Hunter::stun_with_stake(&mut self.players[i].roster.a.foes[slot]);
                    interrupt[j] = true;
                }
                self.players[i].roster.varek.reject_stake(slot);
            }
        }
        // A transforming Boran still takes the opening hit. Resolve its
        // damage and attacker rewards normally, then discard new control
        // before any capture, interrupt or displacement can take effect.
        for j in 0..N {
            if !self.players[j].roster.a.resists_control() {
                continue;
            }
            interrupt[j] = false;
            pull[j] = O;
            for (i, row) in slots.iter().enumerate() {
                let Some(slot) = row[j] else { continue };
                let f = &mut self.players[i];
                if openings[i] & (1 << slot) != 0 {
                    rejected[i] |= 1 << slot;
                    if f.roster.hero() == StarBoy {
                        f.roster.a.immune = false;
                    }
                }
                // Keep damage-over-time, marks and damage. Age conditions
                // already present on press without extending their timers.
                let mut before = status[i][j];
                before.tick();
                let target = &mut f.roster.a.foes[slot];
                target.stun = before.stun;
                target.net = before.net;
                target.freeze = before.freeze;
                target.slow = before.slow;
                target.chill = before.chill;
                target.pull_down = false;
                if matches!(target.tag, "STUN" | "STUNNED" | "FROZEN" | "NETTED" | "ROOTED" | "GROUNDED") {
                    target.tag = before.tag;
                    target.tag_left = before.tag_left;
                }
                if f.roster.hero() == Kumbaba {
                    f.ward.stunned[slot] = before.stun;
                }
            }
        }
        // Resolve all attempts together. An evasion already active on
        // contact can avoid the ray, but a pending roll cannot start later.
        for (i, f) in self.players.iter_mut().enumerate() {
            if rejected[i] != 0 {
                match f.roster.hero() {
                    Saya => f.roster.swallow.missed_grab(&mut f.roster.a),
                    Boran => f.roster.boran.grab.reject(),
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
            if f.roster.hero() == Boran && openings[i] != 0 && rejected[i] == 0 {
                f.roster.boran.grab.confirmed();
            }
            if grounded[i] && !f.roster.a.armored && f.roster.a.z > 0. {
                f.interrupt_launch();
                f.roster.a.land_now();
            }
            if interrupt[i] {
                // Cancel the current cast and any buffered action on the
                // very first 120 Hz substep, including a roll in startup.
                f.interrupt_launch();
            }
        }
        let now = self.players.each_ref().map(|f| f.position);
        let mut absorbed = [false; N];
        for (i, &hit) in contacts.iter().enumerate() {
            let slow = self.control(i);
            let shielded_net = slow.net > 0. && slots.iter().enumerate().any(|(j, row)| {
                row[i].is_some_and(|slot| {
                    net_survives_shield(j, i) && self.players[j].roster.a.foes[slot].net > 0.
                })
            });
            let pinned = self.captured(i);
            let f = &mut self.players[i];
            // Rolling drives itself even with neutral input, so stun and
            // freeze must actually end it after evades and blocks resolve.
            if f.roster.hero() == Saya && slow.held() {
                f.roster.swallow.controlled(&mut f.roster.a, slow);
            }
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
            let drag = a.response.slide_step(true);
            if drag != O && len(drag) > len(pull[i]) {
                pull[i] = drag;
            }
            // A capture suppresses other forces, including a queued slide.
            if !pinned && pull[i] != O && !a.tumbling() && !a.resists_control() {
                f.position = a.walls.move_circle(f.position, pull[i], RADIUS, HEIGHT).pos;
            }
            a.p = f.position;
            if hit.damage > 0. && !a.immune {
                let j = source[i];
                if let Some(map) = &mut self.siege {
                    map.attacked(i, a.p, j, now[j]);
                }
                let amount = hit.damage * a.reduction;
                let absorb = a.absorb(amount);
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
                    } else {
                        self.arena_kd[j].0 += 1;
                        self.arena_kd[i].1 += 1;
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
                if a.carried.is_some() && hit.strike.group == crate::strike::Group::PrimalThrow {
                    // A shield pays for the hit. It cannot undo a grab
                    // that already passed the target's defenses.
                    a.hurl(hit.strike);
                }
                a.fx.burst(a.chest(), 9, if absorb > 0. { LILAC } else { PINK }, 104.);
                if !flying && a.tumbling() && a.hp > 0. {
                    if hit.strike.primal_leap {
                        a.response.mark_leap(displacement_source[i]);
                    }
                    if matches!(hit.strike.group, crate::strike::Group::Bicycle | crate::strike::Group::PrimalThrow) {
                        a.response.kick_owner = Some(j);
                    }
                    f.interrupt_launch();
                }
                f.roster.check_impact(old[i].p, old[i].z);
            }
            // Use the same shield rule for the interruption and the root below.
            let net_held = slow.net > 0. && (!absorbed[i] || shielded_net);
            if f.roster.hero() == Boran && !f.roster.tumbling() && f.roster.a.hp > 0.
                && (slow.stun > 0. || slow.freeze > 0.
                    || (net_held && (f.roster.boran.leap.busy() || f.roster.boran.charging()
                        || f.roster.boran.jumping())))
            {
                let leaping = f.roster.boran.leap.busy() || f.roster.boran.jumping();
                f.interrupt_launch();
                if leaping && f.roster.a.z > 0. {
                    f.roster.a.land_now();
                }
            }
            if f.roster.hero() == Varek && slow.held() {
                f.roster.varek.controlled(&mut f.roster.a, slow, net_held);
            }
            if f.roster.a.channeling
                && (slow.stun > 0.
                    || slow.freeze > 0.
                    || net_held
                    || (hit.strike.pull && f.roster.a.pulled()))
            {
                f.interrupt_launch();
            }
        }
        self.sync_carries(&slots);
        // Pose offsets are presentation only. Nets, armour and visibility
        // belong to a specific victim even when two heroes share a kit.
        for (j, &blocked) in absorbed.iter().enumerate() {
            let f = &self.players[j];
            let a = &f.roster.a;
            let (p, z, scale, hero) = (a.p, a.z, a.scale, a.hero);
            let down = a.tumbling() || a.knock.is_some();
            let pinned_for_skyfall = self.captured(j);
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
            let vanished = f.ward.concealed() || f.ward.phasing()
                || (hero == WindDancer && f.roster.wind.jete.ascending())
                || (siege && a.knock.is_some());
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
                target.forced_motion = down || pull[j] != O || pinned_for_skyfall;
                if blocked {
                    // A fully shielded hit cannot start or refresh a burn.
                    target.burn = status[i][j].burn;
                    target.burn.tick();
                }
                if down || (blocked && !net_survives_shield(i, j)) {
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

#[cfg(test)]
mod silver_contacts;
