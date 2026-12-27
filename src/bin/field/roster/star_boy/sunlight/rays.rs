//! Transfer sparks, the opening lock and the much heavier firing rays.
//! Short-lived flashes store world positions, never foe indices.
use super::*;

const SPAN: f32 = 0.245;
const NOVA_SPAN: f32 = 0.36;
const GOLDEN_ANGLE: f32 = 2.39996;

#[derive(Clone)]
enum Flash {
    Arrival,
    Kick { axis: V, size: f32 },
    Lift,
    Nova,
}
#[derive(Clone)]
pub(in crate::roster::star_boy) struct Flare {
    at: Point,
    age: f32,
    kind: Flash,
}

impl Flare {
    pub(in crate::roster::star_boy) fn arrival(at: Point) -> Self {
        Self {
            at,
            age: 0.,
            kind: Flash::Arrival,
        }
    }
    pub(in crate::roster::star_boy) fn kick(at: Point, axis: V, size: f32) -> Self {
        Self {
            at,
            age: 0.,
            kind: Flash::Kick { axis, size },
        }
    }
    pub(in crate::roster::star_boy) fn lift(at: Point) -> Self {
        Self {
            at,
            age: 0.,
            kind: Flash::Lift,
        }
    }
    pub(in crate::roster::star_boy) fn nova(at: Point) -> Self {
        Self {
            at,
            age: 0.,
            kind: Flash::Nova,
        }
    }
    fn span(&self) -> f32 {
        if matches!(self.kind, Flash::Nova) {
            NOVA_SPAN
        } else {
            SPAN
        }
    }
    pub(in crate::roster::star_boy) fn tick(&mut self) -> bool {
        self.age += STEP;
        self.age < self.span()
    }
}

