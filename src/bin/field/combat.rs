use super::{
    fire::{Fire, Point},
    *,
};
use crate::strike::HitSound;
use serde::Deserialize;
#[path = "skills.rs"]
mod skills;
use skills::{Skills, Spell};
use susuki::ui::{Ui, UiInput};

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
    power: Option<Spell>,
}

#[derive(Clone, Copy)]
struct Shot {
    from: Point,
    axis: V,
    bend: V,
    length: f32,
    along: f32,
    travel: f32,
    height: f32,
    aim_height: f32,
    giant: bool,
    volley: bool,
}
impl Shot {
    fn new(from: Point, goal: V, track: &Track) -> Self {
        let d = [goal[0] - from[0], goal[1] - from[1]];
        let len = d[0].hypot(d[1]).max(0.001);
        let length = len.min(205.);
        let (up, right) = track.roll.to_radians().sin_cos();
        // Harmony Arena's cubic. The launch tangent is 50 degrees off-axis,
        // both kicks converge onto the aim line with zero lateral speed.
        let k = length * track.angle.to_radians().tan() / 6.75;
        Self {
            from,
            axis: d.map(|x| x / len),
            bend: [right * k, up * k],
            length,
            along: 0.,
            travel: 0.,
            height: len.min(185.),
            aim_height: 42.,
            giant: false,
            volley: false,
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
    current: Option<Swing>,
    pub held: bool,
    pub target: Option<usize>,
    pub aim: Option<V>,
    buffer: f32,
    pub counts: [u32; 3],
    // The two practice score counters. Every real contact lives in Fire.
    pub hits: [u32; 2],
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
    pub fn press(&mut self) {
        self.buffer = 0.25;
    }
    pub fn pose(&self) -> Option<(usize, f32)> {
        let Some(s) = self.current else {
            return self.skills.pose();
        };
        let t = &self.tracks[s.hit];
        // Sheets are every other UE sample. Never wrap the last pose to the first.
        let frame = (s.time * t.rate * 0.5)
            .round()
            .min(((t.samples.len() - 1) / 2) as f32);
        Some((self.clips[s.hit], frame / 30.))
    }
    fn flights(&mut self, world: &World) {
        self.shots.retain_mut(|shot| {
            let prev = shot.at(shot.along);
            // Advance along the cubic in short steps. A single 120 Hz
            // step now covers more than the radius of a regular shot.
            let rate = if shot.giant {
                0.74
            } else if shot.volley {
                1.10
            } else {
                1.15
            };
            let travel = (tempo::FIRE_SPEED * rate * STEP).min(tempo::FIRE_RANGE - shot.travel);
            let radius = if shot.giant { 26. } else { 7. };
            let steps = (travel / 3.).ceil().max(1.) as usize;
            let mut p = prev;
            for _ in 0..steps {
                p = shot.step(travel / steps as f32);
                if world.depth([p[0], p[1]], radius, [p[2] - radius, p[2] + radius]) <= 0. {
                    continue;
                }
                if let Some(i) = self
                    .fire
                    .targets
                    .iter()
                    .position(|q| (q[0] - p[0]).hypot(q[1] - p[1]) <= 15.1 + radius)
                {
                    if let Some(n) = self.hits.get_mut(i) {
                        *n += 1;
                    }
                    let d = [p[0] - prev[0], p[1] - prev[1]];
                    let strike = if shot.giant {
                        Strike::blow(d, 3, 145., 2040.)
                    } else if shot.volley {
                        Strike::blow(d, 1, 74., 1020.).once(Group::ChargedShot)
                    } else {
                        Strike::blow(d, 1, 34., 0.)
                    };
                    self.fire.contacts[i].add(if shot.giant { 32. } else { 13. }, strike);
                    self.fire.ignite(i, shot.giant || shot.volley);
                } else {
                    self.fire.surface.burst(
                        [p[0], p[1]],
                        if shot.giant {
                            HitSound::Heavy
                        } else {
                            HitSound::Normal
                        },
                    );
                }
                self.fire.impact(p);
                if shot.giant {
                    self.fire.crater([p[0], p[1]], 1.65);
                }
                return false;
            }
            self.fire.trail(prev, p);
            if shot.giant {
                self.fire.glow[3] = 1.65;
            }
            shot.travel + 0.001 < tempo::FIRE_RANGE
        });
    }
    pub fn tick(
        &mut self,
        pos: &mut V,
        yaw: &mut f32,
        world: &World,
        terrain: &World,
        moving: bool,
    ) -> bool {
        self.fire.tick();
        self.flights(world);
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
        let step = row[0] - track.sample(previous)[0];
        *pos = world
            .move_circle(*pos, axis.map(|x| x * step), RADIUS, HEIGHT)
            .pos;
        let alt = self.skills.height;
        let raised = |mut p: Point| {
            p[2] += alt;
            p
        };
        let foot = raised(place(*pos, *yaw, &row[1..4]));
        let knee = raised(place(*pos, *yaw, &row[4..7]));
        self.crown = Some(raised(place(*pos, *yaw, &row[7..10])));
        if hit > 0 && action.time >= track.ribbon[0] && action.time <= track.ribbon[1] {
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
            let ahead = |p: V| (p[0] - pos[0]) * axis[0] + (p[1] - pos[1]) * axis[1];
            let to = goal
                .filter(|p| ahead(*p) > 0.)
                .unwrap_or([pos[0] + axis[0] * 205., pos[1] + axis[1] * 205.]);
            self.fire.launch(source);
            // A point-blank kick may put the foot beyond the target. Check
            // the segment from Scorch's chest to the muzzle before launch.
            let chest = [pos[0], pos[1], 43. + alt];
            let mut muzzle = chest;
            for step in 1..=16 {
                let p: Point =
                    std::array::from_fn(|i| chest[i] + (source[i] - chest[i]) * step as f32 / 16.);
                if world.depth([p[0], p[1]], 7., [p[2] - 7., p[2] + 7.]) > 0. {
                    break;
                }
                muzzle = p;
            }
            let mut shot = Shot::new(muzzle, to, track);
            if let Some(i) = self.target {
                shot.aim_height = self.fire.aim_height[i];
                if shot.aim_height > 42. {
                    shot.height = (to[0] - muzzle[0]).hypot(to[1] - muzzle[1]).max(1.);
                }
            }
            shot.giant = action.power == Some(Spell::Giant);
            if action.power == Some(Spell::Volley) {
                shot.volley = true;
                for lane in [-1., 1.] {
                    let k = shot.length * 0.222;
                    self.shots.push(Shot {
                        bend: [lane * k, 0.42 * k],
                        ..shot
                    });
                }
            }
            self.shots.push(shot);
        }
        if action.queued && action.time >= track.chain {
            self.current = Some(Swing {
                hit: hit + 1,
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
    pub fn draw(&self, scene: &mut Scene, tilt: f32) {
        self.fire.draw(
            scene,
            tilt,
            self.shots.iter().map(|shot| {
                let p = shot.at(shot.along);
                let q = shot.at(shot.along + 1.);
                (p, facing([q[0] - p[0], q[1] - p[1]]), shot.giant)
            }),
        );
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
        // ui.over takes a layer index. Unproject on a plane passing through
        // the fighter's chest so screen-centre aims work at both camera tilts.
        let over = |at: V| ui.over(at, 42. / susuki::scene::SLICE_THICK);
        let ground = ui.over(pos, 0.);
        let from = screen_to_world(
            [
                p[0] - ground[0],
                (p[1] - ground[1]) / ui.view.squash.max(0.1),
            ],
            ui.view.angle,
        );
        let zoom = if ui.zoom > 0. { ui.zoom } else { 1. };
        self.skills.ground = Some([pos[0] + from[0] / zoom, pos[1] + from[1] / zoom]);
        let center = over(pos);
        let delta = [
            p[0] - center[0],
            (p[1] - center[1]) / ui.view.squash.max(0.1),
        ];
        self.aim = (delta[0].hypot(delta[1]) > 5.).then(|| screen_to_world(delta, ui.view.angle));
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
                    let q = over(at);
                    let dx = (q[0] - p[0]).abs();
                    let dy = (q[1] - p[1] + 4. * zoom).abs();
                    (dx < 23. * zoom.max(0.65) && dy < 35. * zoom.max(0.65))
                        .then_some((i, dx * dx + dy * dy * 0.55))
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
    fn matching_montage_and_opposed_curves() {
        let tracks: [Track; 3] =
            serde_json::from_str(include_str!("../../../assets/attacks/tracks.json")).unwrap();
        for (i, t) in tracks.iter().enumerate() {
            assert!((t.release - [0.5 / 1.625, 0.66 / 1.5, 0.15 / 1.25][i]).abs() < 0.0001);
            let shot = Shot::new([0., 0., 42.], [0., 180.], t);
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
