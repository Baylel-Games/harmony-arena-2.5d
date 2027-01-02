use super::{
    fire::{Fire, Point},
    *,
};
use crate::strike::HitSound;
use serde::Deserialize;
#[path = "footwork.rs"]
mod footwork;
#[path = "skills.rs"]
mod skills;
use crate::roster as kit;
pub(crate) use skills::FireEffect;
use skills::{Skills, Spell};
use susuki::ui::{Ui, UiInput};

// The aiming plane passes through the fighter's chest at every camera tilt.
// Both hover and press-time aiming use the same screen-space origin.
pub(super) fn pointer_aim(ui: &Ui, p: V, pos: V) -> Option<V> {
    let center = ui.over(pos, 42. / susuki::scene::SLICE_THICK);
    let delta = [
        p[0] - center[0],
        (p[1] - center[1]) / ui.view.squash.max(0.1),
    ];
    (delta[0].hypot(delta[1]) > 5.).then(|| screen_to_world(delta, ui.view.angle))
}

pub(super) fn pointer_ground(ui: &Ui, p: V, pos: V) -> V {
    let ground = ui.over(pos, 0.);
    let from = screen_to_world(
        [
            p[0] - ground[0],
            (p[1] - ground[1]) / ui.view.squash.max(0.1),
        ],
        ui.view.angle,
    );
    let zoom = if ui.zoom > 0. { ui.zoom } else { 1. };
    [pos[0] + from[0] / zoom, pos[1] + from[1] / zoom]
}

// A direct hit always beats the small margin around an already selected
// opponent. Only Saya's airborne mouse press opts into that margin.
pub(super) fn pointer_hit(p: V, chest: V, zoom: f32, retain: bool) -> Option<(bool, f32)> {
    let dx = (chest[0] - p[0]).abs();
    let dy = (chest[1] - p[1] + 4. * zoom).abs();
    let scale = zoom.max(0.65);
    let direct = dx < 23. * scale && dy < 35. * scale;
    (direct || (retain && dx < 30. * scale && dy < 41. * scale))
        .then_some((!direct, dx * dx + dy * dy * 0.55))
}

#[derive(Deserialize)]
struct Track {
    rate: f32,
    duration: f32,
    release: f32,
    angle: f32,
    roll: f32,
    aim: f32,
    chain: f32,
    window: f32,
    cancel: f32,
    ribbon: V,
    // Root travel, strike point, right knee, flame crown. Coordinates in world px.
    samples: Vec<[f32; 10]>,
}
impl Track {
    fn frame(&self, time: f32) -> usize {
        // Sheets are every other UE sample. Never wrap the last pose to the first.
        ((time * self.rate * 0.5).round() as usize).min((self.samples.len() - 1) / 2)
    }
    fn sample(&self, t: f32) -> [f32; 10] {
        let at = (t * self.rate).clamp(0., (self.samples.len() - 1) as f32);
        let a = self.samples[at.floor() as usize];
        let b = self.samples[at.ceil() as usize];
        std::array::from_fn(|i| a[i] + (b[i] - a[i]) * at.fract())
    }
}
#[derive(Clone, Copy, Default)]
struct Swing {
    hit: usize,
    time: f32,
    queued: bool,
    // Once the player steers, don't add the stationary lunge back when
    // they release WASD in the middle of a swing.
    mobile: bool,
    power: Option<Spell>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Fireball {
    Basic,
    Volley,
    Giant,
}

impl Fireball {
    fn range(self) -> f32 {
        match self {
            Self::Basic => tempo::RANGED_REACH,
            Self::Volley | Self::Giant => tempo::SKILL_REACH,
        }
    }

    fn speed(self) -> f32 {
        match self {
            Self::Basic => tempo::FIRE_SPEED,
            Self::Volley => tempo::VOLLEY_SPEED,
            Self::Giant => tempo::GIANT_SPEED,
        }
    }

