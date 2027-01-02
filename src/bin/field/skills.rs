//! Scorch's individual skills. The simulation runs at 120 Hz, separately from
//! the pixel poses. A meteor or lava wave outlives the animation that cast it.
use super::*;
use std::collections::{HashMap, VecDeque};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spell {
    Shower,
    Lava,
    Inferno,
    Volley,
    Giant,
    Dash,
    Jump,
}
use tempo::{inferno, lava, METEOR_RADIUS};
use Spell::*;
const GRAVITY: f32 = 750.;
const FUEL: f32 = 3.;

#[derive(Clone, Copy)]
pub(crate) enum FireEffect {
    Burst(V),
    Ring(V),
    Sparks(V, V),
    Fist(V, V),
    Trail(V, V, f32),
}
#[derive(Clone, Copy)]
struct Ember {
    from: V,
    to: V,
    left: f32,
    outside: bool,
}
impl Ember {
    fn reentered(&mut self, pos: V) -> bool {
        self.left -= STEP;
        let length = distance(self.from, self.to);
        let Some(axis) = unit(delta(self.to, self.from)) else {
            return false;
        };
        let [x, y] = delta(pos, self.from);
        let along = (x * axis[0] + y * axis[1]).clamp(0., length);
        let on_path = distance(pos, ahead(self.from, axis, along)) < 23.;
        if !on_path {
            self.outside = true;
        }
        self.left > 0. && on_path && (self.outside || along + 24. < length)
    }
}
const NAMES: [&str; 11] = [
    "shower",
    "lava",
    "inferno",
    "dash",
    "dash-l",
    "dash-r",
    "jump",
    "jet-up",
    "jet-front",
    "jet-left",
    "jet-right",
];

