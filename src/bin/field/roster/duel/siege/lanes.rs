use super::*;

const BOW_REACH: f32 = 177.;
const MELEE_REACH: f32 = 39.;
const CHASE: f32 = 203.;
const SPEED: f32 = 126.;
// Cover the longer route on the original wave schedule. Pursuit, melee
// movement and hero contact keep their original local speed.
const MARCH_SPEED: f32 = SPEED * 1.5;
const SIEGE_REACH: f32 = 332.;
const UNIT_TICK: f32 = 1. / 60.;
const PUSH_DECAY: f32 = 0.86;

impl Unit {
    pub(super) fn attack(&self, target: Target) -> (u16, f32) {
        let (cooldown, base) = match self.kind {
            UnitKind::Warrior | UnitKind::Captain => (68, 6.),
            UnitKind::Archer => (85, 9.),
            UnitKind::Mega => (75, 15.),
            UnitKind::Warden => (68, 11.),
            UnitKind::Sprout => (85, 15.),
            UnitKind::Catapult => (108, 15.),
        };
        let against = match target {
            Target::Hero(_) => 0.62,
            Target::Post(id) => match self.kind {
                UnitKind::Catapult => 2.45,
                UnitKind::Mega => 2.3,
                UnitKind::Warden | UnitKind::Sprout => 1.65,
                UnitKind::Captain if id % PER_SIDE == CORE => 4.6,
                UnitKind::Captain => 3.82,
                _ => 1.25,
            },
            Target::Unit(_) | Target::Sapling { .. } => match self.kind {
                UnitKind::Captain => 1.70,
                UnitKind::Mega | UnitKind::Warden | UnitKind::Sprout => 1.4,
                _ => 1.,
            },
            Target::Wild(_) | Target::Fountain(_) => unreachable!(),
        };
        (cooldown, base * against * (1. + self.growth))
    }

    fn deploy(team: usize, lane: usize, file: usize, kind: UnitKind, opening: bool) -> Self {
        let side = sign(team);
        let y = sign(lane);
        let mut u = Self {
            yaw: facing([-side, if opening { 0. } else { y }]),
            team,
            lane,
            kind,
            station: u8::from(opening),
            file,
            ..Default::default()
        };
        let front = if opening { 1387.5 } else { END - 220. };
        let depth = match kind {
            UnitKind::Archer => 64.,
            UnitKind::Mega => -60.,
            _ => 0.,
        };
        u.p = lane_at(lane, side * (front + depth), u.flank());
        u.hp = u.max();
        u
    }
    fn flank(&self) -> f32 {
        match self.kind {
            UnitKind::Catapult => sign(self.file) * 29.,
            UnitKind::Warden | UnitKind::Sprout => 0.,
            _ => match self.file {
                0 => -45.,
                2 => 45.,
                4 => -90.,
                5 => -48.,
                _ => 0.,
            },
        }
    }
    fn march(&mut self, outer_intact: bool) -> V {
        let side = sign(self.team);
        let s = lane_progress(self.p);
        if self.station == 3 {
            // The camp recruits rally on their own lane before fighting.
            // An invaded camp lies behind the enemy outer tower. Rally on
            // its approach, otherwise recruits could skip the locked tier.
            let entry = if outer_intact {
                side * (s * side).max(95. - ROWS[0])
            } else {
                s
            };
            let rendezvous = lane_at(self.lane, entry, self.flank());
            if dist(self.p, rendezvous) > 46. {
                return rendezvous;
            }
        }
        self.station = if side * s > FORK {
            0
        } else if side * s > -FORK {
            1
        } else {
            2
        };
        let next = (s - side * 126.).clamp(-END, END);
        let spacing = self.flank() * sat((END + next * side) / 210.);
        lane_at(self.lane, next, spacing)
    }
    pub(super) fn draw_in(&mut self, hit: Strike) {
        let speed = tempo::court(hit.push) * (1. - PUSH_DECAY) / UNIT_TICK;
        self.push = mul(dir(hit.along), speed);
        self.held = self.held.max(14);
    }
    pub(super) fn drift(&mut self) -> V {
        let delta = mul(self.push, UNIT_TICK);
        self.push = if len(self.push) < 1. {
            O
        } else {
            mul(self.push, PUSH_DECAY)
        };
        delta
    }
    fn approach<const N: usize>(
        &mut self,
        players: &[Box<Field>; N],
        goal: V,
        spacing: V,
        marching: bool,
    ) {
        let speed = if self.station == 3 {
            167.
        } else if marching {
            MARCH_SPEED
        } else {
            SPEED
        };
        let max_speed = speed * (1. - self.slow.clamp(0., 0.75));
        let stride = if self.held == 0 {
            limited(O, sub(goal, self.p), max_speed * UNIT_TICK)
        } else {
            O
        };
        let before = self.p;
        let mut v = add(
            offset(add(sub(before, HOME), stride), spacing, UNIT_TICK),
            self.drift(),
        );
        // Keep the formation in its corridor even after a hard knockback.
        v[0] = geography::lane_x(v[0].clamp(-HALF[0] + 22., HALF[0] - 22.));
        v[1] = v[1].clamp(-HALF[1] + 22., HALF[1] - 22.);
        if v[0].abs() < FORK + 30. && self.station != 3 {
            v[1] = sign(self.lane) * (v[1] * sign(self.lane)).max(lane_y(v[0]) - 219.);
        }
        self.p = self.moved(players, sub(add(HOME, v), before));
        self.dist += dist(self.p, before);
        if len(stride) > 0.1 && self.swing == 0 {
            self.yaw = facing(stride);
        }
    }
}

