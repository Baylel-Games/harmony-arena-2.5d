//! Live roster changes are single simulation inputs. The pristine template
//! already contains every kit. Avoid file loads, scene edits and wall time
//! when the same transition is simulated again by a late network input.
use super::*;

#[derive(Clone, Default)]
pub(super) struct PlayerSwitch {
    pub(super) at: u32,
    // These resources don't have a corresponding action on every hero.
    // Store absolute 60 Hz deadlines so they keep recharging off the field.
    fuel: u32,
    blooms: (usize, u32),
    bolts: Option<(bekonto::Tip, usize, u32, u32)>,
    rolls: [u32; bekonto::ROLL_CHARGES],
    scissors: [u32; saya::DASH_CHARGES],
    pursuit: [u32; varek::PURSUIT_CHARGES],
    flickers: [u32; star_boy::FLICKER_CHARGES],
    detonations: [u32; abaraku::DETONATE_CHARGES],
    // Pirouette can start on either 120 Hz substep. Keep that precision.
    pirouette: u32,
}

impl PlayerSwitch {
    pub(super) fn digest(&self, mut add: impl FnMut(u32)) {
        add(self.at);
        add(self.fuel);
        if self.pirouette != 0 {
            add(self.pirouette);
        }
        add(self.blooms.0 as u32);
        add(self.blooms.1);
        if let Some((tip, ammo, swap, reload)) = self.bolts {
            add(tip as u32);
            add(ammo as u32);
            add(swap);
            add(reload);
        }
        for &until in self
            .rolls
            .iter()
            .chain(&self.scissors)
            .chain(&self.pursuit)
            .chain(&self.flickers)
            .chain(&self.detonations)
        {
            add(until);
        }
    }

    fn transfer(&mut self, frame: u32, old: &Field, next: &mut Field) {
        self.at = frame;
        let deadline = |time: f32| frame + (time * 60.).round() as u32;
        let left = |until: u32| until.saturating_sub(frame) as f32 / 60.;
        let queue = |slots: &mut [u32], spent: usize, first: f32, period: f32| {
            for (i, slot) in slots.iter_mut().enumerate() {
                *slot = if i < spent {
                    deadline(first + period * i as f32)
                } else {
                    0
                };
            }
        };
        match old.roster.hero() {
            WindDancer => {
                let ticks = old.roster.wind.footwork.recharge;
                self.pirouette = if ticks == 0 {
                    0
                } else {
                    frame * 2 + u32::from(ticks)
                };
            }
            Scorch => self.fuel = deadline(old.combat.skills.refuel_time()),
            Saya => self.scissors = old.roster.swallow.refills.map(deadline),
            Varek => self.pursuit = old.roster.varek.refills.map(deadline),
            Elder => self.blooms = (old.roster.grove.spent, deadline(old.roster.grove.refill)),
            StarBoy => {
                let light = &old.roster.light;
                queue(
                    &mut self.flickers,
                    light.spent,
                    light.refill,
                    star_boy::FLICKER_REFILL,
                );
            }
            Bekonto => {
                let h = &old.roster.hunter;
                queue(&mut self.rolls, bekonto::ROLL_CHARGES - h.rolls, h.refill, bekonto::ROLL_REFILL);
                self.bolts = Some((h.tip, h.ammo, deadline(h.swap), deadline(bekonto::RELOAD - h.reload)));
            }
            Abaraku => {
                let times = &old.roster.voids.renew;
                self.detonations =
                    std::array::from_fn(|i| times.get(i).copied().map_or(0, deadline));
            }
            _ => {}
        }
        let hero = next.roster.hero();
        match hero {
            WindDancer => {
                next.roster.wind.footwork.recharge =
                    self.pirouette.saturating_sub(frame * 2) as u16;
            }
            Scorch => next.combat.skills.refuel_in(left(self.fuel)),
            Saya => next.roster.swallow.refills = self.scissors.map(left),
            Varek => next.roster.varek.refills = self.pursuit.map(left),
            Elder if self.blooms.1 > frame => {
                next.roster.grove.spent = self.blooms.0;
                next.roster.grove.refill = left(self.blooms.1);
            }
            StarBoy => {
                let light = &mut next.roster.light;
                let mut pending = self.flickers.map(left).into_iter().filter(|&t| t > 0.);
                light.spent = pending.clone().count();
                light.refill = pending.next().unwrap_or(0.);
            }
            Bekonto => {
                let h = &mut next.roster.hunter;
                let mut pending = self.rolls.map(left).into_iter().filter(|&t| t > 0.);
                h.rolls = bekonto::ROLL_CHARGES - pending.clone().count();
                h.refill = pending.next().unwrap_or(0.);
                if let Some((tip, ammo, swap, reload)) = self.bolts {
                    h.tip = tip;
                    h.swap = left(swap);
                    h.ammo = ammo;
                    if ammo == 0 {
                        if reload <= frame {
                            h.ammo = bekonto::QUIVER_CAPACITY;
                        } else {
                            h.reload = (bekonto::RELOAD - left(reload)).max(0.);
                        }
                    }
                }
            }
            Abaraku => {
                next.roster
                    .voids
                    .renew
                    .extend(self.detonations.map(left).into_iter().filter(|&t| t > 0.));
            }
            _ => {}
        }
        // The same key inherits the remaining seconds, including R. The
        // basic attack differs (melee combo, magazine, beam, etc.).
        for slot in B..=JUMP {
            let (remaining, total) = old.recharge(slot);
            match hero {
                Kumbaba => next.ward.inherit_recharge(slot, remaining),
                Scorch => next.combat.skills.inherit_recharge(slot, remaining),
                _ => {
                    next.roster.a.cd[slot] = remaining;
                    next.roster.a.total[slot] = total;
                }
            }
        }
        // Scorch stores inherited jump time but has no fixed duration for
        // its fuel-driven jet. Restore the Vault bar on a switch back.
        if hero == Varek && next.roster.a.cd[JUMP] > 0. && next.roster.a.total[JUMP] == 0. {
            next.roster.a.total[JUMP] = varek::VAULT_CD.max(next.roster.a.cd[JUMP]);
        }
        if hero == Boran {
            next.roster.boran.inherit_recharge(&next.roster.a.cd);
        }
    }
}

