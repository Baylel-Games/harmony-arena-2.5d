use super::*;
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Kind {
    Hit,
    Punch,
    Blast,
    Eruption,
    Voice,
    Summon,
    Dust,
    Fizzle,
}
#[derive(Clone, Copy)]
pub(crate) struct Burst {
    pub pos: V,
    pub z: f32,
    pub age: f32,
    pub kind: Kind,
}
impl Burst {
    pub(crate) fn new(pos: V, z: f32, kind: Kind) -> Self {
        Self {
            pos,
            z,
            age: 0.,
            kind,
        }
    }
    pub(crate) fn light(&self) -> [f32; 4] {
        // A full hit flash would hide the face during every exhalation.
        let gain = if self.kind == Kind::Voice { 0.24 } else { 1. };
        [
            self.pos[0],
            self.pos[1],
            self.z,
            gain * (1. - smooth(0., 0.23, self.age)),
        ]
    }
    pub(crate) fn kick(&self) -> f32 {
        let strength = match self.kind {
            Kind::Dust | Kind::Fizzle => 0.,
            Kind::Hit => 2.1,
            Kind::Voice => 1.3,
            Kind::Summon => 1.8,
            _ => 3.2,
        };
        strength * (1. - smooth(0., 0.18, self.age))
    }
}
pub(crate) fn particle(
    sc: &mut Scene,
    a: &Assets,
    name: &str,
    pos: V,
    z: f32,
    yaw: f32,
    scale: f32,
    tint: [u8; 3],
    alpha: f32,
) {
    sc.objects.push(Object {
        def: a.def(name).unwrap(),
        pos,
        turn: yaw,
        alt: z,
        scale: scale.max(0.001),
        tint,
        opacity: alpha.clamp(0., 1.),
        motion: Motion::Free,
        ..Default::default()
    })
}
const ICE: [u8; 3] = [148, 255, 245];
const MINT: [u8; 3] = [51, 227, 201];
const IRIS: [u8; 3] = [141, 95, 255];
const WHITE: [u8; 3] = [255; 3];
fn at(p: V, theta: f32, radius: f32) -> V {
    add(p, mul(dir(theta), radius))
}
fn mote(sc: &mut Scene, a: &Assets, p: V, z: f32, size: f32, tint: [u8; 3], alpha: f32) {
    if alpha > 0.04 && size > 0.12 {
        particle(sc, a, "fx-mote", p, z - 3. * size, 0., size, tint, alpha)
    }
}
// Connect samples of the actual limb trajectory. Stop sampling at impact
// so a returning arm cannot draw a second strike.
pub(crate) fn trail(
    sc: &mut Scene,
    a: &Assets,
    t: f32,
    start: f32,
    end: f32,
    mark: impl Fn(f32) -> [f32; 3],
) {
    const LIFE: f32 = 0.135;
    if !(start..end + LIFE).contains(&t) {
        return;
    }
    let top = t.min(end);
    let mut last = mark(top);
    for j in 1..=6 {
        let when = (top - LIFE * j as f32 / 6.).max(start);
        let next = mark(when);
        let age = (t - when) / LIFE;
        if age >= 1. {
            break;
        }
        let alpha = 1. - smooth(0., 1., age);
        rake::filament(
            sc,
            a,
            last,
            next,
            age > 0.64,
            if j < 3 { ICE } else { IRIS },
            alpha * 0.85,
        );
        last = next;
        if when == start {
            break;
        }
    }
}