impl<const N: usize> Battlefield<N> {
    // A summon follows the same bends as a sword minion, but isn't a wave
    // member. It cannot grant siege support, drop a globe or yield lane XP.
    pub(in crate::roster::duel) fn sapling_order(&self, owner: usize, p: V) -> elder::LaneOrder {
        let team = owner & 1;
        let lane = usize::from(p[1] > HOME[1]);
        let mut guide = Unit {
            p,
            team,
            lane,
            file: 1,
            ..Unit::default()
        };
        let enemy = 1 - team;
        let outer = post_id(enemy, lane, 0);
        let mut goal = guide.march(self.posts[outer].alive());
        let mut supported = 0;
        for id in (enemy * PER_SIDE)..((enemy + 1) * PER_SIDE) {
            let post = self.posts[id];
            if !post.alive() || !self.vulnerable(id) {
                continue;
            }
            if self.pushing[id] {
                supported |= 1 << Target::Post(id).slot();
            }
            if post.lane().is_none_or(|l| l == lane) && dist(p, post.p) < 148. {
                // Wait at the first exposed post until a real wave arrives.
                goal = if dist(p, post.p) < 57. { p } else { post.p };
            }
        }
        elder::LaneOrder {
            march: bot::waypoint(p, goal),
            supported,
        }
    }

    pub(super) fn spawn(&mut self, seed: u32) {
        for team in 0..2 {
            for lane in 0..2 {
                // Only the three enemy forts on this road award extra bodies.
                // The captain still replaces the central sword every third wave.
                let start = (self.wave as usize * 2 + lane) * MAX_PACK;
                let mut pack = [0; MAX_PACK];
                let mut size = 0;
                for file in 0..self.wave_size(team, lane) {
                    // Search the whole reserve before dropping a deployment.
                    // Never recycle a living or fading body or a recruit slot.
                    let id = (0..LINE_UNITS)
                        .map(|k| team * TROOPS + (start + file + k) % LINE_UNITS)
                        .find(|&slot| !self.units[slot].alive() && self.units[slot].fallen == 0);
                    if let Some(id) = id {
                        let kind = match file {
                            1 if (self.wave + 1).is_multiple_of(3) => UnitKind::Captain,
                            3 | 5 => UnitKind::Archer,
                            6 => UnitKind::Mega,
                            _ => UnitKind::Warrior,
                        };
                        let mut u = Unit::deploy(team, lane, file, kind, self.wave == 0);
                        u.scale_to(self.time);
                        self.units[id] = u;
                        pack[size] = id;
                        size += 1;
                    }
                }
                if size > 0 {
                    let carrier = pack[globes::carrier(self.wave ^ seed, team, lane, size)];
                    self.units[carrier].globe = true;
                }
            }
        }
        self.wave += 1;
        self.last_wave = self.time;
        self.event(HOME, EventKind::Wave, 0, 0.);
    }

    fn sapling(
        &self,
        players: &[Box<Field>; N],
        owner: usize,
        index: usize,
    ) -> Option<(Target, V)> {
        let r = &players[owner].roster;
        if self.down(owner) || r.a.hp <= 0. {
            return None;
        }
        let (p, _, _) = r.summon(elder::SAPLING + index)?;
        Some((
            Target::Sapling {
                owner,
                cast: r.summon_id(),
                index,
            },
            p,
        ))
    }

