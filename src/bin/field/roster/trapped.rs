//! Held actors use the same world-space palm as the simulation. Each joint
//! is solved from the fixed-step clock, including after a rollback.
use super::*;
use susuki::scene::{tilted_point, SLICE_THICK};

pub(super) const DUMMY_GRIP: f32 = 33.;

pub(super) fn grips_height(hero: Hero, scale: f32) -> f32 {
    let chest = match hero {
        Colossus | Boran => 72.,
        Abaraku => 62.,
        Ghoul => 39.,
        _ => 54.,
    };
    chest * scale
}

// Angles around the model's own axes. Resolve the rotating attachment
// before projecting height, exactly as Susuki does for its tilted slabs.
#[derive(Clone, Copy)]
struct Bend {
    yaw: f32,
    pitch: f32,
    roll: f32,
}

impl Bend {
    fn rotate(self, v: Point, scale: f32) -> Point {
        let [x, y, z] = tilted_point(v, self.pitch, self.roll);
        let front = polar(self.yaw);
        pt(
            add(mul(side(front), x * scale), mul(front, y * scale)),
            z * scale,
        )
    }

    fn from(self, local: Point, anchor: Point, world: Point, scale: f32) -> Point {
        let offset = self.rotate(std::array::from_fn(|i| local[i] - anchor[i]), scale);
        std::array::from_fn(|i| world[i] + offset[i])
    }

    fn bind(self, o: &mut Object, joint: Point, world: Point, rise: f32) {
        let offset = self.rotate([joint[0], joint[1], 0.], o.scale);
        o.turn = self.yaw;
        o.pitch = self.pitch;
        o.roll = self.roll;
        o.tilt_at = joint[2] / SLICE_THICK;
        o.pos = sub(xy(world), xy(offset));
        o.alt = (world[2] - offset[2] - joint[2] * o.scale) * rise;
    }
}

struct Struggle {
    chest: Bend,
    head: Bend,
    legs: Bend,
    strain: f32,
    kick: f32,
}

impl Struggle {
    fn at(g: Carried) -> Self {
        let t = g.age;
        let pulse = |start: f32, peak: f32, end: f32| {
            smooth((t - start) / (peak - start)) * smooth((end - t) / (end - peak))
        };
        // The hand stops the sternum first. The head snaps back, then
        // folds down. A short recoil precedes the two attempts to break free.
        let catch = pulse(0., 0.076, 0.21);
        let snap = pulse(0.026, 0.117, 0.29);
        let lift = smooth(t / 0.22);
        let wind = smooth(g.windup);
        let whip = smooth((g.windup - 0.58) / 0.42);
        let loose = 1. - wind;
        let left = pulse(0.145, 0.272, 0.525);
        let right = pulse(0.388, 0.546, 0.727);
        let heave = pulse(0.657, 0.761, 0.982);
        let twist = (left - right + 0.71 * heave) * loose;
        let trailing = (pulse(0.216, 0.345, 0.58) - pulse(0.47, 0.632, 0.79)
            + 0.65 * pulse(0.70, 0.851, 1.07))
            * loose;
        let back = g.yaw + PI;
        let chest = Bend {
            yaw: back - 0.22 * catch + 0.38 * twist - 0.41 * wind + 0.36 * whip,
            pitch: -0.07 - 0.29 * catch + 0.16 * twist.abs() - 0.31 * wind + 0.21 * whip,
            roll: 0.13 * catch - 0.23 * twist + 0.19 * wind,
        };
        let head = Bend {
            yaw: chest.yaw - 0.19 * trailing + 0.12 * snap,
            pitch: chest.pitch - 0.22 * snap + 0.15 * lift - 0.18 * whip,
            roll: chest.roll + 0.12 * trailing - 0.08 * snap,
        };
        let legs = Bend {
            yaw: back + 0.22 * trailing - 0.25 * wind,
            pitch: -0.11 - 0.44 * snap + 0.28 * trailing - 0.46 * wind + 0.87 * whip,
            roll: -0.26 * catch + 0.28 * trailing - 0.14 * wind,
        };
        // A hesitant tuck, two unequal scissor kicks and a late extension.
        // Never derive a running loop from distance travelled by the captor.
        let kick = 0.19
            + 0.17 * smooth(t / 0.24)
            + 0.45 * smooth((t - 0.177) / 0.22)
            + 0.54 * smooth((t - 0.43) / 0.178)
            + 0.34 * smooth((t - 0.704) / 0.21);
        let strain = sat(0.41 * catch + left + 0.85 * right + 0.93 * heave);
        Self {
            chest,
            head,
            legs,
            strain: strain * loose + wind * 0.76,
            kick: (kick + 0.18 * whip).fract(),
        }
    }
}

fn layer(height: f32) -> u16 {
    (height / SLICE_THICK).round() as u16
}

