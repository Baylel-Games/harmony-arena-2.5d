//! Breath of the Tempest. Gather, then sweep a continuous cone.
//! Damage is metered separately from the 120 Hz pressure on bodies.
use super::*;

const DRAW: u16 = 42;
pub(in crate::roster) const CHANNEL: u16 = 360;
const PERIOD: u16 = 12;
// Pulse at age zero and then every PERIOD, reserving the last step for the finisher.
pub(in crate::roster) const PULSES: u16 = (CHANNEL - 1).div_ceil(PERIOD);
pub(in crate::roster) const PULSE_DAMAGE: f32 = 2.;
pub(in crate::roster) const FINISH_DAMAGE: f32 = 20.;
pub(in crate::roster) const COOLDOWN: f32 = 40.;
pub(in crate::roster) const BRACE: u8 = 42;
pub(in crate::roster) const WALK_SPEED: f32 = 0.4;
pub(in crate::roster) const RANGE: f32 = 550.;
const TURN: f32 = PI * 0.48 * STEP;
// Opponents can walk into the wind and stay close enough to interrupt.
const FORCE: f32 = 40.;
const FINISH_CM: f32 = 600.;
// Leave room for all three seconds of push when following a target.
pub(in crate::roster) const TEMPEST_FOLLOW_RANGE: f32 = RANGE - FORCE * CHANNEL as f32 * STEP;

fn width(distance: f32) -> f32 {
    // Keep the existing cone angle as the stream ends earlier.
    90. + 70. * distance / tempo::RANGED_REACH
}

#[derive(Clone, Default)]
pub(in crate::roster) struct Storm {
    queued: bool,
    tick: u16,
    yaw: f32,
}

impl Dancer {
    pub(super) fn tempest(&mut self, a: &mut Arena, turning: bool) -> bool {
        if turning {
            self.storm = Default::default();
            a.tempest_brace = 0;
            return false;
        }
        let storm = &mut self.storm;
        if a.want(R) {
            storm.queued = true;
        }
        // A quick E -> R must let the lift leave the wand.
        if storm.queued && !self.wave.winding_up() {
            storm.queued = false;
            storm.tick = 1;
            storm.yaw = facing(a.aim);
            self.crescent.cancel();
            self.wave.cancel();
            self.age = None;
            self.buffer = 0;
            self.returning = 0;
            self.follow_up = 0;
            self.tip = None;
            a.start(R, COOLDOWN, "BREATH OF THE TEMPEST");
        }
        if storm.tick == 0 {
            return false;
        }
        // Only a fresh Q during the cast can brace. The rest of Wind
        // Sphere still reflects projectiles on its independent clock.
        a.tempest_brace = if self.guard.just_cast() {
            BRACE
        } else {
            a.tempest_brace.saturating_sub(1)
        };
        let delta = (facing(a.aim) - storm.yaw + PI).rem_euclid(TAU) - PI;
        storm.yaw += delta.clamp(-TURN, TURN);
        a.yaw = storm.yaw;
        a.walk(WALK_SPEED, false);
        let u = if storm.tick <= DRAW {
            0.5 * storm.tick as f32 / DRAW as f32
        } else {
            0.5 + 0.5 * ((storm.tick - DRAW) % 60) as f32 / 60.
        };
        let clip = if a.split_cast() {
            "wind-tempest-upper"
        } else {
            "wind-tempest"
        };
        a.set(clip, u);
        let tip = a.socket(6);
        if storm.tick <= DRAW {
            let t = storm.tick as f32 / DRAW as f32;
            a.meter("GATHERING", t);
            storm.gather(a, tip, t);
        } else {
            let age = storm.tick - DRAW - 1;
            let last = age == CHANNEL - 1;
            a.meter("SPACE  CANCEL", 1. - age as f32 / CHANNEL as f32);
            storm.blast(a, age, last);
            storm.stream(a, tip, age, last);
        }
        if a.tempest_brace > 0 {
            a.meter.title = "BRACING";
        } else if a.notice > 0. && a.last == "BRACED" {
            a.meter.title = "BRACED";
        }
        storm.tick = if storm.tick == DRAW + CHANNEL {
            a.tempest_brace = 0;
            0
        } else {
            storm.tick + 1
        };
        true
    }
}

