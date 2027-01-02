//! Run-side adapter for AFOR's stable multi-target hit slots. Never recycle
//! slots within a room: burns, marks and the masks of a travelling cast are
//! indexed by their original victim, even between waves.
use super::*;

impl Run {
    pub(super) fn bind_targets(&mut self) {
        let f = &mut self.f;
        let mut points = [None; TARGET_COUNT];
        for (i, m) in self.monsters.iter().enumerate() {
            if m.targetable() {
                points[i] = Some(m.body());
            }
        }
        for d in &self.danger {
            if let Hazard::Thread { a, b, .. } = d.what {
                points[SLOTS + 2 * d.owner] = Some(a);
                points[SLOTS + 2 * d.owner + 1] = Some(b);
            }
        }
        f.ward.hidden_targets = 0;
        f.ward.hero_targets = 0;
        f.combat.lane_targets = 0;
        f.combat.skills.burning = 0;
        let legacy = !f.roster.hero().new_kit();
        let mut walls = if legacy {
            f.roster.a.walls.colliders.clone()
        } else {
            vec![]
        };
        for (i, p) in points.into_iter().enumerate() {
            let in_fire = p.is_some_and(|point| f.roster.a.on_fire_trail(point));
            let t = &mut f.roster.a.foes[i];
            let flag = 1u128 << i;
            let Some(p) = p else {
                f.ward.hidden_targets |= flag;
                if t.p != ABSENT {
                    *t = off();
                    f.ward.targets[i] = ABSENT;
                    f.ward.stunned[i] = 0.;
                    f.ward.clear_mark(i);
                    f.combat.fire.retire_target(i, ABSENT);
                    f.roster.hunter.retire_target(i);
                    f.roster.grove.retire_target(i);
                    f.roster.voids.retire_target(i);
                    f.roster.light.retire_target(i);
                    f.roster.varek.retire_target(i);
                    if f.combat.target == Some(i) {
                        f.combat.target = None
                    }
                }
                continue;
            };
            let needle = i >= SLOTS;
            t.p = p;
            t.hidden = false;
            if !needle && (t.burn.active() || in_fire) {
                f.combat.skills.burning |= flag;
            }
            t.structure = needle;
            t.pass_through = needle;
            t.snare_blocked = needle;
            // Keep hero-only techniques enabled without spawning an opponent
            // hero or granting monster utility objects a hero lock.
            t.form = (!needle).then_some(Scorch);
            t.scale = if !needle && self.monsters[i].kind.boss() {
                1.2
            } else {
                1.
            };
            if needle {
                // Scorch uses the non-solid lane mask for shots that can
                // strike an object without blocking the player's feet.
                f.combat.lane_targets |= flag;
            } else {
                f.ward.hero_targets |= flag;
                if legacy && !self.monsters[i].carried {
                    walls.push(Collider::new(
                        Solid::Round(15.),
                        p,
                        0.,
                        1.,
                        [t.z, t.z + t.scale * 68.],
                        usize::MAX,
                    ));
                }
            }
            f.ward.targets[i] = p;
            f.combat.fire.targets[i] = p;
            f.combat.fire.aim_height[i] = t.z + if needle { 20. } else { 42. * t.scale };
        }
        if legacy {
            f.world = World::new(walls);
        }
        if f.combat.target.is_some_and(|s| f.roster.a.foes[s].hidden) {
            f.combat.target = None;
        }
    }
    pub(super) fn resolve_contacts(&mut self) {
        // An immovable boss takes the enhanced throw on contact, without a recast.
        if let Some((i, _)) = self.f.roster.boran.carried() {
            if self.build.skills.has(E) && self.monsters.get(i).is_some_and(|m| m.kind.boss()) {
                let roster = &mut self.f.roster;
                roster.boran.grab.slam_boss(&mut roster.a, i);
            }
        }
        let mut hits = [Contact::default(); TARGET_COUNT];
        let a = &mut self.f.roster.a;
        hits[0] = std::mem::take(&mut a.dealt);
        for (id, amount, hit) in a.collateral.drain(..) {
            hits[id].add(amount, hit);
        }
        for (id, extra) in a.relics.extra_hits.drain(..) {
            hits[id].direct_hits += extra;
        }
        for (id, from, amount) in std::mem::take(&mut a.sapling_hit).into_iter().flatten() {
            hits[id].add(amount, Strike::touch(sub(a.foes[id].p, from)));
        }
        self.f.roster.ice.sky_evades = 0;
        if let Some(i) = self.f.roster.varek.pending_stake() {
            if hits[i].damage > 0. && i < SLOTS {
                varek::Hunter::confirm_stake(&mut self.f.roster.a, i);
            }
        }
        let held = self.f.combo_holds();
        let grip = self.f.roster.boran.carried();
        for (i, &hit) in hits.iter().enumerate().take(self.monsters.len()) {
            if !self.monsters[i].targetable() {
                continue;
            }
            if self.monsters[i].kind.boss() && hit.damage > 0. {
                if hit.strike.group == Group::Bicycle && self.build.skills.has(R) {
                    self.f
                        .roster
                        .a
                        .blast(self.monsters[i].p, 110., 24., 0., ORANGE);
                }
            }
            let caught = held & (1 << i) != 0;
            let t = &mut self.f.roster.a.foes[i];
            let start_z = t.z;
            if t.seed_hit {
                t.parasite = elder::Parasite::apply();
            }
            let m = &mut self.monsters[i];
            if m.kind.boss() {
                // Keep damage from melee chains, charged shots and ultimates.
                // Repeated control hits fill a single stagger bar.
                if (caught
                    || t.held()
                    || hit.strike.launch > 0.
                    || hit.strike.knock_up
                    || hit.strike.pull)
                    && m.cc_gate <= 0.
                {
                    m.cc_gate = 0.44;
                    m.guard += 0.34;
                    if m.guard >= 1. && m.stagger <= 0. {
                        m.stun(1.35);
                        m.guard = 0.;
                    }
                }
                t.stun = 0.;
                t.net = 0.;
                t.freeze = 0.;
                t.lift = None;
                t.z = 0.;
                t.p = m.p;
                self.f.ward.stunned[i] = 0.;
            } else {
                // Several native abilities move a target directly, e.g.
                // Gravity Pull, while others send knockback through Strike.
                let layout = road::get(self.stage);
                let body = m.kind.radius() + 2.;
                m.p = if t.p == m.body() {
                    m.p
                } else if let Some(map) = layout {
                    map.slide(m.p, t.p, body)
                } else {
                    safe(t.p, 22.)
                };
                if let Some((_, carry)) = grip.filter(|(slot, _)| *slot == i) {
                    m.p = if let Some(map) = layout {
                        map.slide(m.p, xy(carry.hand), body)
                    } else {
                        safe(xy(carry.hand), 23.)
                    };
                    t.z = (carry.hand[2] - 27.).max(0.);
                    m.stun(0.12);
                    if !m.carried {
                        self.f.roster.boran.grab.confirmed();
                    }
                    m.carried = true;
                    m.flight = O;
                    m.fly = 0.;
                    m.thrown = Group::Single;
                } else if m.carried {
                    t.z = 0.;
                    m.carried = false;
                }
                if caught || t.stun > 0. || t.freeze > 0. || t.lift.is_some() {
                    m.stun(0.10);
                }
                if t.net > 0.
                    && matches!(
                        m.cast,
                        Some(Cast {
                            act: Charge | Dive,
                            ..
                        })
                    )
                {
                    m.stun(0.15);
                }
                if hit.damage > 0. {
                    let axis = dir(hit.strike.along);
                    let push = tempo::court(hit.strike.push);
                    if hit.strike.pull && push > 0. {
                        m.flight = mul(axis, 7. * push.min(270.));
                    } else if hit.strike.launch > 0. || hit.strike.knock_up {
                        let strong =
                            matches!(hit.strike.group, Group::Bicycle | Group::PrimalThrow);
                        m.thrown = hit.strike.group;
                        m.fly = if strong {
                            0.47 + 0.16 * (0.2 + hit.strike.launch / 3000.)
                        } else {
                            0.32
                        };
                        m.launch = m.fly;
                        m.launch_z = start_z;
                        m.flight = mul(
                            axis,
                            if strong {
                                tempo::court(hit.strike.launch) / m.launch
                            } else {
                                (hit.strike.launch * 0.35).clamp(185., 510.)
                            },
                        );
                        m.stun(m.fly + 0.17);
                    } else if push > 0. {
                        m.flight = mul(axis, push.min(54.) * 7.);
                    }
                }
            }
            if hit.damage > 0. {
                let direct = hit.direct_hits > 0;
                let mut value = hit.damage * self.build.damage();
                if self.monsters[i].kind == Bell
                    && self.monsters[i].broken
                    && self.monsters[i].stagger > 0.
                {
                    value *= 1.35;
                }
                if self.f.roster.hero() == Boran {
                    self.f.roster.boran.confirm_fist(i);
                }
                for _ in 0..hit.direct_hits {
                    self.hits += 1;
                    if self.hits % 5 == 0 && self.build.stacks(Gift::Storm) > 0. {
                        let extra = 22. * self.build.stacks(Gift::Storm);
                        let pos = self.monsters[i].p;
                        if let Some(j) = self
                            .monsters
                            .iter()
                            .enumerate()
                            .filter(|(j, o)| *j != i && o.targetable() && dist(o.p, pos) < 340.)
                            .min_by(|a, b| dist(a.1.p, pos).total_cmp(&dist(b.1.p, pos)))
                            .map(|(j, _)| j)
                        {
                            self.beam(pos, self.monsters[j].p, 4., LILAC, 0.3);
                            self.damage_enemy(j, extra, true);
                        } else {
                            value += extra;
                        }
                        self.flare(pos, 60., LILAC, 0.33);
                        self.sound_at(Cue::ArcSnap, pos, 0.39, 1.31);
                    }
                }
                self.damage_enemy(i, value, direct);
                if i >= 2 && direct && self.throttle <= 0. {
                    self.sound_at(
                        if hit.strike.sound.heavy() {
                            Cue::Crush
                        } else {
                            Cue::SteelHit
                        },
                        self.monsters[i].p,
                        0.24,
                        1.1,
                    );
                }
            }
        }
        for i in 0..SLOTS {
            if hits[SLOTS + i * 2].damage > 0. || hits[SLOTS + i * 2 + 1].damage > 0. {
                self.cut_thread(i);
            }
        }
    }
    pub(super) fn cut_thread(&mut self, owner: usize) {
        let mut at = None;
        self.danger.retain(|d| {
            if d.owner == owner {
                if let Hazard::Thread { a, b, .. } = d.what {
                    at = Some((a, b));
                    return false;
                }
            }
            true
        });
        if let Some((p, q)) = at {
            self.flare(p, 34., PINK, 0.23);
            self.flare(q, 34., PINK, 0.23);
            self.sound_at(Cue::Snap, p, 0.36, 1.2);
        }
    }
    pub(super) fn damage_enemy(&mut self, i: usize, amount: f32, direct: bool) {
        if i >= self.monsters.len() || !self.monsters[i].targetable() || amount <= 0. {
            return;
        }
        let m = &mut self.monsters[i];
        let disrupted = direct && matches!(m.cast, Some(Cast { act: Kindle, .. }));
        if disrupted {
            m.stun(1.2);
        }
        m.hp = (m.hp - amount).max(0.);
        m.hit = 0.17;
        let kind = m.kind;
        let p = m.p;
        let dead = !m.alive();
        let phase = kind.boss() && !dead && !m.phase2 && m.hp <= m.cap * 0.5;
        if phase {
            m.phase2 = true;
            m.broken = false;
            if kind == Bell {
                m.link = road::get(self.stage).unwrap().link(m.p, true);
            }
            m.stun(0.71);
            m.guard = 0.;
        }
        if dead {
            m.death = 0.;
            m.dead_once = true;
            m.cast = None;
            m.reviving = [None; 2];
            if m.carried {
                self.f.roster.boran.grab.reject();
                m.carried = false;
            }
        }
        if disrupted {
            self.pop(p, 95., "LANTERN OUT", AQUA);
        }
        if phase {
            self.pop(p, kind.height() + 26., "PHASE TWO", SUN);
            self.flare(p, 155., kind.tint(), 0.65);
            self.sound_at(Cue::BellLock, p, 0.55, 0.72);
        }
        if amount >= 0.5 {
            let col = if !direct {
                ORANGE
            } else if amount >= 30. {
                SUN
            } else {
                WHITE
            };
            let text = format!("{:0.0}", amount);
            let d = if self.hits % 2 == 0 { 14. } else { -14. };
            self.pop(add(p, [d, 0.]), kind.height() + 8., text, col);
        }
        if !dead {
            return;
        }
        self.kills += 1;
        if self.kills % 10 == 0 {
            self.drops += 1;
            self.orbs.push(Orb { p, age: 0. });
            self.flare(p, 46., AQUA, 0.66);
            self.sound_at(Cue::WingChime, p, 0.54, 1.22);
        }
        self.cut_thread(i);
        self.danger.retain(|d| {
            d.owner != i || matches!(d.what, Hazard::Bolt { .. } | Hazard::Wave { .. })
        });
        self.flare(
            p,
            if kind.boss() { 186. } else { 62. },
            kind.tint(),
            if kind.boss() { 0.87 } else { 0.38 },
        );
        self.f.roster.a.fx.burst(
            pt(p, 36.),
            if kind.boss() { 44 } else { 14 },
            kind.tint(),
            149.,
        );
        self.sound_at(
            if kind.boss() {
                Cue::TowerDown
            } else {
                Cue::Masonry
            },
            p,
            if kind.boss() { 0.65 } else { 0.30 },
            if kind.boss() { 0.83 } else { 1.19 },
        );
        let blast = 16. * self.build.stacks(Gift::Ash);
        if blast > 0. {
            self.flare(p, 133., AMBER, 0.36);
            for j in 0..self.monsters.len() {
                if j != i && dist(self.monsters[j].p, p) < 133. {
                    self.damage_enemy(j, blast, false);
                }
            }
        }
    }

