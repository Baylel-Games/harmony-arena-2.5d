//! Offline opponent. It sends exactly the same quantised controls as a
//! human. No direct damage, invulnerability, altered speed or free casts.
use super::*;
mod navigation;
mod silver_storm;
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
            WindDancer => (distance - 60.).max(0.) / wind::BLAST_SPEED,
            Elder => 0.17,
            Varek if distance <= varek::WHIP_REACH => 0.20,
            Varek => 0.53,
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
            add(
                q,
                limited(
                    O,
                    prediction,
                    if hero == Varek {
                        (distance * 0.5).clamp(22., 132.)
                    } else {
                        80.
                    },
                ),
            ),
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

fn spinning(f: &Field) -> bool {
    f.roster
        .varek
        .cast
        .is_some_and(|c| c.kind == varek::Move::Whipnado)
}

fn varek_stop(f: &Field, can_spin: bool) -> f32 {
    if spinning(f) {
        varek::WHIPNADO_RADIUS * 0.60
    } else if can_spin && f.roster.a.ready(B) {
        varek::WHIPNADO_RADIUS * 0.85
    } else {
        varek::WHIP_REACH * 0.73
    }
}

// Keep the second charge for a fight or for escaping a turret.
fn spare_pursuit(f: &Field) -> bool {
    !spinning(f) && f.roster.a.ready(SHIFT) && f.roster.varek.refills.iter().all(|&t| t <= 0.)
}

fn attack_range(f: &Field) -> f32 {
    match f.roster.hero() {
        Kumbaba => f.ward.next_slash_radius(),
        Colossus => brawler::REACH[0],
        Saya => 105.,
        Ghoul => brawler::REACH[0],
        Boran => crate::boran::fists::REACH[0] * f.roster.a.scale,
        Varek => varek::WHIP_REACH,
        Scorch | Bekonto | StarBoy | Elder | Abaraku | WindDancer => tempo::RANGED_REACH,
    }
}

/// Local controller only. Neither player state nor rollback data carries AI.
#[derive(Default)]
pub(in crate::roster::duel) struct ArenaBot {
    sight: Sight,
}

impl ArenaBot {
    pub(in crate::roster::duel) fn command<const N: usize>(
        &mut self,
        duel: &Contest<N>,
        i: usize,
    ) -> Command {
        debug_assert_eq!(N, 2);
        let f = &duel.players[i];
        let hero = f.roster.hero();
        if !matches!(duel.phase, Phase::Live(_)) {
            self.sight = Sight::default();
            return if matches!(duel.phase, Phase::Won(_)) {
                Command::vote(hero)
            } else {
                Command::default()
            };
        }
        let rival = &duel.players[1 - i];
        let visible = !rival.ward.concealed() && !rival.ward.phasing()
            && !rival.roster.wind.jete.ascending();
        self.sight
            .observe(duel.frame, visible.then_some(rival.position));
        if hero == Boran && f.roster.boran.grab.busy() {
            return silver_storm::throw_order(duel, i);
        }
        let p = f.position;
        if hero == Colossus {
            if let Some(axis) = f.roster.ice.fault_windup() {
                return Command::free_point(&Keys::default(), offset(p, axis, 300.));
            }
        }
        let Some(q) = self.sight.observed else {
            // Return to open ground rather than following an invisible hero.
            let mut k = Keys::default();
            if dist(p, HOME) > 140. {
                k.mv = towards(p, HOME);
            }
            return Command::free_point(&k, HOME);
        };
        let period = duel.frame + 17 * i as u32;
        let point = self.sight.lead(p, q, hero, duel.frame, i);
        let d = dist(p, q);
        if hero == Bekonto && f.roster.hunter.airborne_volley() {
            let mut k = Keys {
                primary: d <= tempo::SKILL_REACH && period.is_multiple_of(21),
                ..Default::default()
            };
            k.hero.number = 3;
            return Command::free_point(&k, point);
        }
        let range = attack_range(f);
        let axis = towards(p, q);
        let mut keys = Keys::default();
        if hero == Varek {
            // Close obliquely to the lash's sweet spot. Vary the approach
            // with the normal reaction phase so two hunters don't mirror
            // every cast and trade simultaneous finishing blows forever.
            if d > varek_stop(f, true) {
                let lateral = if d > 500. || d <= range {
                    0.
                } else if period % 120 < 48 {
                    0.85
                } else if period % 120 < 92 {
                    -0.5
                } else {
                    0.
                };
                keys.mv = dir(add(axis, mul(side(axis), lateral)));
            }
        } else if matches!(hero, Colossus | Kumbaba | Saya | Ghoul | Boran) {
            if d > range * 0.65 {
                keys.mv = axis;
            }
        } else {
            // Break the rhythm of a strafe occasionally. A cornered marksman
            // turns back into the ring instead of kiting against the wall.
            let stand = match hero {
                StarBoy => 239.,
                Elder => 273.,
                Scorch | Bekonto => 363.,
                _ => 322.,
            };
            let radial = if d > stand + 62. {
                1.
            } else if d < stand * 0.63 {
                -0.84
            } else {
                0.
            };
            let strafe = if period % 103 > 79 || d > range + 40. {
                0.
            } else if period % 224 < 112 {
                0.63
            } else {
                -0.63
            };
            let mut motion = add(mul(axis, radial), mul(side(axis), strafe));
            for j in 0..2 {
                let edge = p[j] - HOME[j];
                if edge.abs() > meadow::LIMIT - 92. && edge * motion[j] >= 0. {
                    motion[j] = -edge.signum() * 0.85;
                }
            }
            keys.mv = dir(motion);
        }
        // Keep the approach and ground casts independent of a basic shot.
        // The forest can open farther out than a basic attack.
        let engage = match hero {
            Elder => tempo::court(3200.),
            StarBoy | Scorch | Bekonto | Abaraku => tempo::SKILL_REACH,
            Varek => varek::WHIP_REACH + varek::PURSUIT_REACH,
            Boran => crate::boran::primal::RANGE,
            _ => 520.,
        };
        if d > engage
            && !(hero == Colossus
                && (f.roster.ice.charging_leap().is_some()
                    || f.roster.ice.can_skyfall(&f.roster.a)))
        {
            return Command::free_point(&keys, point);
        }
        Fight {
            period,
            kind: Focus::Rival,
            q,
            point,
            in_reach: d <= range,
            waiting: false,
            danger: false,
            screened: false,
            objective: None,
        }
        .command(duel, i, 1 - i, keys)
    }
}

