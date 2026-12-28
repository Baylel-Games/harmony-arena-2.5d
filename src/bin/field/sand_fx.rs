use super::*;

#[derive(Clone)]
pub(super) struct Art {
    dune: [usize; 6],
    furrow: usize,
    silk: usize,
    plume: usize,
    rift: usize,
    glint: usize,
    blade: usize,
    edge: usize,
    grit: usize,
    spike: usize,
    prism: usize,
    ring: usize,
    spiral: usize,
    sweep: usize,
    bird: usize,
    wings: [usize; 2],
}

#[derive(Clone, Copy)]
pub(super) enum Kind {
    Pulse,
    Cut(f32, f32),
    Wake,
    Plough,
    FlurryCircle,
    Ghost(usize),
    Ridge,
    Double,
    BladeShot {
        height: f32,
        to: V,
        leave: f32,
        flight: f32,
    },
    Bolt(usize, bool),
    Wave,
    Trace([Point; 3], f32),
    Shatter,
}
#[derive(Clone, Copy)]
pub(super) struct Effect {
    kind: Kind,
    pos: V,
    d: V,
    launch: V,
    age: f32,
    life: f32,
    hit: crate::HitMask,
    count: usize,
}

fn placed(def: usize, p: V, z: f32, yaw: f32, size: f32, alpha: f32) -> Object {
    Object {
        def,
        pos: p,
        alt: z,
        turn: yaw,
        scale: size,
        opacity: sat(alpha),
        motion: Motion::Free,
        ..Default::default()
    }
}
fn joint(p: V, z: f32, yaw: f32, local: Point) -> Point {
    let d = dir(yaw);
    point(
        along(along(p, d, local[1]), side(d), local[0]),
        z + local[2],
    )
}
fn blade(def: usize, [a, m, b]: [Point; 3], power: f32, alpha: f32, edge: bool) -> Object {
    let v: [f32; 3] = std::array::from_fn(|i| b[i] - a[i]);
    let d = [v[0], v[1]];
    let pitch = -v[2].atan2(len(d));
    // Recover the curve plane from the third socket, including wrist roll.
    let bow: [f32; 3] = std::array::from_fn(|i| m[i] - 0.5 * (a[i] + b[i]));
    let plane = [bow[0], bow[1]];
    let x = dot(side(unit(d)), plane);
    let z = dot(unit(d), plane) * pitch.sin() + bow[2] * pitch.cos();
    let scale = (len(d).hypot(v[2]) / 47.) * (1. + power * 0.45);
    let pivot = if edge { 3. } else { 6. };
    let mut o = placed(
        def,
        [a[0], a[1]],
        a[2] - pivot * susuki::scene::SLICE_THICK * scale,
        facing(d),
        scale,
        alpha,
    );
    o.tilt_at = pivot;
    o.pitch = pitch;
    o.roll = (-z).atan2(x);
    o
}
impl Art {
    pub(super) fn new(get: impl Fn(&str) -> Result<usize, String>) -> Result<Self, String> {
        Ok(Self {
            dune: [
                get("dune-0")?,
                get("dune-1")?,
                get("dune-2")?,
                get("dune-3")?,
                get("dune-4")?,
                get("dune-5")?,
            ],
            furrow: get("furrow")?,
            silk: get("silk")?,
            plume: get("plume")?,
            rift: get("rift")?,
            glint: get("glint")?,
            blade: get("blade")?,
            edge: get("edge")?,
            grit: get("grit")?,
            spike: get("spike")?,
            prism: get("prism")?,
            ring: get("ring")?,
            spiral: get("spiral")?,
            sweep: get("sweep")?,
            bird: get("phoenix")?,
            wings: [get("wing-l")?, get("wing-r")?],
        })
    }
    fn phoenix(&self, f: &mut Fire, at: V, d: V, u: f32, scale: f32) {
        let yaw = facing(d);
        let height = 49. + 26. * (PI * u).sin() - 36. * u.powi(5);
        let mut bird = placed(self.bird, at, height - 14. * scale, yaw, scale, 1.);
        bird.pitch = 0.5 * u.powi(6);
        bird.tilt_at = 9.;
        f.pieces.push(bird);
        for (i, &def) in self.wings.iter().enumerate() {
            let mut wing = placed(def, at, height - 14. * scale, yaw, scale, 1.);
            wing.roll = (1. - 2. * i as f32) * (0.35 + 0.69 * (TAU * u * 1.5).sin());
            wing.tilt_at = 9.;
            wing.pitch = 0.5 * u.powi(6);
            f.pieces.push(wing)
        }
    }
    pub(super) fn vortex(&self, f: &mut Fire, p: V, t: f32, s: f32, z: f32) {
        f.piece(self.ring, point(p, 1.), t * 5., s, 0.64);
        for j in 0..3 {
            let i = j as f32;
            f.piece(
                self.spiral,
                point(p, z + i * 13.),
                t * (9. + i * 2.) + i * 2.7,
                (0.68 + 0.19 * i) * s,
                0.83 - 0.1 * i,
            );
        }
        for j in 0..13 {
            let u = j as f32 / 13.;
            let center = along(p, dir(TAU * u + 9. * t), (40. + 9. * (u * 51.).sin()) * s);
            f.piece(
                self.grit,
                point(center, z + ((u * 5. + t * 1.6).fract()) * 71.),
                t,
                0.37 + 0.45 * u,
                0.9,
            );
        }
    }
}
impl Ward {
    pub(crate) fn decoy(&self) -> Option<V> {
        self.effects
            .iter()
            .find(|e| matches!(e.kind, Double))
            .map(|e| e.pos)
    }
    pub(super) fn spawn(&mut self, kind: Kind, pos: V, d: V, life: f32) {
        self.effects.push(Effect {
            kind,
            pos,
            d,
            launch: d,
            age: 0.,
            life,
            hit: 0,
            count: 0,
        })
    }
    // The entire pattern locks on cast. Each blade has a separate contact
    // point, so walking the mouse across another target cannot steer a volley.
    pub(super) fn rain(&mut self, c: &Combat, at: V, axis: V) {
        let v = c
            .target
            .map(|i| self.targets[i])
            .or(c.skills.ground)
            .map(|q| sub(q, at))
            .unwrap_or_else(|| mul(axis, BLADES_RANGE));
        let center = along(at, unit(v), len(v).min(BLADES_RANGE));
        for n in 0..6 {
            let i = n as f32;
            let phi = facing(axis) + (137.5_f32.to_radians() * i);
            let from = along(at, dir(phi), 12.);
            let height = self.height + 38. + (n % 3) as f32 * 3.;
            let goal = along(center, dir(phi + 0.7), tempo::court(170.) * (i / 5.).sqrt());
            let ray = sub(goal, from);
            let mut to = goal;
            for step in 1..=(len(ray) / 3.).ceil() as usize {
                let p = along(from, unit(ray), (3. * step as f32).min(len(ray)));
                if self.terrain.depth(p, 2., HEIGHT) > 0.01 {
                    to = p;
                    break;
                }
            }
            let leave = 0.2 + 0.07 * i;
            let flight = len(sub(to, from)).hypot(height) / BLADE_SPEED;
            self.spawn(
                BladeShot {
                    height,
                    to,
                    leave,
                    flight,
                },
                from,
                unit(sub(to, from)),
                leave + flight + 0.7,
            );
        }
    }
    pub(super) fn scatter(&self, f: &mut Fire, p: V, z: f32, n: usize, speed: f32) {
        f.sand(self.art.grit, point(p, z), n, speed)
    }
    fn echo(
        &self,
        f: &mut Fire,
        (key, time): (&str, f32),
        p: V,
        yaw: f32,
        alpha: f32,
        solid: bool,
    ) {
        let tr = &self.tracks[key];
        let i = tr.frame(time, key == "decoy" || key == "rush");
        let mut o = placed(tr.def, p, 0., yaw, 1., alpha);
        o.phase = i as f32 / 24. + 0.0001;
        o.speed = 0.;
        if !solid {
            o.tint = [255, 207, 104];
            o.flash = 0.25
        }
        f.pieces.push(o);
        if key != "partner" {
            let nodes = tr.sockets[i].map(|q| joint(p, 0., yaw, q));
            f.pieces
                .push(blade(self.art.blade, nodes, self.momentum, alpha, false));
        }
    }
    pub(super) fn sword(
        &mut self,
        f: &mut Fire,
        p: V,
        yaw: f32,
        gait: Gait,
        phase: f32,
        duel: bool,
    ) {
        let (name, i) = self.pose(gait, phase);
        let mut nodes = self.tracks[name].sockets[i].map(|q| joint(p, self.height, yaw, q));
        if self.act == Guard {
            // The guard blade orbits independently of the stance. Sweep at shoulder height.
            let d = dir(self.time * 14.);
            nodes = [
                point(along(p, d, 11.), 37.),
                point(along(along(p, d, 32.), side(d), 7.), 37.),
                point(along(p, d, 59.), 37.),
            ];
        }
        let alpha = self.alpha();
        let charge = self.slash_charge.unwrap_or(self.momentum);
        self.private_blade = None;
        if duel && self.concealed() {
            self.private_blade = Some(blade(self.art.blade, nodes, charge, 0.84, false));
        } else if alpha > 0. {
            f.pieces
                .push(blade(self.art.blade, nodes, charge, alpha, false));
        }
        let t = self.time;
        let trace = match self.act {
            Slash(i) => t >= [0.13, 0.10, 0.02][i as usize] && t < [0.37, 0.37, 0.43][i as usize],
            Guard | Blades => true,
            Eruption => t > 0.1 && t < SHOT + 0.07,
            Flurry => t > 1.88 && t < 1.96,
            Glass => t > 1.18 && t < 1.57,
            _ => false,
        };
        if trace {
            if let Some(old) = self.previous {
                let dist = (0..3)
                    .map(|k| (nodes[2][k] - old[2][k]).powi(2))
                    .sum::<f32>()
                    .sqrt();
                let count = (dist / 4.).ceil().min(12.) as usize;
                for i in 0..count {
                    let u = i as f32 / count as f32;
                    let row = std::array::from_fn(|j| {
                        std::array::from_fn(|k| old[j][k] + u * (nodes[j][k] - old[j][k]))
                    });
                    self.spawn(Trace(row, charge), p, UNIT, 0.090 + charge * 0.065);
                }
            }
            self.previous = Some(nodes);
        } else {
            self.previous = None
        }
    }
    pub(super) fn harmony(&mut self, c: &mut Combat, p: V, t: f32) {
        let d = self.axis;
        let f = &mut c.fire;
        let mate = along(along(p, side(d), 48.), d, -43.);
        self.echo(
            f,
            ("partner", t),
            mate,
            facing(d),
            sat(t * 7.) * sat((1.85 - t) * 4.),
            true,
        );
        let center = along(p, d, 54.);
        if (0.32..1.45).contains(&t) {
            let power = sat((t - 0.32) * 1.5);
            self.art.vortex(f, center, t, power * 0.8, 0.);
            let flame = along(mate, sub(center, mate), power);
            f.charge(point(flame, 43.), power);
            if t > 1.10 {
                self.art
                    .phoenix(f, flame, d, 0., 0.34 * sat((t - 1.10) / 0.31));
            }
            for j in -3i32..=3 {
                let at = along(center, side(d), j as f32 * 14.);
                let u = sat((t - 0.78 - j.abs() as f32 * 0.11) * 6.);
                let s = power * (0.94 - 0.1 * j.abs() as f32);
                f.piece(self.art.spike, point(at, 0.), t, s, 1. - u);
                f.piece(self.art.prism, point(at, 0.), t, s * u, u);
            }
        }
        if crossed(t, 1.45) {
            f.impact(point(center, 32.));
            self.spawn(Wave, along(p, d, 26.), d, 0.75)
        }
    }
    // Returns true if a wind sphere consumed this projectile.
    fn contacts(&mut self, c: &mut Combat, e: &mut Effect, p: V, r: f32) -> bool {
        for i in 0..self.targets.len() {
            if matches!(e.kind, Ridge) && c.fire.ground_immune & (1 << i) != 0 {
                continue;
            }
            let q = self.targets[i];
            if e.hit & (1 << i) == 0 && len(sub(q, p)) < r + 15. && clear(&self.terrain, p, q, 2.) {
                e.hit |= 1 << i;
                let (damage, strike) = match e.kind {
                    Ridge => (
                        24.,
                        Strike::blow(e.d, 2, 135., 1560.).sounding(crate::strike::HitSound::Sand),
                    ),
                    BladeShot { .. } => (6., Strike::blow(e.d, 1, 0., 0.).once(Group::AirSwords)),
                    Wave => (
                        112.,
                        Strike::blow(e.d, 3, 390., 3000.).sounding(crate::strike::HitSound::Glass),
                    ),
                    _ => unreachable!(),
                };
                if matches!(e.kind, BladeShot { .. } | Wave)
                    && c.fire.deflections.intercept(i, damage, p)
                {
                    return true;
                }
                self.hit(c, i, damage, strike)
            }
        }
        false
    }