    pub(super) fn radius(self) -> f32 {
        match self {
            Self::Basic => 10.,
            Self::Volley => 7. * 1.30,
            Self::Giant => 26.,
        }
    }
}

fn in_reach(origin: V, target: V, range: f32) -> bool {
    (target[0] - origin[0]).hypot(target[1] - origin[1]) <= range + 0.001
}

#[derive(Clone, Copy)]
struct Shot {
    origin: V,
    from: Point,
    axis: V,
    reach: f32,
    bend: V,
    length: f32,
    along: f32,
    travel: f32,
    height: f32,
    aim_height: f32,
    kind: Fireball,
    piercing: bool,
    passed: Option<usize>,
    outer: Option<usize>,
}
impl Shot {
    fn new(origin: V, from: Point, goal: V, track: &Track, kind: Fireball) -> Self {
        let d = [goal[0] - from[0], goal[1] - from[1]];
        let len = d[0].hypot(d[1]);
        let axis = if len > 0.001 {
            d.map(|x| x / len)
        } else {
            let dir = [goal[0] - origin[0], goal[1] - origin[1]];
            forward(facing(dir))
        };
        // The curve is straight by 205. Intersect that ray with the reach
        // circle at release, so height, lateral bend and socket offsets do
        // not change the maximum horizontal range.
        let [x, y] = [from[0] - origin[0], from[1] - origin[1]];
        let side = x * axis[1] - y * axis[0];
        let reach = (kind.range().powi(2) - side * side).sqrt() - x * axis[0] - y * axis[1];
        let len = len.max(0.001);
        let length = len.min(205.);
        let (up, right) = track.roll.to_radians().sin_cos();
        // Harmony Arena's cubic. The launch tangent is 50 degrees off-axis,
        // both kicks converge onto the aim line with zero lateral speed.
        let k = length * track.angle.to_radians().tan() / 6.75;
        Self {
            origin,
            from,
            axis,
            reach,
            bend: [right * k, up * k],
            length,
            along: 0.,
            travel: 0.,
            height: len.min(185.),
            aim_height: 42.,
            piercing: false,
            passed: None,
            outer: None,
            kind,
        }
    }
    fn at(&self, s: f32) -> Point {
        let u = (s / self.length).min(1.);
        let arc = 6.75 * u * (1. - u) * (1. - u);
        let [x, y, z] = self.from;
        let [dx, dy] = self.axis;
        let side = arc * self.bend[0];
        [
            x + dx * s + dy * side,
            y + dy * s - dx * side,
            z + (self.aim_height - z) * (s / self.height).min(1.) + arc * self.bend[1],
        ]
    }
    fn step(&mut self, ds: f32) -> Point {
        let a = self.at(self.along);
        let b = self.at(self.along + ds);
        let length = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2) + (b[2] - a[2]).powi(2)).sqrt();
        self.along += ds * ds / length.max(ds);
        self.travel += ds;
        self.at(self.along)
    }
}
fn shot_contact(world: &World, targets: &[V], mut lanes: HitMask, p: Point, radius: f32) -> bool {
    let z = [p[2] - radius, p[2] + radius];
    if world.depth([p[0], p[1]], radius, z) > 0. {
        return true;
    }
    if susuki::collide::overlap(z, [0., 68.]) {
        while lanes != 0 {
            let q = targets[lanes.trailing_zeros() as usize];
            if (q[0] - p[0]).hypot(q[1] - p[1]) < 15. + radius {
                return true;
            }
            lanes &= lanes - 1;
        }
    }
    false
}