#[derive(Deserialize)]
struct MotionTrack {
    duration: f32,
    release: f32,
    cancel: f32,
    cooldown: f32,
    sockets: Vec<[Point; 5]>,
    #[serde(skip)]
    def: usize,
}
impl MotionTrack {
    fn frame(&self, time: f32) -> usize {
        ((time / self.duration).clamp(0., 1.) * (self.sockets.len() - 1) as f32).round() as usize
    }
}
#[derive(Clone, Copy)]
struct Cast {
    spell: Spell,
    clip: usize,
    time: f32,
    axis: V,
    goal: V,
}
#[derive(Clone)]
struct Meteor {
    origin: Point,
    goal: V,
    time: f32,
    delay: f32,
    center: V,
    support: Option<usize>,
}
#[derive(Clone)]
struct InfernoFront {
    origin: V,
    dir: V,
    distance: f32,
    fade: Option<f32>,
    mask: crate::HitMask,
}
#[derive(Clone)]
struct LavaFront {
    start: V,
    dir: V,
    dist: f32,
    age: f32,
    stop: Option<V>,
}
#[derive(Clone, Default)]
struct Flight {
    time: f32,
    speed: f32,
    spent: bool,
    pressed: f32,
    active: bool,
    blend: f32,
    jet: usize,
    hits: u8,
}
#[derive(Clone)]
pub struct Skills {
    clips: Arc<Vec<MotionTrack>>,
    cast: Option<Cast>,
    air: Option<Flight>,
    fuel: f32,
    pub(crate) boons: kit::Boons,
    pub(crate) effects_queue: Vec<FireEffect>,
    pub(crate) burning: crate::HitMask,
    outer: Option<(usize, usize)>,
    dash_from: V,
    paid_dash: bool,
    // A paid dash can recharge before its trail expires. Retain each eligible
    // path independently, then spend the oldest earned charge first.
    embers: Vec<Ember>,
    free_dashes: VecDeque<f32>,
    ebb: Option<(V, crate::HitMask, f32)>,
    pub height: f32,
    pending: tempo::InputBuffer<(Spell, V)>,
    dir: V,
    space: bool,
    pub ground: Option<V>,
    pub cooldown: [f32; 7],
    total: [f32; 7],
    pub casts: [usize; 7],
    fist: Option<InfernoFront>,
    pub fists: usize,
    pub landed: usize,
    pub ignitions: usize,
    drops: Vec<Meteor>,
    lava: Option<LavaFront>,
    images: Vec<(Point, f32, usize, f32, f32)>,
}
fn unit(v: V) -> Option<V> {
    let n = v[0].hypot(v[1]);
    (n > 0.01).then(|| v.map(|a| a / n))
}
fn ahead(p: V, v: V, d: f32) -> V {
    [p[0] + v[0] * d, p[1] + v[1] * d]
}
fn delta(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1]]
}
fn distance(a: V, b: V) -> f32 {
    let [x, y] = delta(a, b);
    x.hypot(y)
}
impl Skills {
    pub fn new(assets: &Assets) -> Result<Self, String> {
        let mut data: HashMap<String, MotionTrack> =
            serde_json::from_str(include_str!("../../../assets/skills/tracks.json"))
                .map_err(|e| e.to_string())?;
        let mut clips = Vec::new();
        for n in NAMES {
            let mut t = data.remove(n).ok_or_else(|| format!("Missing {n} track"))?;
            t.def = assets
                .def(&format!("scorch-{n}"))
                .ok_or_else(|| format!("Missing {n} poses"))?;
            clips.push(t);
        }
        let total = [
            clips[0].cooldown + 1.5, // Bombardment
            clips[1].cooldown,
            clips[2].cooldown,
            6.,
            9.,
            clips[3].cooldown,
            0.,
        ];
        Ok(Self {
            clips: Arc::new(clips),
            cast: None,
            air: None,
            height: 0.,
            fuel: FUEL,
            boons: Default::default(),
            effects_queue: vec![],
            burning: 0,
            outer: None,
            dash_from: [0.; 2],
            paid_dash: false,
            embers: vec![],
            free_dashes: VecDeque::new(),
            ebb: None,
            pending: Default::default(),
            dir: [0.; 2],
            space: false,
            ground: None,
            cooldown: [0.; 7],
            total,
            casts: [0; 7],
            fist: None,
            fists: 0,
            landed: 0,
            ignitions: 0,
            drops: vec![],
            lava: None,
            images: vec![],
        })
    }
    fn value(&self, slot: usize) -> f32 {
        self.boons.value(Hero::Scorch, slot)
    }
    pub(crate) fn apply_boons(&mut self, boons: kit::Boons) {
        self.boons = boons;
        self.fuel = self.value(kit::JUMP);
    }
    pub(super) fn outer_hit(&mut self, id: usize, slot: usize, at: V) {
        if self.outer == Some((id, slot)) {
            self.effects_queue.push(FireEffect::Ring(at));
            self.outer = None;
        } else {
            self.outer = Some((id, slot));
        }
    }
    pub(super) fn air_support(&mut self, i: usize, at: V) {
        if !self.boons.has(kit::JUMP) {
            return;
        }
        if let Some(f) = self.air.as_mut().filter(|f| f.active && f.hits < 9) {
            f.hits += 1;
            if f.hits.is_multiple_of(3) {
                self.drops.push(Meteor {
                    origin: [at[0], at[1], 280.],
                    goal: at,
                    center: at,
                    time: 0.,
                    delay: 0.25,
                    support: Some(i),
                });
            }
        }
    }
    pub(super) fn interrupt(&mut self) {
        // Fired projectiles, meteors, wave fronts and cooldowns keep ticking.
        self.pending.clear();
        self.air = None;
        self.cast = None;
        self.height = 0.;
        self.space = false;
    }
    pub fn input(&mut self, keys: &Keys, angle: f32) {
        self.dir = screen_to_world(keys.mv, angle);
        self.space = keys.hero.space_held;
        if keys.primary {
            self.pending.clear();
        }
        for (down, spell) in [
            (keys.hero.jump, Jump),
            (keys.hero.dash, Dash),
            (keys.secondary, Inferno),
            (keys.skills[0], Shower),
            (keys.skills[1], Lava),
            (keys.skills[2], Volley),
            (keys.hero.giant, Giant),
        ] {
            if down {
                if spell == Jump {
                    let duration = if self.air.is_none() {
                        tempo::JUMP_BUFFER
                    } else {
                        0.
                    };
                    self.pending.press_for((spell, self.dir), duration);
                } else {
                    self.pending.press((spell, self.dir));
                }
                break;
            }
        }
    }
    fn animation(&self) -> Option<(usize, usize)> {
        let (clip, time) = if let Some(c) = self.cast {
            (c.clip, c.time)
        } else {
            let a = self.air.as_ref()?;
            if a.blend > 0. {
                (a.jet, a.blend * 0.4)
            } else {
                (
                    6,
                    if a.spent {
                        0.8 - (self.height / 180.).clamp(0., 0.35)
                    } else {
                        a.time.min(0.79)
                    },
                )
            }
        };
        Some((clip, self.clips[clip].frame(time)))
    }
    pub fn pose(&self) -> Option<(usize, f32)> {
        let (i, f) = self.animation()?;
        Some((self.clips[i].def, f as f32 / 24.))
    }
    fn begin(&mut self, spell: Spell) {
        let n = spell as usize;
        self.casts[n] += 1;
        self.cooldown[n] = self.total[n];
    }
}