    // A soft steer toward a visible runner in the original forward cone.
    // Keeping the launch axis avoids U-turns when a hero passes the double.
    fn mirage_heading(&self, e: Effect) -> V {
        let eligible = self.hero_targets & !self.hidden_targets;
        let mut nearest = 560.;
        let mut goal = e.d;
        for (i, &q) in self.targets.iter().enumerate() {
            if eligible & (1 << i) == 0 {
                continue;
            }
            let v = sub(q, e.pos);
            let d = len(v);
            if d >= nearest
                || d < 0.1
                || dot(v, e.launch) < 0.84 * d
                || dot(v, e.d) < 0.68 * d
                || !clear(&self.terrain, e.pos, q, 2.)
            {
                continue;
            }
            nearest = d;
            goal = unit(v);
        }
        let across = side(e.d);
        let turn = dot(goal, across)
            .atan2(dot(goal, e.d))
            .clamp(-1.65 * STEP, 1.65 * STEP);
        unit(along(mul(e.d, turn.cos()), across, turn.sin()))
    }

    pub(super) fn effects_tick(&mut self, c: &mut Combat, hero: V, world: &World) {
        // Effects can create new effects. Process only the original set this tick.
        for i in (0..self.effects.len()).rev() {
            let mut e = self.effects[i];
            e.age += STEP;
            let t = e.age;
            let u = sat(t / e.life);
            if matches!(e.kind, Double) {
                e.d = self.mirage_heading(e);
            }
            let d = e.d;
            let p = e.pos;
            let yaw = facing(d);
            let mut done = t >= e.life;
            match e.kind {
                Pulse => c
                    .fire
                    .piece(self.art.ring, point(p, 1.), t * 3., 0.22 + u * 1.35, 1. - u),
                Trace(nodes, charge) => {
                    c.fire
                        .pieces
                        .push(blade(self.art.edge, nodes, charge, 0.87 * (1. - u), true))
                }
                Cut(roll, charge) => {
                    let mut o = placed(
                        self.art.sweep,
                        p,
                        24.,
                        yaw + (u - 0.5) * 1.7 * roll.signum(),
                        (1.21 + 0.47 * u) * SLASH_SCALE * (1. + charge * 0.39),
                        sat(2. - 2. * u),
                    );
                    o.roll = roll;
                    o.pitch = 0.1;
                    c.fire.pieces.push(o)
                }
                Wake => self.echo(
                    &mut c.fire,
                    ("rush", self.time),
                    p,
                    yaw,
                    0.44 * (1. - u),
                    false,
                ),
                FlurryCircle => {
                    let rise = sat(t / 0.145);
                    let fade = sat((e.life - t) / 0.28);
                    let size = FLURRY_RADIUS / 47.;
                    // The sand settles on the boundary. Keep this marker
                    // stationary while successive ghosts change direction.
                    c.fire
                        .piece(self.art.ring, point(p, 1.), yaw, size * rise, 0.64 * fade);
                    for i in 0..15 {
                        let angle = yaw + i as f32 * TAU / 15.;
                        let ledge = along(p, dir(angle), FLURRY_RADIUS * rise);
                        let tick = (t * 4.3 + i as f32 * 0.312).fract();
                        c.fire.piece(
                            self.art.grit,
                            point(ledge, 2. + 16. * tick),
                            angle,
                            0.39 * (1. - tick) + 0.17,
                            0.90 * fade * (1. - tick),
                        );
                    }
                }
                Ghost(n) => self.strike(&mut c.fire, p, d, n, t),
                Plough => {
                    // Paired skid furrows stay behind as sand runs outward.
                    for s in [-1., 1.] {
                        let at = along(p, side(d), s * (17. + 19. * u) * WHIRL_RADIUS_SCALE);
                        c.fire.piece(
                            self.art.furrow,
                            point(at, 0.),
                            yaw + 0.29 * s,
                            0.87 - 0.42 * u,
                            sat((1. - u) * 1.5),
                        );
                        for j in 0..3 {
                            let a = 3.12 * j as f32 + p[0] * 0.1 + p[1] * 0.08;
                            let q = along(
                                along(at, side(d), s * (13. + 9. * a.cos()) * u),
                                d,
                                u * (19. * a.sin() - 7.),
                            );
                            let h = 2. + (9. + j as f32 * 6.) * 4. * u * (1. - u);
                            c.fire.piece(
                                self.art.grit,
                                point(q, h),
                                a + 7. * u,
                                (0.93 - 0.23 * j as f32) * (1. - u),
                                1. - u * u,
                            );
                        }
                    }
                }
                Ridge => {
                    // Sixteen sandstone teeth over 518 ms. One damage event per victim.
                    for n in 0..16 {
                        let a = t - 0.518 * n as f32 / 15.;
                        if a < 0. {
                            break;
                        }
                        let gap = tempo::court(2342. - 135.) / 15.;
                        let at = along(p, d, tempo::court(135.) + gap * n as f32);
                        if n >= e.count {
                            let prev = if n == 0 { p } else { along(at, d, -gap) };
                            let ds = len(sub(at, prev));
                            if (0..=10).any(|k| {
                                self.terrain
                                    .depth(along(prev, d, ds * k as f32 / 10.), 2., HEIGHT)
                                    > 0.01
                            }) {
                                break;
                            }
                            self.scatter(&mut c.fire, at, 5., 9, 88.);
                            e.count += 1;
                        }
                        if a >= 0.95 {
                            continue;
                        }
                        let scale = RIDGE_SPIKE_SCALE
                            * (0.83 + 0.27 * (n % 3) as f32)
                            * sat(a / 0.085).sqrt()
                            * sat((0.95 - a) / 0.31);
                        c.fire.piece(
                            self.art.spike,
                            point(at, 0.),
                            yaw + 0.19 * (n as f32 * 3.1).cos(),
                            scale,
                            sat((0.95 - a) * 6.),
                        );
                        c.fire.piece(
                            self.art.ring,
                            point(at, 1.),
                            yaw,
                            RIDGE_RADIUS_SCALE * (0.55 + 0.22 * a),
                            sat(1. - 3. * a),
                        );
                        if (0.054..0.23).contains(&a) {
                            self.contacts(c, &mut e, at, tempo::court(103.) * RIDGE_RADIUS_SCALE);
                        }
                    }
                }
                Double => {
                    let dt = (e.life - (t - STEP)).clamp(0., STEP);
                    // Resolve the nearest target and cover on the same step.
                    // Mirage bursts once on contact. Its run is independent
                    // of the 2.4 second stealth on the actual character.
                    let mut travel = dt * MIRAGE_SPEED * E_RATE;
                    let mut first = None;
                    for i in 0..self.targets.len() {
                        if self.hero_targets & (1 << i) == 0 {
                            continue;
                        }
                        let q = self.targets[i];
                        let v = sub(q, p);
                        let inside = MIRAGE_REACH.powi(2) - dot(v, side(d)).powi(2);
                        if inside < 0. {
                            continue;
                        }
                        let x = dot(v, d);
                        let dx = inside.sqrt();
                        let entry = (x - dx).max(0.);
                        if x + dx >= 0. && entry <= travel && clear(&self.terrain, p, q, 1.) {
                            travel = entry;
                            first = Some(i);
                        }
                    }
                    let at = along(p, d, travel);
                    if self.terrain.depth(at, RADIUS, HEIGHT) > 0.01 {
                        done = true;
                        first = None;
                    } else {
                        e.pos = at;
                    }
                    self.echo(
                        &mut c.fire,
                        ("decoy", t * E_RATE * 3.15),
                        e.pos,
                        yaw,
                        0.94,
                        true,
                    );
                    if let Some(i) = first {
                        self.hit(c, i, 12., Strike::blow(d, 2, 85., 1140.));
                        done = true;
                    }
                    if done {
                        self.spawn(Pulse, e.pos, d, 0.37);
                        self.scatter(&mut c.fire, e.pos, 28., 39, 195.);
                    } else if (t * 21.).floor() != ((t - STEP) * 21.).floor() {
                        self.echo(
                            &mut c.fire,
                            ("decoy", t * E_RATE * 3.15),
                            p,
                            yaw,
                            0.39,
                            false,
                        );
                        self.scatter(&mut c.fire, p, 5., 5, 65.);
                    }
                }
                BladeShot {
                    height,
                    to,
                    leave,
                    flight,
                } => {
                    let since = t - leave;
                    if since >= -0.18 {
                        let travel = sat(since / flight);
                        let stood = (since - flight).max(0.);
                        let v = sub(to, p);
                        let length = len(v).hypot(height);
                        let tip = along(p, v, travel);
                        let fade = sat(1. + since / 0.18) * sat((0.7 - stood) / 0.28);
                        let reach = (39. * fade - 5. * sat(stood * 15.)).max(0.);
                        let grip = along(tip, v, -reach / length);
                        let z = height * (1. - travel + reach / length);
                        if fade > 0.02 {
                            let mut sword = placed(
                                self.art.blade,
                                grip,
                                z - 6. * susuki::scene::SLICE_THICK * 0.83 * fade,
                                yaw,
                                0.83 * fade,
                                fade,
                            );
                            sword.pitch = height.atan2(len(v));
                            sword.tilt_at = 6.;
                            sword.flash = 0.38 * (1. - sat(stood * 5.));
                            c.fire.pieces.push(sword);
                            if since >= 0. && since < flight {
                                self.scatter(&mut c.fire, grip, z, 1, 29.);
                            }
                        }
                        if since >= flight && e.count == 0 {
                            e.count = 1;
                            if self.contacts(c, &mut e, to, tempo::court(130.) * BLADE_RADIUS_SCALE)
                            {
                                self.effects.swap_remove(i);
                                continue;
                            }
                            self.scatter(&mut c.fire, to, 3., 14, 101.);
                            c.fire.piece(
                                self.art.ring,
                                point(to, 1.),
                                yaw,
                                0.67 * BLADE_RADIUS_SCALE,
                                0.9,
                            );
                        }
                    }
                }
                Bolt(source, reflected) => {
                    e.pos = along(p, d, STEP * 304.);
                    let q = e.pos;
                    if reflected {
                        if len(sub(q, self.targets[source])) < 17. {
                            self.hit(c, source, 12., Strike::touch(d));
                            done = true
                        }
                    } else if self.act == Guard && len(sub(q, hero)) < 51. {
                        e.kind = Bolt(source, true);
                        e.d = unit(sub(self.targets[source], q));
                        e.age = 0.;
                        self.reflects += 1;
                        self.spawn(Pulse, q, d, 0.25);
                        self.scatter(&mut c.fire, q, 37., 17, 116.);
                    } else if len(sub(q, hero)) < 17. && self.height < 38. && self.alpha() >= 1. {
                        if !self.whirling() {
                            c.fire.impact(point(hero, 32.));
                            self.received += 12.;
                            self.last_hit = d;
                            self.flash = 0.82;
                        }
                        done = true;
                    }
                    if len(sub(q, self.targets[source])) > 18. && world.depth(q, 1., HEIGHT) > 0.01
                    {
                        done = true
                    }
                    c.fire.bolt(point(q, 38.), reflected);
                }
                Wave => {
                    // Between launch at 1.45 s and impact at 2.20 s the two elements
                    // travel as a burning glass wing, widening in front of the caster.
                    let at = along(p, d, 360. * u);
                    let spread = (0.34 + u * 1.2).min(1.);
                    for j in -6i32..=6 {
                        let k = j.abs() as f32;
                        let q = along(along(at, side(d), j as f32 * 13. * spread), d, -k * 6.);
                        let mut o =
                            placed(self.art.prism, q, 2. + k * 3., yaw, 0.95 - 0.061 * k, 0.96);
                        o.pitch = -0.68;
                        o.roll = j as f32 * 0.105;
                        c.fire.pieces.push(o);
                        if self.contacts(c, &mut e, q, 17.) {
                            done = true;
                            break;
                        }
                    }
                    self.art.phoenix(&mut c.fire, at, d, u, spread);
                    if done {
                        c.fire.impact(point(at, 29.));
                        self.spawn(Shatter, at, d, 0.52)
                    }
                }
                Shatter => {
                    for n in 0..18 {
                        let a = n as f32 * 2.39;
                        let at = along(p, dir(a), u * (50. + (n % 5) as f32 * 16.));
                        let mut o = placed(
                            self.art.prism,
                            at,
                            54. * (1. - u) * u * 4.,
                            a,
                            0.25 * (1. - u),
                            1. - u,
                        );
                        o.pitch = 10. * t + a;
                        c.fire.pieces.push(o)
                    }
                }
            }
            if done {
                self.effects.swap_remove(i);
            } else {
                self.effects[i] = e
            }
        }
    }
}