fn forward(yaw: f32) -> V {
    [-yaw.sin(), yaw.cos()]
}
fn place(pos: V, yaw: f32, p: &[f32]) -> Point {
    let (s, c) = yaw.sin_cos();
    [
        pos[0] + c * p[0] - s * p[1],
        pos[1] + s * p[0] + c * p[1],
        p[2],
    ]
}
#[derive(Clone)]
pub struct Combat {
    tracks: Arc<[Track; 3]>,
    clips: [usize; 3],
    feet: footwork::Footwork,
    current: Option<Swing>,
    pub held: bool,
    pub target: Option<usize>,
    pub aim: Option<V>,
    buffer: f32,
    pub counts: [u32; 3],
    // The two practice score counters. Every real contact lives in Fire.
    pub hits: [u32; 2],
    // Soldiers yield to walking heroes but must still stop fireballs.
    pub(super) lane_targets: HitMask,
    pub crown: Option<Point>,
    shots: Vec<Shot>,
    pub fire: Fire,
    pub skills: Skills,
}
impl Combat {
    pub fn new(scene: &mut Scene, assets: &Assets) -> Result<Self, String> {
        let def = |id: &str| assets.def(id).ok_or_else(|| format!("Missing {id}"));
        let tracks = serde_json::from_str(include_str!("../../../assets/attacks/tracks.json"))
            .map_err(|e| e.to_string())?;
        Ok(Self {
            tracks: Arc::new(tracks),
            feet: footwork::Footwork::new(def)?,
            clips: [
                def("scorch-punch")?,
                def("scorch-kick")?,
                def("scorch-leap")?,
            ],
            current: None,
            held: false,
            target: None,
            aim: None,
            buffer: 0.,
            counts: [0; 3],
            hits: [0; 2],
            lane_targets: 0,
            crown: None,
            shots: Vec::new(),
            fire: Fire::new(scene, assets)?,
            skills: Skills::new(assets)?,
        })
    }
    pub(super) fn interrupt(&mut self) {
        self.held = false;
        self.buffer = 0.;
        self.current = None;
        self.crown = None;
        self.skills.interrupt();
        self.fire.end_ribbon();
    }
    pub(super) fn combo_step(&self) -> usize {
        self.current.map_or(0, |s| s.hit)
    }
    // Account for the stationary kick's real forward motion in the fixed
    // range drill. A moving shot still uses the live feet at release.
    pub(super) fn opening_lunge(&self) -> f32 {
        let track = &self.tracks[0];
        let time = (track.release / STEP).ceil() * STEP;
        track.sample(time)[0] - track.sample(0.)[0]
    }
    #[cfg(test)]
    pub(super) fn shot_origin(&self) -> Option<V> {
        self.shots.first().map(|s| s.origin)
    }
    pub fn press(&mut self) {
        self.buffer = 0.25;
    }
    pub fn pose(&self) -> Option<(usize, f32)> {
        let Some(s) = self.current else {
            return self.skills.pose();
        };
        let frame = self.tracks[s.hit].frame(s.time);
        let clips = if s.mobile {
            self.feet.upper
        } else {
            self.clips
        };
        Some((clips[s.hit], frame as f32 / 30.))
    }

    pub(super) fn draw_footwork(&self, o: &mut Object, tilt: f32) -> Option<Object> {
        let s = self.current.filter(|s| s.mobile)?;
        self.feet.draw(s, self.tracks[s.hit].frame(s.time), o, tilt)
    }