    fn enemy_saplings<'a>(
        &'a self,
        players: &'a [Box<Field>; N],
        team: usize,
    ) -> impl Iterator<Item = (Target, V)> + 'a {
        (team..N).step_by(2).flat_map(move |owner| {
            (0..elder::SAPLINGS).filter_map(move |index| self.sapling(players, owner, index))
        })
    }

    fn destination(&self, players: &[Box<Field>; N], target: Target) -> Option<V> {
        match target {
            Target::Hero(i)
                if !self.down(i) && self.safe[i] == 0 && players[i].roster.a.hp > 0. =>
            {
                Some(players[i].position)
            }
            Target::Sapling { owner, index, .. } => self
                .sapling(players, owner, index)
                .filter(|(current, _)| *current == target)
                .map(|(_, p)| p),
            _ => self.body(target),
        }
    }
    pub(super) fn visible(&self, players: &[Box<Field>; N], i: usize) -> bool {
        !self.down(i)
            && self.safe[i] == 0
            && players[i].roster.a.hp > 0.
            && !players[i].ward.concealed()
            && !players[i].ward.phasing()
    }

    // Both seats of a team share the same terrain and hostile branches.
    // Neutral camps have no allied Elder. Test from the source's side at
    // selection and again when the missile lands, even after its owner dies.
    pub(super) fn clear_shot(players: &[Box<Field>; N], team: usize, from: V, to: V) -> bool {
        let clear = |side: usize| players[side].roster.a.clear(from, to);
        if team == NEUTRAL {
            clear(0) && clear(1)
        } else {
            clear(team)
        }
    }

    fn choose(&self, u: Unit, players: &[Box<Field>; N]) -> Option<(Target, V)> {
        if u.station == 3 {
            return None;
        }
        let rival = 1 - u.team;
        let clear = |p| Self::clear_shot(players, u.team, u.p, p);
        // Siege crews set up just outside turret range. An intact bastion
        // takes priority over the exposed crystal behind it.
        let id = self.lane_objective(rival, u.lane);
        let post = self.posts[id];
        let may_attack = post.alive() && (!post.core() || u.station > 1) && self.vulnerable(id);
        let distance = dist(u.p, post.p);
        if u.kind == UnitKind::Catapult && may_attack && distance <= SIEGE_REACH && clear(post.p) {
            return Some((Target::Post(id), post.p));
        }
        let mut best = CHASE;
        let mut found = None;
        for (i, t) in self.units.iter().enumerate() {
            if t.team != rival || !t.alive() || t.lane != u.lane {
                continue;
            }
            let d = dist(u.p, t.p);
            if d < best && clear(t.p) {
                best = d;
                found = Some((Target::Unit(i), t.p));
            }
        }
        for (target, p) in self.enemy_saplings(players, rival) {
            let d = dist(u.p, p);
            if d < best && usize::from(p[1] > HOME[1]) == u.lane && clear(p) {
                best = d;
                found = Some((target, p));
            }
        }
        let taunt = (u.team..N).step_by(2).any(|ally| {
            self.time < self.last_damage[ally] + 95
                && self.last_damage[ally] > 0
                && dist(u.p, players[ally].position) < 215.
        });
        let consider_heroes = found.is_none() || taunt;
        for j in (rival..N).step_by(2) {
            if !self.visible(players, j) || !consider_heroes {
                continue;
            }
            let enemy = players[j].position;
            let d = dist(u.p, enemy);
            if d < best.min(160.) && clear(enemy) {
                best = d;
                found = Some((Target::Hero(j), enemy));
            }
        }
        // A troop already at a tower won't chase a distant target away.
        if may_attack
            && distance < best
            && (found.is_none() || distance < 65. || (post.core() && u.kind.heavy()))
            && clear(post.p)
        {
            found = Some((Target::Post(id), post.p));
        }
        found
    }

    fn unit_turn(&mut self, players: &mut [Box<Field>; N]) {
        let mut next = self.units;
        for (i, u) in next.iter_mut().enumerate() {
            if !u.alive() {
                u.fallen = u.fallen.saturating_sub(1);
                continue;
            }
            u.cooldown = u.cooldown.saturating_sub(1);
            u.swing = u.swing.saturating_sub(1);
            u.flash = u.flash.saturating_sub(1);
            u.held = u.held.saturating_sub(1);
            let mut goal = u.march(self.posts[post_id(1 - u.team, u.lane, 0)].alive());
            // Sum each formation separately so the order of the two slot
            // ranges can't bias the contact forces on a mirrored pair.
            let mut pressure = [O; 2];
            for (j, v) in self.units.iter().enumerate() {
                if j == i || !v.alive() {
                    continue;
                }
                let delta = sub(u.p, v.p);
                if delta[0].abs() > 41. || delta[1].abs() > 41. {
                    continue;
                }
                let d = len(delta);
                let personal = if v.team == u.team {
                    if v.kind.heavy() || u.kind.heavy() {
                        40.
                    } else {
                        36.
                    }
                } else {
                    31.
                };
                if d < personal {
                    let n = if d > 0.01 {
                        mul(delta, 1. / d)
                    } else if v.team != u.team {
                        [sign(u.team), 0.]
                    } else {
                        [0., if j > i { -1. } else { 1. }]
                    };
                    pressure[v.team] = offset(pressure[v.team], n, (personal - d) * 6.4);
                }
            }
            let mut space = add(pressure[0], pressure[1]);
            for p in &self.posts {
                if !p.alive() {
                    continue;
                }
                let d = dist(p.p, u.p);
                let r = if p.core() { 57. } else { 39. };
                if d < r {
                    space = offset(space, towards(p.p, u.p), (r - d) * 8.);
                }
            }
            let order = self.choose(*u, players);
            if let Some((target, to)) = order {
                let radius = if u.kind == UnitKind::Catapult && matches!(target, Target::Post(_)) {
                    SIEGE_REACH
                } else {
                    (if u.kind.ranged() {
                        BOW_REACH
                    } else {
                        MELEE_REACH
                    }) + match target {
                        Target::Post(id) if self.posts[id].core() => 37.,
                        Target::Post(_) => 16.,
                        _ => 0.,
                    }
                };
                if dist(u.p, to) <= radius {
                    goal = u.p;
                    u.yaw = facing(towards(u.p, to));
                    if u.held == 0 && u.cooldown == 0 {
                        let (cooldown, force) = u.attack(target);
                        u.cooldown = cooldown;
                        u.swing = u.kind.swing_ticks();
                        self.shots.push(Missile {
                            team: u.team,
                            source: u.owner.map_or(Actor::Minion(u.team), Actor::Guard),
                            start: pt(u.p, if u.owner.is_some() { 40. } else { 27. }),
                            to,
                            target,
                            age: 0,
                            travel: if u.kind == UnitKind::Catapult {
                                (dist(u.p, to) / 6.).round() as u16 + 8
                            } else if u.kind.ranged() {
                                (dist(u.p, to) / 7.).round().max(7.) as u16
                            } else {
                                6
                            },
                            kind: u.kind.attack_event(),
                            force,
                        });
                    }
                } else {
                    goal = to;
                }
            }
            u.approach(players, goal, space, order.is_none());
        }
        self.hero_contacts(players, &mut next);
        self.units = next;
    }

    fn hero_contacts(&self, players: &mut [Box<Field>; N], next: &mut [Unit; 2 * TROOPS]) {
        const GAP: f32 = 26.;
        let blocked = |dest| {
            self.posts
                .iter()
                .any(|p| p.alive() && dist(p.p, dest) < p.footprint())
        };
        // All heroes see the same unit movement. Accumulate before applying so
        // several contacts cannot carry a hero faster than a marching wave.
        let mut yield_to_hero = [O; 2 * TROOPS];
        for (seat, f) in players.iter_mut().enumerate() {
            let a = &mut f.roster.a;
            if self.down(seat) || a.hp <= 0. || a.z >= 30. || a.crossing || a.tumbling() {
                continue;
            }
            let mut shove = O;
            for (id, unit) in next.iter().enumerate() {
                if !unit.alive() || (unit.p[0] - f.position[0]).abs() >= GAP {
                    continue;
                }
                let delta = sub(unit.p, f.position);
                let distance = len(delta);
                if distance >= GAP {
                    continue;
                }
                let stride = sub(unit.p, self.units[id].p);
                let normal = if distance > 0.01 {
                    dir(delta)
                } else if f.input.mv != O {
                    dir(f.input.mv)
                } else {
                    mul(dir(stride), -1.)
                };
                let overlap = GAP - distance;
                if f.input.mv != O {
                    yield_to_hero[id] = offset(yield_to_hero[id], normal, overlap);
                } else {
                    let approach = (-dot(stride, normal)).clamp(0., overlap);
                    shove = offset(shove, normal, -approach);
                }
            }
            if shove != O {
                let dest = a
                    .walls
                    .move_circle(
                        f.position,
                        limited(O, shove, SPEED * UNIT_TICK),
                        RADIUS,
                        HEIGHT,
                    )
                    .pos;
                if !blocked(dest) && dist(dest, f.position) <= SPEED * UNIT_TICK + 0.01 {
                    f.position = dest;
                    a.p = dest;
                }
            }
        }
        for (unit, delta) in next.iter_mut().zip(yield_to_hero) {
            if delta != O {
                let dest = unit.moved(players, limited(O, delta, 7.));
                if !blocked(dest) && dist(dest, unit.p) <= 7.01 {
                    unit.p = dest;
                }
            }
        }
    }

    fn towers(&mut self, players: &[Box<Field>; N]) {
        for i in 0..self.posts.len() {
            let mut p = self.posts[i];
            if !p.alive() {
                continue;
            }
            let rival = 1 - p.team;
            let clear = |to| Self::clear_shot(players, p.team, p.p, to);
            p.cooldown = p.cooldown.saturating_sub(1);
            p.aggro = p.aggro.saturating_sub(1);
            p.flash = p.flash.saturating_sub(1);
            p.shot = p.shot.saturating_sub(1);
            // Visit each body once. Retaliation comes first, then troops
            // and summons, then heroes. Break ties by distance and seat.
            let mut targets = [None; 2];
            let mut ranks = [(u8::MAX, f32::INFINITY, usize::MAX); 2];
            let mut order = 0;
            let count = if p.index >= BASTION { 2 } else { 1 };
            let mut consider = |target, at, priority: u8| {
                let d = dist(p.p, at);
                // Keep the original visit order even when a higher-priority
                // target pushes the first of two tied heroes into slot two.
                let rank = (priority, d, order);
                order += 1;
                if d > p.reach()
                    || (priority == 1 && d == p.reach())
                    || rank >= ranks[count - 1]
                    || !clear(at)
                {
                    return;
                }
                let mut candidate = Some(target);
                let mut score = rank;
                for k in 0..count {
                    if score < ranks[k] {
                        std::mem::swap(&mut score, &mut ranks[k]);
                        std::mem::swap(&mut candidate, &mut targets[k]);
                    }
                }
            };
            for j in (rival..N).step_by(2) {
                if self.visible(players, j) {
                    let retaliate = p.aggro > 0 && p.aggressor == Some(j);
                    consider(
                        Target::Hero(j),
                        players[j].position,
                        if retaliate { 0 } else { 2 },
                    );
                }
            }
            for (j, u) in self.units.iter().enumerate() {
                if u.team == rival && u.alive() {
                    consider(Target::Unit(j), u.p, 1);
                }
            }
            for (target, at) in self.enemy_saplings(players, rival) {
                consider(target, at, 1);
            }
            if p.focus.is_none() && targets[0].is_some() {
                p.cooldown = p.cooldown.max(31);
            }
            for target in targets.into_iter().flatten() {
                if let Target::Hero(j) = target {
                    if !p.targets_hero(j) {
                        self.event(p.p, EventKind::Targeted, j, 0.);
                    }
                }
            }
            [p.focus, p.secondary] = targets;
            if p.focus.is_some() && p.cooldown == 0 {
                p.cooldown = if p.core() { 57 } else { 68 };
                p.shot = 16;
                for target in targets.into_iter().flatten() {
                    let to = self.destination(players, target).unwrap();
                    self.shots.push(Missile {
                        source: Actor::Post(i),
                        team: p.team,
                        start: pt(p.p, if p.core() { 102. } else { 119. }),
                        to,
                        target,
                        kind: EventKind::Tower,
                        age: 0,
                        travel: (dist(p.p, to) / 9. + 7.).round() as u16,
                        force: p.shot_damage(target),
                    });
                }
                self.event(p.p, EventKind::Tower, p.team, 0.);
            }
            self.posts[i] = p;
        }
    }

    fn impact(&mut self, players: &mut [Box<Field>; N], b: Missile) {
        if !Self::clear_shot(players, b.team, xy(b.start), b.to) {
            return;
        }
        match b.target {
            Target::Post(id) => {
                self.damage_from(id, b.force, b.source, HitSound::Normal);
            }
            Target::Wild(_) | Target::Fountain(_) => {}
            Target::Unit(_) | Target::Sapling { .. } => {
                // advance() already checked this exact body exists, including
                // the cast ID. A summon is destructible but pays no lane XP.
                if let Target::Unit(id) = b.target {
                    let u = &mut self.units[id];
                    u.hurt(b.force);
                    if !u.alive() {
                        self.unit_fell(id, b.source.owner(), &self.xp_positions(players));
                    }
                } else if let Target::Sapling { owner, index, .. } = b.target {
                    players[owner]
                        .roster
                        .hurt_summon(elder::SAPLING + index, b.force);
                }
                let kind = if b.kind == EventKind::Tower {
                    EventKind::Stone
                } else {
                    b.kind
                };
                self.event(b.to, kind, b.team, 0.);
            }
            Target::Hero(i) => {
                let f = &mut players[i];
                let a = &mut f.roster.a;
                let tower = b.kind == EventKind::Tower;
                let covered = a.ice_wall.intercept(xy(b.start), a.p);
                let guarded = matches!(b.kind, EventKind::Arrow | EventKind::Boulder | EventKind::Tower)
                    && f.ward.guarding()
                    && dot(towards(a.p, xy(b.start)), polar(a.yaw)) > 0.05;
                if a.immune || f.ward.phasing() || a.knock.is_some() || a.hp <= 0. {
                    return;
                }
                if b.kind == EventKind::Sword && (a.z > 57. || dist(xy(b.start), a.p) > 83.) {
                    return;
                }
                if covered.is_some() || guarded {
                    if let Some(slot) = covered {
                        a.ice_wall.hit(slot, b.force);
                    }
                    self.event(a.p, EventKind::Parry, i, 0.);
                    return;
                }
                let amount = b.force * a.reduction;
                let shield = a.absorb(amount);
                a.hp = (a.hp - (amount - shield)).max(0.);
                if a.hp == 0. {
                    self.eliminations.push((b.source, Actor::Hero(i, a.hero)));
                    if let Some(j) = b.source.owner() {
                        self.credit_hero(j);
                    } else if matches!(b.source, Actor::Minion(_) | Actor::Post(_)) {
                        self.lane_takedowns[b.team] += 1;
                    }
                }
                a.hurt = if tower { 0.14 } else { 0.06 };
                let d = sub(a.p, xy(b.start));
                if amount > shield {
                    a.react(amount - shield, Strike::touch(d), d);
                    self.last_damage[i] = self.time;
                }
                let (p, z) = (a.p, a.z);
                a.fx.burst(a.chest(), if tower { 9 } else { 3 }, PINK, 79.);
                self.event(
                    p,
                    if tower { EventKind::Stone } else { b.kind },
                    b.team,
                    amount - shield,
                );
                f.roster.check_impact(p, z);
            }
        }
    }

    pub(super) fn advance(&mut self, players: &mut [Box<Field>; N]) {
        self.jungle_turn(players);
        self.unit_turn(players);
        self.towers(players);
        let mut shots = std::mem::take(&mut self.shots);
        shots.retain_mut(|b| {
            let Some(to) = self.destination(players, b.target) else {
                return false;
            };
            b.to = to;
            b.age += 1;
            if b.age < b.travel {
                return true;
            }
            self.impact(players, *b);
            false
        });
        self.shots = shots;
    }
}

