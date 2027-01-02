use super::{meadow::TARGETS, *};

pub type Point = [f32; 3];
type Tint = [u8; 3];
const WHITE: Tint = [255; 3];
const HEAT: Tint = [255, 228, 90];
const GOLD: Tint = [255, 148, 19];
const ORANGE: Tint = [255, 70, 10];
const RED: Tint = [210, 29, 11];
const CAPACITY: usize = 512;
// Three pulses over the existing 1.35 s flame effect at 120 Hz.
const BURN_INTERVAL: u8 = 54;
pub(super) const BURN_PULSES: u8 = 3;
const BURN_STEPS: u8 = BURN_INTERVAL * BURN_PULSES;
pub(super) const BURN: f32 = BURN_STEPS as f32 * STEP;
pub(super) const BURN_DAMAGE: f32 = 3.;

#[derive(Clone, Copy, Default)]
pub(super) struct Burn {
    remaining: u8,
    phase: u8,
}

impl Burn {
    pub(super) fn refresh(&mut self) {
        // A salvo extends one burn without delaying its next pulse.
        self.remaining = BURN_STEPS;
    }

    pub(super) fn tick(&mut self) {
        if self.remaining == 0 {
            self.phase = 0;
        } else {
            self.remaining -= 1;
            self.phase = self.phase % BURN_INTERVAL + 1;
        }
    }

    pub(super) fn pulsed(self) -> bool {
        self.phase == BURN_INTERVAL
    }

    pub(super) fn signature(self) -> u32 {
        u32::from(self.remaining) << 8 | u32::from(self.phase)
    }
}