impl Combat {
    fn request(&mut self, spell: Spell, pos: V, yaw: &mut f32, pressed_dir: V) {
        let s = &mut self.skills;
        if spell == Jump {
            if let Some(a) = &mut s.air {
                if !a.spent {
                    a.pressed = STEP
                }
                s.pending.clear();
                return;
            }
        }
        let free_dash = spell == Dash && !s.free_dashes.is_empty();
        if (s.cooldown[spell as usize] > 0. && !free_dash)
            || (s.air.is_some() && matches!(spell, Shower | Lava | Inferno))
        {
            return;
        }
        if let Some(c) = s.cast {
            if c.spell == Dash
                || (c.spell == Inferno && c.time < s.clips[c.clip].release)
                || (!matches!(spell, Dash | Jump) && c.time < s.clips[c.clip].cancel)
            {
                return;
            }
        }
        if let Some(swing) = self.current {
            if !matches!(spell, Dash | Jump) && swing.time < self.tracks[swing.hit].release {
                return;
            }
        }
        s.pending.clear();
        s.cast = None;
        self.current = None;
        self.buffer = 0.;
        self.fire.end_ribbon();
        if spell == Dash {
            s.paid_dash = !free_dash;
            s.dash_from = pos;
        }
        if free_dash {
            s.casts[Dash as usize] += 1;
            s.free_dashes.pop_front();
        } else {
            s.begin(spell);
        }
        let target = self.target.map(|i| self.fire.targets[i]);
        let aim = target.map(|p| delta(p, pos)).or(self.aim);
        let mut axis = aim.and_then(unit).unwrap_or_else(|| forward(*yaw));
        if spell == Jump {
            let dir = unit(s.dir);
            if let Some(d) = dir {
                *yaw = facing(d)
            }
            s.air = Some(Flight {
                speed: if dir.is_some() { 305. } else { 278. },
                jet: 7,
                ..Default::default()
            });
            self.fire.launch([pos[0], pos[1], 6.]);
            return;
        }
        if matches!(spell, Volley | Giant) {
            *yaw = facing(axis);
            self.current = Some(Swing {
                power: Some(spell),
                ..Default::default()
            });
            return;
        }
        let mut goal = ahead(pos, axis, 165.);
        let mut clip = spell as usize;
        if spell == Dash {
            let dir = unit(s.dir).or_else(|| unit(pressed_dir)).unwrap_or(axis);
            let across = dir[0] * axis[1] - dir[1] * axis[0];
            clip = if across > 0.72 {
                4
            } else if across < -0.72 {
                5
            } else {
                3
            };
            *yaw = facing(if clip == 3 { dir } else { axis });
            axis = dir;
            self.fire.launch([pos[0], pos[1], 25. + s.height]);
        } else {
            if spell == Shower {
                let p = target.or(s.ground).unwrap_or(goal);
                axis = unit(delta(p, pos)).unwrap_or(axis);
                goal = ahead(pos, axis, distance(p, pos).clamp(25., tempo::SKILL_REACH));
            }
            *yaw = facing(axis);
        }
        s.cast = Some(Cast {
            spell,
            clip,
            time: 0.,
            axis,
            goal,
        });
    }