impl Burst {
    fn draw(&self, sc: &mut Scene, a: &Assets) {
        let age = self.age;
        let seed = self.pos[0] * 2.2 + self.pos[1] * 1.3;
        let (life, radius, count) = match self.kind {
            Kind::Dust => (0.31, 23., 6),
            Kind::Hit => (0.36, 56., 15),
            Kind::Summon => (0.64, 55., 18),
            Kind::Punch => (0.44, 77., 19),
            Kind::Voice => (0.48, WAIL_RADIUS, 23),
            Kind::Blast => (0.49, 57., 15),
            Kind::Fizzle => (0.31, 19., 4),
            Kind::Eruption => (0.51, 67., 17),
        };
        let t = age / life;
        if t >= 1. {
            return;
        }
        let opacity = 1. - smooth(0.16, 1., t);
        let travel = 1. - (1. - t).powi(3);
        // Death Wail stays anchored even when Ghoul starts moving again.
        let p = self.pos;
        if self.kind == Kind::Voice {
            for j in 0..2 {
                let d = t - j as f32 * 0.093;
                if d <= 0. {
                    continue;
                }
                let r = 0.15 + 2.28 * d * (WAIL_RADIUS / 180.);
                particle(
                    sc,
                    a,
                    "gh-echo",
                    p,
                    self.z * (1. - d) + 21. * d + 9. * j as f32,
                    d * 1.1,
                    r,
                    if j == 0 { ICE } else { IRIS },
                    opacity * 0.84,
                );
            }
        } else if matches!(self.kind, Kind::Hit | Kind::Punch | Kind::Blast) {
            let s = (1. - smooth(0.12, 0.5, t)) * radius / 55.;
            if s > 0.03 {
                particle(
                    sc,
                    a,
                    "fx-nova",
                    p,
                    self.z - 27. * s,
                    seed + t,
                    s,
                    ICE,
                    opacity,
                )
            }
            if self.kind == Kind::Blast {
                particle(
                    sc,
                    a,
                    "fx-shade",
                    p,
                    1.,
                    seed,
                    1.14 * travel,
                    WHITE,
                    0.83 * opacity,
                );
            }
        }
        if !matches!(
            self.kind,
            Kind::Fizzle | Kind::Hit | Kind::Voice | Kind::Dust
        ) {
            particle(
                sc,
                a,
                "fx-ring",
                p,
                2.,
                0.,
                (travel + 0.12) * radius / 50.,
                MINT,
                opacity * 0.84,
            );
            particle(
                sc,
                a,
                "fx-sweep",
                p,
                6.,
                seed + 4. * t,
                travel * radius / 54.,
                IRIS,
                opacity * 0.88,
            )
        }
        for j in 0..count {
            let f = j as f32;
            let theta = seed + f * 2.39996;
            let m = (f * 0.38197 + 0.5).fract();
            let r = if self.kind == Kind::Voice {
                radius * t
            } else {
                radius * (0.2 + 0.8 * m) * travel
            };
            let height = match self.kind {
                Kind::Voice => self.z * (1. - t) + t * 10. + 21. * (f * 3.1).cos(),
                Kind::Fizzle => 9. + t * 55.,
                Kind::Eruption | Kind::Summon => 6. + (47. + 51. * m) * t,
                Kind::Dust => self.z + 34. * t * (1. - t),
                _ => self.z + (m * 2. - 0.65) * radius * t * 1.9 - 74. * t * t,
            };
            if height < 0. {
                continue;
            }
            let q = at(p, theta, r);
            let tint = if j % 4 == 0 {
                IRIS
            } else if j % 3 == 0 {
                MINT
            } else {
                ICE
            };
            if self.kind == Kind::Dust {
                mote(
                    sc,
                    a,
                    q,
                    height,
                    0.6 + m * 0.5,
                    [145, 134, 176],
                    0.57 * opacity,
                );
            } else if j % 3 == 1 && t < 0.7 && !matches!(self.kind, Kind::Voice | Kind::Fizzle) {
                particle(
                    sc,
                    a,
                    "fx-dart",
                    q,
                    height,
                    theta,
                    0.32 + 0.39 * m,
                    tint,
                    opacity,
                );
                let o = sc.objects.last_mut().unwrap();
                o.pitch = -0.95 * m + 1.6 * t;
                o.roll = 0.0001;
            } else {
                mote(sc, a, q, height, 0.28 + m * 0.62, tint, opacity)
            }
        }
    }
}
// Normalized to the gameplay delay. The seal warns at full radius, then
// the outer talons erupt once. Only caught units keep the inner claws.
pub(crate) fn grasp(sc: &mut Scene, a: &Assets, center: V, radius: f32, phase: f32) {
    let windup = phase.min(1.);
    let impact = smooth(1., 1.10, phase) * (1. - smooth(1.25, 2.45, phase));
    let fade = 1. - smooth(1.1, 2.72, phase);
    particle(sc, a, "fx-seal", center, 1.2, -windup * 1.2, 0.96 - windup * 0.56, IRIS, 0.76 * fade);
    for j in 0..8 {
        let angle = j as f32 * TAU / 8. + PI / 8.;
        let edge = at(center, angle, radius - 9.);
        let claw = at(center, angle, radius - 12. - 19. * impact);
        if impact > 0.01 {
            particle(sc, a, "gh-talon", claw, -39. * (1. - impact), angle + PI, 0.70, WHITE, impact);
            sc.objects.last_mut().unwrap().roll = 0.0001;
        }
        let glow = 0.4 + windup * 0.6;
        particle(sc, a, "gh-flame", edge, 0., angle, 0.61 * glow, WHITE, fade);
        let inward = at(center, angle + (1.-windup)*0.45, (radius-16.) * (1.-windup));
        mote(sc, a, inward, 4. + impact * 20., 0.72, ICE, fade);
    }
}