struct Rig {
    upper: Object,
    lower: Object,
    hip: Point,
    belt: Point,
    neck: Point,
    palm: Option<Point>,
}

impl Rig {
    fn sample(a: &Arena, assets: &Assets, motion: &Struggle, original: &Object) -> Self {
        let (strain, kick) = (motion.strain, motion.kick);
        let clock = |id, u| a.fx.pose(id, u, [0.; 3], 0., a.scale);
        let mark = |id, u, i| a.fx.socket(id, u, [0.; 3], 0., 1., i);
        // Long, low arms cross the belt on these silhouettes. Keep both
        // halves on a single animated take, with a shallower hip bend.
        if matches!(a.hero, Ghoul | Boran) {
            let (upper, hip, neck) = if a.hero == Ghoul {
                (
                    clock("gh-scream", 0.248 + 0.207 * strain),
                    [0., 5., 22.],
                    [0., 15., 51.],
                )
            } else {
                (original.clone(), [0., 0., 31.], [0., 8., 69.])
            };
            return Self {
                lower: upper.clone(),
                upper,
                hip,
                belt: hip,
                neck,
                palm: None,
            };
        }
        let (id, phase) = match a.hero {
            // Use the upright part of the flinch for the original two rigs.
            Kumbaba => ("sand-knock", 0.09 + 0.10 * strain),
            Scorch => ("fire-knock", 0.09 + 0.10 * strain),
            Abaraku => ("shadow-knock", 0.09 + 0.10 * strain),
            Colossus => ("ice-jump", 0.14 + 0.45 * strain),
            Bekonto => ("hunt-jump", 0.17 + 0.51 * strain),
            StarBoy => ("star-jump", 0.18 + 0.55 * strain),
            Elder => ("elder-jump", 0.16 + 0.60 * strain),
            Saya => ("saya-jump", 0.17 + 0.53 * strain),
            Varek => ("varek-jump", 0.16 + 0.55 * strain),
            WindDancer => ("wind-knock", 0.09 + 0.10 * strain),
            Ghoul | Boran => unreachable!(),
        };
        let upper = clock(id, phase);
        let root = mark(id, phase, 5);
        let hip = raise(root, -4.);
        let neck = mix3(root, mark(id, phase, 4), 0.74);
        let palm = match a.hero {
            Varek => Some(mark(id, phase, 6)),
            Kumbaba => Some(mark(id, phase, 0)),
            _ => None,
        };
        let (lower, belt) = match a.hero {
            Kumbaba | Scorch => {
                let (name, belt) = if a.hero == Kumbaba {
                    ("kum-run", [0., -4., 37.])
                } else {
                    ("scorch-run", [0., 0., 36.])
                };
                let def = assets.def(name).expect("preloaded locomotion");
                let clip = &assets.defs[def];
                let phase = (kick * clip.paints[0].frames.len() as f32).floor() / clip.fps;
                (
                    Object {
                        def,
                        phase,
                        ..upper.clone()
                    },
                    belt,
                )
            }
            Colossus | WindDancer => (upper.clone(), hip),
            _ => {
                let (gait, u) = match a.hero {
                    Abaraku => ("shadow-knock", 0.09 + 0.115 * (PI * kick).sin()),
                    Bekonto => ("hunt-run", kick),
                    StarBoy => ("star-run", kick),
                    Elder => ("elder-run", kick),
                    Saya => ("saya-run", kick),
                    Varek => ("varek-air-legs", 0.12 + 0.73 * (PI * kick).sin()),
                    _ => unreachable!(),
                };
                (clock(gait, u), raise(mark(gait, u, 5), -4.))
            }
        };
        Self {
            upper,
            lower,
            hip,
            belt,
            neck,
            palm,
        }
    }
}

impl Field {
    pub(super) fn draw_carried_dummy(&self, scene: &mut Scene) {
        if self.roster.hero() != Boran {
            return;
        }
        let carried = self.roster.boran.carried();
        let base = self.hero + 1 + POOL;
        let rise = self.tilt.to_radians().cos();
        for (i, foe) in self.roster.a.foes.iter().take(2).enumerate() {
            let (actors, pool) = scene.objects.split_at_mut(base + 2);
            let post = &mut actors[base + i];
            // Practice reuses the same two instances through the landing.
            post.alt = foe.z * rise;
            post.roll = 0.0001;
            post.tilt_at = 0.;
            post.layer_range = [0, u16::MAX];
            if let Some((_, grip)) = carried.filter(|(slot, _)| *slot == i) {
                let pose = Struggle::at(grip);
                let joint = [0., 0., DUMMY_GRIP];
                let hand = pt(foe.p, grip.hand[2]); // Respect the wall sweep.
                // The crossbar is bound to the post. The heavy lacquer head
                // rocks separately about the joint just above that bar.
                pose.legs.bind(post, joint, hand, rise);
                if let Some(head) = pool.iter_mut().rev().find(|o| o.opacity == 0.) {
                    *head = post.clone();
                    post.layer_range[1] = layer(DUMMY_GRIP) + 1;
                    head.layer_range[0] = layer(DUMMY_GRIP) - 1;
                    pose.head.bind(head, joint, hand, rise);
                }
            } else if foe.z > 0. {
                let flight = smooth(foe.z / 90.);
                post.tilt_at = DUMMY_GRIP / SLICE_THICK;
                post.pitch -= 1.26 * flight;
                post.roll += 0.48 * flight;
            }
        }
    }

