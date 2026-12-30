//! Stacked pixel art, contact shadows, equipment and short-lived effects.
use super::*;
mod chapter;
mod crossing;
mod grove;
mod lands;

pub(super) fn showcase(i: usize) -> V {
    add(
        HOME,
        [
            (i % 4) as f32 * 206. - 309.,
            if i < 4 { -124. } else { 192. },
        ],
    )
}
impl Actor {
    fn pose(&self, clock: f32) -> usize {
        if !self.alive() || self.stagger > 0. {
            return 19;
        }
        if let Some(c) = self.cast {
            return 8 + (c.progress() * 7.95) as usize;
        }
        if self.strike_age < 0.43 {
            return 16 + ((self.strike_age / 0.43) * 8.).floor() as usize;
        }
        if self.walking {
            return (self.move_cycle.fract() * 8.) as usize;
        }
        24 + ((clock * 5. + self.zig + 10.) as usize % 4)
    }
}
/// All short-lived geometry uses real court coordinates. Only the final
/// pass applies the camera zoom and the engine's altitude projection.
struct ViewArt<'a> {
    scene: &'a mut Scene,
    assets: &'a Assets,
    game: &'a Run,
    clock: f32,
}
impl ViewArt<'_> {
    fn put(&mut self, mut o: Object) {
        if o.opacity < 0.012 || o.scale < 0.006 {
            return;
        }
        o.alt *= TILT.to_radians().cos();
        self.scene.objects.push(o);
    }
    fn volume(&self, id: &str, p: V, z: f32, size: f32, angle: f32, frame: usize) -> Object {
        Object {
            def: self
                .assets
                .def(id)
                .unwrap_or_else(|| panic!("missing volume {id}")),
            pos: p,
            alt: z,
            turn: angle,
            scale: size,
            speed: 0.,
            phase: (frame as f32 + 0.01) / 12.,
            motion: Motion::Free,
            roll: 0.0001,
            ..Default::default()
        }
    }
    fn prop(&mut self, id: &str, p: V, z: f32, size: f32, yaw: f32, alpha: f32) {
        let mut o = self.volume(id, p, z, size, yaw, 0);
        o.phase = self.clock + p[0] * 0.032;
        o.opacity = alpha;
        o.roll = 0.;
        self.put(o);
    }
    fn piece(&mut self, id: &str, loc: Point, scale: f32, angle: f32, col: Tint, a: f32) {
        self.put(self.game.f.roster.a.fx.obj(id, loc, scale, angle, col, a));
    }
    fn star(&mut self, p: V, z: f32, r: f32, c: Tint, a: f32) {
        self.piece("nova", pt(p, z - r), r / 27., self.clock * 2., c, a);
    }
    fn spark(&mut self, p: V, z: f32, r: f32, c: Tint, a: f32) {
        self.piece("orb", pt(p, z - r), r / 14., 0., c, a);
    }
    fn rim(&mut self, p: V, z: f32, r: f32, c: Tint, a: f32) {
        let (id, unit) = if r > 84. {
            ("rim", 104.)
        } else {
            ("ring", 50.)
        };
        self.piece(id, pt(p, z), r / unit, self.clock, c, a);
    }
    fn beam(&mut self, a: Point, b: Point, width: f32, col: Tint, alpha: f32) {
        let xyspan = sub(xy(b), xy(a));
        let height = b[2] - a[2];
        let length = len(xyspan).hypot(height);
        let (id, diam, h) = if width < 4. {
            ("ray", 2.5, 1.)
        } else {
            ("laser", 12., 4.)
        };
        let n = (length * diam / (100. * width.max(0.5)))
            .ceil()
            .clamp(1., 27.) as usize;
        if length < 0.1 {
            return;
        }
        let s = length / (n as f32 * 100.);
        for i in 0..n {
            let p = mix3(a, b, (i as f32 + 0.5) / n as f32);
            let mut o = self.game.f.roster.a.fx.obj(
                id,
                raise(p, -h * 1.51 * s),
                s * 1.045,
                facing(xyspan),
                col,
                alpha,
            );
            o.tilt_at = h;
            o.pitch = -height.atan2(len(xyspan));
            o.roll = 0.0001;
            self.put(o);
        }
    }
    fn lamp(&mut self, p: V, z: f32, r: f32, col: Tint, intensity: f32) {
        if self.scene.lights.len() >= 8 {
            return;
        }
        let aim = offset(p, polar(-self.game.f.angle), -z / TILT.to_radians().tan());
        self.scene.lights.push(Light {
            pos: aim,
            radius: r,
            colour: col.map(|v| v as f32 / 255.),
            strength: intensity,
        });
    }
    fn motes(&mut self, p: V, r: f32, z: f32, n: usize, col: Tint) {
        for j in 0..n {
            let u = (self.clock * 0.47 + j as f32 * 0.618).fract();
            let theta = j as f32 * 2.39 + u * 1.07;
            let at = offset(
                p,
                polar(theta),
                r * (0.5 + 0.5 * (j as f32 * 1.63).sin().abs()),
            );
            let size = if self.game.state == Screen::Select {
                0.87
            } else {
                1.7
            };
            self.spark(
                at,
                5. + z * u,
                size * (1.59 - u),
                col,
                0.86 * (PI * u).sin(),
            );
        }
    }
    fn environment(&mut self) {
        if self.game.state == Screen::Select {
            self.motes(HOME, 80., 85., 19, ORANGE);
            self.motes(HOME, 66., 61., 11, AQUA);
            for s in [-1., 1.] {
                let p = add(HOME, [s * 73., -55.]);
                self.prop(
                    if s < 0. {
                        "tg-lamp-tide"
                    } else {
                        "tg-lamp-sun"
                    },
                    p,
                    0.,
                    0.9,
                    0.,
                    1.,
                );
                self.star(p, 39., 12., if s < 0. { AQUA } else { SUN }, 0.55);
                self.lamp(p, 23., 77., if s < 0. { AQUA } else { ORANGE }, 0.96);
            }
            return;
        }
        if let Some(map) = road::get(self.game.stage) {
            self.road_environment(map);
            if self.game.fountain() {
                self.spring();
            }
            return;
        }
        let rear = add(HOME, [0., -EDGE - 19.]);
        self.prop("tg-old-gate", rear, 0., 1.24, 0., 1.);
        for s in [-1., 1.] {
            let side = if s < 0. { "tide" } else { "sun" };
            let flag = add(HOME, [s * (EDGE + 7.), -193.]);
            self.prop(&format!("tg-standard-{side}"), flag, 0., 1.09, -s * 0.7, 1.);
            self.prop("tg-bluebells", add(flag, [-s * 12., 17.]), 0., 0.93, 0., 1.);
            let light = add(HOME, [s * (EDGE + 7.), 163.]);
            self.prop(&format!("tg-lamp-{side}"), light, 0., 1.34, 0., 1.);
            self.prop("tg-ruin", add(light, [s * 15., 47.]), 0., 0.71, 0.48, 1.);
            self.motes(light, 26., 93., 7, if s < 0. { AQUA } else { SUN });
            self.lamp(light, 24., 142., if s < 0. { AQUA } else { ORANGE }, 1.06);
            let p = add(rear, [s * 122., 13.]);
            self.prop("tg-ruin", p, 0., 0.81, s * 0.43, 1.);
            self.prop(
                "tg-bluebells",
                add(p, [-s * 23., 18.]),
                0.,
                0.89,
                -s * 0.38,
                1.,
            );
        }
    }
    fn spring(&mut self) {
        let h = 54. + (self.clock * 3.2).sin() * 4.;
        self.prop("tg-spring-tide", WELL, 0., 1.19, 0., 1.);
        self.prop("tg-spring-water", WELL, 20., 1.19, 0., 1.);
        let mut cross = self.volume("tg-spring-cross", WELL, h, 1.12, -self.game.f.angle, 0);
        cross.tint = AQUA;
        self.put(cross);
        self.rim(WELL, 1.3, 59., AQUA, 0.85);
        self.star(WELL, h + 12., 24., AQUA, 0.43);
        self.lamp(WELL, 28., 144., AQUA, 1.3);
        self.motes(WELL, 59., 80., 18, AQUA);
        if self.game.state == Screen::Blessing {
            let p = self.game.f.position;
            let u = sat(self.game.time / 0.82);
            for i in 0..14 {
                let v = sat(1.59 * u - (i as f32) * 0.041);
                let a = tau_step(i, 14) + 2.5 * v;
                let loc = offset(mix(WELL, p, v), polar(a), 29. - 11. * v);
                self.spark(loc, 29. + 57. * (PI * v).sin(), 3.4, AQUA, 0.88);
                if i % 4 == 0 {
                    self.star(loc, 29. + 57. * (PI * v).sin(), 9., WHITE, 0.77);
                }
            }
            self.rim(p, 2. + 74. * u, 35., AQUA, 1. - u);
            self.motes(p, 31., 89., 14, AQUA);
        }
    }
    // Test the projected torso, not just ground distance. A leap above
    // Knell or a swing in front of it should leave the silhouette solid.
    fn blocking_hero(&self, p: V, z: f32, half: f32, top: f32) -> f32 {
        if self.game.state != Screen::Fight {
            return 1.;
        }
        let delta = sub(p, self.game.f.position);
        let forward = polar(-self.game.f.angle);
        let depth = dot(delta, forward);
        let across = dot(delta, side(forward)).abs();
        let torso = self.game.f.roster.height() + 44. - z + depth * TILT.to_radians().tan();
        let room = 1. - smooth((across - half * 0.78) / (half * 0.22 + 18.));
        let within = smooth((torso + 15.) / 32.) * (1. - smooth((torso - top + 24.) / 46.));
        let front = smooth((depth + half * 0.43) / (half * 0.54));
        1. - 0.77 * within * room * front
    }
    fn wrist_chain(
        &mut self,
        from: Point,
        to: Point,
        size: f32,
        gold: bool,
        alpha: f32,
        flight: Option<f32>,
    ) {
        let span = dist(xy(from), xy(to)).hypot(from[2] - to[2]);
        let links = (span / (16. * size).max(5.)).ceil().clamp(3., 28.) as usize;
        for j in 0..links {
            let u = (j as f32 + 0.5) / links as f32;
            let p = mix3(from, to, u);
            let h = p[2] - size * 23. * (u * PI).sin();
            let mut o = self.volume(
                "echo-link",
                xy(p),
                h,
                size * 1.06,
                facing(sub(xy(to), xy(from))),
                0,
            );
            o.roll = if j % 2 == 0 { 0.12 } else { 1.35 };
            o.pitch = (from[2] - to[2]).atan2(dist(xy(from), xy(to))) + 0.52 * (u * PI).cos();
            o.tint = if gold {
                [255, 226, 145]
            } else {
                [137, 145, 164]
            };
            if let Some(time) = flight {
                Self::scatter(&mut o, j, u, time);
            }
            // A chain that crosses the hero's face can obscure the
            // player even when the bell itself is clear. Only dim the
            // individual links that pass between player and camera.
            o.opacity = alpha * self.blocking_hero(o.pos, o.alt - 36., 18. * size, 60.);
            self.put(o);
        }
    }
    fn hands(&mut self, m: &Actor, frame: usize, base: f32, sz: f32, alpha: f32) {
        let stage = self.game.state != Screen::Gallery;
        let size = sz / m.kind.size();
        for sign in [-1., 1.] {
            let gold = stage && !m.broken && ((sign > 0.) == m.phase2);
            let mut at = add(m.p, [sign * 143. * size, 72. * size]);
            let mut high = base + 5. + 4. * (self.clock * 2.7 + sign).sin();
            let slam = (m.attacks % 4 == 1) == (sign > 0.);
            let mut tilt = 0.;
            if slam {
                if let Some(c) = m.cast.filter(|c| c.act == Palm) {
                    let u = c.progress();
                    at = mix(at, c.to, smooth(u * 1.39));
                    high += 101. * smooth(u * 1.8) * (1. - smooth((u - 0.8) * 5.));
                    tilt = -0.78 * (PI * u).sin();
                } else if let Some(c) = m.last.filter(|c| c.act == Palm && m.strike_age < 0.73) {
                    let u = smooth((m.strike_age - 0.17) / 0.56);
                    at = mix(c.to, at, u);
                    high = high * u + 41. * (PI * u).sin();
                }
            }
            let start = add(m.p, [sign * 42. * size, 6. * size]);
            let from = pt(start, base + 92. * size);
            let to = pt(at, high + 27. * size);
            if !m.broken || (sign > 0.) != m.phase2 {
                self.wrist_chain(from, to, size, gold, alpha, None);
            }
            let mut hand = self.volume("echo-palm", at, high, 1.44 * size, -sign * 0.29, frame);
            hand.pitch = tilt;
            hand.opacity = alpha * self.blocking_hero(at, high, 38. * size, 63. * size);
            hand.flash = m.hit * 2.1;
            self.put(hand);
            if gold && m.targetable() {
                let glow = 0.6 + 0.35 * (self.clock * 5.).sin();
                let mut o = self.volume("echo-link", m.link, 10., 1.47, self.clock * 0.75, 0);
                o.flash = 0.24 * glow;
                o.roll = 0.6;
                self.put(o);
                self.star(m.link, 19., 18., SUN, glow);
                self.motes(m.link, 19., 46., 5, SUN);
            }
        }
    }
    fn creature(&mut self, m: &Actor, i: Option<usize>, gallery_scale: f32) {
        let k = m.kind;
        let time = self.clock;
        let c = k.tint();
        let corpse = if !m.alive() {
            sat(m.death / if k.boss() { 0.87 } else { 0.47 })
        } else {
            0.
        };
        if corpse >= 1. {
            return;
        }
        let frame = m.pose(time);
        let emerge = smooth(1. - m.spawn / 0.68);
        let alpha = emerge * (1. - corpse * corpse);
        let sz = k.size()
            * gallery_scale
            * (if m.elite { 1.08 } else { 1. })
            * (0.51 + 0.49 * emerge)
            * (1. - corpse * 0.26);
        let feet = i.map_or(0., |j| self.game.f.roster.a.foes[j].z);
        let floating = if k == Moth {
            9. + (time * 6.3).sin() * 4.
        } else {
            0.
        };
        let z = feet + floating + m.lift() + 37. * (1. - emerge);
        let body = m.body();
        let mut model = self.volume(&format!("echo-{}", k.id()), body, z, sz, m.yaw, frame);
        model.opacity = if k == Bell {
            alpha * self.blocking_hero(body, z, 54., k.height())
        } else {
            alpha
        };
        model.flash = if corpse > 0. {
            (1. - corpse) * 0.81
        } else {
            sat(m.hit * 4.) * 0.83
        };
        if let Some(j) = i {
            let t = &self.game.f.roster.a.foes[j];
            if t.freeze > 0. {
                model.tint = [125, 209, 255];
                model.flash += 0.23;
            } else if t.chill > 0. {
                model.tint = [168, 209, 255];
            }
            if t.burn.signature() != 0 {
                self.motes(body, k.radius(), k.height() * 0.82, 7, ORANGE);
            }
            if t.net > 0. {
                self.rim(body, z + 4., k.radius() + 4., ICE, 0.89);
            }
        }
        if m.stagger > 0. {
            model.pitch = 0.28;
            model.roll = 0.11 * (time * 14.).sin();
            for j in 0..3 {
                let pos = offset(body, polar(time * 5. + tau_step(j, 3)), k.radius() * 0.72);
                self.star(pos, z + k.height() * 0.88, 6., SUN, 0.98);
            }
        }
        if corpse > 0. {
            model.pitch = 0.94 * smooth(corpse);
            model.roll = corpse * m.zig * 0.48;
        }
        if m.fly > 0. {
            model.roll = (1. - m.fly / m.launch) * TAU;
            model.tilt_at = 19.;
        }
        if k == Bell {
            self.hands(m, frame, z, sz, alpha);
        }
        let mut shadow = self.volume("tg-contact", body, 0.2, sz * (k.radius() / 20.), 0., 0);
        shadow.opacity = 0.6 * alpha;
        shadow.tint = [95, 85, 87];
        self.put(shadow);
        self.put(model);
        if m.elite && m.alive() {
            self.rim(body, 1.1, k.radius() + 9., SUN, 0.62);
            self.motes(body, k.radius() + 6., k.height(), 4, ORANGE);
        }
        if m.spawn > 0. {
            self.motes(body, k.radius() + 11., k.height(), 7, c);
        }
        if let Some(cast) = m.cast {
            let u = cast.progress();
            let at = offset(body, polar(m.yaw), k.radius());
            self.star(at, z + k.height() * 0.49, 5. + 10. * u, c, 0.36 + 0.48 * u);
            match cast.act {
                Seal => {
                    let dest = if cast.age < 1.2 { cast.from } else { cast.to };
                    self.motes(dest, 27., 59., 8, ORANGE);
                    for p in [cast.from, dest] {
                        self.rim(p, 3., 26., SUN, 0.94);
                        self.star(p, 9., 12., SUN, 0.69);
                    }
                }
                Kindle => {
                    for &j in m.reviving.iter().flatten() {
                        let at = self.game.monsters[j].p;
                        self.rim(at, 2., 23., SUN, 0.85);
                        self.beam(pt(body, 44.), pt(at, 7.), 1.8, ORANGE, 0.78);
                        let v = (cast.age / 0.8).fract();
                        let p = mix(body, at, v);
                        let h = 44. - v * 37. + (PI * v).sin() * 49.;
                        self.star(p, h, 16., SUN, 0.96);
                        self.spark(p, h, 5., WHITE, 1.);
                    }
                }
                Dive => {
                    for sign in [-1., 1.] {
                        let p = offset(cast.to, side(polar(m.yaw)), 21. * sign);
                        self.rim(p, 3., 21. - u * 8., LILAC, 0.8);
                        self.star(p, 9., 13., PINK, 0.74);
                    }
                }
                Clap => {
                    for s in [-1., 1.] {
                        let mid = mix(cast.from, cast.to, 0.5);
                        let p = offset(mid, towards(cast.from, cast.to), s * (226. - 154. * u));
                        self.star(p, 26., 14. + u * 9., ORANGE, 0.88);
                        self.beam(pt(p, 2.), pt(p, 39.), 3., SUN, 0.67);
                    }
                }
                Thread => {
                    for p in [cast.from, cast.to] {
                        self.prop("echo-needle", p, 0., 1., 0., 0.3 + 0.64 * u);
                        self.star(p, 22., 9., PINK, 0.92);
                    }
                }
                _ => {}
            }
        }
    }
    fn hazards(&mut self) {
        for d in &self.game.danger {
            match d.what {
                Hazard::Bolt { p, d, single, .. } => {
                    let hue = if single { PINK } else { SUN };
                    self.beam(pt(offset(p, d, -39.), 29.), pt(p, 29.), 3.8, hue, 0.94);
                    self.star(p, 29., 14., hue, 0.9);
                    self.spark(p, 29., 6., WHITE, 0.97);
                }
                Hazard::Thread { a, b, ttl, .. } => {
                    self.beam(pt(a, 14.), pt(b, 14.), 2., PINK, 0.96);
                    for p in [a, b] {
                        self.prop("echo-needle", p, 0., 1.07, 0., 1.);
                        self.star(p, 23., 11., PINK, 0.93);
                    }
                    self.spark(mix(a, b, (ttl * 1.6).fract()), 14., 4., WHITE, 0.95);
                }
                Hazard::Wave {
                    p, r, wait, speed, ..
                } => {
                    if wait > 0. {
                        continue;
                    }
                    self.rim(p, 4., r, SUN, 0.85);
                    for j in 0..14 {
                        let at = offset(p, polar(tau_step(j, 14) + 0.0008 * speed.signum() * r), r);
                        self.star(at, 6., 8., ORANGE, 0.86);
                    }
                }
            }
        }
        for o in &self.game.orbs {
            let z = 12. + (o.age * 5.).sin() * 4.;
            let orb = self.volume(
                "echo-heart",
                o.p,
                z,
                1.,
                self.clock * 1.7,
                (o.age * 12.) as usize % 8,
            );
            self.put(orb);
            self.rim(o.p, 1., 21., AQUA, 0.82);
            self.star(o.p, z + 13., 23., AQUA, 0.48);
            self.motes(o.p, 16., 45., 5, AQUA);
            self.lamp(o.p, z, 89., AQUA, 1.02);
        }
        for e in &self.game.fx {
            let t = sat(e.time / e.life);
            match e.shape {
                FlashShape::BrokenChain { bell, right } => self.shatter(e, t, bell, right),
                FlashShape::Toll => self.toll(e, t),
                FlashShape::Beam(other) => {
                    self.beam(
                        pt(e.p, 12.),
                        pt(other, 12.),
                        e.size * (1. - 0.75 * t),
                        e.col,
                        1. - t,
                    );
                    self.beam(
                        pt(e.p, 13.),
                        pt(other, 13.),
                        e.size * 0.43,
                        WHITE,
                        (1. - t) * 0.88,
                    );
                }
                FlashShape::Burst => {
                    let s = 0.28 + 0.73 * t.sqrt();
                    self.rim(e.p, 3., e.size * s, e.col, 1. - t);
                    self.star(e.p, 21., e.size * 0.46 * (1. - t), e.col, 0.93 * (1. - t));
                    for j in 0..6 {
                        let a = tau_step(j, 6) + e.p[0] * 0.03;
                        let p = offset(e.p, polar(a), s * e.size * 0.71);
                        let height = 8.
                            + (1. - t) * 19.
                            + (t * PI).sin() * e.size * (0.26 + 0.26 * (a * 2.6).sin());
                        self.spark(p, height, (1. - t) * 4.6, e.col, 1. - t);
                    }
                    if e.size > 60. {
                        self.lamp(e.p, 23., e.size * 1.61, e.col, 1. - t);
                    }
                }
            }
        }
    }
}
impl Run {
    pub(super) fn road_focus(&self) -> V {
        if self.overview {
            return HOME;
        }
        let p = self.f.position;
        if self.fountain() {
            return add(mix(WELL, p, 0.56), [0., -50.]);
        }
        let high = (self.f.roster.height() * 0.44).min(110.);
        // Look up the road on the south bank. Leave the wave and both
        // flanking enemies below the top HUD as they step into the room.
        let bias = if self.state == Screen::Clear {
            -105.
        } else {
            -50. - 134. * smooth((p[1] - HOME[1] + 35.) / 235.)
        };
        let relative = sub(
            offset(mix(HOME, p, 0.84), polar(-self.f.angle), bias - high),
            HOME,
        );
        add(
            HOME,
            [
                relative[0].clamp(-328., 328.),
                relative[1].clamp(-316., 297.),
            ],
        )
    }
    pub(super) fn paint(&mut self, scene: &mut Scene, assets: &Assets) {
        scene.objects.truncate(self.pool);
        scene.lights.clear();
        let [w, h] = self.size;
        let unit = (w / 960.).min(h / 540.).max(0.43);
        match self.state {
            Screen::Select => {
                self.zoom = 2.33 * unit;
                self.center = add(
                    HOME,
                    [
                        -0.257 * w / self.zoom,
                        -0.054 * h / (self.zoom * TILT.to_radians().sin()),
                    ],
                );
            }
            Screen::Gallery => {
                self.zoom = 1.09 * unit;
                self.center = HOME;
            }
            _ if road::get(self.stage).is_some() => {
                let focus = if self.overview {
                    0.
                } else if self.state == Screen::Fight {
                    smooth(self.round_time / 0.55)
                } else {
                    1.
                };
                let zoom = if matches!(self.stage, road::DANCER | road::KNELL) && !self.fountain() {
                    0.875
                } else {
                    0.965
                };
                let wide = if self.state == Screen::Landing {
                    0.621
                } else {
                    0.648
                };
                self.zoom = unit * (wide + (zoom - wide) * focus);
            }
            _ => {
                let actor = self.f.position;
                let zoom = if self.fountain() {
                    1.01
                } else if self.room().waves[0][0] == Bell {
                    0.82
                } else {
                    0.91
                };
                self.zoom = zoom * unit;
                let offset_y = (self.f.roster.height() * 0.44).min(110.);
                let mut focus = mix(HOME, actor, 0.69);
                if self.fountain() {
                    focus = mix(WELL, actor, 0.56);
                }
                let target = offset(focus, polar(-self.f.angle), -57. - offset_y);
                if !self.pause && !self.tab {
                    self.center = mix(self.center, target, 0.165);
                }
            }
        }
        self.f.court_zoom = self.zoom;
        self.f.paint(scene, assets);
        if self.state == Screen::Gallery {
            for o in &mut scene.objects {
                o.opacity = 0.;
            }
        }
        let mut render = ViewArt {
            game: self,
            assets,
            scene,
            clock: self.clock,
        };
        if self.state == Screen::Gallery {
            for (i, k) in BESTIARY.into_iter().enumerate() {
                let mut m = Actor::new(k, showcase(i), k.hp(), false, 0.);
                m.yaw = if i % 4 < 2 { -0.29 } else { 0.29 };
                m.spawn = 0.;
                m.move_cycle = self.time * 0.82 + i as f32 * 0.19;
                let u = (self.time * 1.2 + i as f32 * 0.06).rem_euclid(4.);
                m.walking = u > 2.9;
                if u > 1. && u < 2. {
                    let mut c = Cast::new(Slam, m.p, m.p, 1., false);
                    c.age = u - 1.;
                    m.begin(c);
                }
                if (2.0..2.45).contains(&u) {
                    m.strike_age = u - 2.;
                }
                render.rim(m.p, 1., 61., k.tint(), 0.69);
                render.creature(
                    &m,
                    None,
                    if k == Bell {
                        0.58
                    } else if k == Dancer {
                        1.05
                    } else {
                        1.4
                    },
                );
            }
        } else {
            render.environment();
            // The final guardian is already visible on the dial when
            // previewing its room. No combat slots or timers are armed.
            if self.stage == road::KNELL && self.state == Screen::Landing {
                let map = road::get(road::KNELL).unwrap();
                let p = map.spawn(0, 0, self.f.position, &[]);
                let mut guardian = Actor::new(Bell, p, Bell.hp(), false, 0.);
                guardian.spawn = 0.;
                guardian.link = map.link(p, false);
                render.creature(&guardian, None, 1.);
            }
            for (i, m) in self.monsters.iter().enumerate() {
                render.creature(m, Some(i), 1.);
            }
            render.hazards();
        }
        if self.hero() == Elder {
            let actors = std::iter::once((self.f.position, self.f.roster.height() + 44.))
                .chain(
                    self.monsters
                        .iter()
                        .filter(|m| m.targetable())
                        .map(|m| (m.p, m.kind.height() * 0.6)),
                )
                .collect::<Vec<_>>();
            self.f.reveal_grove(scene, assets, self.f.angle, &actors);
        }
        let center = app::whole(self.center);
        for o in &mut scene.objects {
            if o.opacity <= 0. {
                continue;
            }
            o.pos = mix(center, o.pos, self.zoom);
            o.scale *= self.zoom;
            o.alt *= self.zoom;
        }
        for l in &mut scene.lights {
            l.pos = mix(center, l.pos, self.zoom);
            l.radius *= self.zoom;
        }
    }
}