impl Storm {
    pub(in crate::roster) fn fraction(&self) -> f32 {
        if self.tick == 0 {
            return 0.;
        }
        1. - self.tick.saturating_sub(DRAW) as f32 / CHANNEL as f32
    }

    fn blast(&self, a: &mut Arena, age: u16, last: bool) {
        let axis = polar(self.yaw);
        for i in 0..a.foes.len() {
            let foe = &a.foes[i];
            let offset = sub(foe.p, a.p);
            let distance = dot(offset, axis);
            if foe.hidden
                || foe.structure
                || foe.z > 130.
                || !(0.0..=RANGE).contains(&distance)
                || dot(offset, side(axis)).abs() > width(distance) + 15.
                || !a.clear(a.p, foe.p)
            {
                continue;
            }
            let p = foe.p;
            let at = foe.body(37.);
            if last {
                a.strike(
                    i,
                    FINISH_DAMAGE,
                    PEARL,
                    Strike::blow(axis, 3, 0., FINISH_CM).sounding(HitSound::Heavy),
                );
                a.fx.burst(at, 14, ROSE, 230.);
                a.fx.flash(at, 26., PEARL);
                a.foes[i].tag("TEMPEST", 0.42);
            } else if age.is_multiple_of(PERIOD) {
                a.strike(i, PULSE_DAMAGE, ROSE, Strike::touch(axis));
                a.fx.flash(at, 11., ROSE);
            }
            // As with Wind Tether, move the proxy through the court's
            // collision solver. The duel resolves immunity and actual motion.
            let radius = if a.dueling && a.foes[i].form.is_some() {
                crate::RADIUS
            } else {
                15.
            };
            let shove = if last && !a.dueling {
                tempo::court(FINISH_CM)
            } else {
                FORCE * STEP
            };
            a.foes[i].p = a
                .walls
                .move_circle(p, mul(axis, shove), radius, crate::HEIGHT)
                .pos;
        }
    }

    fn gather(&self, a: &mut Arena, tip: Point, t: f32) {
        let axis = polar(self.yaw);
        let across = side(axis);
        a.fx.orb(tip, 5. + 12. * t, BLOOM, 1.);
        a.fx.orb(raise(tip, 3.), 3. + 8. * t, PEARL, 1.);
        for i in 0..9 {
            let u = (t * 1.5 + i as f32 / 9.).fract();
            let angle = i as f32 * 2.4 + t * 4.;
            let radius = (1. - u) * 102.;
            let p = pt(
                offset(
                    offset(xy(tip), across, angle.cos() * radius),
                    axis,
                    -radius * 0.6,
                ),
                (tip[2] + angle.sin() * radius * 0.55).max(4.),
            );
            a.fx.piece(
                "wind-wisp",
                p,
                0.56,
                facing(towards(xy(p), xy(tip))),
                WHITE,
                (PI * u).sin(),
            );
        }
        a.fx.piece("wind-curl", pt(a.p, 4.), 2.4 - t * 1.5, t * TAU, WHITE, 0.9);
    }