    pub(in crate::roster) fn draw_carried(&self, board: &mut Scene, assets: &Assets) {
        let a = &self.roster.a;
        let Some(grip) = a.carried else { return };
        if a.hp <= 0. || self.roster.knocked_out() {
            return;
        }
        let rise = self.tilt.to_radians().cos();
        let pose = Struggle::at(grip);
        let source = &board.objects[self.hero];
        let Rig {
            mut upper,
            mut lower,
            hip,
            belt,
            neck,
            palm,
        } = Rig::sample(a, assets, &pose, source);
        let size = upper.scale;
        // The snatch starts at belt height. Let the palm slide up under
        // the ribs as the feet leave the court, and reverse on a let-go.
        let bulky = matches!(a.hero, Ghoul | Boran | Colossus);
        let tall = grips_height(a.hero, size);
        let lifted = smooth((grip.hand[2] / tall - 0.56) / 0.44);
        let mut joint = mix3(hip, neck, 0.64 * lifted);
        joint[1] += if bulky { 10. } else { 6. };
        let attached = |p| pose.chest.from(p, joint, grip.hand, size);
        for piece in [&mut upper, &mut lower] {
            piece.tint = source.tint;
            piece.opacity = source.opacity;
            piece.flash = source.flash.max(0.42 * (1. - smooth(grip.age / 0.09)));
        }
        let mut head = upper.clone();
        let mut legs = pose.legs;
        let mut look = pose.head;
        legs.pitch += (0.66 - legs.pitch) * (1. - lifted);
        // Don't shear the broad forearms of a crouched fighter, or the
        // crossbow and pauldrons that pass the neck on the high reach.
        if bulky {
            legs = pose.chest.toward(legs, 0.42);
        }
        if bulky || a.hero == Bekonto {
            look = pose.chest.toward(look, 0.41);
        }
        upper.layer_range = [layer(hip[2]) - 1, layer(neck[2]) + 1];
        lower.layer_range = [0, layer(belt[2]) + 1];
        head.layer_range = [layer(neck[2]) - 1, u16::MAX];
        pose.chest.bind(&mut upper, joint, grip.hand, rise);
        legs.bind(&mut lower, belt, attached(hip), rise);
        look.bind(&mut head, neck, attached(neck), rise);
        board.objects[self.hero] = upper;
        board.objects[self.hero + POOL] = lower;
        board.objects.push(head);
        if let Some(hand) = palm {
            // The original weapon follows the interrupted stance. Move the
            // sword to its new grip and replace the unspooled chain.
            let at = attached(hand);
            for o in &mut board.objects[self.hero + POOL + 3..] {
                if o.opacity <= 0. {
                    continue;
                }
                match (a.hero, assets.defs[o.def].id.as_str()) {
                    (Kumbaba, "kum-blade") if dist(o.pos, a.p) < 80. => {
                        let weapon = Bend {
                            yaw: pose.chest.yaw - 1.22 + 0.25 * pose.strain,
                            pitch: 0.62 - pose.legs.pitch * 0.57,
                            roll: -0.22 + pose.legs.roll,
                        };
                        weapon.bind(o, [0., 0., 6. * SLICE_THICK], at, rise);
                        break;
                    }
                    (Varek, "fx-iron-0" | "fx-iron-1" | "fx-mace") => o.opacity = 0.,
                    _ => {}
                }
            }
            if a.hero == Varek {
                dangling_chain(a, board, at, grip, rise);
            }
        }
    }
}

impl Bend {
    fn toward(self, b: Self, t: f32) -> Self {
        Self {
            yaw: self.yaw + (b.yaw - self.yaw) * t,
            pitch: self.pitch + (b.pitch - self.pitch) * t,
            roll: self.roll + (b.roll - self.roll) * t,
        }
    }
}