const ZERO: Point = [0.; 3];
fn mix(a: Point, b: Point, t: f32) -> Point {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

#[derive(Clone)]
struct Flare {
    def: usize,
    pos: Point,
    v: Point,
    age: f32,
    duration: f32,
    start: f32,
    end: f32,
    tint: Tint,
    turn: f32,
    pitch: f32,
}
#[derive(Clone)]
pub struct Fire {
    pub(crate) targets: Vec<V>,
    pub(crate) aim_height: [f32; MAX_TARGETS],
    pub(crate) target_z: [[f32; 2]; MAX_TARGETS],
    pub(crate) ground_immune: HitMask,
    pool: Vec<Flare>,
    pub(super) pieces: Vec<Object>,
    pub(super) sand_hit: [f32; MAX_TARGETS],
    sun: usize,
    pub(super) fist: usize,
    pub(super) plume: usize,
    sweep: usize,
    comet: usize,
    basalt: usize,
    magma: usize,
    sight: usize,
    rune: usize,
    ash: usize,
    base: usize,
    ball: usize,
    coal: usize,
    streak: usize,
    burst: usize,
    shock: usize,
    lick: usize,
    heat: [f32; MAX_TARGETS],
    rng: Rng,
    shin: Option<(Point, Point)>,
    pub contacts: [Contact; MAX_TARGETS],
    pub(crate) deflections: crate::strike::Deflections,
    pub surface: crate::strike::Surface,
    pub cover_hit: Option<(V, V)>,
    pub glow: [f32; 4],
    pub flash: [f32; 4],
}
impl Fire {
    pub fn new(scene: &mut Scene, assets: &Assets) -> Result<Self, String> {
        let def = |id: &str| assets.def(id).ok_or_else(|| format!("Missing {id}"));
        let base = scene.objects.len();
        for pos in TARGETS {
            scene.objects.push(Object {
                def: def("daruma")?,
                pos,
                turn: if pos[0] > HOME[0] { 0.64 } else { -0.64 },
                motion: Motion::Free,
                ..Default::default()
            });
        }
        let coal = def("coal")?;
        for _ in 0..CAPACITY {
            scene.objects.push(Object {
                def: coal,
                motion: Motion::Free,
                opacity: 0.,
                ..Default::default()
            });
        }
        Ok(Self {
            pool: Vec::with_capacity(CAPACITY),
            targets: TARGETS.to_vec(),
            aim_height: [42.; MAX_TARGETS],
            target_z: [[0., 68.]; MAX_TARGETS],
            ground_immune: 0,
            pieces: Vec::with_capacity(150),
            sun: def("sun")?,
            fist: def("fx-fist")?,
            plume: def("fx-plume")?,
            sweep: def("fx-sweep")?,
            comet: def("comet")?,
            basalt: def("basalt")?,
            magma: def("magma")?,
            sight: def("sight")?,
            rune: def("rune")?,
            ash: def("ash")?,
            base,
            ball: def("fireball")?,
            coal,
            streak: def("streak")?,
            burst: def("burst")?,
            shock: def("shock")?,
            lick: def("lick")?,
            heat: [0.; MAX_TARGETS],
            sand_hit: [0.; MAX_TARGETS],
            shin: None,
            rng: Rng(2912317),
            contacts: [Contact::default(); MAX_TARGETS],
            deflections: Default::default(),
            cover_hit: None,
            surface: Default::default(),
            glow: [0.; 4],
            flash: [0.; 4],
        })
    }
    fn emit(&mut self, def: usize, pos: Point, v: Point, tint: Tint, size: V, life: f32) {
        let dir = v[0].hypot(v[1]);
        let turn = if dir > 0.01 { facing([v[0], v[1]]) } else { 0. };
        let pitch = if def == self.streak {
            -v[2].atan2(dir)
        } else {
            0.
        };
        if self.pool.len() >= CAPACITY {
            self.pool.drain(..32);
        }
        self.pool.push(Flare {
            def,
            pos,
            v,
            age: 0.,
            duration: life,
            start: size[0],
            end: size[1],
            tint,
            turn,
            pitch,
        });
    }
    fn sparks(&mut self, pos: Point, n: usize, speed: f32) {
        for i in 0..n {
            let a = self.rng.f() * TAU;
            let v = speed * (0.25 + self.rng.f() * 0.75);
            let d = [a.cos() * v, a.sin() * v, v * (self.rng.f() * 1.35 - 0.42)];
            let life = 0.16 + self.rng.f() * 0.22;
            let tint = [WHITE, HEAT, GOLD, ORANGE][i % 4];
            if i % 3 == 0 {
                self.emit(self.streak, pos, d, tint, [v / 185., 0.07], life * 0.68);
            } else {
                self.emit(self.coal, pos, d, tint, [0.34, 0.06], life);
            }
        }
    }
    pub fn tick(&mut self) {
        self.pieces.clear();
        self.glow = [0.; 4];
        self.flash[3] = (self.flash[3] - STEP * 3.8).max(0.);
        self.pool.retain_mut(|f| {
            f.age += STEP;
            for k in 0..3 {
                f.pos[k] += f.v[k] * STEP;
            }
            f.age < f.duration && f.pos[2] >= -2.
        });
        for i in 0..self.targets.len() {
            let p = self.targets[i];
            self.sand_hit[i] = (self.sand_hit[i] - STEP).max(0.);
            let old = self.heat[i];
            self.heat[i] = (old - STEP).max(0.);
            if (old * 56.).floor() > (self.heat[i] * 56.).floor() {
                let a = self.rng.f() * TAU;
                let r = self.rng.f() * 10. + 6.;
                let pos = [
                    p[0] + r * a.cos(),
                    p[1] + r * a.sin(),
                    46. + 15. * self.rng.f(),
                ];
                let v = [18. * self.rng.f() - 5., 0., 41. + 27. * self.rng.f()];
                let size = (0.62 + self.rng.f() * 0.54) * (old * 2.).min(1.);
                if self.rng.f() < 0.5 {
                    self.emit(self.lick, pos, [v[0], 0., 24.], WHITE, [size, 0.13], 0.29);
                }
                self.emit(self.coal, pos, v, HEAT, [size * 0.32, 0.05], 0.45);
            }
        }
    }
    pub(crate) fn above(&self, i: usize, top: f32) -> bool {
        self.target_z[i][0] > top
    }

    pub(super) fn retire_target(&mut self, i: usize, p: V) {
        self.targets[i] = p;
        self.target_z[i] = [0., 68.];
        self.aim_height[i] = 42.;
        self.heat[i] = 0.;
        self.sand_hit[i] = 0.;
        self.contacts[i] = Default::default();
    }
    pub fn ignite(&mut self, i: usize, ability: bool) {
        self.heat[i] = BURN;
        self.contacts[i].ignites |= ability;
    }
    pub fn impact(&mut self, p: Point) {
        self.flash = [p[0], p[1], p[2], 1.2];
        self.emit(self.burst, p, [0., 0., 25.], WHITE, [0.50, 1.30], 0.215);
        self.emit(self.shock, [p[0], p[1], 1.], ZERO, GOLD, [0.32, 1.5], 0.30);
        self.sparks(p, 42, 242.);
        for n in 0..9 {
            let a = TAU * (n as f32) / 9.;
            let v = [a.cos() * 186., a.sin() * 186., (a * 2.).sin() * 142.];
            self.emit(self.streak, p, v, HEAT, [1.34, 0.1], 0.19);
        }
        for _ in 0..12 {
            let a = self.rng.f() * TAU;
            let v = [a.cos() * 64., a.sin() * 64., self.rng.f() * 82.];
            self.emit(self.coal, p, v, ORANGE, [1.55, 0.18], 0.32);
        }
    }
    pub fn launch(&mut self, p: Point) {
        self.emit(self.burst, p, ZERO, WHITE, [0.26, 0.79], 0.128);
        self.sparks(p, 16, 136.);
    }
    pub fn charge(&mut self, p: Point, progress: f32) {
        self.glow = [p[0], p[1], p[2], progress * 0.65];
        self.emit(
            self.coal,
            p,
            ZERO,
            if progress < 0.7 { GOLD } else { HEAT },
            [progress * 1.35 + 0.12, 0.08],
            0.049,
        );
        let a = self.rng.f() * TAU;
        self.emit(
            self.coal,
            [p[0] + a.cos() * 7., p[1] + a.sin() * 7., p[2] + 3.],
            [0., 0., 41.],
            GOLD,
            [0.29, 0.1],
            0.13,
        );
    }
    pub fn trail(&mut self, prev: Point, p: Point) {
        self.glow = [p[0], p[1], p[2], 1.];
        self.emit(self.coal, prev, [0., 0., 14.], ORANGE, [1.48, 0.09], 0.16);
        self.emit(
            self.coal,
            mix(prev, p, 0.5),
            [0., 0., 19.],
            HEAT,
            [1.39, 0.12],
            0.115,
        );
        let v = [
            (self.rng.f() - 0.5) * 105.,
            (self.rng.f() - 0.5) * 115.,
            (self.rng.f() - 0.2) * 109.,
        ];
        self.emit(self.coal, p, v, GOLD, [0.54, 0.04], 0.27);
    }
    pub fn end_ribbon(&mut self) {
        self.shin = None;
    }
    pub fn ribbon(&mut self, foot: Point, knee: Point) {
        // Draw a hot edge and a longer red body through the path of the shin.
        // Fill between samples at high angular velocities so no gap opens up.
        if let Some((a, b)) = self.shin {
            let d =
                ((foot[0] - a[0]).powi(2) + (foot[1] - a[1]).powi(2) + (foot[2] - a[2]).powi(2))
                    .sqrt();
            let count = (d / 2.5).ceil().clamp(1., 8.) as usize;
            for j in 1..=count {
                let t = j as f32 / count as f32;
                let from = mix(a, foot, t);
                let to = mix(b, knee, t);
                for (u, col, r, life) in [
                    (0.56, RED, 0.63, 0.155),
                    (0.32, ORANGE, 0.65, 0.17),
                    (0.13, GOLD, 0.52, 0.17),
                    (-0.02, HEAT, 0.33, 0.14),
                ] {
                    self.emit(self.coal, mix(from, to, u), ZERO, col, [r, 0.04], life);
                }
            }
        }
        if self.rng.f() < 0.50 {
            self.sparks(foot, 2, 68.);
        }
        self.shin = Some((foot, knee));
    }
    pub(super) fn draw(
        &self,
        scene: &mut Scene,
        tilt: f32,
        shots: impl Iterator<Item = (Point, f32, combat::Fireball)>,
    ) -> std::ops::Range<usize> {
        let rise = tilt.to_radians().cos();
        for (i, t) in self.heat.iter().enumerate() {
            let o = &mut scene.objects[self.base + i];
            let elapsed = if self.sand_hit[i] > 0. {
                0.35 - self.sand_hit[i]
            } else {
                BURN - t
            };
            o.flash = (0.79 - elapsed * 7.).max(0.);
            o.pitch = -(elapsed * 34.).sin() * 0.17 * (1. - elapsed * 3.).max(0.);
            o.tint = if *t > 0. { [255, 184, 121] } else { WHITE };
        }
        let mut slots = scene.objects[self.base + 2..self.base + 2 + CAPACITY].iter_mut();
        for (pos, turn, kind) in shots {
            let o = slots.next().unwrap();
            // Keep the flame core centred on its trajectory as the hit radius grows.
            let (def, scale, centre) = if kind == combat::Fireball::Giant {
                (self.sun, 1.17, 41.)
            } else {
                let growth = kind.radius() / 7.;
                (self.ball, 1.11 * growth, 15.5 * growth)
            };
            *o = Object {
                def,
                scale,
                pos: [pos[0], pos[1]],
                alt: (pos[2] - centre) * rise,
                turn,
                motion: Motion::Free,
                ..Default::default()
            };
        }
        for (piece, o) in self.pieces.iter().zip(&mut slots) {
            *o = Object {
                def: piece.def,
                pos: piece.pos,
                alt: piece.alt * rise,
                turn: piece.turn,
                pitch: piece.pitch,
                roll: piece.roll,
                tilt_at: piece.tilt_at,
                layer_range: piece.layer_range,
                flash: piece.flash,
                scale: piece.scale,
                opacity: piece.opacity,
                tint: piece.tint,
                phase: piece.phase,
                speed: piece.speed,
                motion: Motion::Free,
                ..Default::default()
            };
        }
        for (f, o) in self.pool.iter().rev().zip(&mut slots) {
            let t = f.age / f.duration;
            let scale = f.start + (f.end - f.start) * t;
            let mid = if f.def == self.lick {
                0.
            } else if f.def == self.burst {
                26.
            } else if f.def == self.coal {
                6.
            } else if f.def == self.streak {
                2.
            } else {
                0.
            };
            *o = Object {
                def: f.def,
                pos: [f.pos[0], f.pos[1]],
                turn: f.turn,
                pitch: f.pitch,
                scale,
                tint: f.tint,
                motion: Motion::Free,
                alt: (f.pos[2] - mid * scale) * rise,
                opacity: ((1. - t) * 2.5).min(1.),
                ..Default::default()
            };
        }
        let end = self.base + 2 + CAPACITY;
        let free = end - slots.len()..end;
        for o in slots {
            o.opacity = 0.;
        }
        free
    }
}

impl Fire {
    pub(super) fn piece(&mut self, def: usize, p: Point, turn: f32, size: f32, opacity: f32) {
        if size < 0.015 || opacity < 0.01 {
            return;
        }
        self.pieces.push(Object {
            def,
            pos: [p[0], p[1]],
            alt: p[2],
            turn,
            scale: size,
            opacity: opacity.min(1.),
            motion: Motion::Free,
            ..Default::default()
        });
    }
    pub fn warning(&mut self, at: V, t: f32, size: f32) {
        let p = [at[0], at[1], 1.];
        self.piece(self.rune, p, t * 1.7, size, 0.87);
        if t < 1. {
            self.piece(self.sight, p, -1.7 * t, size * (1. - t), 0.72);
        }
    }
    pub fn rain(&mut self, goal: V) {
        if self.rng.f() > 0.45 {
            return;
        }
        let a = self.rng.f() * TAU;
        let r = (0.18 + self.rng.f() * 0.74) * tempo::METEOR_RADIUS;
        let p = [goal[0] + a.cos() * r - 30., goal[1] + a.sin() * r, 213.];
        let size = 0.86 + self.rng.f() * 1.30;
        self.emit(self.streak, p, [102., 0., -722.], GOLD, [size, 0.78], 0.295);
        self.emit(self.coal, p, [102., 0., -722.], HEAT, [0.28, 0.73], 0.295);
    }
    /// Inferno's charge follows the hand socket. Use the actual clock of
    /// SwordInfernoVisuals, including its final 90 ms compression.
    pub fn gather(&mut self, hand: Point, axis: V, age: f32, release: f32) {
        let ease = |v: f32| {
            let t = v.clamp(0., 1.);
            t * t * (3. - 2. * t)
        };
        let heat = ease((age - 0.075) / (0.57 - 0.075));
        if heat <= 0. {
            return;
        }
        let squeeze = ease((age - release + 0.10) / 0.09);
        let size = tempo::body(8. + 39. * heat + 1.6 * (age * 39.).sin()) * (1. - 0.57 * squeeze);
        let core = [
            hand[0] + axis[0] * 0.16 * size,
            hand[1] + axis[1] * 0.16 * size,
            hand[2],
        ];
        self.charge(core, heat);
        self.focus(core, size / 32.);
        self.glow[3] = 0.28 + heat + 0.35 * squeeze;
        let yaw = facing(axis);
        // Give the embers a little depth along the forearm. A perfectly
        // flat ring would collapse to a line in a side view.
        for j in 0..46 {
            let seed = j as f32 * 2.39996;
            let u = (seed * 0.57 + age * (2.18 + 0.55 * seed.cos())).fract();
            let theta = seed + u * 2.4;
            let radius = tempo::body(20. + (1. - u) * 88.) * (1. - 0.87 * squeeze);
            let across = radius * theta.cos();
            let depth = tempo::body(55. * (seed * 7.33).sin() - 13.) * (1. - u) * (1. - squeeze);
            let p = [
                hand[0] + axis[1] * across + axis[0] * depth,
                hand[1] - axis[0] * across + axis[1] * depth,
                hand[2] + radius * theta.sin(),
            ];
            let brightness = heat * (PI * u).sin();
            if p[2] < 1. || brightness < 0.08 {
                continue;
            }
            let tint = [GOLD, ORANGE, HEAT, RED][j % 4];
            self.pieces.push(Object {
                def: self.coal,
                pos: [p[0], p[1]],
                alt: p[2],
                turn: theta,
                scale: 0.18 + 0.27 * brightness,
                opacity: brightness,
                tint,
                motion: Motion::Free,
                ..Default::default()
            });
        }
        for i in [-1., 1.] {
            let orbit = age * 10. + i * 1.6;
            self.pieces.push(Object {
                def: self.sweep,
                pos: [core[0], core[1]],
                alt: core[2],
                turn: yaw + orbit,
                pitch: i * (0.78 + 0.26 * orbit.sin()),
                roll: i * 0.34,
                scale: size / 26.,
                opacity: 0.87 * heat,
                tint: if i < 0. { GOLD } else { ORANGE },
                motion: Motion::Free,
                ..Default::default()
            });
        }
    }

    pub fn release_fist(&mut self, hand: Point, foot: V, axis: V) {
        self.launch(hand);
        self.flash = [hand[0], hand[1], hand[2], 1.28];
        // The two heel sprays stay planted after the caster moves away.
        for side in [-1., 1.] {
            for j in 0..8 {
                let lateral = side * (0.31 + 0.72 * self.rng.f());
                let speed = 83. + 156. * self.rng.f();
                let d = [-axis[0] + axis[1] * lateral, -axis[1] - axis[0] * lateral];
                let up = 15. + 34. * self.rng.f();
                self.emit(
                    if j % 3 == 0 { self.streak } else { self.coal },
                    [foot[0], foot[1], 3.],
                    [d[0] * speed, d[1] * speed, up],
                    if j % 2 == 0 { GOLD } else { ORANGE },
                    [0.87, 0.07],
                    0.18 + 0.012 * j as f32,
                );
            }
        }
    }
    pub(super) fn inferno_height(open: f32) -> f32 {
        39. + tempo::court(105.) * open
    }
    pub fn inferno(&mut self, origin: V, axis: V, distance: f32, fade: Option<f32>) {
        use tempo::{court, inferno as fist};
        let yaw = facing(axis);
        let at = |d: f32, x: f32, z: f32| {
            [
                origin[0] + axis[0] * d + axis[1] * x,
                origin[1] + axis[1] * d - axis[0] * x,
                z,
            ]
        };
        let open = fist::expansion(distance);
        let r = fist::radius(distance);
        let size = r / 43.;
        let z = Self::inferno_height(open);
        let age = fade.unwrap_or(0.);
        let strength = (1. - age / fist::AFTERGLOW).max(0.);
        let p = at(distance, 0., z);
        self.glow = [p[0], p[1], z, strength * (0.8 + open * 0.58)];
        let flight = distance.max(0.) / fist::SPEED;
        if flight < 0.23 && fade.is_none() {
            let u = flight / 0.23;
            let spread = court(343.) * (1. - (1. - u).powi(2));
            for i in 0..24 {
                let theta = TAU * i as f32 / 24. + u * 0.5;
                let height = 42. + spread * theta.sin();
                if height <= 1. {
                    continue;
                }
                let mut spark = Object {
                    def: self.coal,
                    turn: yaw,
                    scale: 0.95 - 0.56 * u,
                    opacity: 1. - u * u,
                    tint: if i % 3 == 0 { HEAT } else { ORANGE },
                    motion: Motion::Free,
                    ..Default::default()
                };
                let q = at(
                    10. + spread * 0.22 * (theta * 3.).sin(),
                    spread * theta.cos(),
                    height,
                );
                spark.pos = [q[0], q[1]];
                spark.alt = q[2];
                self.pieces.push(spark);
            }
        }
        let alpha = (1. - age / 0.24).clamp(0., 1.);
        if alpha > 0. {
            // The leading knuckle is at +48, the hand centre at z=34.
            // Keep the nose on the simulated front even during collapse.
            let scale = size * (1. + 0.16 * (1. - alpha));
            self.piece(
                self.fist,
                at(distance - 48. * scale, 0., z - 34. * scale),
                yaw,
                scale,
                alpha,
            );
            // Ribbons travel around the wrist with distinct lengths and
            // phases. No particle is locked to the camera or the caster.
            let spin = distance * 0.018 + age * 12.;
            // A plume has a 98-unit local length. Never let the rear
            // outrun the real distance already covered, even point-blank.
            let room = ((distance - 61. * scale) / 91.).max(0.);
            for j in 0..9 {
                let a = j as f32 * TAU / 9. + spin;
                let drift = (j as f32 * 4.3 + spin * 1.57).sin();
                let span = ((0.62 + 0.29 * drift) * size).min(room);
                let across = r * 0.65 * a.cos();
                let altitude = z + r * 0.35 * a.sin();
                let station = distance - scale * 56. - 42. * span;
                self.piece(
                    self.plume,
                    at(station, across, altitude - 14. * span),
                    yaw + 0.24 * a.cos(),
                    span,
                    alpha * 0.82,
                );
                if j % 3 == 0 && fade.is_none() && span > 0.43 {
                    let v = [-axis[0] * 132., -axis[1] * 132., self.rng.f() * 105.];
                    self.emit(
                        self.streak,
                        at(station, across, altitude),
                        v,
                        if j % 2 == 0 { GOLD } else { ORANGE },
                        [0.86 * size, 0.06],
                        0.147,
                    );
                }
            }
            if self.rng.f() < 0.48 {
                let side = (self.rng.f() * 2. - 1.) * r;
                self.sparks(at(distance - 9., side, z), 4, 176.)
            }
        }
        // The break at 20 metres sheds a second, purely visual wave. It
        // does not spawn if the attack was intercepted before that point.
        let since = (distance - fist::SECOND) / fist::SPEED + age;
        if distance >= fist::SECOND && since < 0.34 {
            let t = since / 0.34;
            let expand = 1. - (1. - t).powi(2);
            let d = fist::SECOND - court(235. + 218. * expand);
            for j in 0..17 {
                let a = TAU * j as f32 / 17.;
                let spread = court(163. + expand * (400. + 70. * (a * 4.).sin()));
                let height = z + spread * 0.73 * a.sin();
                if height > 0. {
                    self.piece(
                        self.plume,
                        at(d, a.cos() * spread, height - 11.),
                        yaw + a.cos() * 0.34,
                        1.22 - 0.9 * t,
                        (1. - t) * 0.84,
                    );
                }
            }
        }
        // Two separate, world-anchored trails cool behind the travelling
        // front. Empty space down their centre keeps the struck target clear.
        const SPACING: f32 = 23.;
        let first = ((distance - fist::SPEED * fist::AFTERGLOW) / SPACING).max(0.) as usize;
        for n in first..=(distance.max(0.) / SPACING) as usize {
            let station = n as f32 * SPACING;
            let life = age + (distance - station) / fist::SPEED;
            let heat = 1. - life / fist::AFTERGLOW;
            if heat <= 0. || station > distance {
                continue;
            }
            let extent = fist::expansion(station);
            let jitter = (n as f32 * 2.39).sin();
            let spread = fist::radius(station);
            for sign in [-1., 1.] {
                let side = sign * spread * 0.63 + jitter * 6.;
                let q = at(station, side, 1.);
                self.piece(
                    self.ash,
                    q,
                    yaw + jitter * 0.35,
                    0.45 + extent * 0.42,
                    heat.sqrt() * 0.84,
                );
                let flame = (0.69 + extent * 1.41 + jitter * 0.47 * sign)
                    * heat
                    * (1. + 0.19 * (life * 32. + n as f32).sin());
                self.piece(
                    self.lick,
                    at(station, side, 2.),
                    yaw + sign * 0.35,
                    flame,
                    heat,
                );
            }
        }
    }
    pub fn meteor(&mut self, p: Point, scale: f32) {
        self.piece(self.comet, [p[0], p[1], p[2] - 14. * scale], 0., scale, 1.);
        if self.rng.f() < 0.45 {
            self.emit(self.coal, p, [0., 0., 39.], GOLD, [0.58, 0.08], 0.13)
        }
    }
    pub fn crater(&mut self, pos: V, size: f32) {
        let p = [pos[0], pos[1], 12. * size];
        self.flash = [p[0], p[1], p[2], size * 1.3];
        self.emit(
            self.ash,
            [p[0], p[1], 0.4],
            ZERO,
            WHITE,
            [size * 0.68, size],
            1.48,
        );
        self.emit(
            self.burst,
            p,
            [0., 0., 45.],
            WHITE,
            [size * 0.33, size * 1.31],
            0.18,
        );
        self.emit(
            self.shock,
            [p[0], p[1], 2.],
            ZERO,
            GOLD,
            [size * 0.23, size * 1.36],
            0.28,
        );
        for i in 0..5 {
            let a = i as f32 * TAU / 5.;
            self.emit(
                self.lick,
                [p[0], p[1], 2.],
                [a.cos() * 90., a.sin() * 90., 38.],
                WHITE,
                [size * 1.3, 0.14],
                0.31,
            );
        }
        self.sparks(p, 8, 189.);
    }
    pub fn lava(&mut self, p: V, yaw: f32, age: f32, front: bool) {
        let heat = (1. - age).clamp(0., 1.);
        let width = tempo::lava::HALF_WIDTH;
        let scale = width / 30.;
        self.piece(
            self.magma,
            [p[0], p[1], 0.9],
            yaw,
            scale,
            (heat * 1.48).min(1.),
        );
        if front {
            self.glow = [p[0], p[1], 18., 1.54];
            let (s, c) = yaw.sin_cos();
            let phase = (p[1] * c - p[0] * s) * 0.075;
            for i in -4i32..=4 {
                let t = i as f32 * 0.22;
                let u = width * t;
                let lift = (phase + i as f32 * 1.83).cos();
                let v = u.abs() * 0.23 + 4. * lift;
                let q = [p[0] + c * u + s * v, p[1] + s * u - c * v, 1.];
                self.piece(
                    self.lick,
                    q,
                    yaw + 0.25 * lift,
                    2.71 - t.abs() + 0.43 * lift,
                    1.,
                );
                if self.rng.f() < 0.19 {
                    self.sparks(q, 2, 145.);
                }
            }
        }
    }
    pub fn eruption(&mut self, p: V, yaw: f32, age: f32) {
        let (s, c) = yaw.sin_cos();
        for i in -2i32..=2 {
            let t = age - i.abs() as f32 * 0.025;
            if t < 0. {
                continue;
            }
            let u = i as f32 * tempo::lava::SPIKE[1] * 0.40;
            let peak = (t * 13.).min(1.) * (1. + 0.12 * (t * 31.).sin() * (-9. * t).exp());
            let size = peak * (1.61 - i.abs() as f32 * 0.37) * ((0.91 - t) / 0.67).clamp(0., 1.);
            if size > 0.02 {
                self.piece(
                    self.basalt,
                    [p[0] + c * u, p[1] + s * u, 1.5],
                    yaw - i as f32 * 0.52,
                    size,
                    1.,
                );
            }
        }
    }
    pub fn jet(&mut self, p: Point, dir: V, strength: f32) {
        let origin = [p[0], p[1], p[2].max(2.)];
        // Fast gold core, slower drifting orange embers. The streaks follow
        // the exhaust velocity so the silhouette breaks up during steering.
        let noise = |r: f32| (r - 0.5) * 82.;
        let v = [
            -dir[0] * 171. + noise(self.rng.f()),
            -dir[1] * 171. + noise(self.rng.f()),
            -132. - self.rng.f() * 75.,
        ];
        let size = (0.6 + self.rng.f() * 0.5) * strength;
        self.emit(self.coal, origin, v, ORANGE, [size, 0.06], 0.20);
        self.emit(
            self.coal,
            origin,
            v.map(|d| d * 0.68),
            HEAT,
            [size * 0.86, 0.03],
            0.125,
        );
        self.emit(
            self.coal,
            origin,
            v.map(|d| d * 0.52),
            WHITE,
            [size * 0.62, 0.06],
            0.069,
        );
        if self.rng.f() < 0.45 {
            let streak = [
                v[0] * 1.3 + noise(self.rng.f()),
                v[1] * 1.3 + noise(self.rng.f()),
                v[2] * 1.28,
            ];
            self.emit(self.streak, origin, streak, GOLD, [0.95, 0.12], 0.235);
            self.sparks(origin, 2, 118.);
        }
        self.glow = [p[0], p[1], p[2], 0.84];
    }
    pub fn afterimage(&mut self, def: usize, phase: f32, p: Point, yaw: f32, alpha: f32) {
        self.pieces.push(Object {
            def,
            phase,
            speed: 0.,
            pos: [p[0], p[1]],
            alt: p[2],
            turn: yaw,
            motion: Motion::Free,
            tint: [255, 105, 24],
            opacity: alpha,
            ..Default::default()
        });
    }
    pub fn focus(&mut self, p: Point, power: f32) {
        self.glow = [p[0], p[1], p[2], power * 1.2];
        self.piece(self.sun, [p[0], p[1], p[2] - 35. * power], 0., power, 1.);
    }
}

impl Fire {
    pub(super) fn sand(&mut self, def: usize, p: Point, count: usize, speed: f32) {
        for i in 0..count {
            let a = self.rng.f() * TAU;
            let v = speed * (0.2 + 0.8 * self.rng.f());
            let life = 0.16 + 0.27 * self.rng.f();
            let velocity = [a.cos() * v, a.sin() * v, v * (self.rng.f() * 1.51 - 0.31)];
            let size = 0.25 + 0.55 * self.rng.f();
            if i % 4 == 3 {
                self.emit(
                    self.streak,
                    p,
                    velocity,
                    [255, 232, 133],
                    [0.8, 0.07],
                    life * 0.68,
                );
            } else {
                self.emit(def, p, velocity, WHITE, [size, 0.06], life);
            }
        }
    }
    pub(super) fn bolt(&mut self, p: Point, reflected: bool) {
        if reflected {
            self.piece(self.coal, [p[0], p[1], p[2] - 8.], 0., 1.4, 1.);
            self.pieces.last_mut().unwrap().tint = [83, 255, 227];
        } else {
            self.piece(self.ball, [p[0], p[1], p[2] - 10.], 0., 0.72, 1.);
        }
    }
}