// Keep the cast direction fixed. Only the leading lip and the two banks
// of sand move. Deposit wake samples in the world at regular intervals.
impl Ward {
    pub(super) fn sandwhirl(&mut self, f: &mut Fire, p: V, t: f32, dt: f32) {
        let d = self.axis;
        let size = WHIRL_RADIUS_SCALE
            * (0.43 + 0.81 * sat(t / WHIRL_START) * sat((WHIRL_DURATION - t) / 0.18));
        let frame = (t * 25.) as usize % self.art.dune.len();
        f.piece(self.art.dune[frame], point(p, 0.), facing(d), size, 1.);
        // Grains cross the leading lip and break free in two narrow sprays.
        // Fixed phases keep density and trajectories independent of frame rate.
        for j in 0..34 {
            let a = j as f32 * 2.39996;
            let sign = if j % 2 == 0 { 1. } else { -1. };
            let v = (a + t * (3.3 + 0.74 * a.sin())).fract();
            let x = sign * (6. + v * (41. + 9. * a.cos()));
            let y = 45. - v * (99. + 23. * a.sin());
            let h = (9. + (27. + 11. * a.sin()) * 4. * v * (1. - v)) * size;
            let q = along(along(p, d, y * size), side(d), x * size);
            let mut grain = placed(
                self.art.grit,
                q,
                h,
                a,
                0.28 + 0.16 * (1. + a.cos()),
                sat(4. * (1. - v)),
            );
            grain.flash = 0.16 + 0.39 * (a.sin() + 1.);
            f.pieces.push(grain);
        }
        if t > WHIRL_START && t < WHIRL_END && (t * 44.).floor() > ((t - dt) * 44.).floor() {
            self.spawn(Plough, p, d, 0.38)
        }
    }