    fn stream(&self, a: &mut Arena, tip: Point, age: u16, last: bool) {
        let axis = polar(self.yaw);
        let across = side(axis);
        let time = age as f32 * STEP;
        let origin = a.p;
        let center = |x| offset(origin, axis, x);
        if age == 0 || last {
            a.fx.flash(tip, 28., PEARL);
            a.fx.shock(origin, 85., ROSE, 0.23);
        }
        a.fx.glow(tip, ROSE, 1.2);
        a.fx.orb(tip, 10., PEARL, 1.);
        // Layers of rolling steam, with negative space between the
        // slipstreams so a player inside can still read their silhouette.
        let range = dist(origin, a.reach(origin, axis, RANGE, 1.));
        let start = dot(sub(xy(tip), origin), axis).max(0.);
        for lane in [-1., 1.] {
            let mut x = start;
            let mut n = 0;
            while x < range - 6. {
                let scale = 0.51 + x / 870.;
                let size = scale.min((range - x) / 264.);
                let d = x + 132. * size;
                let sway = (time * 8. - d * 0.016 + lane * 2.).sin();
                let lateral = (0.64 * lane + 0.05 * sway) * width(d) * smooth(d / 200.);
                let pos = offset(center(d), across, lateral);
                let z = (tip[2] - 27. * size + 9. * sway).max(2.);
                let mut jet = a.fx.obj(
                    "wind-steam",
                    pt(pos, z),
                    size,
                    self.yaw + lane * 0.09,
                    WHITE,
                    0.29,
                );
                jet.phase =
                    ((time * 30. + n as f32 * 3. + lane * 2.).rem_euclid(10.)).floor() / 24.;
                jet.speed = 0.;
                a.fx.still.push(jet);
                x += size * 246.;
                n += 1;
            }
        }
        // Curling edges trace the widening damage area. Racing white
        // threads run from the actual wand socket along the whole sweep.
        for sign in [-1., 1.] {
            let end = offset(center(RANGE), across, sign * width(RANGE));
            let edge = a.reach(origin, towards(origin, end), dist(origin, end), 1.);
            let extent = dot(sub(edge, origin), axis).min(RANGE);
            // The pale threads spiral about the axis. Their speed and
            // taper show the direction of the pressure even while turning.
            for lane in 0..3 {
                let mut prev = tip;
                let reach = if lane == 0 { extent } else { range.min(extent) };
                let steps = (reach / 27.).ceil() as usize;
                for i in 1..=steps {
                    let u = i as f32 / steps as f32;
                    let d = start.min(reach) + (reach - start).max(0.) * u;
                    let phase = d * 0.016 - time * 10. + lane as f32 * 1.97;
                    let (s, c) = phase.sin_cos();
                    let r = width(d) * smooth((d - start) / 153.);
                    let (y, z, w, tint, alpha) = match lane {
                        0 => (0.94 + 0.04 * s, 30. + 8. * c, 4.5, ROSE, 0.51 + 0.28 * c),
                        1 => (
                            0.46 + 0.28 * s,
                            48. + sign * 20. * c,
                            8.,
                            PEARL,
                            0.52 + 0.34 * c,
                        ),
                        _ => (0.32 * s, 48. + sign * 18. * c, 6., ROSE, 0.68 + 0.23 * s),
                    };
                    let p = offset(center(d), across, sign * r * y);
                    let to = pt(p, tip[2] + (z - tip[2]) * smooth((d - start) / 115.));
                    a.fx.streak(prev, to, w, tint, alpha * (1. - smooth((u - 0.86) / 0.14)));
                    prev = to;
                }
            }
            for i in 0..10 {
                let u = (time * 1.46 + i as f32 * 0.1 + sign * 0.02).fract();
                let x = u * extent;
                let phase = 7. * u + i as f32 * 2.4;
                let f = sign * (0.54 + 0.37 * phase.sin());
                let at = offset(center(x), across, f * width(x) * smooth(x / 165.));
                let p = pt(at, 35. + 19. * phase.cos());
                let scale = (1.14 + x / 495.) * smooth(x / 130.);
                let angle = self.yaw + f * 0.14;
                a.fx.piece("wind-stream", p, scale, angle, WHITE, 0.89);
                if i % 3 == 0 {
                    a.fx.piece(
                        "wind-curl",
                        raise(p, -18.),
                        scale * 0.6,
                        phase + sign * time * 7.,
                        WHITE,
                        0.58,
                    );
                }
            }
        }
        // A rolling crest races out as the last pressure builds.
        let x = range * smooth((age as f32 - 333.) / 26.);
        if x > 20. {
            let scale = width(x) / 240.;
            let wave = a.fx.obj(
                "wind-crescent",
                pt(center(x), 18.),
                scale,
                self.yaw,
                WHITE,
                1.,
            );
            if last {
                a.fx.fade(wave, scale * 1.15, pt(mul(axis, 280.), 25.), 0., 0., 0.21);
            } else {
                a.fx.still.push(wave);
            }
        }
    }
}
