//! Offline opponent. It sends exactly the same quantised controls as a
//! human. No direct damage, invulnerability, altered speed or free casts.
use super::*;
mod navigation;
pub(super) use navigation::waypoint;

// Ten visual samples per second. The newest sample is still being
// processed: the bot aims from what it could have seen 100–200 ms ago.
const SAMPLE: u32 = 6;
#[derive(Clone, Copy, Default)]
pub(super) struct Sight {
    incoming: Option<V>,
    observed: Option<V>,
    velocity: V,
    at: u32,
}

impl Sight {
    pub(super) fn observe(&mut self, time: u32, point: Option<V>) {
        let Some(p) = point else {
            // A hidden hero or a respawn breaks the trajectory completely.
            *self = Self::default();
            return;
        };
        if self.incoming.is_some() && time - self.at < SAMPLE {
            return;
        }
        let last = self.observed;
        self.observed = self.incoming.replace(p);
        self.at = time;
        self.velocity = match (last, self.observed) {
            (Some(from), Some(to)) => {
                let v = mul(sub(to, from), 60. / SAMPLE as f32);
                if len(v) > RUN * 1.65 {
                    O
                } else {
                    limited(O, v, RUN)
                }
            }
            _ => O,
        };
    }

    fn lead(self, p: V, q: V, hero: Hero, time: u32, seat: usize) -> V {
        let distance = dist(p, q);
        let travel = match hero {
            Bekonto => distance / tempo::court(8200.),
            Scorch => distance / tempo::FIRE_SPEED,
            StarBoy => 0.11,
            Elder => 0.17,
            _ => 0.,
        };
        let age = (time - self.at + SAMPLE + 1) as f32 / 60.;
        let prediction = mul(self.velocity, age * 0.84 + travel * 0.78);
        // Keep a small, slowly varying angular error. Distant targets
        // are harder to hit. No random rolls or access to the next input.
        let phase = self.at as f32 * 0.073 + seat as f32 * 2.37;
        let sway = 0.5 + 0.5 * len(self.velocity) / RUN;
        let drift = (phase.sin() * 0.039 + (phase * 0.47).cos() * 0.022) * distance * sway;
        offset(
            add(q, limited(O, prediction, 80.)),
            side(towards(p, q)),
            drift,
        )
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Focus {
    Road,
    Building,
    Soldier,
    Rival,
}

impl Siege {
    // Stay in a crossing once committed. Outside the river an invasion
    // outranks the push, except during an actual race to the enemy crystal.
    fn attack_lane(&self, duel: &Duel, i: usize, seen: Option<V>) -> usize {
        let f = &duel.players[i];
        let here = sub(f.position, HOME);
        let side = sign(i);
        let home = here[0] * side;
        let current = usize::from(here[1] > 0.);
        let on_bridge = [-CROSS, 0., CROSS]
            .iter()
            .any(|&x| (here[0] - x).abs() < BRIDGE);
        if on_bridge && here[1].abs() < BANK + 37. && f.input.mv[1].abs() > 0.22 {
            return usize::from(f.input.mv[1] > 0.);
        }
        let v = sub(seen.unwrap_or(HOME), HOME);
        // Once a wave makes contact, let it take aggro and stay for a
        // short siege instead of immediately running back across the map.
        let goal = self.march_goal(i, current);
        let finishing = (self.vulnerable(core_id(1 - i)) && home < -FORK + 160.)
            || (self.pushing[goal] && dist(f.position, self.posts[goal].p) < 410. && home < -255.);
        if seen.is_some()
            && !finishing
            && v[1].abs() > BANK + 40.
            && v[0] * side > 58.
            && (home > -598. || v[0] * side > 890.)
        {
            return usize::from(v[1] > 0.);
        }
        if home < -FORK + 45. && self.vulnerable(core_id(1 - i)) {
            return usize::from(self.posts[post_id(1 - i, 0, 2)].alive());
        }
        let yard = home > FORK && here[1].abs() < BANK + 35.;
        if self.vulnerable(core_id(1 - i)) && !self.vulnerable(core_id(i)) && home > -FORK {
            return usize::from(self.posts[post_id(1 - i, 0, 2)].alive());
        }
        if !yard {
            return current;
        }
        // At home, meet a wave threatening a tower or keep working the
        // breached lane. Look for an alternative when a push repeatedly dies.
        let pressure = |lane| {
            self.units
                .iter()
                .filter(|u| u.alive() && u.team != i && u.lane == lane)
                .map(|u| (u.p[0] - HOME[0]) * side)
                .fold(0., f32::max)
        };
        let siege = [pressure(0), pressure(1)];
        if siege[0].max(siege[1]) > 460. {
            return usize::from(siege[0] < siege[1]);
        }
        let strength = |lane| {
            (0..3)
                .map(|t| self.posts[post_id(1 - i, lane, t)].hp)
                .sum::<f32>()
        };
        let remaining = [strength(0), strength(1)];
        // Alternate the opening lane on a rematch while both lanes are intact.
        let best = if remaining[0] == remaining[1] {
            usize::from(duel.round.is_multiple_of(2))
        } else {
            usize::from(remaining[1] < remaining[0])
        };
        // If a defended lane stalls, pressure the other flank rather than
        // colliding with the same defender at mid on every respawn.
        let stalled = self
            .time
            .saturating_sub(self.notice.map_or(0, |(t, _, _)| t))
            > 5 * WAVE;
        if self.deaths[i] % 3 == 2
            && (remaining[best] > TOWER_HP.iter().sum::<f32>() * 0.644
                || (stalled && remaining[best] > 0. && !self.vulnerable(core_id(i))))
        {
            1 - best
        } else {
            best
        }
    }

    /// The three bridge mouths and the two open ends are the only
    /// connections. Approach perpendicularly instead of pushing at a bank.
    fn route(&self, rel: V, rail: f32, side: f32) -> Option<V> {
        if rel[1] * rail > BANK + 57. || (rel[0] * side > FORK && rel[1] * rail >= -BANK - 18.) {
            return None;
        }
        let x = rel[0];
        let span = [-FORK - 160., -CROSS, 0., CROSS, FORK + 160.];
        let dx = |p: &f32| (p - x).abs() - side * p * 0.14;
        let gate = *span.iter().min_by(|a, b| dx(a).total_cmp(&dx(b))).unwrap();
        Some(waypoint(at(x, rel[1]), at(gate, rail * (BANK + 159.))))
    }
    // Visit the near camp on a rotation or a fresh push. Defending against
    // a visible invasion takes priority over farming experience.
    fn camp_order(&self, f: &Field, i: usize, lane: usize, seen: Option<V>) -> Option<Command> {
        let c = 2 * i + lane;
        let home = camp_center(c);
        let a = &f.roster.a;
        let p = f.position;
        let nearby = dist(home, p);
        let fighting = self.focus[c] == Some(i);
        if self.camp_timer[c] > 0
            || self.time < 24 * 60
            || nearby > 580.
            || (p[0] - home[0]).abs() > 221.
            || a.hp < a.hero.hp() * if fighting { 0.25 } else { 0.61 }
            || seen.is_some_and(|q| dist(p, q) < 472. || (q[0] - HOME[0]) * sign(i) > 620.)
            || (!fighting
                && self
                    .units
                    .iter()
                    .any(|u| u.alive() && u.team != i && u.lane == lane && dist(u.p, p) < 465.))
        {
            return None;
        }
        let target = [c * 2, c * 2 + 1]
            .into_iter()
            .filter_map(|j| self.wild[j].body())
            .min_by(|&q, &r| dist(p, q).total_cmp(&dist(p, r)))?;
        let d = dist(p, target);
        let (approach, attack) = match a.hero {
            Kumbaba => {
                let ready = d <= f.ward.next_slash_radius() && a.clear(p, target);
                (!ready, ready)
            }
            Colossus => (d > 43., d < 69.),
            _ => (d > 223., d < 391.),
        };
        let mut keys = Keys::default();
        if approach || nearby > 270. {
            keys.mv = towards(p, waypoint(p, target));
        }
        if nearby < 340. && attack {
            keys.hero.attack_held = true;
            keys.primary = self.time.is_multiple_of(18);
        }
        if nearby < 330. && self.time.is_multiple_of(43) {
            match a.hero {
                Scorch | StarBoy => keys.skills[1] = true,
                Kumbaba => keys.skills[0] = true,
                Elder if self.progress[i].has(Q) && a.ready(Q) => keys.skills[0] = true,
                Colossus | Elder => keys.hero.giant = true,
                Abaraku => keys.skills[2] = true,
                Bekonto => keys.hero.number = 3,
            }
        }
        if a.hero == Colossus && f.roster.ice.rolling() {
            keys.hero.dash = true;
        }
        self.progress[i].filter(&mut keys, a.z);
        Some(Command::free_point(&keys, target))
    }

    fn march_goal(&self, i: usize, lane: usize) -> usize {
        (0..3)
            .map(|tier| post_id(1 - i, lane, tier))
            .find(|&j| self.posts[j].alive())
            .unwrap_or(core_id(1 - i))
    }
    pub(in crate::roster::duel) fn bot(&self, duel: &Duel, i: usize) -> Command {
        if matches!(duel.phase, Phase::Won(_)) {
            return Command::vote(duel.players[i].roster.hero());
        }
        if matches!(duel.phase, Phase::Ready(_) | Phase::Live(_)) {
            if let Some(slot) = self.progress[i].bot_pick(duel.players[i].roster.hero()) {
                return Command::learn(slot);
            }
        }
        if self.down(i) || !matches!(duel.phase, Phase::Live(_)) {
            return Command::default();
        }
        let f = &duel.players[i];
        let a = &f.roster.a;
        let rival = &duel.players[1 - i];
        let hero = a.hero;
        let side = sign(i);
        // Once the first warning is painted the player can sidestep it.
        // Do not swivel after a dash or a newly arrived wave of minions.
        if hero == Colossus {
            if let Some(axis) = f.roster.ice.fault_windup() {
                return Command::free_point(&Keys::default(), offset(f.position, axis, 300.));
            }
        }
        let sight = self.sightings[1 - i];
        let seen = sight.observed.filter(|_| {
            !self.down(1 - i)
                && !rival.ward.concealed()
                && !rival.ward.phasing()
                && self.safe[1 - i] == 0
        });
        let lane = self.attack_lane(duel, i, seen);
        let rail = sign(lane);
        let objective = self.march_goal(i, lane);
        let fort = self.posts[objective];
        let p = f.position;
        let rel = sub(p, HOME);
        let dist_to_post = dist(p, fort.p);
        let escorted = self.pushing[objective];
        let melee = matches!(hero, Kumbaba | Colossus);
        let attack_range = match hero {
            Kumbaba => f.ward.next_slash_radius(),
            Colossus => 77.,
            Elder => 730.,
            _ => 520.,
        };
        let ahead = rel[0] * side;
        let low = a.hp < 0.27 * hero.hp();
        // The volley already marks nearby soldiers. Aim it at a visible
        // tower as a player would, even after the last soldier falls.
        if hero == Bekonto && f.roster.hunter.airborne_volley() {
            let at = if dist_to_post < tempo::court(4000.) && a.clear(p, fort.p) {
                fort.p
            } else {
                seen.map_or(fort.p, |q| sight.lead(p, q, hero, self.time, i))
            };
            let mut k = Keys {
                primary: self.time.is_multiple_of(21),
                ..Keys::default()
            };
            k.hero.number = 3;
            return Command::free_point(&k, at);
        }
        if (!fort.core() || ahead > -FORK) && rel[1] * rail < BANK + 55. {
            if let Some(bridge) = self.route(rel, rail, side) {
                let v = towards(p, bridge);
                let mut k = Keys {
                    mv: v,
                    ..Keys::default()
                };
                k.hero.dash = dist(p, bridge) > 358.
                    && !matches!(hero, Colossus | Elder)
                    && self.time.is_multiple_of(63);
                return Command::free_point(&k, bridge);
            }
        }
        let press = (escorted && (!low || (fort.hp < 207. && a.hp > 39.)))
            || (fort.hp < 74. && a.hp > 59.)
            || (a.hp > 0.57 * hero.hp() && self.respawn[1 - i] > 101 && melee)
            || (fort.core() && a.hp > 0.41 * hero.hp());
        let waiting = !press && dist_to_post < fort.reach() + 75.;
        let danger = fort.focus == Some(Target::Hero(i))
            && dist_to_post < fort.reach() + 32.
            && !(press && (fort.core() || a.hp > hero.hp() * 0.45));
        let period = self.time + 17 * i as u32;
        if let Some(cmd) = self.camp_order(f, i, lane, seen) {
            return cmd;
        }
        // A short lookahead on the same rail used by the troops preserves
        // the turn around each base and avoids cutting through a grove.
        let s = lane_progress(p);
        let mut goal = if ahead > FORK + 280. && rel[1] * rail < 297. {
            lane_at(lane, side * (FORK + 343.), 0.)
        } else if (s - lane_progress(fort.p)) * side > 280. {
            lane_at(lane, s - side * 284., 0.)
        } else {
            fort.p
        };
        let mut enemy = None;
        let mut best = if melee { 451. } else { attack_range - 10. };
        let mut kind = Focus::Road;
        let mut bow = false;
        if dist_to_post < best && a.clear(p, fort.p) {
            best = dist_to_post;
            enemy = Some(fort.p);
            kind = Focus::Building;
        }
        for u in &self.units {
            if !u.alive() || u.team == i {
                continue;
            }
            let d = dist(u.p, p);
            if d < best + 61. && a.clear(p, u.p) && (kind == Focus::Building || d < best) {
                best = d;
                enemy = Some(u.p);
                kind = Focus::Soldier;
                bow = u.bow;
            }
        }
        let enemy_dist = seen.map_or(f32::INFINITY, |point| dist(p, point));
        if let Some(q) = seen {
            if enemy_dist < if melee { 429. } else { 421. }
                && (enemy_dist < best + 91. || kind == Focus::Building)
                && a.clear(p, q)
            {
                enemy = Some(q);
                kind = Focus::Rival;
            }
        }
        // Land damage in the brief window a wave gives us. Don't chase
        // a respawn through a vulnerable core or abandon a near-dead tower.
        let close_to_post = match hero {
            Kumbaba => dist_to_post <= attack_range,
            Colossus => dist_to_post < 81.,
            _ => false,
        };
        if (close_to_post || dist_to_post < if melee { 186. } else { 443. })
            && a.clear(p, fort.p)
            && ((fort.core() && (press || !melee))
                || (press
                    && (kind != Focus::Rival
                        || (matches!(hero, Bekonto | Elder) && escorted && enemy_dist > 195.)
                        || fort.hp < 146.
                        || (escorted && close_to_post))))
        {
            enemy = Some(fort.p);
            kind = Focus::Building;
        }
        let q = enemy.unwrap_or(goal);
        let d = dist(q, p);
        let in_reach = d <= attack_range;
        let engage = enemy.is_some();
        let mut keys = Keys::default();
        if engage {
            let stop = match hero {
                Kumbaba => attack_range,
                Colossus => 56.,
                _ if kind == Focus::Building => fort.reach() + 36.,
                Scorch => 407.,
                _ => 366.,
            };
            goal = if d > stop {
                q
            } else if kind == Focus::Rival && !melee && d < if hero == Scorch { 265. } else { 186. }
            {
                offset(p, towards(q, p), 66.)
            } else if kind == Focus::Rival && !melee && period % 192 < 45 {
                offset(
                    p,
                    crate::roster::side(towards(p, q)),
                    if period % 384 < 192 { 65. } else { -65. },
                )
            } else {
                p
            };
        }
        if waiting || danger {
            let retreat = if fort.core() { [0., rail] } else { [side, 0.] };
            if dist_to_post < fort.reach() + 41. || danger {
                goal = offset(fort.p, retreat, fort.reach() + 67.);
            } else if !engage || kind == Focus::Building {
                goal = p;
            }
        }
        // Don't stand just outside a tower trading health for nothing
        // with an archer. Draw it out until the next friendly wave arrives.
        let screened = melee
            && bow
            && !press
            && kind == Focus::Soldier
            && d > 74.
            && (hero != Kumbaba || !in_reach || waiting || danger)
            && dist(q, fort.p) < fort.reach() + 29.;
        if screened && d < 210. {
            goal = offset(q, towards(q, p), 232.);
        }
        if low
            && (enemy_dist < 400.
                || danger
                || (kind == Focus::Soldier && bow && d > 78. && d < 203.))
            && !(kind == Focus::Building && fort.hp < 72.)
        {
            goal = lane_at(lane, (s + side * 231.).clamp(-END, END), 0.);
        }
        if !danger && a.hp < hero.hp() * 0.92 && (kind != Focus::Building || !press) {
            if let Some(g) = self
                .globes
                .iter()
                .filter(|g| {
                    (g.team == i || self.time - g.born >= globes::RESERVED)
                        && dist(p, g.p) < 198.
                        && (press || dist(fort.p, g.p) > fort.reach() + 31.)
                        && a.clear(p, g.p)
                })
                .min_by(|a, b| dist(p, a.p).total_cmp(&dist(p, b.p)))
            {
                goal = g.p;
            }
        }
        if rel[0].abs() < FORK + 61. && (goal[1] - HOME[1]) * rail < BANK + 56. {
            goal[1] = HOME[1] + rail * (BANK + 82.);
        }
        if dist(p, goal) > 9. {
            keys.mv = towards(p, waypoint(p, goal));
        }
        let mut point = if kind == Focus::Rival {
            sight.lead(p, q, hero, self.time, i)
        } else {
            q
        };
        if engage {
            let attack = in_reach
                && (!melee || (!waiting && !danger) || (kind != Focus::Building && d < 70.));
            keys.hero.attack_held = attack;
            keys.primary = attack && period.is_multiple_of(18);
            if !waiting && !danger || !melee {
                let chance = |time: u32| time.is_multiple_of(39);
                match hero {
                    Scorch => {
                        keys.skills[0] = chance(period + 11);
                        keys.skills[1] = chance(period + 21);
                        keys.skills[2] = chance(period + 31);
                        keys.hero.giant = chance(period + 4);
                        keys.secondary = kind != Focus::Soldier && d < 461. && chance(period + 17);
                        // Keep Flame Dash for escaping a rush. The decision
                        // uses the last sighting, with the usual reaction delay.
                        if kind == Focus::Rival
                            && d < 188.
                            && self.progress[i].has(SHIFT)
                            && f.recharge(SHIFT).0 <= 0.
                            && period.is_multiple_of(14)
                        {
                            let away = towards(q, p);
                            let landing = offset(p, away, tempo::FLAME_DASH);
                            if a.clear(p, landing) && dist(landing, fort.p) > fort.reach() + 20. {
                                keys = Keys {
                                    mv: away,
                                    ..Default::default()
                                };
                                keys.hero.dash = true;
                            }
                        }
                    }
                    Kumbaba => {
                        // A long ground spin overshoots a tower. Close a
                        // contested gap with air blades and Mirage instead.
                        let ready = |slot| f.ward.recharge(slot).0 < 0.08;
                        let air = f.ward.action_detail().1;
                        keys.secondary = kind == Focus::Rival
                            && d < crate::kumbaba::FLURRY_RANGE - 25.
                            && ready(R)
                            && period.is_multiple_of(9);
                        keys.skills[0] = (air || !in_reach) && d > 96. && chance(period + 25);
                        keys.skills[1] = kind == Focus::Rival
                            && !in_reach
                            && d > 175.
                            && ready(E)
                            && period.is_multiple_of(29);
                        if !in_reach && d < 427. && !air && period % 116 == 15 && !low {
                            keys.hero.jump = true;
                        }
                        if air
                            && kind == Focus::Rival
                            && d < 86.
                            && ready(JUMP)
                            && !f.ward.action_detail().0
                        {
                            keys.hero.jump = period.is_multiple_of(9);
                        }
                        if air && d > 63. {
                            keys.primary = period.is_multiple_of(8);
                            keys.hero.attack_held = true;
                        }
                        if kind == Focus::Rival
                            && !in_reach
                            && d > 180.
                            && !low
                            && !air
                            && period % 255 < 23
                        {
                            keys.skills[2] = period.is_multiple_of(255);
                            keys.hero.guard_held = true;
                        }
                        keys.hero.giant = kind == Focus::Rival
                            && d > 220.
                            && dist_to_post > 983.
                            && chance(period + 10);
                    }
                    Colossus => {
                        keys.hero.giant = d > 85. && chance(period);
                        keys.skills[1] = d < 270. && chance(period + 14);
                        keys.skills[2] =
                            kind != Focus::Building && d > 169. && d < 380. && chance(period + 18);
                        keys.secondary = kind != Focus::Soldier && d < 314. && chance(period + 4);
                        // Commit to a charge long enough for an actual arc,
                        // then aim Skyfall at the currently selected enemy.
                        let leap = period % 192;
                        if leap == 0 && d > 187. && !low && a.ready(JUMP) {
                            keys.hero.jump = true;
                        }
                        keys.hero.space_held = leap < 36;
                        if f.roster.ice.can_skyfall(a) && a.z > 64. && d < a.z * 3.4 {
                            keys.primary = period.is_multiple_of(7);
                        }
                    }
                    Abaraku => {
                        keys.skills[0] = kind == Focus::Rival && chance(period);
                        keys.skills[1] = chance(period + 13);
                        keys.secondary = kind == Focus::Rival && chance(period + 30);
                        if period % 450 < 40 && kind != Focus::Building {
                            point = add(point, [0., 41.]);
                        }
                        keys.hero.giant = chance(period + 19);
                        keys.skills[2] = chance(period + 24);
                    }
                    Bekonto => {
                        // Slow a pursuer first. Poison a retreating hero,
                        // then switch back to impact bolts against stone.
                        keys.hero.number = match kind {
                            Focus::Rival if d < 192. => 2,
                            Focus::Rival if rival.roster.a.hp < 84. || d > 326. => 1,
                            _ => 3,
                        };
                        keys.hero.giant = kind == Focus::Rival && chance(period);
                        keys.skills[0] = kind != Focus::Building && chance(period + 10);
                        keys.skills[1] = kind == Focus::Rival && chance(period + 15);
                        // Break a wave or cover a push. Waiting for a hero
                        // alone wastes the volley after winning a duel.
                        if a.ready(R) && chance(period + 31) {
                            let wave = self
                                .units
                                .iter()
                                .filter(|u| u.team != i && u.alive() && dist(p, u.p) < 510.)
                                .take(3)
                                .count()
                                >= 3;
                            keys.secondary = kind == Focus::Rival
                                || wave
                                || (kind == Focus::Building && (escorted || fort.core()));
                        }
                        keys.primary |= period.is_multiple_of(28);
                        keys.hero.guard_held = period % 305 < 45;
                        keys.skills[2] = period % 305 == 1;
                    }
                    Elder => {
                        let rival = kind == Focus::Rival;
                        // Blooms cannot bite structures. Keep attacking a bare post,
                        // saving the wall for a fight, but spend existing branches.
                        let fight = matches!(kind, Focus::Soldier | Focus::Rival);
                        let summon = self.progress[i].has(Q)
                            && a.ready(Q)
                            && d < 550.
                            && (fight || escorted);
                        if rival && self.progress[i].has(R) && a.ready(R) && a.z <= 0. {
                            keys.secondary = period.is_multiple_of(SAMPLE);
                        } else if kind == Focus::Soldier
                            && self.progress[i].has(SHIFT)
                            && a.ready(SHIFT)
                            && a.z <= 0.
                            && !low
                            && !danger
                            && d < 370.
                            && dist(q, fort.p) > fort.reach() + 60.
                            && self.units.iter().any(|u| {
                                u.team != i && u.alive() && (1.0..70.).contains(&dist(q, u.p))
                            })
                        {
                            // Step onto a nearby leaf; the normal held attack
                            // will aim the aerial dive at the wave on takeoff.
                            point = offset(p, towards(p, q), tempo::court(250.));
                            keys.mv = towards(p, q);
                            keys.hero.dash = period.is_multiple_of(SAMPLE);
                        } else if summon && period.is_multiple_of(SAMPLE) {
                            keys.skills[0] = true;
                        } else if fight && a.ready(C) && d < 570. && chance(period + 7) {
                            keys.hero.giant = true;
                        } else if a.ready(E)
                            && rival
                            && d < 420.
                            && !low
                            && dist_to_post > 658.
                            && chance(period + 22)
                        {
                            keys.skills[1] = true;
                        } else if f.roster.grove.branches() > 0 {
                            keys.hero.guard_held = true;
                        } else if rival
                            && self.progress[i].has(B)
                            && a.ready(B)
                            && a.z <= 0.
                            && d > 156.
                            && period % 105 < 52
                        {
                            // Let the arm recover and request a wall at the
                            // bot's visual cadence, even after a long throw.
                            keys.hero.attack_held = false;
                            keys.primary = false;
                            keys.skills[2] = period.is_multiple_of(SAMPLE);
                        } else if rival && d < 128. && a.ready(SHIFT) && chance(period + 42) {
                            keys.hero.dash = true;
                        }
                    }
                    StarBoy => {
                        keys.skills[1] = chance(period);
                        keys.hero.giant = kind == Focus::Rival && d < 257. && chance(period + 21);
                        keys.secondary = kind == Focus::Rival && d < 290. && chance(period + 30);
                        // Use the light path through a duelist, then hover
                        // with RMB. Do not bounce into a defended tower.
                        if kind == Focus::Rival
                            && d < 314.
                            && dist_to_post > 658.
                            && !low
                            && a.ready(Q)
                            && period.is_multiple_of(67)
                        {
                            keys.skills[0] = true;
                            keys.hero.guard_held = true;
                        } else if a.z > 25. && a.cd[Q] > 6.05 {
                            keys.hero.guard_held = true;
                            keys.hero.giant = false;
                            keys.secondary = false;
                        } else if kind == Focus::Rival
                            && d < 137.
                            && period.is_multiple_of(35)
                            && a.ready(SHIFT)
                        {
                            keys.mv = towards(q, p);
                            keys.hero.dash = true;
                        } else if period % 410 < 91 {
                            keys.skills[2] = period % 410 == 1;
                            keys.hero.guard_held = true;
                        }
                    }
                }
            }
            // A melee fighter can close a retreating marksman's gap.
            // Avoid committing to a long roll under an unescorted tower.
            if ((hero == Kumbaba && !in_reach) || (hero == Colossus && d > 220.))
                && kind == Focus::Rival
                && d > 156.
                && !low
                && !danger
                && dist_to_post > fort.reach() + d
                && period.is_multiple_of(22)
            {
                keys.hero.dash = true;
            }
            // Use each hero's ranged option while holding outside an
            // unescorted tower's threat radius.
            if !danger && melee && ((waiting && kind == Focus::Building) || screened) {
                if hero == Colossus {
                    keys.hero.giant = period.is_multiple_of(28);
                } else {
                    keys.skills[0] = period.is_multiple_of(28);
                    keys.hero.jump = period.is_multiple_of(170);
                    keys.hero.attack_held = f.ward.action_detail().1;
                }
            }
            // A distant marksman can keep walking away from the hammer.
            // Raise an ice wall in the line of fire, then aim a punch at it
            // to send it down the lane. This also covers a tower approach.
            if hero == Colossus {
                if let Some((wall, _)) = a.block.filter(|(at, _)| dist(*at, p) < 77.) {
                    if dot(towards(p, wall), towards(p, q)) > 0.54 {
                        keys = Keys {
                            primary: period.is_multiple_of(12),
                            ..Keys::default()
                        };
                        keys.hero.attack_held = true;
                    }
                } else if (kind == Focus::Rival && d > 184.
                    || kind == Focus::Building && !escorted && d > 171.)
                    && a.ready(Q)
                    && period.is_multiple_of(18)
                    && !danger
                {
                    keys = Keys::default();
                    keys.skills[0] = true;
                }
            }
        } else if dist(p, goal) > 238.
            && !waiting
            && period.is_multiple_of(168)
            && hero != Elder
            && (hero != Scorch || enemy_dist > 1120.)
            && (hero != Colossus || rel[1].abs() > BANK + 85.)
        {
            keys.hero.dash = true;
        }
        // Mirage ends on attack. Use the hidden approach or disengage
        // before opening with a close blade, rather than breaking it on Q.
        if hero == Kumbaba && f.ward.concealed() && (low || !in_reach) {
            keys = Keys {
                mv: keys.mv,
                ..Keys::default()
            };
        }
        if hero == Colossus && f.roster.ice.rolling() {
            keys.hero.dash = d < 72. || danger || waiting || a.hp < hero.hp() * 0.22;
            keys.hero.jump = false;
        }
        self.progress[i].filter(&mut keys, a.z);
        Command::free_point(&keys, point)
    }
}

#[test]
fn sight_leads_motion_after_a_delay_and_forgets_concealed_heroes() {
    let mut sight = Sight::default();
    let start = at(120., -ROAD);
    let next = add(start, [0., 20.]);
    let p = at(-180., -ROAD);
    sight.observe(1, Some(start));
    assert!(sight.observed.is_none());
    sight.observe(7, Some(next));
    assert_eq!(sight.observed, Some(start));
    assert_eq!(sight.velocity, O);
    let turn = add(next, [0., -20.]);
    sight.observe(13, Some(turn));
    assert_eq!(sight.observed, Some(next));
    assert_eq!(sight.velocity, [0., 200.]);
    let aim = sight.lead(p, next, Bekonto, 13, 0);
    assert!(aim[1] > next[1] + 10.);
    sight.observe(18, Some(turn));
    assert_eq!(sight.observed, Some(next));
    sight.observe(19, Some(turn));
    assert_eq!(sight.velocity, [0., -200.]);
    sight.observe(20, None);
    assert!(sight.observed.is_none());
    sight.observe(21, Some(start));
    assert!(sight.observed.is_none());
    assert_eq!(sight.velocity, O);
}
