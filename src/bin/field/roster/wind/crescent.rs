//! Air Crescent. A single press commits the backhand and its direction.
use super::*;

#[cfg(test)]
mod tests;

pub(in crate::roster) const DAMAGE: f32 = 28.;
const DRAW: u8 = 9;
const RELEASE: u8 = 15;
const SWING: u8 = 54;
pub(in crate::roster) const COOLDOWN: f32 = 3.;
pub(in crate::roster) const WINDUP: f32 = (DRAW + RELEASE) as f32 * STEP;
const SPEED: f32 = 1060.;
const ENTRIES: [[&str; 2]; 4] = [
    ["wind-draw", "wind-draw-upper"],
    ["wind-draw-cross", "wind-draw-cross-upper"],
    ["wind-draw-high", "wind-draw-high-upper"],
    ["wind-draw-low", "wind-draw-low-upper"],
];

#[derive(Clone, Copy)]
struct Cast {
    entry: usize,
    frame: u8,
    yaw: f32,
}

#[derive(Clone, Default)]
pub(super) struct Crescent {
    cast: Option<Cast>,
    // The wave expires before the next cooldown.
    wave: Option<Wave>,
}

impl Crescent {
    pub(super) fn cancel(&mut self) {
        self.cast = None;
    }

    pub(super) fn fly(&mut self, a: &mut Arena, surface: &mut Surface) {
        if let Some(w) = &mut self.wave {
            if !w.advance(a, surface, SPEED * STEP) {
                self.wave = None;
            }
        }
    }
}

impl Dancer {
    // Buffer one press through a combo, spin or Air Wave. Lock the aim
    // immediately, even if the wand is still finishing the previous stroke.
    pub(super) fn air_crescent(&mut self, a: &mut Arena, busy: bool) -> bool {
        if a.want(B) && self.crescent.cast.is_none() {
            let extended = self.age.is_some() || self.follow_up > 0 || self.returning > RETURN / 2;
            self.crescent.cast = Some(Cast {
                entry: if extended {
                    (self.beat + 1) % BEATS.len()
                } else {
                    0
                },
                frame: 0,
                yaw: facing(a.aim),
            });
        }
        let Some(cast) = &mut self.crescent.cast else {
            return false;
        };
        if busy {
            // Another pose can cover the draw or cancel spent recovery.
            if cast.frame > DRAW + RELEASE {
                self.crescent.cancel();
            } else if cast.frame < DRAW {
                cast.frame += 1;
            }
            return false;
        }
        if self.age.is_some() {
            return false;
        }
        if cast.frame <= DRAW {
            self.tip = None;
            self.buffer = 0;
            self.follow_up = 0;
            self.returning = 0;
        }
        a.yaw = cast.yaw;
        a.walk(
            if cast.frame <= DRAW + RELEASE {
                0.78
            } else {
                1.
            },
            false,
        );
        let upper = usize::from(a.split_cast());
        let tick = cast.frame;
        cast.frame += 1;
        if tick < DRAW {
            a.set(ENTRIES[cast.entry][upper], tick as f32 / DRAW as f32);
            return true;
        }
        let frame = tick - DRAW;
        a.set(
            ["wind-cleave", "wind-cleave-upper"][upper],
            frame as f32 / SWING as f32,
        );
        let tip = a.socket(6);
        wand_trail(a, &mut self.tip, tip, (4..=32).contains(&frame));
        if frame == RELEASE {
            a.start(B, COOLDOWN, "AIR CRESCENT");
            a.fx.flash(tip, 30., BLOOM);
            let d = polar(cast.yaw);
            let mut w = Wave::new(a.p, d);
            let reach = dot(sub(xy(tip), a.p), d).max(0.);
            if w.advance(a, &mut self.surface, reach) {
                self.crescent.wave = Some(w);
            }
        }
        if frame + BUFFER >= SWING && a.buttons.tap[L] {
            self.buffer = BUFFER;
        }
        if frame + 1 == SWING {
            self.crescent.cancel();
        }
        true
    }
}

// Geometry matches the pink blade in art/wind/crescent.mjs. The two
// trailing points arrive later than the centre. The hollow is safe.
const HALF_WIDTH: f32 = 240.;
const STEPS: usize = 64;
#[derive(Clone)]
struct Wave {
    origin: V,
    axis: V,
    distance: f32,
    hit: HitMask,
    age: u16,
}