    pub(super) fn skill_tick(
        &mut self,
        pos: &mut V,
        yaw: &mut f32,
        world: &World,
        terrain: &World,
        moving: bool,
    ) -> bool {
        for timer in &mut self.skills.cooldown {
            *timer = (*timer - STEP).max(0.)
        }
        let s = &mut self.skills;
        s.free_dashes.retain_mut(|left| {
            *left -= STEP;
            *left > 0.
        });
        s.embers.retain_mut(|ember| {
            if ember.reentered(*pos) {
                s.free_dashes.push_back(3.);
                false
            } else {
                ember.left > 0.
            }
        });
        if let Some((spell, d)) = self.skills.pending.tick() {
            self.request(spell, *pos, yaw, d)
        }
        let s = &mut self.skills;
        let mut locked = false;
        if let Some(a) = &mut s.air {
            a.time += STEP;
            let dir = unit(s.dir);
            if !s.space {
                a.active = false;
                a.pressed = 0.
            } else if !a.spent && a.pressed > 0. {
                a.pressed += STEP;
                if a.pressed >= 0.1 && s.fuel > 0.1 {
                    a.active = true;
                    a.spent = true;
                    s.ignitions += 1;
                    a.speed = 130.;
                }
            }
            if a.active {
                s.fuel = (s.fuel - STEP).max(0.);
                a.active = s.fuel > 0.;
                a.speed = (a.speed - STEP * 269.).max(if dir.is_some() { 8. } else { 60. });
            } else {
                a.speed -= GRAVITY * STEP;
            }
            a.blend = (a.blend + STEP * if a.active { 9. } else { -7. }).clamp(0., 1.);
            let lift_rate = if a.active { MOBILITY } else { 1. };
            s.height = (s.height + a.speed * STEP * lift_rate).clamp(0., 137.);
            if s.height >= 137. {
                a.speed = a.speed.min(0.)
            }
            if s.cast.is_none() {
                let firing = self.current.is_some() || self.held || self.buffer > 0.;
                locked = !firing;
                a.jet = 7;
                if let Some(d) = dir {
                    let turn = (facing(d) - *yaw + PI).rem_euclid(TAU) - PI;
                    a.jet = if turn > 0.6 {
                        9
                    } else if turn < -0.6 {
                        10
                    } else {
                        8
                    };
                    if !firing {
                        *yaw += turn.clamp(-STEP * 10., STEP * 10.);
                    }
                    let speed = if a.active { tempo::JET * MOBILITY } else { RUN };
                    *pos = world
                        .move_circle(*pos, d.map(|x| x * STEP * speed), RADIUS, HEIGHT)
                        .pos;
                }
            }
            if s.height <= 0. {
                self.fire.launch([pos[0], pos[1], 4.]);
                s.air = None;
            }
        } else {
            if self.current.is_some_and(|s| s.power.is_some()) {
                if let Some(dir) = unit(s.dir) {
                    *pos = world
                        .move_circle(*pos, dir.map(|v| v * RUN * STEP), RADIUS, HEIGHT)
                        .pos;
                }
            }
            let full = s.value(kit::JUMP);
            s.fuel = (s.fuel + STEP * full / 5.).min(full)
        }

        // Until frame 41 the caster can redirect the leading edge. From
        // release onward it travels independently of the cast and the camera.
        if let Some(c) = &mut s.cast {
            if c.spell == Inferno && c.time < s.clips[c.clip].release {
                if let Some(d) = self
                    .target
                    .map(|i| delta(self.fire.targets[i], *pos))
                    .or(self.aim)
                    .and_then(unit)
                {
                    c.axis = d;
                    *yaw = facing(d);
                }
            }
        }
        let fire = &mut self.fire;
        if let Some((clip, f)) = s.animation() {
            let points = s.clips[clip].sockets[f].map(|p| {
                let mut p = place(*pos, *yaw, &p);
                p[2] += s.height;
                p
            });
            self.crown = Some(points[4]);
            if s.air.as_ref().is_some_and(|a| a.active) {
                for foot in &points[2..4] {
                    fire.jet(*foot, unit(s.dir).unwrap_or_default(), 1.15)
                }
            }
            if let Some(mut c) = s.cast {
                locked = true;
                let old = c.time;
                c.time += STEP
                    * match c.spell {
                        Dash => MOBILITY,
                        Lava => E_RATE,
                        _ => 1.,
                    };
                let t = &s.clips[clip];
                let release = t.release;
                let duration = t.duration;
                let cancel = t.cancel;
                if c.spell == Dash {
                    let dist = |t: f32| {
                        let u = (t / duration).min(1.);
                        tempo::FLAME_DASH * (1. - (1. - u).powi(2))
                    };
                    *pos = world
                        .move_circle(
                            *pos,
                            c.axis.map(|v| v * (dist(c.time) - dist(old))),
                            RADIUS,
                            HEIGHT,
                        )
                        .pos;
                    if (c.time >= duration || (moving && c.time >= cancel))
                        && s.boons.rank[kit::SHIFT] > 0
                    {
                        let life = s.value(kit::SHIFT);
                        s.effects_queue
                            .push(FireEffect::Trail(s.dash_from, *pos, life));
                        if s.paid_dash && s.boons.has(kit::SHIFT) {
                            s.embers.push(Ember {
                                from: s.dash_from,
                                to: *pos,
                                left: life,
                                outside: false,
                            });
                        }
                    }
                    if (old * 37.).floor() != (c.time * 37.).floor() {
                        s.images.push((
                            [pos[0], pos[1], s.height],
                            *yaw,
                            t.def,
                            f as f32 / 24.,
                            0.,
                        ));
                    }
                    for foot in &points[2..4] {
                        fire.jet(*foot, c.axis, 1.72)
                    }
                } else if c.spell == Inferno {
                    let hand = points[0];
                    if c.time < release {
                        fire.gather(hand, c.axis, c.time, release);
                    }
                    if old < release && c.time >= release {
                        fire.release_fist(hand, *pos, c.axis);
                        s.fists += 1;
                        // Trace from the chest too, so a fist cannot start behind cover.
                        s.fist = Some(InfernoFront {
                            origin: *pos,
                            dir: c.axis,
                            distance: 0.,
                            fade: None,
                            mask: 0,
                        });
                    }
                } else {
                    if c.time < release {
                        for &hand in &points[..2] {
                            fire.charge(hand, c.time / release)
                        }
                        if c.spell == Shower {
                            fire.warning(c.goal, c.time / release, METEOR_RADIUS / 42.)
                        }
                    }
                    if old < release && c.time >= release {
                        fire.launch(points[0]);
                        if c.spell == Shower {
                            for n in 0..s.value(kit::Q) as usize {
                                s.drops.push(Meteor {
                                    origin: [
                                        c.goal[0] - 87. + n as f32 * 39.,
                                        c.goal[1] + if n % 2 == 0 { 44. } else { -37. },
                                        276.,
                                    ],
                                    goal: c.goal,
                                    time: -(n as f32) * 0.25,
                                    delay: 0.30,
                                    center: c.goal,
                                    support: None,
                                });
                            }
                        } else {
                            s.lava = Some(LavaFront {
                                start: *pos,
                                dir: c.axis,
                                dist: 0.,
                                age: 0.,
                                stop: None,
                            });
                        }
                    }
                }
                s.cast = if c.time >= duration || (moving && c.time >= cancel) {
                    None
                } else {
                    Some(c)
                };
            }
        }
        s.images.retain_mut(|(p, y, def, phase, age)| {
            *age += STEP;
            fire.afterimage(*def, *phase, *p, *y, (0.53 - *age * 3.).max(0.));
            *age < 0.17
        });
        s.effects(terrain, fire, &mut self.hits, *pos);
        if locked {
            self.buffer = 0.
        }
        locked
    }
}