    pub(super) fn lift(&self, f: &mut Fire, p: V, t: f32) {
        // Two curved currents take the shortest path up from take-off.
        // Cut the tail progressively so a moving jump doesn't drag a pillar.
        let u = sat(t / CYCLONE_DURATION);
        let out = sat((CYCLONE_DURATION - t) / 0.17);
        let launch = self.origin;
        let d = if len(self.axis) > 0.1 {
            self.axis
        } else {
            UNIT
        };
        let base = along(launch, sub(p, launch), 0.54 * u * u);
        let top = self.height + 10.;
        let count = ((len(sub(base, p)).hypot(top) / 9.).ceil() as usize).clamp(7, 18);
        for s in [-1., 1.] {
            let at = |q: f32| {
                let a = PI * q;
                let wave = 7. * (4.6 * q - 6. * t).sin();
                let x = s * (4. + 12. * a.sin() + 9. * q.powi(3) + wave);
                let y = s * 9. * (3.6 * q + 3. * t).sin();
                let center = along(base, sub(p, base), q * q * (2. - q));
                let center = along(along(center, side(d), x), d, y);
                point(center, 3. + q * (top - 3.))
            };
            for i in 0..count {
                let v = i as f32 / count as f32;
                let a = at(v);
                let b = at((i + 1) as f32 / count as f32);
                let alpha = out * sat((v - u * 0.8) * 4. + 0.7);
                if alpha < 0.03 {
                    continue;
                }
                let delta = [b[0] - a[0], b[1] - a[1]];
                let dz = b[2] - a[2];
                let scale = len(delta).hypot(dz) / 13.;
                let mut o = placed(
                    self.art.silk,
                    [a[0], a[1]],
                    a[2] - 3. * susuki::scene::SLICE_THICK * scale,
                    facing(delta),
                    scale,
                    alpha,
                );
                o.pitch = -dz.atan2(len(delta));
                o.tilt_at = 3.;
                f.pieces.push(o);
            }
            // Small flecks lift off the sides before the currents dissipate.
            for j in 0..9 {
                let v = (j as f32 / 9. + t * 1.72).fract();
                let [x, y, z] = at(v);
                let at = along([x, y], side(d), s * (5. + 13. * v));
                let mut o = placed(
                    self.art.grit,
                    at,
                    z,
                    0.,
                    0.27 + 0.21 * (j % 3) as f32,
                    out * (PI * v).sin(),
                );
                o.flash = 0.32;
                f.pieces.push(o)
            }
        }
        // One upward burst at takeoff opens into a split fan and falls away.
        if t < 0.42 {
            let q = t / 0.42;
            for n in 0..9 {
                let a = n as f32 * TAU / 9.;
                let at = along(launch, dir(a), 10. + 44. * q);
                let h = self.air_start + 8. + (1. + 0.27 * (3. * a).sin()) * 23. * (PI * q).sin()
                    - 22. * q;
                let mut o = placed(
                    self.art.plume,
                    at,
                    h,
                    a,
                    0.92 - 0.58 * q,
                    sat((1. - q) * 1.6),
                );
                o.pitch = 1.12 - 2.25 * q;
                o.tilt_at = 3.;
                f.pieces.push(o)
            }
        }
    }