impl Wave {
    fn new(origin: V, axis: V) -> Self {
        Self {
            origin,
            axis,
            distance: 0.,
            hit: 0,
            age: 0,
        }
    }
    fn scale(&self) -> f32 {
        smooth(self.distance / 155.)
    }
    fn at(&self, t: f32, scale: f32) -> V {
        let lag = 70. * t * t + 26. * t.powi(6);
        let p = offset(self.origin, self.axis, self.distance - lag * scale);
        offset(p, side(self.axis), t * HALF_WIDTH * scale)
    }

    fn advance(&mut self, a: &mut Arena, surface: &mut Surface, travel: f32) -> bool {
        let end = (self.distance + travel).min(tempo::RANGED_REACH);
        // Sweep the growing blade in short steps so both tips stop on thin
        // cover. Resolve terrain first and damage each crossed body once.
        while self.distance < end {
            self.distance = (self.distance + 4.).min(end);
            let scale = self.scale();
            let radius = 4. + 6. * scale;
            let z = [HEIGHT - radius, HEIGHT + radius];
            let head = self.at(0., scale);
            let front: [V; STEPS + 1] =
                std::array::from_fn(|i| self.at(2. * i as f32 / STEPS as f32 - 1., scale));
            let extent = dist(head, front[0]) + radius;
            if a.walls.depth(head, extent, z) > 0. {
                if let Some(&p) = front.iter().find(|&&p| a.walls.depth(p, radius, z) > 0.) {
                    surface.burst(p, HitSound::Normal);
                    self.break_at(a, p);
                    return false;
                }
            }
            for i in 0..a.foes.len() {
                let f = &a.foes[i];
                if self.hit & (1 << i) != 0 || f.hidden || f.z > z[1] || f.body(66.)[2] < z[0] {
                    continue;
                }
                let reach = radius + 15.;
                if dist(head, f.p) > extent + 15.
                    || !front
                        .windows(2)
                        .any(|pair| near_segment(pair[0], pair[1], f.p) <= reach)
                    || !a.clear(self.origin, f.p)
                {
                    continue;
                }
                if a.deflections.intercept(i, DAMAGE, head) {
                    return false;
                }
                let impact = pt(f.p, HEIGHT);
                self.hit |= 1 << i;
                a.strike(i, DAMAGE, ROSE, Strike::touch(self.axis));
                a.fx.flash(impact, 15., BLOOM);
                a.fx.burst(impact, 7, PEARL, 130.);
            }
        }
        if self.distance >= tempo::RANGED_REACH {
            self.break_at(a, self.at(0., self.scale()));
            return false;
        }
        self.draw(a);
        self.age += 1;
        true
    }

    fn draw(&self, a: &mut Arena) {
        let scale = self.scale();
        let head = self.at(0., scale);
        let yaw = facing(self.axis);
        let base = pt(head, HEIGHT - 14. * susuki::scene::SLICE_THICK * scale);
        let mut wave = a.fx.obj("wind-crescent", base, scale, yaw, WHITE, 1.);
        let phase = self.age as f32 * STEP;
        wave.phase = phase;
        wave.speed = 0.;
        a.fx.still.push(wave);
        a.fx.glow(pt(head, HEIGHT), ROSE, scale);
        // Let the trailing air unfurl only once the blade clears the wrist.
        let length = scale * smooth((self.distance - 75.) / 112.);
        if length < 0.05 {
            return;
        }
        for sign in [-1., 1.] {
            let angle = yaw + sign * 0.17;
            let wing = self.at(0.82 * sign, scale);
            let p = offset(wing, polar(angle), -53. * length);
            let base = pt(p, HEIGHT - 5. * susuki::scene::SLICE_THICK * length);
            let mut stream = a.fx.obj("wind-stream", base, length, angle, WHITE, 0.68);
            stream.phase = phase + if sign > 0. { 0.125 } else { 0. };
            stream.speed = 0.;
            a.fx.still.push(stream);
        }
    }

    fn break_at(&self, a: &mut Arena, p: V) {
        let scale = self.scale();
        for t in [-0.85, -0.45, 0., 0.45, 0.85] {
            let at = pt(self.at(t, scale), HEIGHT);
            let o = a.fx.obj(
                "wind-bloom",
                at,
                0.83 * scale,
                facing(self.axis),
                WHITE,
                0.9,
            );
            a.fx.fade(
                o,
                0.31 * scale,
                pt(mul(side(self.axis), t * 120.), 45.),
                0.,
                t * 11.,
                0.18,
            );
        }
        a.fx.flash(pt(p, HEIGHT), 13., ROSE);
    }
}