fn visible(terrain: &World, from: V, to: V) -> bool {
    let diff = delta(to, from);
    let steps = (distance(from, to) / 2.).ceil().max(1.) as usize;
    (1..=steps)
        .all(|j| terrain.depth(ahead(from, diff, j as f32 / steps as f32), 1., [18., 48.]) < 0.01)
}

impl Skills {
    fn effects(&mut self, terrain: &World, fire: &mut Fire, hits: &mut [u32; 2], pos: V) {
        let fist_damage = self.value(kit::R);
        let spike_damage = self.value(kit::E);
        let mut snapshot = [[0.; 2]; MAX_TARGETS];
        let targets = &mut snapshot[..fire.targets.len()];
        targets.copy_from_slice(&fire.targets);
        let mut hit = |i: usize, fire: &mut Fire, damage: f32, strike: Strike| {
            if let Some(n) = hits.get_mut(i) {
                *n += 1;
            }
            fire.contacts[i].add(damage, strike);
            fire.ignite(i, true);
        };
        if let Some(f) = &mut self.fist {
            let start = ahead(f.origin, f.dir, inferno::NOSE);
            if let Some(age) = &mut f.fade {
                *age += STEP;
            } else {
                let before = if f.distance == 0. {
                    -inferno::NOSE
                } else {
                    f.distance
                };
                let next = (f.distance + STEP * inferno::SPEED).min(inferno::TRAVEL);
                let mut end = next >= inferno::TRAVEL;
                let steps = ((next - before) / 2.).ceil() as usize;
                f.distance = before;
                for j in 1..=steps {
                    let station = before + (next - before) * j as f32 / steps as f32;
                    let p = ahead(start, f.dir, station);
                    if terrain.depth(p, 2., [20., 53.]) > 0. {
                        fire.cover_hit = Some((p, f.dir));
                        fire.surface.burst(p, HitSound::Heavy);
                        end = true;
                        break;
                    }
                    f.distance = station;
                }
                // Intersect the moving cross-section once per target. The
                // tail has no hitbox. A side contact must also see the caster.
                for (i, &target) in targets.iter().enumerate() {
                    if f.mask & (1 << i) != 0 {
                        continue;
                    }
                    let [x, y] = delta(target, start);
                    let [dx, dy] = f.dir;
                    let along = x * dx + y * dy;
                    let lateral = (x * dy - y * dx).abs();
                    if inferno::crosses(before, f.distance, along, lateral, 15.)
                        && in_reach(f.origin, target, inferno::RANGE)
                    {
                        f.mask |= 1 << i;
                        if visible(terrain, f.origin, target) {
                            if fire.deflections.intercept(
                                i,
                                fist_damage,
                                ahead(start, f.dir, along),
                            ) {
                                end = true;
                                break;
                            }
                            hit(
                                i,
                                fire,
                                fist_damage,
                                Strike::blow(f.dir, 3, 165., 1840.).from(f.origin),
                            );
                            fire.impact([target[0], target[1], 37.]);
                        }
                    }
                }
                if end {
                    f.fade = Some(0.);
                    if self.boons.has(kit::R) {
                        self.effects_queue
                            .push(FireEffect::Fist(f.origin, ahead(start, f.dir, f.distance)));
                    }
                    let area = inferno::radius(f.distance) / 42.;
                    fire.crater(ahead(start, f.dir, f.distance), area.max(1.));
                }
            }
            fire.inferno(start, f.dir, f.distance, f.fade);
            if f.fade.is_some_and(|age| age >= inferno::AFTERGLOW) {
                self.fist = None
            }
        }
        self.drops.retain_mut(|m| {
            m.time += STEP;
            if m.time < 0. {
                return true;
            }
            if let Some(i) = m.support {
                if distance(targets[i], m.goal) > tempo::SKILL_REACH {
                    return false;
                }
                m.goal = targets[i];
            } else if self.boons.has(kit::Q) {
                m.goal = targets
                    .iter()
                    .enumerate()
                    .filter(|(i, p)| {
                        self.burning & (1 << i) != 0
                            && distance(m.center, **p) <= METEOR_RADIUS
                            && visible(terrain, m.center, **p)
                    })
                    .min_by(|(_, x), (_, y)| {
                        distance(m.center, **x).total_cmp(&distance(m.center, **y))
                    })
                    .map_or(m.center, |(_, p)| *p);
            }
            if m.time >= m.delay {
                let mut landed = false;
                for (i, p) in targets.iter().enumerate() {
                    if distance(m.goal, *p) < METEOR_RADIUS + 15. {
                        landed = true;
                        hit(
                            i,
                            fire,
                            11.,
                            Strike::blow(delta(*p, m.goal), 2, 95., 1380.)
                                .from(m.goal)
                                .once(Group::Firestorm)
                                .sounding(HitSound::Meteor),
                        )
                    }
                }
                if !landed {
                    fire.surface.burst(m.goal, HitSound::Meteor);
                }
                self.landed += 1;
                fire.crater(m.goal, METEOR_RADIUS / 42.);
                return false;
            }
            let t = m.time / m.delay;
            if m.time < 0.25 {
                fire.warning(m.goal, t, METEOR_RADIUS / 42.);
                fire.rain(m.goal)
            }
            let p: Point =
                std::array::from_fn(|i| m.origin[i] * (1. - t) + [m.goal[0], m.goal[1], 5.][i] * t);
            fire.meteor(p, 1.12);
            true
        });
        if let Some(lava) = &mut self.lava {
            let yaw = facing(lava.dir);
            if let Some(at) = lava.stop {
                lava.age += STEP;
                fire.eruption(at, yaw, lava.age);
            } else {
                // Check the whole leading edge, including the distance from
                // the caster to the offset at spawn. Keep the impact point
                // across the lane, so an edge hit raises the spike there.
                let side = [lava.dir[1], -lava.dir[0]];
                let old = lava.dist;
                let next = (old.max(lava::START) + STEP * lava::SPEED).min(lava::RANGE);
                let mut end = next;
                let mut impact = (next >= lava::RANGE).then_some((0., None));
                for (i, &target) in targets.iter().enumerate() {
                    if fire.ground_immune & (1 << i) != 0 {
                        continue;
                    }
                    let [x, y] = delta(target, lava.start);
                    let along = x * lava.dir[0] + y * lava.dir[1];
                    let across = x * side[0] + y * side[1];
                    let lateral = (across.abs() - lava::HALF_WIDTH).max(0.);
                    if lateral > 15. {
                        continue;
                    }
                    let dx = (15. * 15. - lateral * lateral).sqrt();
                    if along + dx >= old
                        && along - dx <= end
                        && in_reach(lava.start, target, lava::RANGE)
                    {
                        end = (along - dx).max(old);
                        impact = Some((across.clamp(-lava::HALF_WIDTH, lava::HALF_WIDTH), Some(i)));
                    }
                }
                let steps = ((end - old) / 2.5).ceil().max(1.) as usize;
                'sweep: for j in 1..=steps {
                    let d = old + (end - old) * j as f32 / steps as f32;
                    let p = ahead(lava.start, lava.dir, d);
                    for i in -8..=8 {
                        let shift = i as f32 * (lava::HALF_WIDTH - 4.) / 8.;
                        let at = ahead(p, side, shift);
                        if terrain.depth(at, 4.25, [0., 42.]) > 0. {
                            end = d;
                            impact = Some((shift, None));
                            fire.cover_hit = Some((at, lava.dir));
                            break 'sweep;
                        }
                    }
                }
                lava.dist = end;
                if let Some((shift, direct)) = impact {
                    let p = ahead(ahead(lava.start, lava.dir, end), side, shift);
                    let mut landed = false;
                    for (i, &target) in targets.iter().enumerate() {
                        if fire.ground_immune & (1 << i) != 0 {
                            continue;
                        }
                        let [x, y] = delta(target, p);
                        let along = x * lava.dir[0] + y * lava.dir[1];
                        let across = x * side[0] + y * side[1];
                        if direct == Some(i)
                            || (along.abs() <= lava::SPIKE[0] + 15.
                                && across.abs() <= lava::SPIKE[1] + 15.
                                && visible(terrain, p, target))
                        {
                            landed = true;
                            let strike = Strike::blow(lava.dir, 2, 115., 1540.)
                                .from(lava.start)
                                .sounding(HitSound::Lava);
                            hit(i, fire, spike_damage, strike);
                        }
                    }
                    if !landed {
                        fire.surface.burst(p, HitSound::Lava);
                    }
                    lava.stop = Some(p);
                    if self.boons.has(kit::E) {
                        self.ebb = Some((p, 0, 0.12));
                    }
                    fire.crater(p, 1.54)
                }
            }
            // Cool the ground in place for one second. A moving texture
            // here used to make the entire trail slide with the front.
            const SPACING: f32 = 44.;
            let mut station = lava::OFFSET + SPACING * 0.5;
            while station < lava.dist - 12. {
                let age = lava.age + (lava.dist - station) / lava::SPEED;
                if age < 1. {
                    fire.lava(ahead(lava.start, lava.dir, station), yaw, age, false);
                }
                station += SPACING;
            }
            fire.lava(
                ahead(lava.start, lava.dir, lava.dist),
                yaw,
                lava.age,
                lava.stop.is_none(),
            );
            if lava.age > 1.05 {
                self.lava = None
            }
        }
        if let Some((at, mask, delay)) = &mut self.ebb {
            *delay -= STEP;
            if *delay > 0. {
                return;
            }
            let Some(axis) = unit(delta(pos, *at)) else {
                self.ebb = None;
                return;
            };
            let next = ahead(*at, axis, (lava::SPEED * STEP).min(distance(*at, pos)));
            if !visible(terrain, *at, next) {
                self.ebb = None;
                return;
            }
            fire.lava(next, facing(axis), 0., true);
            for (i, &p) in targets.iter().enumerate() {
                if *mask & (1 << i) == 0
                    && fire.ground_immune & (1 << i) == 0
                    && distance(p, next) <= lava::HALF_WIDTH + 15.
                    && visible(terrain, next, p)
                {
                    hit(
                        i,
                        fire,
                        15.,
                        Strike::touch(axis).from(*at).sounding(HitSound::Lava),
                    );
                    *mask |= 1 << i;
                }
            }
            *at = next;
            if distance(next, pos) <= 1. || *delay < -2. {
                self.ebb = None;
            }
        }
    }
}