pub(crate) fn target(
    sc: &mut Scene,
    a: &Assets,
    q: V,
    root: f32,
    stun: f32,
    marked: bool,
    now: f32,
) {
    if root > 0. {
        let grip = smooth(0., 0.24, root) * (1. - smooth(0.85, 1.15, root));
        for j in 0..5 {
            let theta = TAU * j as f32 / 5. + 0.24;
            particle(
                sc,
                a,
                "gh-talon",
                at(q, theta, 25. + 8. * (1. - grip)),
                -42. * (1. - grip),
                theta + PI,
                0.65,
                WHITE,
                grip,
            );
            sc.objects.last_mut().unwrap().roll = 0.0001;
        }
        particle(sc, a, "fx-sweep", q, 17., now * 4., 0.58, MINT, grip)
    }
    if stun > 0. {
        for j in 0..3 {
            let theta = j as f32 * TAU / 3. + now * 4.;
            let q = at(q, theta, 19.);
            particle(
                sc,
                a,
                "fx-nova",
                q,
                87. + 3. * theta.cos(),
                theta,
                0.27,
                [255, 209, 111],
                1.,
            );
        }
    }
    if marked {
        particle(sc, a, "fx-seal", q, 0.6, now, 0.78, IRIS, 0.82);
        particle(
            sc,
            a,
            "fx-dart",
            q,
            107. + (now * 6.).cos() * 2.,
            now,
            0.63,
            MINT,
            1.,
        );
        sc.objects.last_mut().unwrap().pitch = PI / 2.;
    }
}