impl<const N: usize> Battlefield<N> {
    // Stay in a crossing once committed. Outside the river an invasion
    // outranks the push, except during an actual race to the enemy crystal.
    fn attack_lane(&self, duel: &Contest<N>, i: usize, seen: Option<V>) -> usize {
        let f = &duel.players[i];
        let here = sub(f.position, HOME);
        let team = i & 1;
        let enemy = 1 - team;
        let side = sign(team);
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
        let goal = self.march_goal(team, current);
        let finishing = (self.vulnerable(core_id(enemy)) && home < -FORK + 160.)
            || (self.pushing[goal] && dist(f.position, self.posts[goal].p) < 410. && home < -255.);
        if seen.is_some()
            && !finishing
            && v[1].abs() > BANK + 40.
            && v[0] * side > 58.
            && (home > -ROWS[0] + 42. || v[0] * side > CROSS - 58.)
        {
            return usize::from(v[1] > 0.);
        }
        if home < -FORK + 45. && self.vulnerable(core_id(enemy)) {
            return usize::from(self.posts[post_id(enemy, 0, 2)].alive());
        }
        let yard = home > FORK && here[1].abs() < BANK + 35.;
        if self.vulnerable(core_id(enemy)) && !self.vulnerable(core_id(team)) && home > -FORK {
            return usize::from(self.posts[post_id(enemy, 0, 2)].alive());
        }
        if !yard {
            return current;
        }
        // The first pair opens north, the second south. The third pair
        // follows the most threatened lane, or helps push a damaged tower.
        if N > 2 && i < 4 && !self.vulnerable(core_id(team)) {
            return i / 2;
        }
        // At home, meet a wave threatening a tower or keep working the
        // breached lane. Look for an alternative when a push repeatedly dies.
        let pressure = |lane| {
            self.units
                .iter()
                .filter(|u| u.alive() && u.team != team && u.lane == lane)
                .map(|u| (u.p[0] - HOME[0]) * side)
                .fold(0., f32::max)
        };
        let siege = [pressure(0), pressure(1)];
        if siege[0].max(siege[1]) > ROWS[0] - 180. {
            return usize::from(siege[0] < siege[1]);
        }
        let strength = |lane| {
            (0..3)
                .map(|t| self.posts[post_id(enemy, lane, t)].hp)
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
                || (stalled && remaining[best] > 0. && !self.vulnerable(core_id(team))))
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
        let team = i & 1;
        let a = &f.roster.a;
        let p = f.position;
        if self.time < 24 * 60 {
            return None;
        }
        let inner = 2 * team + lane;
        let c = [inner, inner + 4]
            .into_iter()
            .filter(|&j| self.camp_timer[j] == 0 && (p[0] - camp_center(j)[0]).abs() <= 240.)
            .min_by(|&j, &k| {
                let score = |id: usize| {
                    if self.focus[id] == Some(i) {
                        0.
                    } else {
                        dist(p, camp_center(id))
                    }
                };
                score(j).total_cmp(&score(k))
            })?;
        let home = camp_center(c);
        let nearby = dist(home, p);
        let fighting = self.focus[c] == Some(i);
        if nearby > 925.
            || a.hp < a.max_hp() * if fighting { 0.25 } else { 0.61 }
            || seen.is_some_and(|q| dist(p, q) < 472. || (q[0] - HOME[0]) * sign(team) > 620.)
            || (!fighting
                && self
                    .units
                    .iter()
                    .any(|u| u.alive() && u.team != team && u.lane == lane && dist(u.p, p) < 465.))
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
            Colossus => (d > 90., d <= attack_range(f)),
            Saya => (d > 70., d < 108.),
            Ghoul => (d > 76., d <= brawler::REACH[0]),
            Boran => (d > 90., d <= attack_range(f)),
            Varek => (d > 0.73 * attack_range(f), d <= attack_range(f)),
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
                Kumbaba | Varek | Ghoul | Boran => keys.skills[0] = true,
                Elder if self.progress[i].has(Q) && a.ready(Q) => keys.skills[0] = true,
                Colossus | Elder | Saya => keys.hero.giant = true,
                Abaraku => keys.skills[2] = true,
                Bekonto => keys.hero.number = 3,
                WindDancer => keys.skills[2] = true,
            }
        }
        if a.hero == Colossus && f.roster.ice.rolling() {
            keys.hero.dash = true;
        }
        self.progress[i].filter(&mut keys, a.z);
        Some(Command::free_point(&keys, target))
    }

    // Take a short step off the lane when hurt. A damaged hero should
    // never chase a well across the map or run into a wall to reach it.
    fn nearby_fountain(&self, f: &Field, i: usize, seen: Option<V>) -> Option<Fountain> {
        let a = &f.roster.a;
        if self.fountain_cd[i] > 0
            || a.hp <= 0.
            || a.hp > 0.65 * a.max_hp()
            || a.z > 0.
            || a.tumbling()
            || f.ward.flurry_active()
            || f.ward.guarding()
            || f.roster.ice.rolling()
            || f.roster.ice.charging_leap().is_some()
        {
            return None;
        }
        let p = f.position;
        let well = *self
            .fountains
            .iter()
            .find(|w| w.team == i & 1 && w.alive() && dist(p, w.p) <= DRINK_RANGE + 138.)?;
        let span = dist(p, well.p);
        if span <= DRINK_RANGE {
            return well.in_range(i, f).then_some(well);
        }
        // Keep fighting unless this is a retreat away from a visible rival.
        // Towers are solid to heroes but are not part of the terrain grid.
        if a.hp > 0.55 * a.max_hp()
            || seen.is_some_and(|q| {
                dist(q, p) < 430.
                    && (a.hp > 0.30 * a.max_hp() || dot(sub(well.p, p), sub(q, p)) >= 0.)
            })
            || self
                .posts
                .iter()
                .any(|post| post.alive() && near_segment(p, well.p, post.p) < post.footprint() + 1.)
            || dist(a.reach(p, towards(p, well.p), span, RADIUS), well.p) >= 1.
        {
            return None;
        }
        Some(well)
    }

    fn march_goal(&self, team: usize, lane: usize) -> usize {
        self.lane_objective(1 - team, lane)
    }
    pub(in crate::roster::duel) fn bot(&self, duel: &Contest<N>, i: usize) -> Command {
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
        let hero = a.hero;
        let team = i & 1;
        let side = sign(team);
        // Once the first warning is painted the player can sidestep it.
        // Do not swivel after a dash or a newly arrived wave of minions.
        if hero == Colossus {
            if let Some(axis) = f.roster.ice.fault_windup() {
                return Command::free_point(&Keys::default(), offset(f.position, axis, 300.));
            }
        }
        if hero == Boran && f.roster.boran.grab.busy() {
            return silver_storm::throw_order(duel, i);
        }
        // Compare delayed samples only. Keep the captured target while
        // aiming a throw, even if a different opponent runs closer.
        let held = f.roster.swallow.held_target();
        let rival = (1 - team..N)
            .step_by(2)
            .filter_map(|j| {
                let player = &duel.players[j];
                let q = self.sightings[j].observed?;
                if self.down(j)
                    || player.ward.concealed()
                    || player.ward.phasing()
                    || self.safe[j] != 0
                {
                    return None;
                }
                let score = if held.is_some() && held == enemy_slot(i, j, true) {
                    0.
                } else {
                    dist(f.position, q)
                };
                Some((j, score))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(j, _)| j);
        let sight = rival.map(|j| self.sightings[j]).unwrap_or_default();
        let seen = sight.observed;
        // A caught opponent cannot move. Look for actual cover along the
        // throw, or send them back towards the friendly formation. Continue
        // to aim with the same delayed observation as the approach.
        if hero == Saya && f.roster.swallow.held_target().is_some() {
            if let Some(q) = seen {
                let back = towards(q, base(team));
                let mut end = offset(q, back, 320.);
                let mut reach = 319.;
                for n in 0..12 {
                    let axis = polar(facing(back) + n as f32 * TAU / 12.);
                    let wall = a.reach(q, axis, 320., RADIUS);
                    let d = dist(q, wall);
                    if d < reach {
                        reach = d;
                        end = offset(q, axis, 320.);
                    }
                }
                return Command::free_point(&Keys::default(), end);
            }
        }
        let lane = self.attack_lane(duel, i, seen);
        let rail = sign(lane);
        let objective = self.march_goal(team, lane);
        let fort = self.posts[objective];
        let p = f.position;
        let rel = sub(p, HOME);
        let dist_to_post = dist(p, fort.p);
        let escorted = self.pushing[objective];
        let melee = matches!(hero, Kumbaba | Colossus | Saya | Varek | Ghoul | Boran);
        let attack_range = attack_range(f);
        let ahead = rel[0] * side;
        let low = a.hp < 0.27 * a.max_hp();
        // The volley already marks nearby soldiers. Aim it at a visible
        // tower as a player would, even after the last soldier falls.
        if hero == Bekonto && f.roster.hunter.airborne_volley() {
            let visible = |q| dist(p, q) <= tempo::SKILL_REACH && a.clear(p, q);
            let target = Some(fort.p)
                .filter(|&q| visible(q))
                .or_else(|| {
                    seen.filter(|&q| visible(q))
                        .map(|q| sight.lead(p, q, hero, self.time, i))
                })
                .or_else(|| {
                    self.units
                        .iter()
                        .find(|u| u.team != team && u.alive() && visible(u.p))
                        .map(|u| u.p)
                });
            let mut k = Keys {
                primary: target.is_some() && self.time.is_multiple_of(21),
                ..Keys::default()
            };
            k.hero.number = 3;
            return Command::free_point(&k, target.unwrap_or(fort.p));
        }
        if (fort.index < CORE || ahead > -FORK) && rel[1] * rail < BANK + 55. {
            if let Some(bridge) = self.route(rel, rail, side) {
                let v = towards(p, bridge);
                let mut k = Keys {
                    mv: v,
                    ..Keys::default()
                };
                k.hero.dash = dist(p, bridge) > 358.
                    && !matches!(hero, Colossus | Elder | Boran)
                    && (hero != Varek || (self.progress[i].has(SHIFT) && spare_pursuit(f)))
                    && self.time.is_multiple_of(63);
                return Command::free_point(&k, bridge);
            }
        }
        let press = (escorted && (!low || (fort.hp < 207. && a.hp > 39.)))
            || (fort.hp < 74. && a.hp > 59.)
            || (a.hp > 0.57 * a.max_hp()
                && melee
                && (1 - team..N).step_by(2).all(|j| self.respawn[j] > 101))
            || (fort.core() && a.hp > 0.41 * a.max_hp());
        let waiting = !press && dist_to_post < fort.reach() + 75.;
        let danger = fort.targets_hero(i)
            && dist_to_post < fort.reach() + 32.
            && !(press && (fort.core() || a.hp > a.max_hp() * 0.45));
        let period = self.time + 17 * i as u32;
        // Don't spend the last dash on a chase under a hostile tower.
        if (hero == Saya
            || (hero == Varek
                && !spinning(f)
                && f.roster.varek.refills.iter().any(|&t| t <= 0.)
                && !f.roster.varek.followup(a, L)))
            && self.progress[i].has(SHIFT)
            && a.ready(SHIFT)
            && (danger || (low && seen.is_some_and(|q| dist(p, q) < 356.)))
            && !(fort.hp < 60. && press)
        {
            let retreat = lane_at(lane, (lane_progress(p) + 243. * side).clamp(-END, END), 0.);
            let mut k = Keys {
                mv: towards(p, waypoint(p, retreat)),
                ..Default::default()
            };
            k.hero.dash = true;
            return Command::free_point(&k, retreat);
        }
        if let Some(cmd) = self.camp_order(f, i, lane, seen) {
            return cmd;
        }
        // A short lookahead on the same rail used by the troops preserves
        // the turn around each base and avoids cutting through a grove.
        let s = lane_progress(p);
        let mut goal = if ahead > FORK + 420. && rel[1] * rail < BANK + 75. {
            lane_at(lane, side * (FORK + 0.6 * geography::BEND), 0.)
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
            if !u.alive() || u.team == team {
                continue;
            }
            let d = dist(u.p, p);
            if d < best + 61.
                && (melee || d <= attack_range)
                && a.clear(p, u.p)
                && (kind == Focus::Building || d < best)
            {
                best = d;
                enemy = Some(u.p);
                kind = Focus::Soldier;
                bow = u.kind.ranged();
            }
        }
        let enemy_dist = seen.map_or(f32::INFINITY, |point| dist(p, point));
        if let Some(q) = seen {
            let dive = hero == Saya
                && dist(q, fort.p) < fort.reach() + 30.
                && enemy_dist > 112.
                && (!escorted || a.hp < a.max_hp() * 0.6 || fort.targets_hero(i));
            let nearby = enemy_dist < if melee { 429. } else { 421. }
                && (enemy_dist < best + 91. || kind == Focus::Building);
            if !dive && nearby && a.clear(p, q) {
                enemy = Some(q);
                kind = Focus::Rival;
            }
        }
        // Land damage in the brief window a wave gives us. Don't chase
        // a respawn through a vulnerable core or abandon a near-dead tower.
        let close_to_post = match hero {
            Kumbaba | Saya | Varek | Ghoul | Boran => dist_to_post <= attack_range,
            Colossus => dist_to_post <= attack_range,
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
        // A distant skill target can change aim without changing the route
        // or the stopping distance chosen for basic attacks.
        let engage = enemy.is_some();
        if !melee && !engage {
            if let Some(target) =
                seen.filter(|&t| enemy_dist <= tempo::SKILL_REACH && a.clear(p, t))
            {
                kind = Focus::Rival;
                enemy = Some(target);
            } else if dist_to_post <= tempo::SKILL_REACH && a.clear(p, fort.p) {
                kind = Focus::Building;
                enemy = Some(fort.p);
            }
        }
        let q = enemy.unwrap_or(goal);
        let d = dist(q, p);
        let in_reach = d <= attack_range;
        let mut keys = Keys::default();
        if engage {
            let stop = match hero {
                Kumbaba => attack_range,
                Colossus => 56.,
                Saya | Ghoul | Boran => 74.,
                Varek => varek_stop(f, kind != Focus::Building && self.progress[i].has(B)),
                _ if kind == Focus::Building => fort.reach() + 36.,
                WindDancer if kind == Focus::Rival && f.roster.wind.storm.fraction() > 0. => {
                    wind::TEMPEST_FOLLOW_RANGE
                }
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
            let retreat = if fort.index >= CORE {
                [0., rail]
            } else {
                [side, 0.]
            };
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
            && (!matches!(hero, Kumbaba | Varek) || !in_reach || waiting || danger)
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
        if !danger && a.hp < a.max_hp() * 0.92 && (kind != Focus::Building || !press) {
            if let Some(g) = self
                .globes
                .iter()
                .filter(|g| {
                    (g.team == team || self.time - g.born >= globes::RESERVED)
                        && dist(p, g.p) < 198.
                        && (press || dist(fort.p, g.p) > fort.reach() + 31.)
                        && a.clear(p, g.p)
                })
                .min_by(|a, b| dist(p, a.p).total_cmp(&dist(p, b.p)))
            {
                goal = g.p;
            }
        }
        if let Some(well) = self
            .nearby_fountain(f, i, seen)
            .filter(|_| !duel.control(i).held())
        {
            if dist(p, well.p) <= DRINK_RANGE {
                keys.hero.interact = true;
                return Command::from_keys(&keys, 0., None, None, false);
            }
            // Only steer movement. Keep the combat target and ordinary casts.
            goal = well.p;
        }
        if rel[0].abs() < FORK + 61. && (goal[1] - HOME[1]) * rail < BANK + 56. {
            goal[1] = HOME[1] + rail * (BANK + 82.);
        }
        if dist(p, goal) > 9. {
            keys.mv = towards(p, waypoint(p, goal));
        }
        let point = if kind == Focus::Rival {
            sight.lead(p, q, hero, self.time, i)
        } else {
            q
        };
        if !engage
            && dist(p, goal) > 238.
            && !waiting
            && period.is_multiple_of(168)
            && !matches!(hero, Elder | Boran)
            && (hero != Varek || (self.progress[i].has(SHIFT) && spare_pursuit(f)))
            && (hero != Scorch || enemy_dist > 1120.)
            && (hero != Colossus || rel[1].abs() > BANK + 85.)
        {
            keys.hero.dash = true;
        }
        Fight {
            period,
            kind,
            q,
            point,
            in_reach,
            waiting,
            danger,
            screened,
            objective: Some(objective),
        }
        .command(duel, i, rival.unwrap_or(1 - team), keys)
    }
}

// Both modes use the same hero controls. Lane movement and the turret's
// danger zone matter only while there is a structure to push or defend.
struct Fight {
    period: u32,
    kind: Focus,
    q: V,
    point: V,
    in_reach: bool,
    waiting: bool,
    danger: bool,
    screened: bool,
    objective: Option<usize>,
}
impl Fight {
    fn command<const N: usize>(
        self,
        duel: &Contest<N>,
        i: usize,
        opponent: usize,
        mut keys: Keys,
    ) -> Command {
        if duel.players[i].roster.hero() == Boran {
            return silver_storm::fight(self, duel, i, keys);
        }
        let Self {
            period,
            kind,
            q,
            mut point,
            in_reach,
            waiting,
            danger,
            screened,
            objective,
        } = self;
        let f = &duel.players[i];
        let rival = &duel.players[opponent];
        let a = &f.roster.a;
        let hero = a.hero;
        let p = f.position;
        let d = dist(p, q);
        let in_skill_reach = d <= tempo::SKILL_REACH;
        let melee = matches!(hero, Kumbaba | Colossus | Saya | Varek | Ghoul | Boran);
        let low = a.hp < 0.27 * a.max_hp();
        let map = duel.siege.as_deref();
        let has = |slot| map.is_none_or(|m| m.progress[i].has(slot));
        let troops = || map.into_iter().flat_map(|m| m.units.iter());
        let fort = map.zip(objective).map(|(m, j)| m.posts[j]);
        let escorted = map.zip(objective).is_some_and(|(m, j)| m.pushing[j]);
        let dist_to_post = fort.map_or(f32::INFINITY, |tower| dist(p, tower.p));
        let safe = |at, margin| fort.is_none_or(|t| dist(at, t.p) > t.reach() + margin);
        if hero == Varek && spinning(f) {
            // Both a second RMB press and Pursuit cancel the spin. Let the
            // normal navigation follow the target or retreat from a tower.
            let movement = Keys {
                mv: keys.mv,
                ..Default::default()
            };
            return Command::free_point(&movement, point);
        }
        if hero == Elder && f.roster.grove.can_spiral() {
            // Keep steering during takeoff. Aim a fresh click from the last
            // sighting; if retreating, keep the full leap instead of diving back.
            keys.primary = matches!(kind, Focus::Rival | Focus::Soldier)
                && a.z > 25.
                && !low
                && !danger
                && safe(point, 45.)
                && dist(p, point) <= 390.
                && a.clear(p, point)
                && period.is_multiple_of(SAMPLE);
            return Command::free_point(&keys, point);
        }
        // Only commit to a confirmed catch. Save the dive when retreating
        // or when the other end would put us under an enemy tower.
        if hero == Elder
            && f.roster.grove.held_target().is_some()
            && f.roster.grove.recast(E)
            && kind == Focus::Rival
            && !low
            && !danger
            && safe(q, 45.)
        {
            keys.skills[1] = period.is_multiple_of(SAMPLE);
            return Command::free_point(&keys, point);
        }
        if hero == Colossus {
            // Keep Space down until a real charge is visible. Don't let a wall
            // throw, a buffered C or the regular attack timer cancel the jump.
            let ice = &f.roster.ice;
            let engage = matches!(kind, Focus::Rival | Focus::Soldier)
                && !waiting
                && !danger
                && !screened
                && (escorted || safe(point, 24.));
            if let Some(held) = ice.charging_leap() {
                keys.hero.space_held = engage && held < if d > 350. { 0.76 } else { 0.60 };
                return Command::free_point(&keys, point);
            }
            if ice.can_skyfall(a) {
                // Commit near the apex, using the old sighting. The resulting
                // ground point is fixed and a moving rival can still dodge.
                keys.primary = engage
                    && a.z >= 64.
                    && a.vz <= 105.
                    && dist(p, point) < a.z * 3.6 + 75.
                    && period.is_multiple_of(SAMPLE);
                return Command::free_point(&keys, point);
            }
            if engage
                && !low
                && (180. ..=520.).contains(&d)
                && has(JUMP)
                && a.ready(JUMP)
                && a.z <= 0.
                && !a.tumbling()
                && !ice.rolling()
                && a.ice_wall.standing().next().is_none()
                && a.clear(p, q)
                && period.is_multiple_of(12)
            {
                keys.hero.jump = true;
                keys.hero.space_held = true;
                return Command::free_point(&keys, point);
            }
        }
        if kind != Focus::Road {
            let attack = in_reach
                && (!melee || (!waiting && !danger) || (kind != Focus::Building && d < 70.));
            keys.hero.attack_held = attack;
            keys.primary = attack && period.is_multiple_of(18);
            if !waiting && !danger || !melee || hero == Varek {
                let chance = |time: u32| time.is_multiple_of(39);
                match hero {
                    Boran => unreachable!("Silver Storm has a dedicated melee controller"),
                    Ghoul => {
                        if period.is_multiple_of(SAMPLE) && a.clear(p, q) {
                            use crate::ghoul_kit::{POUNCE_RANGE, SWARM_RANGE, WAIL_RADIUS};
                            let rival = kind == Focus::Rival;
                            let master = &f.roster.master;
                            // Issue Hunt independently of the ground snare and before a marked leap.
                            if rival && has(B) && master.pet.is_some() && master.hunt_ready() && d <= tempo::RANGED_REACH {
                                keys.skills[2] = true;
                            }
                            keys.hero.giant = rival && has(C) && a.ready(C) && d <= master::GRASP_RANGE;
                            if kind == Focus::Rival && has(R) && a.ready(R) && d < WAIL_RADIUS - 36. {
                                keys.secondary = true;
                            } else if kind == Focus::Rival && has(Q) && a.ready(Q)
                                && (92. ..=POUNCE_RANGE).contains(&d) && !low && !danger && safe(q, 45.)
                            {
                                keys.skills[0] = true;
                                return Command::free_point(&keys, q);
                            } else if has(E) && a.ready(E) && d < SWARM_RANGE - 20. {
                                keys.skills[1] = true;
                            } else if has(B) && a.ready(B) && f.roster.master.pet.is_none() {
                                keys.skills[2] = true;
                            } else if map.is_none() && a.ready(SHIFT) && (180. ..=410.).contains(&d) {
                                keys.hero.dash = true;
                            }
                        }
                    }
                    Varek => {
                        // Don't auto-click on the throw. A fresh press shatters
                        // the bottles only if the moving front is a better bet
                        // than leaving a pool over the intended target.
                        if f.roster
                            .varek
                            .cast
                            .is_some_and(|c| c.kind == varek::Move::Toss)
                        {
                            keys.hero.attack_held = false;
                            // Near casts can now cover a formation too. Check the actual
                            // landing spots, leaving a little room for moving soldiers.
                            let covered = f.roster.varek.water.is_some_and(|w| {
                                w.centres.into_iter().any(|at| dist(at, q) <= 65.)
                            });
                            keys.primary = f.roster.varek.followup(a, L)
                                && (126. ..=476.).contains(&d)
                                && (kind == Focus::Rival || !covered);
                        } else if f.roster.varek.cast.is_some_and(|c| {
                            c.kind == varek::Move::Bell
                                && c.f + (SAMPLE as f32) < varek::BELL_RECOVER
                        }) {
                            // Queue the pin on the last sighting before recovery so
                            // it can still catch the target before the second toll.
                            keys.hero.attack_held = false;
                            keys.primary = false;
                        } else if period.is_multiple_of(SAMPLE) && a.clear(p, q) {
                            // No backflip on a miss. Leave room for a full
                            // lunge outside the tower unless escorted.
                            let axis = towards(p, point);
                            let end = offset(p, axis, varek::STAKE_REACH);
                            let landing = offset(p, axis, varek::PURSUIT_REACH);
                            let rival = kind == Focus::Rival;
                            // Prefer a vertical escape when a rival closes to melee.
                            let close = rival && d <= 150.;
                            let vault = close
                                && !f.roster.varek.mobility_blocked
                                && has(JUMP)
                                && !a.basic_jump_only
                                && !a.jump_used
                                && a.ready(JUMP)
                                && !danger
                                && !screened;
                            let water = !danger && d <= varek::WATER_REACH && has(E) && a.ready(E);
                            let pursue = rival
                                && !in_reach
                                && !low
                                && !waiting
                                && !screened
                                && !danger
                                && has(SHIFT)
                                && spare_pursuit(f)
                                && d <= varek::WHIP_REACH + varek::PURSUIT_REACH
                                && (escorted || safe(landing, 26.))
                                && a.clear(p, landing);
                            if a.z > 0. {
                                // Press Space once in the air, then aim the flasks on
                                // the bounce. Ground-only attacks must not steal E.
                                keys.primary = false;
                                keys.hero.attack_held = false;
                                if f.roster.varek.air_ready() {
                                    keys.hero.jump = vault;
                                    keys.skills[1] = !vault && water;
                                }
                            } else if rival
                                && d <= varek::BELL_REACH
                                && !danger
                                && !waiting
                                && !screened
                                && has(R)
                                && a.ready(R)
                            {
                                // Save the long cooldown for a visible opponent.
                                // Towers cannot be marked, even when exposed.
                                keys.primary = false;
                                keys.hero.attack_held = false;
                                keys.secondary = true;
                            } else if rival
                                && d <= varek::STAKE_REACH
                                && !danger
                                && !screened
                                && (escorted || (safe(q, 26.) && safe(end, 0.)))
                                && has(C)
                                && a.ready(C)
                            {
                                keys.hero.giant = true;
                            } else if !danger
                                && !waiting
                                && !screened
                                && d <= varek::WHIPNADO_RADIUS
                                && has(B)
                                && a.ready(B)
                                && (rival
                                    || (kind == Focus::Soldier
                                        && troops().any(|u| {
                                            u.team != i & 1
                                                && u.alive()
                                                && u.p != q
                                                && dist(p, u.p) <= varek::WHIPNADO_RADIUS
                                                && a.clear(p, u.p)
                                        })))
                            {
                                // Spend the spin on a rival or a group of troops.
                                keys.hero.attack_held = false;
                                keys.primary = false;
                                keys.skills[2] = true;
                            } else if !danger && d <= 420. && has(Q) && a.ready(Q) {
                                keys.skills[0] = true;
                            } else if water {
                                keys.primary = false;
                                keys.hero.attack_held = false;
                                // Occasionally vault during melee. Never
                                // interrupt an ongoing lash or wait for a jump to land.
                                keys.hero.jump = vault
                                    && f.roster.varek.cast.is_none()
                                    && period.is_multiple_of(SAMPLE * 5);
                                keys.skills[1] = !keys.hero.jump;
                            } else if pursue {
                                // Movement has priority over the cursor during Pursuit.
                                keys.mv = axis;
                                keys.hero.dash = true;
                            }
                            if keys.skills[1] {
                                point = limited(p, point, varek::WATER_REACH);
                            }
                        }
                    }
                    Saya => {
                        let rival = kind == Focus::Rival;
                        let commit = !screened
                            && (map.is_none() || !low)
                            && (safe(point, 26.) || (escorted && a.hp > a.max_hp() * 0.55));
                        // Never let an autoattack consume a second bounce. Pick
                        // the ground point afresh using the delayed sighting.
                        if a.z > 0. {
                            keys.hero.attack_held = false;
                            keys.primary = commit
                                && kind != Focus::Building
                                && d <= 236.
                                && period.is_multiple_of(SAMPLE);
                            keys.hero.jump = !keys.primary
                                && d > 235.
                                && has(JUMP)
                                && !a.jump_used
                                && a.vz < 0.
                                && a.ready(JUMP)
                                && commit;
                        }
                        if rival
                            && d < 128.
                            && has(R)
                            && a.ready(R)
                            && period.is_multiple_of(SAMPLE)
                        {
                            keys.secondary = true;
                        } else if a.z <= 0.
                            && rival
                            && d < 134.
                            && has(E)
                            && a.ready(E)
                            && (low || a.hurt > 0.)
                            && period.is_multiple_of(11)
                        {
                            keys.skills[1] = true;
                        } else if a.z <= 0.
                            && d < 119.
                            && kind != Focus::Building
                            && has(C)
                            && a.ready(C)
                            && period.is_multiple_of(11)
                        {
                            keys.hero.giant = true;
                        } else if a.z <= 0.
                            && commit
                            && kind != Focus::Building
                            && d < 298.
                            && has(Q)
                            && a.ready(Q)
                            && period.is_multiple_of(8)
                        {
                            keys.skills[0] = true;
                        } else if a.z <= 0.
                            && rival
                            && commit
                            && (173. ..414.).contains(&d)
                            && (map.is_none() || a.hp > a.max_hp() * 0.51)
                            && a.ready(SHIFT)
                            && has(SHIFT)
                            && period.is_multiple_of(15)
                        {
                            keys.mv = towards(p, point);
                            keys.hero.dash = true;
                        } else if a.z <= 0.
                            && d < 536.
                            && has(B)
                            && a.ready(B)
                            && period.is_multiple_of(10)
                        {
                            keys.skills[2] = true;
                        } else if a.z <= 0.
                            && commit
                            && kind != Focus::Building
                            && !low
                            && (129. ..226.).contains(&d)
                            && period.is_multiple_of(18)
                        {
                            keys.hero.jump = true;
                        }
                    }
                    WindDancer => {
                        let dancer = &f.roster.wind;
                        let fighting = kind == Focus::Rival;
                        let away = offset(p, towards(q, p), 210.);
                        let escape = safe(away, 25.) && a.clear(p, away);
                        if dancer.jete.active() {
                            point = away;
                        } else if dancer.storm.fraction() > 0. {
                            // Use the same delayed sighting as the other ranged bots.
                            keys.skills[0] = has(Q) && a.ready(Q) && period.is_multiple_of(31);
                        } else if !dancer.footwork.turning() && period.is_multiple_of(SAMPLE) {
                            if fighting && d < 120. && escape && has(SHIFT) && a.ready(SHIFT) {
                                keys.hero.dash = true;
                                point = away;
                            } else if fighting && d < 155. && escape && has(JUMP)
                                && dancer.footwork.ready_in() <= 0. {
                                keys.hero.jump = true;
                                point = away;
                            } else if fighting && has(C) && a.ready(C) && !screened {
                                keys.hero.giant = true;
                                point = q;
                            } else if fighting && has(E) && a.ready(E) && !screened {
                                keys.skills[1] = true;
                            } else if fighting && has(R) && a.ready(R) && !danger
                                && !screened && a.clear(p, q) && d > 175. && d <= wind::storm::RANGE {
                                keys.secondary = true;
                            } else if kind != Focus::Building && has(B) && a.ready(B) {
                                keys.skills[2] = true;
                            } else if fighting && has(Q) && a.ready(Q) && a.hurt > 0. {
                                keys.skills[0] = true;
                            }
                        }
                    }
                    Scorch => {
                        keys.skills[0] = chance(period + 11);
                        keys.skills[1] = chance(period + 21);
                        keys.skills[2] = chance(period + 31);
                        keys.hero.giant = chance(period + 4);
                        keys.secondary =
                            kind != Focus::Soldier && in_skill_reach && chance(period + 17);
                        // Keep Flame Dash for escaping a rush. The decision
                        // uses the last sighting, with the usual reaction delay.
                        if kind == Focus::Rival
                            && d < 188.
                            && has(SHIFT)
                            && f.recharge(SHIFT).0 <= 0.
                            && period.is_multiple_of(14)
                        {
                            let away = towards(q, p);
                            let landing = offset(p, away, tempo::FLAME_DASH);
                            if a.clear(p, landing) && safe(landing, 20.) {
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
                        let living = kind != Focus::Building;
                        let slot = enemy_slot(i, opponent, map.is_some()).unwrap();
                        let frost = a.foes[slot].frost;
                        let shatter = f.roster.ice.winter_live()
                            && kind == Focus::Rival
                            && (frost >= 3 || (frost >= 2 && d > 165. && a.shield < 12.))
                            && period.is_multiple_of(SAMPLE);
                        // Shield before the first jab. Opening one swing late
                        // sends the enemy out of reach with just two stacks.
                        let shield =
                            living && a.ready(E) && (in_reach || period.is_multiple_of(SAMPLE));
                        if has(E) && d <= 210. && (shatter || shield) {
                            keys.skills[1] = true;
                        } else if (110. ..=420.).contains(&d)
                            && has(C)
                            && a.ready(C)
                            && chance(period)
                        {
                            keys.hero.giant = true;
                        } else {
                            keys.skills[2] = living && d > 169. && d < 380. && chance(period + 18);
                            keys.secondary =
                                kind != Focus::Soldier && d < 314. && chance(period + 4);
                        }
                    }
                    Abaraku => {
                        if f.roster.voids.eclipse_active() {
                            keys.hero.attack_held = in_skill_reach;
                        }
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
                        keys.skills[0] =
                            in_skill_reach && kind == Focus::Rival && chance(period + 10);
                        keys.skills[1] = kind == Focus::Rival && chance(period + 15);
                        // Break a wave or cover a push. Waiting for a hero
                        // alone wastes the volley after winning a duel.
                        if in_skill_reach && a.ready(R) && chance(period + 31) {
                            let wave = troops()
                                .filter(|u| {
                                    u.team != i & 1
                                        && u.alive()
                                        && dist(p, u.p) <= tempo::SKILL_REACH
                                })
                                .take(3)
                                .count()
                                >= 3;
                            keys.secondary = kind == Focus::Rival
                                || wave
                                || (kind == Focus::Building
                                    && (escorted || fort.is_some_and(|tower| tower.core())));
                        }
                        keys.primary |= in_reach && period.is_multiple_of(28);
                        keys.hero.guard_held = in_skill_reach && period % 305 < 45;
                        keys.skills[2] = in_skill_reach && period % 305 == 1;
                    }
                    Elder => {
                        let rival = kind == Focus::Rival;
                        // Blooms cannot bite structures. Keep attacking a bare post,
                        // saving the wall for a fight, but spend existing branches.
                        let fight = matches!(kind, Focus::Soldier | Focus::Rival);
                        let summon = has(Q) && a.ready(Q) && d < 550. && (fight || escorted);
                        let packed = kind == Focus::Soldier
                            && !low
                            && !danger
                            && d < 370.
                            && safe(q, 60.)
                            && troops().any(|u| {
                                u.team != i & 1 && u.alive() && (1.0..70.).contains(&dist(q, u.p))
                            });
                        let escape = rival && d < 128. && (low || danger);
                        let leap = has(SHIFT) && a.ready(SHIFT) && a.z <= 0.;
                        if leap && (packed || escape) {
                            // Do not start a throw while waiting for the leap.
                            keys.primary = false;
                            keys.hero.attack_held = false;
                            keys.hero.dash = period.is_multiple_of(SAMPLE);
                        } else if rival && has(R) && a.ready(R) && a.z <= 0. {
                            keys.secondary = period.is_multiple_of(SAMPLE);
                        } else if summon && period.is_multiple_of(SAMPLE) {
                            keys.skills[0] = true;
                        } else if fight && a.ready(C) && d < 570. && chance(period + 7) {
                            keys.hero.giant = true;
                        } else if a.ready(E)
                            && rival
                            && in_skill_reach
                            && !low
                            && dist_to_post > 658.
                            && chance(period + 22)
                        {
                            keys.skills[1] = true;
                        } else if in_skill_reach && f.roster.grove.branches() > 0 {
                            keys.hero.guard_held = true;
                        } else if rival
                            && has(B)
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
                        } else if rival && d < 128. && leap && chance(period + 42) {
                            keys.primary = false;
                            keys.hero.attack_held = false;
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
                && safe(p, d)
                && period.is_multiple_of(22)
            {
                keys.hero.dash = true;
            }
            // Use each hero's ranged option while holding outside an
            // unescorted tower's threat radius.
            if !danger
                && melee
                && hero != Varek
                && ((waiting && kind == Focus::Building) || screened)
            {
                if hero == Saya {
                    keys.skills[2] = has(B) && d < 536. && period.is_multiple_of(16);
                } else if hero == Colossus {
                    keys.hero.giant = d <= 420. && period.is_multiple_of(28);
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
                if a.ice_wall.target(p, towards(p, q)).is_some() {
                    keys = Keys {
                        primary: period.is_multiple_of(12),
                        ..Keys::default()
                    };
                    keys.hero.attack_held = true;
                } else if (kind == Focus::Rival && d > 184.
                    || kind == Focus::Building && !escorted && d > 171.)
                    && has(Q)
                    && a.ready(Q)
                    && period.is_multiple_of(18)
                    && !danger
                {
                    keys = Keys::default();
                    keys.skills[0] = true;
                }
            }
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
            keys.hero.dash = d < 72. || danger || waiting || a.hp < a.max_hp() * 0.22;
            keys.hero.jump = false;
        }
        if let Some(map) = map {
            map.progress[i].filter(&mut keys, a.z);
        }
        Command::free_point(&keys, point)
    }
}

#[test]
fn varek_bot_rings_bell_in_range_then_pins_before_the_marks_lock() {
    let art = crate::tests::art();
    let (mut d, mut boards) = Duel::new(art, [Varek, Scorch]).unwrap();
    d.phase = Phase::Live(LIMIT);
    let p = add(HOME, [-240., 0.]);
    let cast = |d: &Duel, period, distance, kind, danger| {
        let q = add(p, [distance, 0.]);
        Fight {
            period,
            kind,
            q,
            point: q,
            in_reach: distance <= attack_range(&d.players[0]),
            waiting: false,
            danger,
            screened: false,
            objective: None,
        }
        .command(d, 0, 1, Keys::default())
    };
    d.stage([p, add(p, [480., 0.])]);
    let edge = cast(&d, 0, 480., Focus::Rival, false).keys();
    assert!(edge.secondary && !edge.primary && !edge.hero.dash);
    for (distance, kind, danger) in [
        (481., Focus::Rival, false),
        (300., Focus::Rival, true),
        (240., Focus::Building, false),
        (240., Focus::Soldier, false),
    ] {
        assert!(!cast(&d, 0, distance, kind, danger).keys().secondary);
    }
    d.stage([p, add(p, [345., 0.])]);
    for period in 0..45 {
        let cmd = cast(&d, period, 345., Focus::Rival, false);
        d.step(&mut boards, art, [cmd, Command::default()]);
    }
    let r = &d.players[0].roster;
    assert_eq!(r.a.uses[R], 1);
    assert_eq!(r.a.uses[C], 1);
    let bell = r.varek.bell.as_ref().unwrap();
    assert!(bell.f < varek::BELL_LOCK && !bell.marks.is_empty());
}

#[test]
fn varek_bot_spins_in_reach_and_preserves_a_pursuit_charge_outside_lash_range() {
    let art = crate::tests::art();
    let (mut d, mut boards) = Duel::new(art, [Varek, Scorch]).unwrap();
    d.phase = Phase::Live(LIMIT);
    let p = add(HOME, [-120., 0.]);
    let command = |d: &Duel, distance: f32| {
        let q = add(p, [distance, 0.]);
        Fight {
            period: SAMPLE,
            kind: Focus::Rival,
            q,
            point: q,
            in_reach: distance <= attack_range(&d.players[0]),
            waiting: false,
            danger: false,
            screened: false,
            objective: None,
        }
        .command(d, 0, 1, Keys::default())
        .keys()
    };
    d.stage([p, add(p, [240., 0.])]);
    for slot in [C, Q, E, R] {
        d.players[0].roster.a.cd[slot] = 4.;
    }
    let spin = command(&d, 240.);
    assert!(spin.skills[2] && !spin.primary && !spin.hero.attack_held && !spin.hero.dash);
    for distance in [241., 335.] {
        let whip = command(&d, distance);
        assert!(whip.hero.attack_held && !whip.skills[2] && !whip.hero.dash);
    }
    let chase = command(&d, 426.);
    assert!(chase.hero.dash && !chase.skills[2] && chase.mv[0] > 0.95);
    d.players[0].roster.varek.refills = [3., 0.];
    assert!(!command(&d, 426.).hero.dash);
    d.players[0].roster.varek.refills = [0.; 2];

    // Let the real controller steer the whole cast, including the last pulse.
    let mut bot = ArenaBot::default();
    let mut triggered = false;
    for _ in 0..SAMPLE + 180 {
        let cmd = bot.command(&d, 0);
        let k = cmd.keys();
        if triggered {
            assert!(!k.skills[2] && !k.hero.dash && !k.primary && !k.hero.attack_held);
        }
        triggered |= k.skills[2];
        d.step(&mut boards, art, [cmd, Command::default()]);
    }
    assert!(triggered && d.players[0].position[0] > p[0]);
    assert_eq!(d.players[0].roster.a.uses[B], 1);
    assert_eq!(Scorch.hp() - d.players[1].roster.a.hp, 66.);
}

#[test]
fn varek_bot_reaches_beyond_the_whip_but_keeps_the_stake_inside_396() {
    let (mut d, _) = Duel::new(crate::tests::art(), [Varek, Scorch]).unwrap();
    d.phase = Phase::Live(LIMIT);
    let p = add(HOME, [-198., 0.]);
    d.players[0].roster.a.cd[R] = 4.;
    for (distance, danger, stake) in [
        (340., false, true),
        (396., false, true),
        (397., false, false),
        (360., true, false),
    ] {
        let q = add(p, [distance, 0.]);
        d.stage([p, q]);
        let cmd = Fight {
            period: SAMPLE,
            kind: Focus::Rival,
            q,
            point: q,
            in_reach: false,
            waiting: false,
            danger,
            screened: false,
            objective: None,
        }
        .command(&d, 0, 1, Keys::default());
        let keys = cmd.keys();
        assert_eq!(
            keys.hero.giant, stake,
            "distance {distance} danger {danger}"
        );
        assert!(!keys.primary && !keys.hero.attack_held && !keys.hero.dash);
        assert!(cmd.unassisted());
    }
}

#[test]
fn varek_bot_vaults_once_at_close_range_then_aims_holy_water() {
    let (mut d, _) = Duel::new(crate::tests::art(), [Varek, Scorch]).unwrap();
    let q = add(HOME, [50., 0.]);
    d.stage([add(HOME, [-50., 0.]), q]);
    d.phase = Phase::Live(LIMIT);
    let command = |d: &Duel| {
        Fight {
            period: 0,
            kind: Focus::Rival,
            q,
            point: q,
            in_reach: true,
            waiting: false,
            danger: false,
            screened: false,
            objective: None,
        }
        .command(d, 0, 1, Keys::default())
        .keys()
    };
    for slot in [B, C, Q, R] {
        d.players[0].roster.a.cd[slot] = 4.;
    }
    let ground = command(&d);
    assert!(ground.hero.jump && !ground.primary && !ground.skills[1]);
    d.players[0].roster.a.z = 33.;
    let vault = command(&d);
    assert!(vault.hero.jump && !vault.hero.attack_held && !vault.skills[1]);
    d.players[0].roster.a.jump_used = true;
    let bounce = command(&d);
    assert!(!bounce.hero.jump && bounce.skills[1]);
    d.players[0].roster.a.jump_used = false;
    d.players[0].roster.a.cd[JUMP] = varek::VAULT_CD;
    let recharging = command(&d);
    assert!(!recharging.hero.jump && recharging.skills[1]);
    d.players[0].roster.a.cd[JUMP] = 0.;
    d.players[0].roster.a.basic_jump_only = true;
    let normal = command(&d);
    assert!(!normal.hero.jump && normal.skills[1]);
}

#[test]
fn varek_bot_cuts_against_a_rival_and_leaves_a_pool_over_a_formation() {
    let art = crate::tests::art();
    for (kind, range, shatter) in [
        (Focus::Rival, 338., true),
        (Focus::Soldier, 104., false),
        (Focus::Soldier, 226., false),
        (Focus::Soldier, 338., false),
        (Focus::Soldier, 442., false),
        (Focus::Soldier, 475., false),
        (Focus::Rival, 475., true),
        (Focus::Rival, 486., false),
        (Focus::Soldier, 486., false),
    ] {
        let (mut d, mut boards) = Duel::new(art, [Varek, Scorch]).unwrap();
        let p = add(HOME, [-range * 0.5, 0.]);
        let q = add(HOME, [range * 0.5, 0.]);
        d.stage([p, q]);
        d.phase = Phase::Live(LIMIT);
        // Keep the higher-priority casts cooling while exercising E.
        d.players[0].roster.a.cd[R] = 4.;
        d.players[0].roster.a.cd[B] = 4.;
        d.players[0].roster.varek.refills = [4., 0.];
        d.players[0].roster.a.cd[C] = 4.;
        d.players[0].roster.a.cd[Q] = 4.;
        assert!((attack_range(&d.players[0]) - 335.6505).abs() < 0.001);
        let mut cuts = 0;
        for period in 0..78 {
            let cmd = Fight {
                period,
                kind,
                q,
                point: q,
                in_reach: false,
                waiting: false,
                danger: false,
                screened: false,
                objective: None,
            }
            .command(&d, 0, 1, Keys::default());
            assert!(cmd.unassisted());
            let k = cmd.keys();
            assert!(!k.hero.dash && !k.secondary && !k.skills[2]);
            if k.primary {
                cuts += 1;
                let r = &d.players[0].roster;
                assert!(r.varek.followup(&r.a, L));
            }
            d.step(&mut boards, art, [cmd, Command::default()]);
            if period == 0 {
                let water = d.players[0].roster.varek.water.unwrap();
                assert!(dist(water.centres[1], limited(p, q, varek::WATER_REACH)) < 0.25);
            }
        }
        let r = &d.players[0].roster;
        assert_eq!(r.a.uses[E], 1);
        assert_eq!(cuts, usize::from(shatter));
        assert_eq!(r.varek.water.unwrap().cut, shatter);
        assert!(d.players[1].roster.a.hp < Scorch.hp());
    }
}

#[test]
fn elder_bot_only_follows_a_catch_when_healthy_and_safe() {
    let art = crate::tests::art();
    let (mut d, mut stages) = Duel::new(art, [Elder, Scorch]).unwrap();
    d.stage([add(HOME, [-90., 0.]), add(HOME, [90., 0.])]);
    d.phase = Phase::Live(LIMIT);
    let mut keys = Keys::default();
    keys.skills[1] = true;
    let cast = Command::free_point(&keys, d.players[1].position);
    let mut bot = ArenaBot::default();
    for frame in 0..50 {
        let _ = bot.command(&d, 0);
        d.step(
            &mut stages,
            art,
            [
                if frame == 0 { cast } else { cast.hold() },
                Command::default(),
            ],
        );
        if d.captured(1) && d.frame.is_multiple_of(SAMPLE) {
            break;
        }
    }
    assert!(d.captured(1));
    d.players[0].roster.a.hp = 25.;
    assert!(!bot.command(&d, 0).keys().skills[1]);
    d.players[0].roster.a.hp = Elder.hp();
    let command = bot.command(&d, 0);
    assert!(command.keys().skills[1] && command.unassisted());
    d.step(&mut stages, art, [command, Command::default()]);
    assert!(!d.players[0].roster.grove.recast(E));
}

#[test]
fn injured_elder_bot_steers_away_without_diving_back_at_its_pursuer() {
    let art = crate::tests::art();
    let (mut d, mut stages) = Duel::new(art, [Elder, Colossus]).unwrap();
    d.stage([HOME, add(HOME, [92., 0.])]);
    d.phase = Phase::Live(LIMIT);
    d.players[0].roster.a.hp = 25.;
    let mut bot = ArenaBot::default();
    for _ in 0..28 {
        let c = bot.command(&d, 0);
        if d.players[0].roster.grove.can_spiral() {
            assert!(!c.keys().primary && !c.keys().hero.attack_held);
        }
        d.step(&mut stages, art, [c, Command::default()]);
    }
    let f = &d.players[0];
    assert_eq!(f.roster.a.uses[SHIFT], 1);
    assert!(f.position[0] < HOME[0] - 15.);
    assert_eq!(f.roster.grove.dives, 0);
}

#[test]
fn every_arena_bot_can_hit_scorch_without_a_target_lock() {
    let art = crate::tests::art();
    for hero in HEROES {
        let (mut d, mut stages) = Duel::new(art, [Scorch, hero]).unwrap();
        let mut bot = ArenaBot::default();
        d.phase = Phase::Live(LIMIT);
        for _ in 0..360 {
            let cmd = bot.command(&d, 1);
            assert!(cmd.unassisted(), "{hero:?}");
            d.step(&mut stages, art, [Command::default(), cmd]);
            if d.players[0].roster.a.hp < Scorch.hp() {
                break;
            }
        }
        assert!(d.players[0].roster.a.hp < Scorch.hp(), "{hero:?}");
    }
}

#[test]
fn arena_aim_is_unassisted_and_cannot_follow_an_instant_turn() {
    let (mut d, _) = Duel::new(crate::tests::art(), [StarBoy, Bekonto]).unwrap();
    d.phase = Phase::Live(LIMIT);
    let mut bot = ArenaBot::default();
    let start = add(HOME, [300., 0.]);
    d.stage([HOME, start]);
    bot.command(&d, 0);
    d.frame = SAMPLE;
    d.stage([HOME, add(HOME, [0., 300.])]);
    let aim = bot.command(&d, 0);
    assert!(aim.unassisted() && aim.keys().hero.attack_held);
    assert!(aim.aim_from(HOME).unwrap()[0] > 0.95);
    d.frame += SAMPLE;
    let next = bot.command(&d, 0);
    assert!(next.unassisted() && next.aim_from(HOME).unwrap()[1] > 0.95);
    d.phase = Phase::Ready(READY);
    bot.command(&d, 0);
    assert!(bot.sight.observed.is_none());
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

#[test]
fn arena_liora_matches_finish_from_either_seat_and_reset_on_rematch() {
    check_arena_matches(WindDancer);
}

#[test]
fn arena_varek_matches_finish_from_either_seat_and_reset_on_rematch() {
    check_arena_matches(Varek);
}

#[test]
fn arena_ghoul_matches_finish_from_either_seat_and_reset_on_rematch() {
    check_arena_matches(Ghoul);
}

#[test]
fn arena_saya_matches_finish_from_either_seat_and_reset_on_rematch() {
    check_arena_matches(Saya);
}

#[test]
fn arena_scorch_matches_finish_from_either_seat_and_reset_on_rematch() {
    check_arena_matches(Scorch);
}
#[cfg(test)]
fn check_arena_matches(hero: Hero) {
    let art = crate::tests::art();
    for rival in HEROES {
        for seat in 0..2 {
            let mut heroes = [rival; 2];
            heroes[seat] = hero;
            let (mut d, mut boards) = Duel::new(art, heroes).unwrap();
            let mut bots = [ArenaBot::default(), ArenaBot::default()];
            let mut hit = [false; 2];
            for _ in 0..4 * (LIMIT as u32 + READY as u32 + FINISH as u32) {
                let input = std::array::from_fn(|i| bots[i].command(&d, i));
                d.step(&mut boards, art, input);
                for (i, p) in d.players.iter().enumerate() {
                    let a = &p.roster.a;
                    assert!(a.hp.is_finite() && a.p.into_iter().all(f32::is_finite));
                    hit[i] |= a.hp < a.hero.hp();
                }
                if matches!(d.phase, Phase::Won(_)) {
                    break;
                }
            }
            println!(
                "arena {heroes:?} score {:?} frames {} hits {hit:?}",
                d.score, d.frame
            );
            assert!(
                matches!(d.phase, Phase::Won(_)),
                "{heroes:?} never reached rematch"
            );
            assert!(
                hit.into_iter().all(|v| v),
                "{heroes:?} completely missed a fighter"
            );
            d.step(&mut boards, art, heroes.map(Command::vote));
            assert!(matches!(d.phase, Phase::Ready(_)));
            assert_eq!(d.score, [0, 0]);
            for p in &d.players {
                assert_eq!(p.roster.a.hp, p.roster.hero().hp());
                assert_eq!(p.combat.skills.ignitions, 0);
                assert_eq!(p.roster.swallow.refills, [0.; 2]);
                assert_eq!(p.roster.varek.refills, [0.; 2]);
            }
        }
    }
}

#[cfg(test)]
mod colossus_tests;
#[cfg(test)]
mod fountain_tests;
#[cfg(test)]
mod range_tests;

#[cfg(test)]
mod balance;