impl Sunlight<'_> {
    pub(super) fn turn(&self, from: Point, to: Point) -> f32 {
        let v = sub(self.project(to), self.project(from));
        v[1].atan2(v[0])
    }

    // One winding pair per 108 texels, with soft joins to the next pair.
    // Subdivision also supplies a separate world depth at every midpoint.
    pub(super) fn ribbon(
        &mut self,
        from: Point,
        to: Point,
        width: f32,
        t: f32,
        alpha: f32,
        filled: f32,
    ) {
        let v = sub(self.project(to), self.project(from));
        let distance = len(v);
        if distance * filled * self.zoom < 1. || alpha <= 0.01 {
            return;
        }
        let spin = v[1].atan2(v[0]);
        let length = (width * 13.).max(63.);
        let count = (distance / length).round().clamp(1., 24.) as usize;
        let size = distance / (108. * count as f32);
        let frame = (t * 44.).round() as u32 % PHASES;
        for i in 0..count {
            // Clip the texture at the real tip. Stretching a growing
            // Lightpath across an integer tile count makes it pulse in
            // width and can put the last tile on the far side of cover.
            let left = if i == 0 { 10 } else { 0 };
            let right = (10. + (filled * count as f32 - i as f32) * 108.)
                .round()
                .clamp(0., 128.) as u16;
            if right <= left {
                break;
            }
            let middle = (left + right) as f32 * 0.5;
            let u = (i as f32 + (middle - 10.) / 108.) / count as f32;
            let at = mix3(from, to, u);
            let first = self.out.len();
            // A wide, continuous bank of lamps clips both filaments to
            // white. Keep the centre emissive and the edges additive.
            self.fleck(RIBBON + frame, at, size, spin, 0.63 * alpha);
            self.sprite(RIBBON + frame, at, size, spin, 0.37 * alpha);
            for tile in &mut self.out[first..] {
                tile.rect[0] += left;
                tile.rect[2] = right - left;
                tile.misc[0] = (middle - left as f32).round() as i16;
            }
        }
    }

    // A disconnected chain reads as a blink even between two concurrent
    // long-range casts. The rise is perpendicular to the actual transfer.
    pub(super) fn thread(&mut self, from: Point, to: Point, u: f32, alpha: f32) {
        let turn = self.turn(from, to);
        let rise = (to[2] - from[2]).abs() > dist(xy(from), xy(to));
        let (s, c) = self.rot;
        for i in 0..6 {
            let k = (i as f32 + 1.) / 7.;
            let wave = (k * PI).sin() * (9. + 5. * (k * TAU + u * PI).sin());
            let mut p = mix3(from, to, k);
            if rise {
                p = pt(offset(xy(p), [c, -s], wave * (k * 7. + u).sin()), p[2]);
            } else {
                p[2] += wave;
            }
            let pulse = 1. - smooth((k - u).abs() * 2.3);
            let f = (0.41 + 0.59 * pulse) * alpha;
            self.fleck(SHARD, p, 0.48 + 0.33 * pulse, turn + (0.5 - k) * 0.82, f);
            self.sprite(
                if i % 2 == 0 { GLINT } else { MOTE },
                p,
                0.44 + 0.32 * pulse,
                turn * 0.4,
                f,
            );
        }
    }

    // Detached light chips have different launch angles and heights.
    // They fade in place if camera or aim changes after the hit.
    pub(super) fn scatter(&mut self, p: Point, t: f32, radius: f32, n: usize, seed: f32) {
        let alpha = 1. - smooth(t);
        if alpha < 0.03 {
            return;
        }
        let step = if self.zoom < 0.45 { 2 } else { 1 };
        let progress = 1. - (1. - sat(t)).powi(3);
        for i in (0..n).step_by(step) {
            let theta = i as f32 * GOLDEN_ANGLE + seed;
            let r = radius * (0.78 + 0.28 * (theta * 1.72).sin());
            let travel = (0.22 + 0.78 * progress) * r;
            let h = p[2] + travel * (theta * 2.7).cos() * 0.71 + radius * (0.61 * t - 0.75 * t * t);
            let q = pt(offset(xy(p), polar(theta), travel), h.max(1.));
            let (kind, size) = match i % 5 {
                0 => (GLINT, 0.54),
                2 => (MOTE, 0.82),
                _ => (SHARD, 0.77),
            };
            self.fleck(
                kind,
                q,
                size * (1. - 0.45 * t),
                self.turn(p, q) + 0.35 * t,
                alpha * (0.48 + 0.52 * smooth(t * 5.)),
            );
        }
    }

    pub(super) fn flare(&mut self, f: &Flare) {
        let t = f.age / f.span();
        let p = f.at;
        let alpha = 1. - smooth(t);
        let grow = 1. - (1. - t).powi(3);
        match f.kind {
            Flash::Nova => {
                // A last, quieter set of fragments floats past the ring
                // after the bright core collapses. The hit stays put.
                self.scatter(p, t, 133., 16, 0.62);
                for i in 0..7 {
                    let angle = TAU * i as f32 / 7. + 0.34;
                    let r = (31. + 86. * grow) * (1. + 0.19 * (angle * 3.).cos());
                    let h = p[2] + t * (82. + 36. * (angle * 2.).sin()) - 106. * t * t;
                    let q = pt(offset(xy(p), polar(angle), r), h.max(3.));
                    let intensity = smooth(t * 4.) * (1. - smooth((t - 0.31) / 0.69));
                    self.sprite(GLINT, q, 0.61 - 0.22 * t, angle * 0.5 + t * 0.45, intensity);
                    self.fleck(SHARD, q, 0.87 - 0.79 * t, self.turn(p, q), intensity);
                }
            }
            Flash::Lift => {
                self.fleck(ORBIT, p, 0.21 + 0.55 * grow, 0., 0.85 * alpha);
                self.scatter(p, t, 35., 7, 0.65);
            }
            Flash::Arrival => {
                self.sprite(GLINT, p, 1.27 * (1. - t), 0.08 + 0.34 * t, alpha);
                self.fleck(ORBIT, p, 0.41 + 0.61 * grow, 0.28 - 3.2 * t, alpha);
                self.fleck(ORBIT, p, 0.38 + 0.45 * grow, -0.78 + 2.4 * t, 0.8 * alpha);
                self.scatter(p, t, 50., 10, 0.3);
            }
            Flash::Kick { axis, size } => {
                let turn = self.turn(p, pt(offset(xy(p), axis, 40.), p[2]));
                self.sprite(GLINT, p, 1.31 * size * (1. - t), turn + 0.2, 0.9 * alpha);
                self.fleck(HAZE, p, 1.1 * size, turn, 0.46 * alpha);
                for i in 0..2 {
                    let k = i as f32;
                    let q = pt(offset(xy(p), axis, (5. + 16. * k) * grow), p[2]);
                    self.fleck(
                        LENS,
                        q,
                        (0.34 + grow * (1.16 - 0.42 * k)) * size,
                        turn + PI * 0.5,
                        alpha * (0.89 - k * 0.27),
                    );
                }
                self.fleck(
                    ARC,
                    p,
                    (0.28 + 1.02 * grow) * size,
                    turn + 0.77 * t,
                    0.84 * alpha,
                );
                self.scatter(p, t, 65. * size, 12, turn);
            }
        }
    }

    pub(super) fn beam(&mut self, b: &Beam) {
        let t = sat(1. - b.life / BEAM_LIFE);
        let alpha = 1. - smooth(t);
        let turn = self.turn(b.from, b.to);
        let (start, end) = (b.from, b.to);
        match b.ray {
            Ray::Transfer => {
                self.thread(start, end, smooth(t * 1.9), alpha);
                self.sprite(GLINT, end, 1.06 * (1. - t), -0.32 + t, alpha);
                self.fleck(ARC, end, 0.52 + 0.59 * t, t + 0.5, alpha * 0.78);
            }
            Ray::Lock => {
                self.ribbon(start, end, 5.3, t * BEAM_LIFE, 0.89 * alpha, 1.);
                self.sprite(GLINT, start, 0.86 * (1. - t), -0.14 + t, alpha);
                // The opener can miss or be parried. Only a live lock
                // gets a target mark, and only the actual blow gets a nova.
                self.sprite(GLINT, end, 0.82 * (1. - t), turn + 0.37, alpha);
            }
            Ray::Cannon | Ray::Finale => {
                let finisher = b.ray == Ray::Finale;
                let scale = b.width / 25.;
                let grow = 1. - (1. - t).powi(3);
                let flash = 1. - smooth(t / 0.43);
                let width = if finisher { 22. } else { b.width * 0.54 };
                self.ribbon(start, end, width, t * BEAM_LIFE, alpha, 1.);
                // Two pressure waves run from the boot towards the contact.
                for k in [0., 0.26] {
                    let u = (grow * 1.08 + k).min(1.);
                    let q = mix3(start, end, u);
                    self.fleck(
                        LENS,
                        q,
                        (0.58 + 0.48 * scale.min(1.25)) * (1. - k),
                        turn + PI * 0.5,
                        alpha * (1. - smooth((u - 0.86) / 0.14)),
                    );
                }
                self.sprite(GLINT, start, 1.1 * scale * (1. - t), turn, 0.84 * alpha);
                self.fleck(
                    CORONA,
                    start,
                    (0.42 + 0.28 * t) * scale,
                    -0.41 * t,
                    0.82 * alpha,
                );
                self.fleck(SUNLET, end, (0.31 + 0.37 * flash) * scale, t, alpha);
                self.sprite(
                    GLINT,
                    end,
                    (0.91 + 0.5 * scale) * (1. - t),
                    0.14 - t * 0.38,
                    0.84 * alpha,
                );
                self.fleck(HAZE, end, 1.45 * scale, turn, 0.39 * alpha);
                self.fleck(
                    CORONA,
                    end,
                    (0.55 + 0.85 * grow) * scale,
                    turn + 0.37 * t,
                    0.83 * alpha,
                );
                self.fleck(ARC, end, (0.83 + 1.31 * grow) * scale, turn - t, alpha);
                if finisher {
                    self.fleck(GLINT, end, 2.18 * flash, turn + 0.81, 0.68 * flash);
                    self.fleck(ORBIT, end, 1.1 + 1.68 * grow, -0.1 - 0.5 * t, 0.86 * alpha);
                } else {
                    self.scatter(end, t, 73. * scale, 15, turn);
                }
            }
        }
    }
}