impl Visuals<'_> {
    pub(crate) fn effects(&self, sc: &mut Scene, a: &Assets) {
        let p = self.pos;
        let t = self.elapsed;
        let now = self.time;
        self.rake(sc, a);
        let (clip, u, lo, z, yaw) = self.pose;
        let bone = |index| self.socket.joint(clip, u, lo, index, p, z, yaw);
        let power = if matches!(self.action, 6 | 9) {
            smooth(0., 0.55, t) * (1. - smooth(LENGTH[self.action] - 0.38, LENGTH[self.action], t))
        } else {
            0.
        };
        // Call sweeps up, Hunt points one claw and Grasp strikes down.
        let mut stroke = |finger, start, end| {
            trail(sc, a, t, start, end, |when| {
                self.socket
                    .joint(clip, when / LENGTH[self.action], false, finger, p, z, yaw)
            });
        };
        match self.action {
            3 => stroke(2, 0.16, 0.4),
            4 => stroke(1, 0.09, 0.27),
            SWARM => stroke(1, 0.06, 0.24),
            5 => {
                stroke(1, 0.30, 0.45);
                stroke(2, 0.30, 0.45);
            }
            _ => {}
        }
        let shadow = self.shadow;
        let stride = self.stride;
        // Curls of dark flame trail from the crest and both wrists. Separate motion
        // periods prevent a visible reset when the underlying breathing clip loops.
        if shadow < 1. {
            for i in [3, 4, 6] {
                let [x, y, h] = bone(i);
                let phase = now * 4.2 + i as f32 * 1.89;
                let r = if i == 6 { 0.85 } else { 0.49 };
                let q = at([x, y], yaw + PI, if i == 6 { 11. } else { 1. });
                for j in 0..2 {
                    let f = phase + j as f32 * 2.7;
                    let size = (r + power * 0.49) * (1. + f.sin() * 0.16);
                    let spot = at(q, f * 0.32, 4.);
                    particle(
                        sc,
                        a,
                        "gh-flame",
                        spot,
                        h + if i == 6 { 1. } else { 4. },
                        f * 0.64,
                        size,
                        WHITE,
                        (1. - shadow) * (0.85 - j as f32 * 0.17),
                    );
                    let o = sc.objects.last_mut().unwrap();
                    // Air drag bends the flames away from travel, in world
                    // space. Keep the bases fixed to the posed wrist/crest.
                    o.pitch = f.cos() * 0.31 - stride * 0.81 * (yaw - o.turn).cos();
                    o.roll = 0.36 * f.sin() + stride * 0.81 * (yaw - o.turn).sin();
                }
            }
            // Eye glints fixed to the skull through turns, pitch and jaw extension.
            let [x, y, h] = bone(0);
            for side in [-1., 1.] {
                let q = at(at([x, y], yaw, 0.6), yaw + PI * 0.5, side * 1.95);
                mote(sc, a, q, h + 0.65, 0.47 + 0.13 * power, ICE, 1. - shadow);
            }
        }
        for j in 0..19 {
            let f = j as f32;
            let rise = (now * (0.6 + (0.419 * f).fract() * 0.69) + f * 0.618).fract();
            let theta = f * 2.4 + now * 0.95 + rise * 0.73;
            let r = 22. + 12. * (f * 3.59).sin() + 19. * rise + power * 18.;
            let q = at(p, theta, r);
            let h = (1. - shadow * 0.81) * rise * (54. + 21. * (f * 1.41).cos() + power * 61.);
            let strength = (PI * rise).sin();
            mote(
                sc,
                a,
                q,
                h,
                0.22 + 0.34 * strength,
                if j % 3 == 0 { MINT } else { IRIS },
                strength * 0.85,
            )
        }
        if self.action == 3 || self.action == 7 {
            let at_call = self.action == 3;
            let center = if at_call { self.summon } else { p };
            let s = if at_call {
                t
            } else if t < 0.24 {
                0.24 - t
            } else {
                t - 1.24
            };
            if s >= 0. && s < 0.72 {
                for i in 0..10 {
                    let spin = TAU * (s * 0.46 + i as f32 / 10.);
                    let opacity = 1. - smooth(0.27, 0.72, s);
                    let scale = (0.45 + 0.8 * smooth(0., 0.26, s)) * opacity;
                    particle(
                        sc,
                        a,
                        "gh-flame",
                        at(center, spin, 34. + 5. * (spin * 3.).sin()),
                        0.,
                        spin,
                        scale,
                        WHITE,
                        opacity,
                    )
                }
            }
        }
        if self.action == 5 {
            let grow = smooth(0.29, 0.47, t) * (1. - smooth(0.56, 0.82, t));
            let diff = sub(self.goal, p);
            for i in 0..12 {
                let f = i as f32 / 12.;
                let q = add(p, mul(diff, f));
                let dt = t - 0.034 * i as f32;
                if !(0.0..0.32).contains(&dt) {
                    continue;
                }
                let pulse = (PI * dt / 0.32).sin();
                particle(
                    sc,
                    a,
                    "gh-flame",
                    q,
                    1.,
                    self.yaw,
                    0.81 * pulse,
                    WHITE,
                    pulse,
                );
            }
            if grow > 0.01 {
                for j in 0..7 {
                    let theta = TAU * j as f32 / 7.;
                    particle(
                        sc,
                        a,
                        "gh-talon",
                        at(self.goal, theta, 57.),
                        -54. * (1. - grow),
                        theta + PI,
                        0.88,
                        WHITE,
                        grow,
                    );
                    sc.objects.last_mut().unwrap().pitch = -0.21 + 0.59 * smooth(0.42, 0.69, t)
                }
            }
        }
        if self.action == 6 {
            // Each arm leaves a curved wake that loses height as it ages.
            for finger in [1, 2] {
                let tip = |when| {
                    let (h, angle) = swarm_transform(self.yaw, when);
                    self.socket
                        .joint(clip, when / LENGTH[6], false, finger, p, h, angle)
                };
                trail(sc, a, t, 0.24, 1.97, tip);
                for j in 0..19 {
                    let f = j as f32 / 19.;
                    let past = t - 0.34 * f;
                    if past < 0.16 {
                        break;
                    }
                    let [x, y, altitude] = tip(past);
                    let h = altitude * (1. - f * f);
                    let q = add([x, y], mul(unit(sub([x, y], p)), f * 47.));
                    mote(
                        sc,
                        a,
                        q,
                        h,
                        (1. - f * 0.68) * power,
                        if j % 3 == 0 { ICE } else { IRIS },
                        power,
                    );
                }
            }
            for j in 1..=4 {
                let past = t - 0.036 * j as f32;
                if past <= 0.26 {
                    continue;
                }
                let (h, angle) = swarm_transform(self.yaw, past);
                actor(sc, a, clip, past / LENGTH[6], false, p, h, angle);
                let ghost = sc.objects.last_mut().unwrap();
                ghost.tint = if j < 3 { MINT } else { IRIS };
                ghost.opacity = power * (0.41 - 0.08 * j as f32)
            }
        }
        if self.action == 9 {
            let [x, y, h] = bone(5);
            let center = [x, y];
            let pulse = (TAU * (t - 0.6) / 0.4125).cos();
            // The mouth stays visible between the two pressure fronts.
            // Inhaled motes converge on it before the first exhalation.
            if t < 0.62 {
                for i in 0..32 {
                    let f = i as f32;
                    let v = ((t + 0.013 * f) * 1.95).fract();
                    let q = at(center, f * 2.4 - t * 3., 121. * (1. - v));
                    mote(
                        sc,
                        a,
                        q,
                        h * v + (12. * (f * 3.).sin() + 10.) * (1. - v),
                        0.69,
                        ICE,
                        (v * PI).sin(),
                    );
                }
            } else {
                for i in 0..12 {
                    let theta = TAU * i as f32 / 12. + t * 0.78;
                    let q = at(p, theta, WAIL_RADIUS - 23. + 10. * pulse);
                    particle(
                        sc,
                        a,
                        "gh-flame",
                        q,
                        0.,
                        theta,
                        (0.57 + 0.21 * pulse) * power,
                        WHITE,
                        power * 0.84,
                    );
                }
            }
        }
        for e in self.fx {
            e.draw(sc, a)
        }
    }
}
