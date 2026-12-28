//! The short anticipation layer uses the same successful-cast counters as
//! audio. Input, aim, shots and damage have no dependency on this layer.
//! No gameplay RNG is consumed, including when a predicted tick is replayed.
use super::*;

pub(crate) struct Trace {
    slots: [u32; 8],
    glass: u32,
    airborne: bool,
}

impl Field {
    pub(crate) fn action_counts(&self) -> [u32; 8] {
        match self.roster.hero() {
            Scorch => {
                let [q, e, r, b, c, dash, jump] = self.combat.skills.casts.map(|n| n as u32);
                [self.combat.counts.iter().sum(), b, c, q, e, r, dash, jump]
            }
            Kumbaba => self.ward.action_counts(),
            _ => self.roster.a.uses,
        }
    }

    pub(crate) fn cast_trace(&self) -> Trace {
        Trace {
            slots: self.action_counts(),
            glass: self.ward.harmony_cues().0,
            airborne: self.ward.action_detail().1,
        }
    }

    pub(crate) fn decorate_cast(&mut self, before: Trace, old: V) {
        if self.demo == "reel" {
            return;
        }
        let after = self.cast_trace();
        let a = &mut self.roster.a;
        for (slot, &count) in after.slots.iter().enumerate() {
            if count <= before.slots[slot] {
                continue;
            }
            // The stake, cross and three bottles have their own socket-timed
            // windups. A generic launch burst would precede the actual throw.
            if matches!(a.hero, Varek | Boran) {
                continue;
            }
            // Star Boy's trails and arcs are attached to the live cast.
            // Keep one short 3D glint on the source, without a second volley.
            if a.hero == StarBoy {
                let at = match slot {
                    L => continue, // Twin Pulse already alternates its two hands.
                    SHIFT if after.slots[JUMP] > before.slots[JUMP] => continue,
                    B => a.socket(2),
                    C => a.socket(1),
                    Q | E | R => a.socket(0),
                    JUMP if a.z < 5. => raise(a.feet(), 3.),
                    _ => a.chest(),
                };
                let spark = a.fx.obj("sun-spear", at, 0.54, a.yaw, WHITE, 0.84);
                a.fx.fade(spark, 0.065, [0.; 3], 0., 4., 0.097);
                continue;
            }
            let pattern = match (a.hero, slot) {
                (Kumbaba, L) if after.airborne => Pattern::Volley(3, 0.9),
                (Kumbaba, L) if self.ward.slash_step() == 2 => Pattern::Cut(5, 25., 114.),
                (Scorch, L) if self.combat.combo_step() == 2 => Pattern::Volley(4, 0.54),
                (Colossus, L) if self.roster.ice.punch_step() == 2 => Pattern::Scatter(5, 69., 82.),
                (Colossus, L) if a.last == "SKYFALL" => Pattern::Scatter(5, 95., -130.),
                _ => choreography(a.hero, slot),
            };
            let tint = if a.hero == Bekonto && matches!(slot, L | B | R) {
                self.roster.hunter.arrowhead().color()
            } else {
                WHITE
            };
            a.flourish(pattern, old, count, tint);
        }
        if a.hero == Kumbaba {
            if after.glass > before.glass {
                a.flourish(Pattern::Fold(9, 86., 56.), old, after.glass, WHITE);
            } else if after.airborne && !before.airborne && after.slots[JUMP] == before.slots[JUMP]
            {
                a.flourish(Pattern::Wake(2, 22., 31.), old, 0, WHITE);
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Pattern {
    // Muzzle flash fan, rising guard, inrush, push-off, spreading ground
    // debris, and successive marks along the attack vector.
    Volley(u32, f32),
    Halo(u32, f32, f32),
    Fold(u32, f32, f32),
    Wake(u32, f32, f32),
    Scatter(u32, f32, f32),
    Cut(u32, f32, f32),
}
fn choreography(hero: Hero, slot: usize) -> Pattern {
    use Pattern::*;
    // LMB, RMB, C, Q, E, R, Shift, Space. Avoid a common "big ring" for R.
    let moves = match hero {
        Ghoul => [
            Cut(3, 32., 85.), Halo(4, 37., 149.), Volley(2, 0.72), Fold(4, 36., 10.),
            Halo(6, 51., 244.), Fold(6, 74., 40.), Wake(3, 21., 40.), Scatter(3, 69., 38.),
        ],
        Varek | Boran => unreachable!("authored trails follow the animation"),
        WindDancer => [
            Volley(2, 0.38), Cut(3, 27., 88.), Fold(2, 42., 24.), Halo(3, 29., 41.),
            Scatter(3, 64., 68.), Fold(5, 67., 52.), Wake(2, 16., 83.), Halo(2, 20., 14.),
        ],
        Scorch => [
            Volley(2, 0.36),
            Volley(3, 0.97),
            Fold(6, 43., 64.),
            Halo(5, 24., 169.),
            Cut(3, 10., 50.),
            Halo(8, 41., 282.),
            Wake(4, 17., 82.),
            Scatter(5, 88., 34.),
        ],
        Kumbaba => [
            Cut(2, 24., 71.),
            Halo(4, 32., 103.),
            Scatter(4, 164., 24.),
            Cut(4, 4., 78.),
            Wake(3, 34., 30.),
            Volley(5, 1.48),
            Wake(3, 9., 67.),
            Halo(3, 34., 151.),
        ],
        Abaraku => [
            Fold(2, 30., 53.),
            Fold(4, 48., 34.),
            Fold(6, 101., 12.),
            Halo(4, 41., 61.),
            Wake(4, 32., 14.),
            Fold(9, 111., 94.),
            Wake(3, 41., -19.),
            Fold(4, 32., 4.),
        ],
        Colossus => [
            Volley(2, 1.20),
            Cut(3, 19., 101.),
            Fold(5, 53., 39.),
            Halo(6, 30., 104.),
            Scatter(7, 131., 74.),
            Cut(8, 3., 173.),
            Scatter(3, 90., 47.),
            Scatter(6, 115., 105.),
        ],
        Bekonto => [
            Volley(2, 0.54),
            Cut(3, 47., 29.),
            Scatter(4, 127., 93.),
            Volley(4, 1.11),
            Fold(3, 42., 5.),
            Halo(6, 29., 254.),
            Wake(3, 18., 89.),
            Scatter(3, 79., 49.),
        ],
        Saya => [
            Cut(3, 43., 19.),
            Volley(3, 0.64),
            Halo(6, 51., 15.),
            Wake(4, 25., 86.),
            Fold(4, 26., 9.),
            Cut(5, 58., 50.),
            Wake(3, 23., 28.),
            Scatter(4, 62., 82.),
        ],
        Elder => [
            Volley(2, 0.63),
            Fold(5, 38., 15.),
            Halo(4, 25., 46.),
            Volley(3, 0.83),
            Fold(4, 32., 9.),
            Scatter(9, 120., 91.),
            Wake(4, 29., 39.),
            Scatter(3, 75., 61.),
        ],
        StarBoy => [
            Volley(2, 0.76),
            Volley(4, 0.65),
            Cut(4, 32., 133.),
            Wake(4, 25., -24.),
            Halo(5, 37., 112.),
            Scatter(8, 193., 107.),
            Wake(3, 28., 26.),
            Halo(4, 25., 192.),
        ],
    };
    moves[slot]
}

impl Arena {
    fn flourish(&mut self, motion: Pattern, old: V, n: u32, tint: Tint) {
        use Pattern::*;
        let key = match self.hero {
            Scorch => "cinder",
            Kumbaba => "sirocco",
            Abaraku => "umbra-knot",
            Colossus => "ice-fork",
            Bekonto => "quill",
            StarBoy => "sun-spear",
            Elder => "grove-leaf",
            Saya => "saya-feather",
            Varek => "iron-1",
            Ghoul => "gh-talon",
            Boran => return,
            WindDancer => "wind-curl",
        };
        let hand = if n.is_multiple_of(2) { -1. } else { 1. };
        let facing_dir = polar(self.yaw);
        let right = side(facing_dir);
        let dir = if self.mv == O {
            facing_dir
        } else {
            dir(self.mv)
        };
        let count = match motion {
            Volley(c, _)
            | Halo(c, _, _)
            | Fold(c, _, _)
            | Wake(c, _, _)
            | Scatter(c, _, _)
            | Cut(c, _, _) => c,
        };
        // Drift on repeated attacks, but with repeatable rollback state.
        let phase = n as f32 * 2.39996;
        let size = self.scale.clamp(0.9, 1.5);
        for i in 0..count {
            let f = i as f32 / (count - 1).max(1) as f32;
            let x = f * 2. - 1.;
            let theta = self.yaw + phase + TAU * i as f32 / count as f32;
            let ray = polar(theta);
            let bias = (theta * 1.6).cos();
            let (origin, velocity, gravity, turn, spin, life) = match motion {
                Volley(_, span) => {
                    let v = polar(self.yaw + span * x * 0.68 + hand * 0.09);
                    let q = offset(offset(self.p, facing_dir, 25. * size), right, hand * 7.);
                    (
                        pt(q, self.z + (41. + 6. * bias) * size),
                        pt(mul(v, 142. + bias * 49.), 48. * x + 25.),
                        145.,
                        facing(v),
                        hand * 2.,
                        0.15 + f * 0.057,
                    )
                }
                Halo(_, radius, lift) => {
                    let q = offset(self.p, ray, radius * size);
                    let v = add(mul(side(ray), 83. * hand), mul(ray, -16.));
                    (
                        pt(q, self.z + (bias + 1.1) * 12.),
                        pt(v, lift + bias * 28.),
                        85.,
                        theta,
                        8. * hand,
                        0.32 + 0.07 * f,
                    )
                }
                Fold(_, radius, height) => {
                    let life = 0.22 + f * 0.065;
                    let p = offset(self.p, ray, radius * size);
                    let v = add(mul(ray, -radius * size / life), mul(side(ray), 47. * hand));
                    (
                        pt(p, self.z + (height + 12. * bias).max(1.)),
                        pt(v, 46.),
                        116.,
                        facing(v),
                        -5. * hand,
                        life,
                    )
                }
                Wake(_, height, up) => {
                    let q = offset(old, side(dir), 20. * x);
                    let v = add(mul(dir, -73. - bias * 16.), mul(side(dir), x * 46.));
                    (
                        pt(q, self.z + height + 6. * bias),
                        pt(v, up),
                        68.,
                        facing(dir),
                        hand * 3.1,
                        0.245 + f * 0.056,
                    )
                }
                Scatter(_, speed, up) => {
                    let p = offset(self.p, ray, 13. * size);
                    (
                        pt(p, self.z + 4.),
                        pt(mul(ray, speed + 21. * bias), up + 17. * bias),
                        up.max(0.) * 4.3,
                        theta,
                        hand * 4.8,
                        0.27 + f * 0.1,
                    )
                }
                Cut(_, height, rise) => {
                    let flank = if i.is_multiple_of(2) { hand } else { -hand };
                    let r = offset(self.p, facing_dir, 19. + f * count as f32 * 11.);
                    let q = offset(r, right, flank * (8. + 9. * f));
                    let v = add(mul(facing_dir, 49.), mul(right, flank * 72.));
                    (
                        pt(q, self.z + height),
                        pt(v, rise * (1.12 - f * 0.38)),
                        rise * 3.9,
                        self.yaw - flank * 0.67,
                        flank * 3.6,
                        0.21 + f * 0.082,
                    )
                }
            };
            let scale = (if count <= 2 {
                0.33
            } else if count < 5 {
                0.42
            } else {
                0.55
            }) * size
                * (1. + 0.17 * bias);
            let mut o = self.fx.obj(key, origin, scale, turn, tint, 0.94);
            o.pitch = (velocity[2] / 184.).clamp(-0.88, 1.14);
            self.fx.fade(o, 0.035, velocity, gravity, spin, life);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{art, start};

    #[test]
    fn short_lived_motifs_are_distinct_and_bounded() {
        let (mut scene, mut f) = start();
        let mut shapes = Vec::new();
        for hero in HEROES {
            f.select(&mut scene, art(), hero, true);
            if matches!(hero, Varek | Boran) {
                // Both rigs use hand-timed effects. None of their eight cast
                // edges may produce a duplicate generic launch burst.
                for slot in 0..8 {
                    let before = f.cast_trace();
                    f.roster.a.uses[slot] += 1;
                    f.decorate_cast(before, f.position);
                    f.combat.fire.pieces.clear();
                    f.roster.a.fx.flush(&mut f.combat.fire);
                    assert!(f.combat.fire.pieces.is_empty(), "{hero:?} slot {slot}");
                }
                continue;
            }
            let mut signatures = Vec::new();
            for slot in 0..8 {
                let pattern = choreography(hero, slot);
                assert!(!signatures.contains(&pattern));
                signatures.push(pattern);
                let a = &mut f.roster.a;
                let fire = &mut f.combat.fire;
                a.flourish(pattern, f.position, 1, WHITE);
                fire.pieces.clear();
                a.fx.flush(fire);
                assert!((2..=9).contains(&fire.pieces.len()));
                let id = fire.pieces[0].def;
                if slot == 0 {
                    assert!(!shapes.contains(&id));
                    shapes.push(id);
                }
                assert!(fire
                    .pieces
                    .iter()
                    .all(|p| p.def == id && p.alt.is_finite() && p.scale > 0.));
                for _ in 0..50 {
                    a.fx.tick();
                }
                fire.pieces.clear();
                a.fx.flush(fire);
                assert!(fire.pieces.is_empty());
            }
        }
    }
}