    pub(super) fn focus_blade(&self, f: &mut Fire, p: V, t: f32) {
        let u = sat(t / FLURRY_LAUNCH);
        let d = self.axis;
        let tr = &self.tracks["flurry"];
        let tip = joint(p, 0., facing(d), tr.sockets[tr.frame(t, false)][2]);
        // Pull the grains in toward the sword once, then flash on release.
        let at = [tip[0], tip[1]];
        for j in 0..17 {
            let a = 2.4 * j as f32;
            let v = sat((u - 0.018 * j as f32) * 1.5);
            let start = along(p, dir(a), 50. + 13. * a.sin());
            let center = along(start, sub(at, start), v);
            let h = (5. + 7. * a.cos()) * (1. - v) + tip[2] * v + 20. * (PI * v).sin();
            f.piece(
                self.art.grit,
                point(center, h),
                a,
                0.51 - 0.27 * v,
                sat(7. * v),
            )
        }
        self.art
            .star(f, at, tip[2], facing(d), 0.16 + u.powi(3) * 1.22, u)
    }

    fn strike(&self, f: &mut Fire, center: V, axis: V, n: usize, t: f32) {
        let (p, d, slant) = slash_line(center, axis, n);
        let yaw = facing(d);
        let thrust = sat(t / GHOST_DASH);
        let at = along(p, d, FLURRY_RADIUS * (1.9 * thrust - 0.95));
        let swing = SWINGS[[0, 1, 0, 1, 2][n]];
        // One takeoff pose remains briefly at the rim. Movement and the
        // actual hit are staggered by the source montage's 70 ms lead.
        if t < 0.15 {
            self.echo(
                f,
                (swing, 0.07),
                along(p, d, -FLURRY_RADIUS * 0.95),
                yaw,
                0.36 * sat(1. - t / 0.15),
                false,
            );
        }
        if t < 0.23 {
            self.echo(
                f,
                (swing, 0.075 + 0.245 * thrust),
                at,
                yaw,
                0.97 * sat((0.23 - t) / 0.11),
                false,
            );
        }
        let since = t - GHOST_LEAD;
        if since < 0. {
            return;
        }
        let u = sat(since / if n == 4 { 0.32 } else { 0.19 });
        let alpha = sat((1. - u) * 1.8);
        let h = tempo::body(95.);
        let span = FLURRY_RADIUS * 2.7 / 199.;
        let power = if n == 4 { span * 1.52 } else { span };
        if n == 4 && since < 0.22 {
            let fade = (1. - since / 0.22).sqrt();
            for j in 0..4 {
                let (q, dir, pitch) = slash_line(center, axis, j);
                self.art
                    .line(f, point(q, h), facing(dir), pitch, span, 0.81 * fade);
            }
        }
        // A handful of chips carry the impulse past the tip. They follow
        // the slope of this cut instead of exploding all around the target.
        for i in 0..12 {
            let a = 2.4 * i as f32 + n as f32;
            let v = (18. + (79. + 24. * a.cos()) * u) * if i % 2 == 0 { 1. } else { -1. };
            let q = along(along(p, d, v * slant.cos()), side(d), u * 13. * a.cos());
            let z = h - v * slant.sin() + u * 22. * a.sin();
            if z > 0. {
                let mut chip = placed(self.art.grit, q, z, yaw, 0.39 + 0.18 * a.sin(), alpha);
                chip.flash = 0.7;
                f.pieces.push(chip);
            }
        }
        let size = power * (0.78 + 0.22 * sat(u * 7.));
        let offset = along(p, d, -12. * (1. - sat(u * 7.)));
        self.art.line(f, point(offset, h), yaw, slant, size, alpha);
        if n == 4 {
            self.art
                .line(f, point(p, h + 6.), yaw, -0.035, size * 0.94, alpha * 0.65);
        }
        if u < 0.46 {
            self.art
                .star(f, p, h, yaw, 1.07 * power, sat(1. - u * 2.15))
        }
    }
}

impl Art {
    pub(super) fn line(
        &self,
        f: &mut Fire,
        [x, y, z]: Point,
        yaw: f32,
        slant: f32,
        s: f32,
        alpha: f32,
    ) {
        let mut o = placed(
            self.rift,
            [x, y],
            z - 6. * susuki::scene::SLICE_THICK * s,
            yaw + PI * 0.5,
            s,
            alpha,
        );
        o.tilt_at = 6.;
        o.roll = slant;
        f.pieces.push(o)
    }
    fn star(&self, f: &mut Fire, p: V, z: f32, yaw: f32, s: f32, alpha: f32) {
        for turn in [yaw, yaw + PI * 0.5] {
            let mut o = placed(
                self.glint,
                p,
                z - 16. * susuki::scene::SLICE_THICK * s,
                turn,
                s,
                alpha,
            );
            o.tilt_at = 16.;
            o.roll = 0.18;
            f.pieces.push(o)
        }
    }
}