impl Skills {
    pub(crate) fn jet_active(&self) -> bool {
        self.air.as_ref().is_some_and(|a| a.active)
    }
    pub(crate) fn fist_view(&self) -> Option<(V, f32, f32)> {
        let front = self.fist.as_ref()?;
        let flying = front.distance.max(0.) / inferno::SPEED;
        Some((front.dir, flying, front.fade.unwrap_or(0.)))
    }

    pub(crate) fn refuel_time(&self) -> f32 {
        5. * (1. - self.fuel / self.value(kit::JUMP))
    }
    pub(crate) fn refuel_in(&mut self, time: f32) {
        self.fuel = self.value(kit::JUMP) * (1. - time / 5.).clamp(0., 1.);
    }
    pub(crate) fn inherit_recharge(&mut self, slot: usize, time: f32) {
        self.cooldown[Self::cooldown_index(slot)] = time;
    }
    fn cooldown_index(slot: usize) -> usize {
        [0, 3, 4, 0, 1, 2, 5, 6][slot]
    }
    pub(crate) fn recharge(&self, slot: usize) -> (f32, f32) {
        if slot == 0 || (slot == kit::SHIFT && !self.free_dashes.is_empty()) {
            return (0., 0.);
        }
        let i = Self::cooldown_index(slot);
        (self.cooldown[i], self.total[i])
    }
    pub(super) fn status(&self, powered: Option<(Spell, f32)>) -> (&'static str, f32, f32) {
        let active = if let Some(c) = self.cast {
            Some((c.spell, c.time / self.clips[c.clip].duration))
        } else if powered.is_some() {
            powered
        } else {
            self.air.as_ref().map(|a| {
                (
                    Jump,
                    if a.active {
                        self.fuel / self.value(kit::JUMP)
                    } else {
                        self.height / 137.
                    },
                )
            })
        };
        if let Some((spell, progress)) = active {
            let name = match spell {
                Shower => "BOMBARDMENT",
                Lava => "LAVA WAVE",
                Inferno => "INFERNO FIST",
                Dash => "FLAME DASH",
                Volley => "TRIPLE VOLLEY",
                Giant => "GIANT FIREBALL",
                Jump if self.air.as_ref().is_some_and(|a| a.active) => "ROCKET FLIGHT",
                Jump if self.air.as_ref().is_some_and(|a| a.spent) => "LANDING",
                Jump => "HOLD SPC AGAIN",
            };
            (name, progress, self.fuel / self.value(kit::JUMP))
        } else {
            let label = match self.free_dashes.len() {
                0 => "",
                1 => "FREE DASH",
                _ => "FREE DASHES",
            };
            (
                label,
                self.free_dashes.front().copied().unwrap_or(0.) / 3.,
                self.fuel / self.value(kit::JUMP),
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bombardment_lands_after_release_in_quarter_second_intervals() {
        let (_, f) = crate::tests::start();
        let mut c = f.combat;
        let empty = World::new(vec![]);
        let (mut pos, mut yaw) = (HOME, 0.);
        c.request(Shower, pos, &mut yaw, [1., 0.]);
        let release = c.skills.clips[Shower as usize].release;
        let mut landed = 0;
        for tick in 1..=240 {
            c.tick(&mut pos, &mut yaw, &empty, &empty, [0.; 2]);
            if c.skills.landed > landed {
                let expected = release + 0.30 + landed as f32 * 0.25;
                assert!((tick as f32 * STEP - expected).abs() <= STEP + 0.0001);
                landed += 1;
            }
        }
        assert_eq!(landed, 4);
    }

    #[test]
    fn scorch_fronts_stop_at_the_feet_limit_and_local_blasts_keep_their_size() {
        let (_, f) = crate::tests::start();
        let empty = World::new(vec![]);
        for (spell, edge, expected) in [
            (Inferno, 675., 1),
            // A missed wave erupts at 675. Each dummy has a 15-unit radius.
            (Lava, 675. + 40.5 + 15., 1),
            (Shower, 675. + 81. + 15., 4),
        ] {
            let mut c = f.combat.clone();
            let mut pos = HOME;
            let mut yaw = 0.;
            let dir = [1., 0.];
            c.aim = Some(dir);
            c.skills.ground = Some(ahead(pos, dir, 800.));
            c.fire.targets = vec![ahead(pos, dir, edge - 0.1), ahead(pos, dir, edge + 0.1)];
            c.request(spell, pos, &mut yaw, dir);
            for _ in 0..480 {
                c.tick(&mut pos, &mut yaw, &empty, &empty, [0.; 2]);
            }
            assert_eq!(c.hits, [expected, 0], "{spell:?}");
            assert!(c.fire.contacts[0].strike.origin.is_some());
            assert!(
                c.skills.lava.is_none() && c.skills.fist.is_none() && c.skills.drops.is_empty()
            );
        }
    }
}
