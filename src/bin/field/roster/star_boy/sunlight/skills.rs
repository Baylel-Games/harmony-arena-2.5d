//! Live poses and charged effects. Nothing here advances the simulation.
use super::*;

impl Sunlight<'_> {
    pub(super) fn casts(&mut self, light: &Light, a: &Arena) {
        if let Some((age, emitted)) = light.barrage {
            self.barrage(light, a, age, emitted);
        }
        if let Some(w) = &light.warp {
            self.flicker(w);
        }
        if let Some(p) = &light.path {
            self.path(a, p);
        }
        if let Some(c) = light.cannon.as_ref().filter(|c| !c.fired) {
            let level = c.level as f32;
            let ramp = smooth(c.time / 0.18);
            let power = level / (CANNON_DAMAGE.len() - 1) as f32;
            let surge = if c.level > 0 {
                1. - smooth((c.time - level * CHARGE_STEP) / 0.17)
            } else {
                0.
            };
            let q = a.socket(2);
            let alpha = if light.warp.is_some() { a.alpha } else { 1. };
            self.charge(
                q,
                (0.44 + 0.57 * power + 0.15 * surge) * ramp,
                c.time,
                alpha,
            );
            // A stable count even during the firing pose. Each glint
            // matches one of the four earned damage upgrades.
            for i in 0..c.level {
                let angle = c.time * 1.52 + i as f32 * PI * 0.5;
                let r = 21. + 17. * power;
                let (s, c) = self.rot;
                let at = pt(
                    offset(xy(q), [c, -s], r * angle.cos()),
                    (q[2] + 0.65 * r * angle.sin()).max(2.),
                );
                self.fleck(GLINT, at, 0.48, 0.19, alpha);
            }
        }
        if let Some(s) = &light.volley {
            self.volley(a, s);
        }
        if let Some(s) = &light.divine {
            self.divine(a, s);
        }
    }

    fn gather(&mut self, p: Point, u: f32, power: f32) {
        let scale = 0.18 + smooth(u) * power;
        self.sprite(GLINT, p, scale, -0.75 * (1. - u), smooth(u * 3.));
        self.fleck(ARC, p, (1. - 0.66 * u) * power, 1.8 * u, (PI * u).sin());
        for i in 0..5 {
            let t = i as f32 * TAU / 5. + 0.8 * u;
            let r = (43. - 38. * smooth(u)) * power;
            let q = pt(
                offset(xy(p), polar(t), r),
                p[2] + r * (2.1 * t).cos() * 0.72,
            );
            self.fleck(SHARD, q, 0.49 * power, self.turn(q, p), (PI * u).sin());
        }
    }

    fn barrage(&mut self, light: &Light, a: &Arena, age: f32, emitted: usize) {
        let hand = a.socket(0);
        if age < 0.33 {
            self.gather(hand, age / 0.33, 0.86);
        }
        // Keep the five pairs separated along the camera's right axis,
        // even in profile. The crown is cosmetic. Every pearl peels away
        // and converges on the original, cover-checked emission point.
        let (s, c) = self.rot;
        let right = [c, -s];
        let quiet = light.divine.is_some() || light.path.is_some();
        let dim = if quiet { 0.75 } else { 1. };
        let body = a.chest();
        let mut centre = body;
        if let Some(w) = &light.warp {
            let delay = if w.up { 0.051 } else { 0. };
            centre = raise(mix3(w.from, w.to, smooth((w.age - delay) / TRANSFER)), 47.);
        }
        // On a low viewport the vertical blink can take the crown above
        // the frame. Fan the waiting lights out around the shoulders,
        // without changing camera fit, aim, or an already emitted shot.
        let top = self.cam.view[1] * 0.5 / self.zoom.max(0.01) + self.project(centre)[1];
        let room = (top - 15.) / self.rise.max(0.1);
        let drop = (81. - room).clamp(0., 84.);
        let spread = 22. * smooth(drop / 44.);
        for i in emitted..BARRAGE_COUNT {
            let pair = (i / 2) as f32;
            let sign = if i.is_multiple_of(2) { 1. } else { -1. };
            let open = smooth((age - 0.065 - (4. - pair) * 0.023) / 0.164);
            if open == 0. {
                continue;
            }
            let time_left = launch_time(i) - age;
            let ready = 1. - smooth(time_left / 0.119);
            let phase = a.time * 3.9 + i as f32 * 2.4;
            let angle = 0.035 + pair * 0.334;
            let radius = 78. + 1.42 * phase.cos();
            let flank = offset(xy(centre), right, sign * (radius * angle.cos() + spread));
            let high = (centre[2] + radius * angle.sin() + 1.58 * phase.sin() - drop).max(4.);
            let mut p = mix3(raise(centre, 23.), pt(flank, high), open);
            if ready > 0. {
                let muzzle = Light::muzzle(a, light.orbit(a, i));
                // Barrage pauses through a transfer. Its almost-ready
                // pearl stays with the crown until the clock resumes.
                let launch = std::array::from_fn(|j| muzzle[j] + (centre[j] - body[j]));
                p = mix3(p, launch, 1. - smooth(time_left / 0.087));
                let spark = mix3(p, launch, 0.7);
                self.fleck(
                    SHARD,
                    spark,
                    0.51,
                    self.turn(p, launch),
                    0.86 * (PI * ready).sin(),
                );
            }
            let size = (0.255 + 0.012 * phase.cos() + 0.133 * ready) * open;
            let alpha = dim * open;
            self.sprite(SUNLET, p, size, phase * 0.41, 0.88 * alpha);
            self.fleck(ORBIT, p, size * 0.94, sign * phase * 0.64, 0.89 * alpha);
            self.fleck(
                ORBIT,
                p,
                size * 0.79,
                -sign * phase * 0.77 + 0.65,
                alpha * 0.74,
            );
            let glint = 0.54 * smooth((phase.cos() - 0.15) / 0.85);
            self.fleck(
                GLINT,
                p,
                0.42 + 0.26 * ready,
                phase * 0.09,
                alpha * glint.max(ready),
            );
        }
    }

    fn flicker(&mut self, w: &Warp) {
        let u = smooth(w.age / TRANSFER);
        let fade = 1. - smooth((w.age - TRANSFER) / 0.08);
        let start = raise(w.from, 43.);
        let end = raise(w.to, 43.);
        self.thread(start, end, u, fade);
        self.sprite(GLINT, start, 0.64 + 0.73 * fade, 0.49 * u, fade);
        self.fleck(ORBIT, start, 0.94 - 0.42 * u, 0.3 - 1.6 * u, fade);
        self.fleck(ORBIT, start, 0.68, 1.52 + 1.67 * u, fade);
        self.scatter(start, w.age / 0.18, 43., 8, 0.8);
        if w.age < TRANSFER {
            self.gather(end, u, 1.06);
        }
    }

    fn path(&mut self, a: &Arena, p: &Path) {
        if p.first <= 0. {
            self.gather(a.socket(0), p.age / PATH_WINDUP, 1.03);
            return;
        }
        let travel = p.distance();
        let (first, next) = p.tips(travel);
        let at = if travel <= p.first { first } else { next };
        let elapsed = (travel - p.first - p.second) / PATH_SPEED;
        let alpha = 1. - smooth(elapsed / 0.12);
        self.ribbon(p.origin, p.knee, 8.4, p.age, alpha, sat(travel / p.first));
        if travel > p.first {
            self.ribbon(
                p.knee,
                p.end,
                8.4,
                p.age,
                alpha,
                sat((travel - p.first) / p.second.max(0.01)),
            );
            let rebound = sat((travel - p.first) / (PATH_SPEED * 0.183));
            self.sprite(
                GLINT,
                p.knee,
                1.25 - 0.71 * rebound,
                0.26 + rebound * 0.28,
                alpha,
            );
            self.fleck(ARC, p.knee, 0.31 + rebound, 0.6 + rebound, 1. - rebound);
            self.scatter(p.knee, rebound, 47., 9, 0.2);
        }
        // The small following star must go around the corner as well.
        let lag = (travel - PATH_SPEED * 0.056).max(0.);
        let (left, right) = p.tips(lag);
        let echo = if lag <= p.first { left } else { right };
        self.sprite(GLINT, echo, 0.78, 0.48, 0.84 * alpha);
        self.sprite(GLINT, at, 1.56, 0.18 * (p.age * 16.).cos(), alpha);
        self.fleck(ORBIT, at, 0.69, p.age * 8., 0.92 * alpha);
        self.fleck(HAZE, at, 1.16, 0., 0.38 * alpha);
        for i in 0..10 {
            let age = (p.age * 5.2 + i as f32 / 10.).fract();
            let gap = age * 0.17 * PATH_SPEED;
            if gap > travel {
                continue;
            }
            let (left, right) = p.tips(travel - gap);
            let q = if travel - gap <= p.first { left } else { right };
            let angle = (p.age * 5.2 - age) * 2.39996 + i as f32 * 1.52;
            let r = 9. + 22. * age;
            let dust = pt(
                offset(xy(q), polar(angle), r),
                (q[2] + r * (angle * 2.7).cos()).max(2.),
            );
            self.fleck(
                if i % 3 == 0 { GLINT } else { SHARD },
                dust,
                0.47,
                self.turn(q, at),
                alpha * (1. - age),
            );
        }
    }

    fn charge(&mut self, q: Point, size: f32, t: f32, alpha: f32) {
        let energy = size * (1. + 0.041 * (t * 13.).sin());
        self.fleck(HAZE, q, 1.27 * size, t, 0.42 * alpha);
        self.fleck(SUNLET, q, energy * 0.8, t * 1.7, alpha);
        self.sprite(GLINT, q, energy * 1.23, 0.27 * (t * 3.).cos(), 0.76 * alpha);
        for dir in [-1., 1.] {
            self.fleck(
                ORBIT,
                q,
                energy * (0.74 + dir * 0.063),
                dir * (t * 2.7 + 0.71),
                alpha,
            );
        }
        let n = if self.zoom < 0.45 { 6 } else { 12 };
        for i in 0..n {
            let u = (t * 1.64 + i as f32 / n as f32).fract();
            let angle = i as f32 * 2.39996 + 1.33 * u + t * 0.48;
            let r = size * (12. + 63. * (1. - u));
            let hue = if i % 3 == 0 { GLINT } else { SHARD };
            let p = pt(
                offset(xy(q), polar(angle), r),
                (q[2] + r * (2.45 * angle).sin()).max(2.),
            );
            self.fleck(
                hue,
                p,
                0.23 + 0.26 * size,
                self.turn(p, q),
                alpha * (PI * u).sin(),
            );
        }
    }

    fn mark(&mut self, at: Point, age: f32, alpha: f32) {
        let spin = 0.32 + age * 2.8;
        self.fleck(ARC, at, 0.64, spin, 0.82 * alpha);
        self.fleck(ARC, at, 0.51, -spin, 0.52 * alpha);
        self.fleck(GLINT, raise(at, 17.), 0.46, 0.22, alpha);
    }

    fn slash(&mut self, q: Point, at: Point, phase: f32, spin: f32, size: f32) {
        let t = sat(phase);
        let light = smooth(t * 3.4) * (1. - smooth((phase - 0.85) / 0.48));
        if light < 0.01 {
            return;
        }
        let angle = spin + 1.9 * (t - 0.8);
        self.sprite(SLASH, at, size, angle, light);
        self.fleck(SLASH, at, size * 0.82, angle - 0.25, light * 0.64);
        self.sprite(GLINT, q, 0.92 * size, 0.2 + phase * 0.48, light);
        self.fleck(ORBIT, q, 0.51 * size, angle, light);
        for k in 0..5 {
            let a = angle - 0.37 * k as f32;
            let (s, c) = self.rot;
            let r = size * (47. + (k * 5) as f32 * 0.6);
            let p = pt(
                offset(xy(at), [c, -s], r * a.cos()),
                (at[2] - r * a.sin()).max(2.),
            );
            self.fleck(
                if k % 2 == 0 { SHARD } else { GLINT },
                p,
                0.48,
                a + PI * 0.5,
                light,
            );
        }
    }

    fn volley(&mut self, a: &Arena, s: &Assault) {
        if s.age < VOLLEY_RELEASE {
            self.gather(a.socket(1), s.age / VOLLEY_RELEASE, 0.96);
        }
        let Some(foe) = s
            .target
            .and_then(|i| a.foes.get(i))
            .filter(|f| f.p != duel::ABSENT && !f.hidden)
        else {
            return;
        };
        let at = foe.body(39.);
        if !s.hit {
            self.mark(at, s.age, smooth((s.age - VOLLEY_RELEASE) / 0.069));
        }
        if s.age >= VOLLEY_TRANSFER {
            let phase = (s.age - VOLLEY_TRANSFER) / (VOLLEY_HIT - VOLLEY_TRANSFER);
            let axis = self.turn(a.chest(), pt(offset(a.p, s.axis, 60.), a.chest()[2]));
            self.slash(
                a.socket(2),
                mix3(a.chest(), at, 0.43),
                phase,
                axis + 0.72,
                1.13,
            );
        }
    }

    fn divine(&mut self, a: &Arena, s: &Assault) {
        if s.age < DIVINE_RELEASE {
            self.gather(a.socket(0), s.age / DIVINE_RELEASE, 1.03);
        }
        let Some(foe) = s
            .target
            .and_then(|i| a.foes.get(i))
            .filter(|f| f.p != duel::ABSENT && !f.hidden)
        else {
            return;
        };
        let at = foe.body(39.);
        let frames = s.age * 60.;
        let power = smooth((frames - DIVINE[3].0) / (DIVINE[3].1 - DIVINE[3].0));
        let fade = 1. - smooth((s.age - 2.) / 0.33);
        if !s.hit {
            self.mark(at, s.age, 0.76);
        }
        // Four lights around the existing world-space seal. Leave the
        // centre clear so both the victim and the attacker's pose read.
        for k in 0..4 {
            let angle = -s.age * 2.4 + k as f32 * PI * 0.5;
            let p = pt(offset(xy(at), polar(angle), 51. + power * 23.), 4.);
            self.sprite(GLINT, p, 0.41 + 0.27 * power, angle, fade * 0.84);
        }
        for (j, (start, contact)) in DIVINE.into_iter().enumerate() {
            let u = (frames - start) / (contact - start);
            if j < 3 && (0. ..1.33).contains(&u) {
                let angle = self.turn(a.chest(), at) + [-0.86, 0.19, 1.02][j];
                self.slash(a.socket(2 + j % 2), at, u, angle, 1.17 + 0.1 * j as f32);
            } else if j == 3 && (0. ..1.).contains(&u) {
                self.charge(a.socket(2), 0.41 + 0.89 * power, u * 0.83, 1.);
            }
        }
    }
}
