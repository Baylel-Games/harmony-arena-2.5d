use super::*;
use std::collections::HashMap;

#[derive(serde::Deserialize)]
struct Clip {
    #[serde(skip)]
    def: usize,
    #[serde(skip)]
    fps: f32,
    marks: Vec<[Point; 7]>,
    #[serde(default)]
    cyclic: bool,
    #[serde(default)]
    drive: Vec<f32>,
}

impl Clip {
    // At a loop seam the last interval belongs to the first sample.
    // The projected pose, carried weapon and foot trails share this clock.
    fn key(&self, u: f32) -> usize {
        let n = self.marks.len();
        if self.cyclic {
            (sat(u) * n as f32).round() as usize % n
        } else {
            (sat(u) * (n - 1) as f32).round() as usize
        }
    }
}

#[derive(Clone)]
struct Particle {
    body: Object,
    from: f32,
    to: f32,
    velocity: Point,
    gravity: f32,
    tumble: f32,
    age: f32,
    life: f32,
    alpha: f32,
}

/// All poses and effects use the same object pool, depth test and world
/// projection. No screen-space beam can float over a nearer character.
#[derive(Clone)]
pub(super) struct Effects {
    clips: Arc<HashMap<String, Clip>>,
    defs: Arc<HashMap<String, usize>>,
    moving: Vec<Particle>,
    pub still: Vec<Object>,
    pub owner_aim: Vec<Object>,
    rng: Rng,
    pub hot: [f32; 4],
    pub hue: Tint,
}

impl Arena {
    // Keep practice previews in the ordinary scene. In a match the same
    // simulation can be painted from several seats, each with its own view.
    pub(super) fn aim_for_owner(&mut self, start: usize) {
        if self.dueling {
            self.fx.owner_aim.extend(self.fx.still.drain(start..));
        }
    }
}
pub(super) const ICE: Tint = [95, 218, 255];
pub(super) const SNOW: Tint = [216, 251, 255];
pub(super) const LILAC: Tint = [211, 147, 255];
pub(super) const VOID: Tint = [132, 48, 250];
pub(super) const NIGHT: Tint = [33, 12, 73];
pub(super) const GOLD: Tint = [255, 176, 45];
pub(super) const SUN: Tint = [255, 244, 154];
pub(super) const WHITE: Tint = [255; 3];
pub(super) const GREEN: Tint = [155, 246, 57];
pub(super) const AMBER: Tint = [255, 99, 31];
pub(super) const PINK: Tint = [255, 113, 93];