    pub(super) fn ground_step(&self) -> Option<(f32, f32, bool)> {
        let s = self.current.filter(|s| s.mobile)?;
        let grounded = self.feet.grounded(s, self.tracks[s.hit].frame(s.time));
        Some((self.feet.travel, self.feet.phase, grounded))
    }
    fn flights(&mut self, world: &World, terrain: &World) {
        let boons = self.skills.boons;
        self.shots.retain_mut(|shot| {
            let prev = shot.at(shot.along);
            // Advance along the cubic in short steps. A single 120 Hz
            // step now covers more than the radius of a regular shot.
            let travel = (shot.kind.speed() * STEP).min(shot.reach - shot.along);
            let radius = shot.kind.radius();
            let steps = (travel / 3.).ceil().max(1.) as usize;
            let mut p = prev;
            for _ in 0..steps {
                p = shot.step(travel / steps as f32);
                let at = [p[0], p[1]];
                let contact = |id: usize| {
                    let q = self.fire.targets[id];
                    (q[0] - p[0]).hypot(q[1] - p[1]) <= 15.1 + radius
                        && in_reach(shot.origin, q, shot.kind.range())
                };
                if let Some(first) = shot.passed {
                    let wall = terrain.depth(at, radius, [p[2] - radius, p[2] + radius]) > 0.;
                    if wall
                        || (0..self.fire.targets.len()).any(|id| {
                            id != first
                                && contact(id)
                                && (p[2] - self.fire.aim_height[id]).abs() < 40. + radius
                        })
                    {
                        self.fire.impact(p);
                        self.skills.effects_queue.push(FireEffect::Burst(at));
                        return false;
                    }
                    continue;
                }
                if !shot_contact(world, &self.fire.targets, self.lane_targets, p, radius) {
                    continue;
                }
                if let Some(i) = (0..self.fire.targets.len()).find(|&id| contact(id)) {
                    let d = [p[0] - prev[0], p[1] - prev[1]];
                    let (damage, strike) = match shot.kind {
                        Fireball::Giant => (
                            boons.value(Hero::Scorch, kit::C),
                            Strike::blow(d, 3, 145., 2040.),
                        ),
                        Fireball::Volley => (
                            boons.value(Hero::Scorch, kit::B),
                            Strike::blow(d, 1, 74., 1020.).once(Group::ChargedShot),
                        ),
                        Fireball::Basic => (
                            boons.value(Hero::Scorch, kit::L),
                            Strike::blow(d, 1, 34., 0.),
                        ),
                    };
                    if self.fire.deflections.intercept(i, damage, [p[0], p[1]]) {
                        return false;
                    }
                    if let Some(n) = self.hits.get_mut(i) {
                        *n += 1;
                    }
                    self.fire.contacts[i].add(damage, strike.from([prev[0], prev[1]]));
                    self.fire.ignite(i, shot.kind != Fireball::Basic);
                    if let Some(id) = shot.outer {
                        self.skills.outer_hit(id, i, self.fire.targets[i]);
                    }
                    if shot.kind == Fireball::Basic {
                        self.skills.air_support(i, self.fire.targets[i]);
                        if shot.piercing {
                            self.fire.impact(p);
                            shot.passed = Some(i);
                            continue;
                        }
                    }
                } else {
                    self.fire.surface.burst(
                        [p[0], p[1]],
                        if shot.kind == Fireball::Giant {
                            HitSound::Heavy
                        } else {
                            HitSound::Normal
                        },
                    );
                }
                self.fire.impact(p);
                if shot.kind == Fireball::Giant {
                    self.fire.crater(at, 1.65);
                    if boons.has(kit::C) {
                        self.skills
                            .effects_queue
                            .push(FireEffect::Sparks(at, shot.axis));
                    }
                } else if shot.piercing {
                    self.skills.effects_queue.push(FireEffect::Burst(at));
                }
                return false;
            }
            self.fire.trail(prev, p);
            if shot.kind == Fireball::Giant {
                self.fire.glow[3] = 1.65;
            }
            let live = shot.along + 0.001 < shot.reach;
            if !live && (shot.piercing || (shot.kind == Fireball::Giant && boons.has(kit::C))) {
                self.fire.impact(p);
                let at = [p[0], p[1]];
                self.skills.effects_queue.push(if shot.piercing {
                    FireEffect::Burst(at)
                } else {
                    FireEffect::Sparks(at, shot.axis)
                });
            }
            live
        });
    }
    pub fn tick(
        &mut self,
        pos: &mut V,
        yaw: &mut f32,
        world: &World,
        terrain: &World,
        movement: V,
    ) -> bool {
        let moving = movement != [0.; 2];
        let airborne = self.skills.height > 0.;
        self.fire.tick();
        self.flights(world, terrain);
        self.crown = None;
        if self.skill_tick(pos, yaw, world, terrain, moving) {
            return true;
        }
        let pressed = self.buffer > 0.;
        self.buffer = (self.buffer - STEP).max(0.);
        if self.current.is_none() && (pressed || self.held) {
            self.current = Some(Swing::default());
            self.buffer = 0.;
        }
        let Some(mut action) = self.current else {
            return false;
        };
        let hit = action.hit;
        let track = &self.tracks[hit];
        let previous = action.time;
        action.time += STEP;
        if action.power.is_none()
            && hit < 2
            && action.time >= track.release
            && previous <= track.window
            && (self.held || self.buffer > 0.)
        {
            action.queued = true;
            self.buffer = 0.;
        }
        let goal = self.target.map(|i| self.fire.targets[i]);
        let dir = goal.map(|p| [p[0] - pos[0], p[1] - pos[1]]).or(self.aim);
        if previous < track.aim {
            if let Some(d) = dir {
                let delta = (facing(d) - *yaw + PI).rem_euclid(TAU) - PI;
                *yaw = (*yaw + delta.clamp(-STEP * 23., STEP * 23.)).rem_euclid(TAU);
            }
        }
        let axis = forward(*yaw);
        let row = track.sample(action.time);
        // Walking replaces the attack's root translation, so forward,
        // sideways and backward all cover the same distance. Flight and
        // powered shots already have their own movement in skill_tick.
        if !airborne && self.skills.height <= 0. && action.power.is_none() && moving {
            action.mobile = true;
        }
        let offset = if action.mobile {
            let from = *pos;
            *pos = world
                .move_circle(from, movement.map(|x| x * STEP * 0.65), RADIUS, HEIGHT)
                .pos;
            self.feet.step(from, *pos, *yaw);
            self.feet.offset(action, track.frame(action.time), *yaw)
        } else {
            let step = row[0] - track.sample(previous)[0];
            *pos = world
                .move_circle(*pos, axis.map(|x| x * step), RADIUS, HEIGHT)
                .pos;
            [0.; 3]
        };
        let alt = self.skills.height;
        let raised = |p: Point| [p[0] + offset[0], p[1] + offset[1], p[2] + alt + offset[2]];
        let foot = raised(place(*pos, *yaw, &row[1..4]));
        let knee = raised(place(*pos, *yaw, &row[4..7]));
        self.crown = Some(raised(place(*pos, *yaw, &row[7..10])));
        if hit > 0
            && action.time >= track.ribbon[0]
            && action.time <= track.ribbon[1]
            && (!action.mobile || !self.feet.grounded(action, track.frame(action.time)))
        {
            self.fire.ribbon(foot, knee);
        } else {
            self.fire.end_ribbon();
        }
        let until = track.release - action.time;
        if action.power == Some(Spell::Giant) && until > 0. {
            self.fire.focus(
                [foot[0], foot[1], foot[2] + 12.],
                0.21 + 0.59 * (1. - until / track.release),
            );
        } else if (0.0..0.14).contains(&until) {
            self.fire.charge(foot, 1. - until / 0.14);
        }
        if previous < track.release && action.time >= track.release {
            if action.power.is_none() {
                self.counts[hit] += 1;
            }
            let mut source = raised(place(*pos, *yaw, &track.sample(track.release)[1..4]));
            if action.power == Some(Spell::Giant) {
                source[2] = source[2].max(60. + alt);
            }
            let kind = match action.power {
                Some(Spell::Giant) => Fireball::Giant,
                Some(Spell::Volley) => Fireball::Volley,
                _ => Fireball::Basic,
            };
            let range = kind.range();
            let ahead = |p: V| (p[0] - pos[0]) * axis[0] + (p[1] - pos[1]) * axis[1];
            let target = self.target.filter(|&i| {
                let p = self.fire.targets[i];
                ahead(p) > 0. && in_reach(*pos, p, range)
            });
            let to = target
                .map(|i| self.fire.targets[i])
                .unwrap_or([pos[0] + axis[0] * range, pos[1] + axis[1] * range]);
            self.fire.launch(source);
            // A point-blank kick may put the foot beyond the target. Check
            // the segment from Scorch's chest to the muzzle before launch.
            // The giant fireball still expands from its original core on launch.
            let radius = if kind == Fireball::Giant {
                7.
            } else {
                kind.radius()
            };
            let chest = [pos[0], pos[1], 43. + alt];
            let mut muzzle = chest;
            for step in 1..=16 {
                let p: Point =
                    std::array::from_fn(|i| chest[i] + (source[i] - chest[i]) * step as f32 / 16.);
                if shot_contact(world, &self.fire.targets, self.lane_targets, p, radius) {
                    break;
                }
                muzzle = p;
            }
            let mut shot = Shot::new(*pos, muzzle, to, track, kind);
            if let Some(i) = target {
                shot.aim_height = self.fire.aim_height[i];
                if shot.aim_height > 42. {
                    shot.height = (to[0] - muzzle[0]).hypot(to[1] - muzzle[1]).max(1.);
                }
            }
            if kind == Fireball::Basic && self.skills.boons.has(kit::L) {
                shot.piercing = self.counts.iter().sum::<u32>().is_multiple_of(3);
            }
            if kind == Fireball::Volley {
                for lane in [-1., 1.] {
                    let k = shot.length * 0.222;
                    self.shots.push(Shot {
                        bend: [lane * k, 0.42 * k],
                        outer: self
                            .skills
                            .boons
                            .has(kit::B)
                            .then_some(self.skills.casts[Spell::Volley as usize]),
                        ..shot
                    });
                }
            }
            self.shots.push(shot);
        }
        if action.queued && action.time >= track.chain {
            self.current = Some(Swing {
                hit: hit + 1,
                mobile: action.mobile,
                ..Default::default()
            });
            self.fire.end_ribbon();
        } else if action.time >= track.duration
            || (moving && action.time >= track.cancel && !self.held)
        {
            self.current = None;
            self.fire.end_ribbon();
        } else {
            self.current = Some(action);
        }
        true
    }
    pub fn draw(&self, scene: &mut Scene, tilt: f32) -> std::ops::Range<usize> {
        self.fire.draw(
            scene,
            tilt,
            self.shots.iter().map(|shot| {
                let p = shot.at(shot.along);
                let q = shot.at(shot.along + 1.);
                (p, facing([q[0] - p[0], q[1] - p[1]]), shot.kind)
            }),
        )
    }
    pub fn pointer_at<const N: usize>(
        &mut self,
        ui: &mut Ui,
        input: &UiInput,
        pos: V,
        targets: [V; N],
        tracking: bool,
    ) {
        let Some(p) = input.pointer else {
            self.held = false;
            self.skills.ground = None;
            self.aim = None;
            self.target = None;
            return;
        };
        let over = |at: V| ui.over(at, 42. / susuki::scene::SLICE_THICK);
        let zoom = if ui.zoom > 0. { ui.zoom } else { 1. };
        self.skills.ground = Some(pointer_ground(ui, p, pos));
        self.aim = pointer_aim(ui, p, pos);
        // A Q rebound or a rising charge moves the camera under a stationary
        // cursor. Only deliberate pointer movement should switch its target.
        if input.moved
            || input.click
            || (!tracking && (self.target.is_none() || (!self.held && self.current.is_none())))
        {
            self.target = targets
                .iter()
                .enumerate()
                .filter_map(|(i, &at)| {
                    pointer_hit(p, over(at), zoom, false).map(|(_, score)| (i, score))
                })
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .map(|(i, _)| i);
        }
        self.held = input.held;
    }