fn dangling_chain(a: &Arena, board: &mut Scene, mut p: Point, g: Carried, rise: f32) {
    // The free end lags the wrist. Preserve the link length as the mace
    // sweeps out in the opposite direction during the throw.
    let mut add = |name, pivot, at, angle: Bend| {
        let mut o = a.fx.obj(name, at, a.scale, 0., WHITE, a.alpha);
        angle.bind(&mut o, [0., 0., pivot * SLICE_THICK], at, rise);
        board.objects.push(o);
    };
    let mut last = Bend {
        yaw: g.yaw,
        pitch: 0.,
        roll: 0.01,
    };
    for i in 0..6 {
        let t = g.age - 0.028 * i as f32;
        let angle = Bend {
            yaw: g.yaw + 0.58 * (t * 8.).sin(),
            pitch: PI - 0.52 * (t * 11.).cos() - 0.96 * smooth(g.windup),
            roll: 0.30 * (t * 9. - 0.7).sin(),
        };
        let next = angle.from([0., 0., 7.5], [0.; 3], p, a.scale);
        if next[2] < 9. {
            break;
        }
        add(
            if i % 2 == 0 { "iron-0" } else { "iron-1" },
            2.5,
            mix3(p, next, 0.5),
            angle,
        );
        p = next;
        last = angle;
    }
    add("mace", 6.5, p, last);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{art, start};

    // Reconstruct from the submitted draw fields rather than the pose solver.
    fn point(o: &Object, p: Point, rise: f32) -> Point {
        let pivot = o.tilt_at * SLICE_THICK;
        let [x, y, z] = tilted_point(raise(p, -pivot), o.pitch, o.roll);
        let (s, c) = o.turn.sin_cos();
        [
            o.pos[0] + (x * c - y * s) * o.scale,
            o.pos[1] + (x * s + y * c) * o.scale,
            o.alt / rise + (z + pivot) * o.scale,
        ]
    }

    fn joined(a: Point, b: Point) {
        assert!(dist(xy(a), xy(b)).hypot(a[2] - b[2]) < 0.001, "{a:?} {b:?}");
    }

    #[test]
    fn thrown_post_moves_with_its_target_and_resets_on_landing() {
        let (mut scene, mut f) = start();
        f.select(&mut scene, art(), Boran, true);
        f.tilt = 38.;
        let slot = f.hero + 1 + POOL;
        let pos = [HOME[0] - 33., HOME[1] + 240.];
        f.roster.a.foes[0].p = pos;
        f.roster.a.foes[0].z = 84.;
        f.draw_targets(&mut scene);
        let post = &scene.objects[slot];
        assert_eq!(post.pos, pos);
        assert_eq!(post.alt, 84. * f.tilt.to_radians().cos());
        assert!(post.pitch.abs() > 0.9);
        assert_eq!(scene.objects[slot + 1].alt, 0.);
        f.roster.a.foes[0].z = 0.;
        f.draw_targets(&mut scene);
        let post = &scene.objects[slot];
        assert_eq!(post.alt, 0.);
        assert_eq!(post.pitch, 0.);
        assert_eq!(post.tilt_at, 0.);
        assert_eq!(post.layer_range, [0, u16::MAX]);
    }

    #[test]
    fn held_fighters_keep_the_belt_neck_and_hands_attached_across_camera_tilts() {
        let (mut scene, mut f) = start();
        for &hero in arena_heroes() {
            f.select(&mut scene, art(), hero, true);
            f.roster.a.dueling = true;
            let pool_len = scene.objects.len();
            for (age, yaw, tilt, windup) in [
                (0.08, 0.1, 21., 0.),
                (0.32, 1.8, 41., 0.),
                (0.52, -2.6, 53., 0.),
                (0.82, 2.7, 30., 0.87),
            ] {
                let hand = [1110., 1020., if age < 0.1 { 34. } else { 94. }];
                let grip = Carried {
                    hand,
                    age,
                    yaw,
                    windup,
                };
                f.tilt = tilt;
                f.roster.a.carried = Some(grip);
                f.paint(&mut scene, art());
                let rig = Rig::sample(
                    &f.roster.a,
                    art(),
                    &Struggle::at(grip),
                    &scene.objects[f.hero],
                );
                f.draw_carried(&mut scene, art());
                let rise = tilt.to_radians().cos();
                let upper = &scene.objects[f.hero];
                let head = &scene.objects[pool_len];
                let legs = &scene.objects[f.hero + POOL];
                assert!(upper.layer_range[0] > 0 && upper.layer_range[1] > head.layer_range[0]);
                assert_ne!(upper.pitch, legs.pitch);
                assert_ne!(upper.pitch, head.pitch);
                joined(point(upper, rig.hip, rise), point(legs, rig.belt, rise));
                joined(point(upper, rig.neck, rise), point(head, rig.neck, rise));
                if hero == Varek {
                    let link = &scene.objects[pool_len + 1];
                    let start = [0., 0., 2.5 * SLICE_THICK - 3.75];
                    joined(
                        point(upper, rig.palm.unwrap(), rise),
                        point(link, start, rise),
                    );
                }
                scene.objects.truncate(pool_len);
            }
        }
    }
}