    pub(super) fn collect_orbs(&mut self, cleared: bool) {
        let to = self.f.position;
        let mut pickup = 0;
        let live = self.f.roster.a.hp > 0.;
        self.orbs.retain_mut(|o| {
            o.age += STEP;
            let gap = dist(o.p, to);
            if o.age > 0.25 && (gap < 139. || cleared) {
                o.p = mix(o.p, to, sat(STEP * if cleared { 8. } else { 5. }));
                if live && (gap < 28. || cleared && o.age > 1.17) {
                    pickup += 1;
                    return false;
                }
            }
            true
        });
        self.collected += pickup;
        for _ in 0..pickup {
            self.restore(self.max_hp() * 0.10);
        }
    }
    pub(super) fn hurt(&mut self, owner: usize, from: V, base: f32, projectile: bool) {
        let p = self.f.position;
        if self.f.roster.a.hp <= 0. || self.grace > 0. {
            return;
        }
        if self.f.ward.phasing() || self.f.roster.a.immune {
            self.f.roster.a.lens.close_call(true);
            return;
        }
        let amount = base * self.room().attack * self.build.taken();
        if projectile {
            if self
                .f
                .roster
                .grove
                .block_shot(from, p, self.build.skills.has(B))
            {
                self.flare(p, 33., GREEN, 0.25);
                return;
            }
            if let Some(slot) = self.f.roster.a.ice_wall.intercept(from, p) {
                self.f.roster.a.ice_wall.hit(slot, amount);
                self.flare(p, 30., ICE, 0.19);
                return;
            }
        }
        let dir_from = towards(p, from);
        let guard = self.f.ward.guarding() && dot(dir_from, polar(self.f.yaw)) > 0.05;
        let parry = self.hero() == Saya && self.f.roster.swallow.parry(&mut self.f.roster.a, from);
        if guard || parry || self.wards > 0 {
            self.grace = 0.25;
            if !guard && !parry {
                self.wards -= 1;
            }
            self.pop(p, 91., if guard || parry { "PARRIED" } else { "WARD" }, ICE);
            self.sound_at(Cue::Parried, p, 0.43, 1.);
            self.flare(p, 56., ICE, 0.35);
            if guard && self.f.ward.parry_upgrade(projectile) {
                self.f.roster.a.upgrade_shield(B, 3.);
            }
            if guard && projectile {
                self.beam(p, from, 4., SUN, 0.25);
                self.damage_enemy(owner, base * 1.6, true);
            }
            return;
        }
        let a = &mut self.f.roster.a;
        let amount = amount * a.reduction;
        let absorb = a.absorb(amount);
        let hp = (amount - absorb).max(0.);
        a.hp = (a.hp - hp).max(0.);
        a.lens.hurt(absorb > 0.);
        let d = mul(dir_from, -1.);
        if hp > 0. {
            a.hurt = 0.18;
            a.last_hit = d;
            a.react(
                hp,
                Strike::blow(d, 0, if projectile { 0. } else { 38. }, 0.),
                d,
            );
        }
        self.grace = 0.41;
        self.flare(p, 37., if hp > 0. { PINK } else { ICE }, 0.24);
        self.sound_at(
            if hp > 0. { Cue::FlailHit } else { Cue::Absorb },
            p,
            0.41,
            0.92,
        );
        self.pop(
            p,
            90.,
            if hp > 0. {
                format!("-{:0.0}", hp)
            } else {
                "SHIELDED".to_string()
            },
            if hp > 0. { PINK } else { ICE },
        );
        if hp > 0. && owner < self.monsters.len() && self.build.stacks(Gift::Thorn) > 0. {
            self.beam(p, from, 3., GREEN, 0.29);
            self.damage_enemy(owner, 20. * self.build.stacks(Gift::Thorn), false);
        }
    }
}