    pub fn highlight<const N: usize>(&self, ui: &mut Ui, targets: [V; N]) {
        if let Some(i) = self.target {
            let [x, y] = ui.over(targets[i], 42. / susuki::scene::SLICE_THICK);
            for side in [-1., 1.] {
                let c = [255, 217, 105, 245];
                ui.line([x + side * 24., y - 6.], [x + side * 20., y], 2., c);
                ui.line([x + side * 20., y], [x + side * 24., y + 6.], 2., c);
            }
        }
    }
    pub(super) fn status(&self) -> (&'static str, f32, f32) {
        let powered = self
            .current
            .and_then(|s| s.power.map(|p| (p, s.time / self.tracks[s.hit].duration)));
        self.skills.status(powered)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scorch_launches_each_fireball_with_its_own_radius_and_flight_speed() {
        use crate::tests::{art, start};

        let base = tempo::court(3500. * 1.35);
        for (kind, count, radius, speed) in [
            (Fireball::Basic, 1, 10., base * 1.15 * 1.30),
            (Fireball::Volley, 3, 9.1, base * 1.10 * 1.25),
            (Fireball::Giant, 1, 26., base * 0.74 * 1.35),
        ] {
            let (mut scene, mut f) = start();
            f.combat.target = Some(1);
            let mut keys = Keys {
                primary: kind == Fireball::Basic,
                ..Default::default()
            };
            keys.skills[2] = kind == Fireball::Volley;
            keys.hero.giant = kind == Fireball::Giant;
            f.update(&mut scene, art(), &keys, 0., STEP);
            for _ in 0..120 {
                if !f.combat.shots.is_empty() {
                    break;
                }
                f.update(&mut scene, art(), &Keys::default(), 0., STEP);
            }
            f.update(&mut scene, art(), &Keys::default(), 0., STEP);
            assert_eq!(f.combat.shots.len(), count);
            for shot in &f.combat.shots {
                assert!(shot.kind == kind);
                assert!((shot.kind.radius() - radius).abs() < 0.001);
                assert!((shot.travel - speed * STEP).abs() < 0.001);
            }
        }
    }

    #[test]
    fn scorch_fireballs_respect_their_ground_reach_despite_bend_height_and_radius() {
        let (_, f) = crate::tests::start();
        let empty = World::new(vec![]);
        for (index, kind, limit) in [
            (0, Fireball::Basic, 450.),
            (1, Fireball::Volley, 675.),
            (2, Fireball::Giant, 675.),
        ] {
            for (range, expected) in [(limit, 1), (limit + 0.1, 0), (limit + 150., 0)] {
                let mut c = f.combat.clone();
                c.lane_targets = 1;
                c.fire.targets = vec![[range, 0.]];
                c.shots.push(Shot::new(
                    [0.; 2],
                    [38., -14., 179.],
                    [limit, 0.],
                    &c.tracks[index],
                    kind,
                ));
                for _ in 0..90 {
                    c.flights(&empty, &empty);
                    if c.shots.is_empty() {
                        break;
                    }
                }
                assert!(c.shots.is_empty());
                assert_eq!(c.hits, [expected, 0], "shot {index} at {range}");
                if expected > 0 {
                    let source = c.fire.contacts[0].strike.origin.unwrap();
                    assert!(source[0] > 380. && source[0] < range);
                }
                if range > limit + 100. {
                    let [x, y, ..] = c.fire.glow;
                    assert!((x - limit).abs() < 0.01 && y.abs() < 0.01);
                }
            }
        }
    }

    #[test]
    fn matching_montage_and_opposed_curves() {
        let tracks: [Track; 3] =
            serde_json::from_str(include_str!("../../../assets/attacks/tracks.json")).unwrap();
        for (i, t) in tracks.iter().enumerate() {
            assert!((t.release - [0.5 / 1.625, 0.66 / 1.5, 0.15 / 1.25][i]).abs() < 0.0001);
            let shot = Shot::new([0.; 2], [0., 0., 42.], [0., 180.], t, Fireball::Basic);
            let p = shot.at(60.);
            match i {
                0 => assert_eq!(p, [0., 60., 42.]),
                1 => assert!(p[0] > 25. && p[2] > 45.),
                _ => assert!(p[0] < -25. && p[2] > 45.),
            }
            assert_eq!(shot.at(180.), [0., 180., 42.]);
        }
    }
}