#[test]
fn bastion_keeps_the_earlier_seat_when_a_minion_displaces_tied_heroes() {
    let (mut d, _) = Contest::new(crate::tests::art(), [Scorch; 4]).unwrap();
    d.set_siege();
    d.phase = Phase::Live(LIMIT);
    let id = bastion_id(0, 0);
    let p = d.siege.as_ref().unwrap().posts[id].p;
    d.stage([base(0), add(p, [-90., -45.]), base(0), add(p, [-90., 45.])]);
    let m = d.siege.as_mut().unwrap();
    m.towers(&d.players);
    assert_eq!(m.posts[id].focus, Some(Target::Hero(1)));
    assert_eq!(m.posts[id].secondary, Some(Target::Hero(3)));
    // A minion enters on the firing tick. Only one hero can remain.
    m.posts[id].cooldown = 1;
    m.units[TROOPS] = Unit {
        team: 1,
        p: add(p, [-80., 0.]),
        lane: 0,
        file: 1,
        hp: MAX_SWORD_HP,
        ..Default::default()
    };
    m.towers(&d.players);
    let volley: Vec<_> = m
        .shots
        .iter()
        .filter(|b| matches!(b.source, Actor::Post(i) if i == id))
        .map(|b| b.target)
        .collect();
    assert_eq!(volley, [Target::Unit(TROOPS), Target::Hero(1)]);
}