pub(super) fn teammate_has(heroes: &[Hero], seat: usize, hero: Hero) -> bool {
    (seat & 1..heroes.len())
        .step_by(2)
        .any(|other| other != seat && heroes[other] == hero)
}

impl<const N: usize> Contest<N> {
    // next_heroes tracks live changes as well as locked rematch votes.
    // A fallen teammate still owns their hero when they respawn.
    pub(super) fn teammate_has(&self, seat: usize, hero: Hero) -> bool {
        self.siege.is_some() && teammate_has(&self.next_heroes, seat, hero)
    }

    pub(super) fn choose_starter(&mut self, i: usize, hero: Hero) {
        if self.initial[i].roster.hero() == hero {
            return;
        }
        // Keep rollback snapshots and the other player's spawn intact.
        let starter = &mut Arc::make_mut(&mut self.initial)[i].roster;
        starter.a.hero = hero;
        starter.a.hp = hero.hp();
        starter.cursor = hero;
    }

    pub(super) fn switch_hero(&mut self, i: usize, hero: Hero) {
        if self.teammate_has(i, hero) {
            self.players[i].roster.a.say(HERO_TAKEN);
            return;
        }
        if self.players[i].roster.hero() == hero || self.players[i].ward.flurry_active() {
            return;
        }
        self.choose_starter(i, hero);
        self.next_heroes[i] = hero;
        let mut next = self.initial[i].clone();
        let old = &mut self.players[i];
        // A live swap ends airborne skills. Pass the landing cooldown to
        // the next kit just like any other recharge on the same key.
        old.roster.a.finish_vault();
        if old.roster.hero() == Abaraku {
            let roster = &mut old.roster;
            roster.voids.finish_phase(&mut roster.a);
        }
        self.switches[i].transfer(self.frame, old, &mut next);
        next.position = old.position;
        next.yaw = old.yaw;
        next.rng = old.rng.clone();
        let prev = &old.roster.a;
        let a = &mut next.roster.a;
        a.p = next.position;
        a.yaw = next.yaw;
        a.lens.clone_from(&prev.lens);
        a.time = prev.time;
        a.level_bonus = prev.level_bonus;
        a.hp = (prev.hp / prev.max_hp()).clamp(0., 1.) * a.max_hp();
        a.hurt = prev.hurt;
        // Statuses on the shooter's foe slots belong to the people hit.
        // Keep catches, forced movement and KO, never the old kit's casts,
        // shields, minions summoned by a spell, or projectiles.
        a.foes.clone_from(&prev.foes);
        if prev.hero == Colossus {
            for foe in &mut a.foes {
                foe.clear_frost();
            }
        }
        if prev.hero == Elder {
            // An untriggered seed belongs to this caster. It cannot pause
            // while playing another hero and spring back after a swap.
            for foe in &mut a.foes {
                foe.parasite = Default::default();
            }
        }
        a.response.clone_from(&prev.response);
        a.knock.clone_from(&prev.knock);
        if a.tumbling() || a.knock.is_some() {
            a.z = prev.z;
            a.vz = prev.vz;
            a.vel = prev.vel;
        }
        if a.hp > 0. {
            a.fx.shock(a.p, 45., hero.color(), 0.34);
            a.fx.burst(a.chest(), 12, hero.color(), 115.);
        }
        self.players[i] = next;
    }
}