impl Effects {
    pub fn new(assets: &Assets) -> Result<Self, String> {
        let mut clips: HashMap<String, Clip> =
            serde_json::from_str(include_str!("../../../../assets/roster/tracks.json"))
                .map_err(|e| e.to_string())?;
        let hunter: HashMap<String, Clip> =
            serde_json::from_str(include_str!("../../../../assets/varek/tracks.json"))
                .map_err(|e| e.to_string())?;
        clips.extend(hunter);
        // The PR bakes the master, guardian and imps at 60 fps, with
        // variable-length socket tracks. Keep the roster's seven slots.
        let undead: HashMap<String, Vec<Vec<Point>>> =
            serde_json::from_str(include_str!("../../../../assets/ghoul/tracks.json"))
                .map_err(|e| e.to_string())?;
        for (id, track) in undead {
            let cyclic = id.ends_with("-idle") || id.ends_with("-run") || id.ends_with("-walk");
            let marks = track.into_iter().map(|joints| {
                std::array::from_fn(|i| joints.get(i).copied().unwrap_or_default())
            }).collect();
            clips.insert(id, Clip { def: 0, fps: 0., marks, cyclic, drive: Vec::new() });
        }
        let wind: HashMap<String, Clip> =
            serde_json::from_str(include_str!("../../../../assets/wind/tracks.json"))
                .map_err(|e| e.to_string())?;
        clips.extend(wind);
        for (id, m) in &mut clips {
            m.def = assets.def(id).ok_or_else(|| format!("Missing {id}"))?;
            m.fps = assets.defs[m.def].fps;
            if m.marks.is_empty() || assets.defs[m.def].paints[0].frames.len() != m.marks.len() {
                return Err(format!("Mismatched {id} frames and sockets"));
            }
        }
        let defs = assets
            .defs
            .iter()
            .enumerate()
            .filter_map(|(i, d)| {
                let key =
                    d.id.strip_prefix("fx-")
                        .or_else(|| (d.id.starts_with("tg-") || d.id == "gh-talon").then_some(d.id.as_str()))?;
                Some((key.to_owned(), i))
            })
            .collect();
        Ok(Self {
            clips: Arc::new(clips),
            defs: Arc::new(defs),
            moving: Vec::with_capacity(256),
            still: Vec::with_capacity(192),
            owner_aim: Vec::new(),
            rng: Rng(134983),
            hot: [0.; 4],
            hue: WHITE,
        })
    }
    /// A 60 Hz root translation curve is independent from the display pose.
    /// The simulation can take two 120 Hz steps between adjacent samples.
    pub fn drive(&self, id: &str, time: f32) -> f32 {
        let path = &self.clips[id].drive;
        if path.is_empty() {
            return 0.;
        }
        let end = path.len() - 1;
        let f = (time * 60.).clamp(0., end as f32);
        let i = f.floor() as usize;
        path[i] + (path[(i + 1).min(end)] - path[i]) * f.fract()
    }
    pub fn def_for(&self, id: &str) -> usize {
        self.defs[id]
    }
    pub fn tick(&mut self) {
        self.still.clear();
        self.owner_aim.clear();
        self.hot[3] = (self.hot[3] - STEP * 6.).max(0.);
        self.moving.retain_mut(|p| {
            p.age += STEP;
            let u = p.age / p.life;
            if u >= 1. {
                return false;
            }
            let o = &mut p.body;
            o.pos = add(o.pos, mul(xy(p.velocity), STEP));
            o.alt += p.velocity[2] * STEP;
            p.velocity[2] -= p.gravity * STEP;
            o.turn += p.tumble * STEP;
            if p.gravity != 0. {
                o.pitch += p.tumble * STEP * 0.69
            }
            o.opacity = p.alpha * (1. - u * u);
            o.scale = (p.from + (p.to - p.from) * u).max(0.001);
            o.alt > -90.
        })
    }
    pub fn flush(&self, fire: &mut fire::Fire) {
        fire.pieces.extend(
            self.still
                .iter()
                .chain(self.moving.iter().rev().map(|p| &p.body))
                .map(|o| Object {
                    def: o.def,
                    pos: o.pos,
                    alt: o.alt,
                    turn: o.turn,
                    scale: o.scale,
                    opacity: o.opacity,
                    tint: o.tint,
                    phase: o.phase,
                    speed: o.speed,
                    pitch: o.pitch,
                    roll: o.roll,
                    tilt_at: o.tilt_at,
                    layer_range: o.layer_range,
                    flash: o.flash,
                    motion: Motion::Free,
                    ..Default::default()
                }),
        );
    }
    pub fn rand(&mut self) -> f32 {
        self.rng.f()
    }
    pub fn glow(&mut self, p: Point, c: Tint, strength: f32) {
        if strength > self.hot[3] {
            self.hot = [p[0], p[1], p[2], strength];
            self.hue = c;
        }
    }
    pub fn pose(&self, id: &str, u: f32, p: Point, angle: f32, scale: f32) -> Object {
        let clip = &self.clips[id];
        let index = clip.key(u);
        Object {
            def: clip.def,
            phase: index as f32 / clip.fps,
            speed: 0.,
            pos: xy(p),
            alt: p[2],
            turn: angle,
            scale,
            roll: 0.0001,
            motion: Motion::Free,
            ..Default::default()
        }
    }
    pub fn socket(
        &self,
        id: &str,
        u: f32,
        origin: Point,
        angle: f32,
        scale: f32,
        slot: usize,
    ) -> Point {
        let c = &self.clips[id];
        let q = c.marks[c.key(u)][slot];
        let (s, k) = angle.sin_cos();
        [
            origin[0] + (k * q[0] - s * q[1]) * scale,
            origin[1] + (s * q[0] + k * q[1]) * scale,
            origin[2] + q[2] * scale,
        ]
    }
    pub fn ghost(&mut self, mut o: Object, tint: Tint, alpha: f32, life: f32) {
        o.tint = tint;
        o.opacity = alpha;
        let size = o.scale;
        self.fade(o, size, [0.; 3], 0., 0., life);
    }
    pub fn obj(&self, id: &str, p: Point, scale: f32, theta: f32, c: Tint, alpha: f32) -> Object {
        Object {
            def: self.defs[id],
            pos: xy(p),
            alt: p[2],
            turn: theta,
            scale: scale.max(0.002),
            tint: c,
            opacity: sat(alpha),
            motion: Motion::Free,
            ..Default::default()
        }
    }
    pub fn piece(&mut self, id: &str, p: Point, scale: f32, theta: f32, c: Tint, alpha: f32) {
        if alpha > 0.005 && scale > 0.005 {
            self.still.push(self.obj(id, p, scale, theta, c, alpha))
        }
    }
    pub fn orb(&mut self, p: Point, r: f32, c: Tint, alpha: f32) {
        self.piece("orb", raise(p, -r), r / 14., 0., c, alpha)
    }
    pub fn star(&mut self, p: Point, r: f32, c: Tint, alpha: f32) {
        self.piece("nova", raise(p, -r), r / 27., 0., c, alpha)
    }
    pub fn ring(&mut self, p: V, r: f32, c: Tint, alpha: f32) {
        let (asset, radius) = if r > 84. {
            ("rim", 104.)
        } else {
            ("ring", 50.)
        };
        self.piece(asset, pt(p, 1.3), r / radius, 0., c, alpha)
    }
    pub fn sight(&mut self, p: V, r: f32, c: Tint, t: f32) {
        self.piece("sight", pt(p, 1.), r / 50., t, c, 0.91)
    }
    pub fn rim(&mut self, p: Point, r: f32, spin: f32, pitch: f32, c: Tint, alpha: f32) {
        let mut o = self.obj("ring", p, r / 50., spin, c, alpha);
        o.pitch = pitch;
        self.still.push(o);
    }
    pub fn streak(&mut self, from: Point, to: Point, width: f32, c: Tint, alpha: f32) {
        let span = sub(xy(to), xy(from));
        let height = to[2] - from[2];
        let d = len(span).hypot(height);
        let (id, diam, h) = if width < 4. {
            ("ray", 2.5, 1.)
        } else {
            ("laser", 12., 4.)
        };
        let n = (d * diam / (100. * width.max(0.4))).ceil().clamp(1., 36.) as usize;
        let scale = d / (100. * n as f32);
        if d < 0.5 || alpha <= 0.005 {
            return;
        }
        for i in 0..n {
            let p = mix3(from, to, (i as f32 + 0.5) / n as f32);
            let mut o = self.obj(
                id,
                raise(p, -h * 1.512 * scale),
                scale * 1.045,
                facing(span),
                c,
                alpha,
            );
            o.tilt_at = h;
            o.pitch = -height.atan2(len(span));
            o.roll = 0.0001;
            self.still.push(o);
        }
    }
    pub fn fade(
        &mut self,
        body: Object,
        to: f32,
        velocity: Point,
        gravity: f32,
        tumble: f32,
        life: f32,
    ) {
        if self.moving.len() >= 320 {
            self.moving.swap_remove(0);
        }
        self.moving.push(Particle {
            from: body.scale,
            to,
            velocity,
            gravity,
            tumble,
            life,
            age: 0.,
            alpha: body.opacity,
            body,
        })
    }
    pub fn shock(&mut self, p: V, r: f32, c: Tint, life: f32) {
        self.fade(
            self.obj("ring", pt(p, 1.5), 0.09, 0., c, 0.96),
            r / 50.,
            [0.; 3],
            0.,
            0.,
            life,
        )
    }
    pub fn flash(&mut self, p: Point, r: f32, c: Tint) {
        self.glow(p, c, 1.25);
        self.fade(
            self.obj("nova", raise(p, -r * 0.45), r / 27., 0., c, 1.),
            0.015,
            [0., 0., 12.],
            0.,
            2.,
            0.19,
        )
    }
    pub fn burst(&mut self, p: Point, n: usize, c: Tint, speed: f32) {
        for _ in 0..n {
            let d = polar(self.rand() * TAU);
            let v = mul(d, (self.rand() * 0.9 + 0.1) * speed);
            let z = speed * (self.rand() * 0.95 + 0.1);
            let s = 0.38 + self.rand() * 0.72;
            let o = self.obj("mote", p, s, 0., c, 1.);
            let life = 0.14 + self.rand() * 0.28;
            self.fade(o, 0.08, pt(v, z), speed * 4., 6., life)
        }
    }
    pub fn debris(&mut self, id: &str, p: Point, n: usize, c: Tint, r: f32) {
        for i in 0..n {
            let theta = i as f32 * 2.39996;
            let d = polar(theta);
            let v = mul(d, (self.rand() * 0.8 + 0.25) * r);
            let z = 65. + self.rand() * 146.;
            let s = 0.09 + self.rand() * 0.44;
            let mut o = self.obj(id, p, s, theta, c, 1.);
            o.tilt_at = 10.;
            o.pitch = theta;
            self.fade(o, 0.03, pt(v, z), 550., 10., 0.57)
        }
    }
}
