//! Rampage. The planted hands and feet in art/boran/rampage.mjs travel
//! backwards by exactly one stride for every 13 frames of root motion.
use super::{rampage_sound::RampageSound, *};

const DRIVE: f32 = 10.;
const BRAKE: f32 = 49.;
const STOP: f32 = 53.;
const END: f32 = 61.;
// Three bounds plus the braking hands. Keep the 61-frame clip and
// the contact timestamps in sync with art/boran/rampage.mjs.
const STRIDE: f32 = 192.;
const DRIVE_PER_FRAME: f32 = STRIDE / 13.;
const SKID: f32 = 24.;
const LAUNCH_CM: f32 = 640.;
const PURPLE: Tint = [134, 73, 255];

impl Kit {
    // Both the swept volume and the edges of the electrical wake use this.
    pub(crate) const RAMPAGE_HALF_WIDTH: f32 = 46. * 1.75;
    pub(crate) const RAMPAGE_DISTANCE: f32 = (BRAKE - DRIVE) * DRIVE_PER_FRAME + SKID;
    pub(in crate::roster) const RAMPAGE_COOLDOWN: f32 = 8.;
    pub(in crate::roster) const RAMPAGE_DAMAGE: f32 = 18.;
}

fn travel(f: f32) -> f32 {
    let stride = (f - DRIVE).clamp(0., BRAKE - DRIVE) * DRIVE_PER_FRAME;
    let coast = sat((STOP - f) / (STOP - BRAKE));
    stride + SKID * (1. - coast * coast)
}

#[derive(Clone, Default)]
pub(super) struct Rampage {
    pending: Option<V>,
    cast: Option<Charge>,
    pub(super) audio: RampageSound,
}

#[derive(Clone)]
struct Charge {
    axis: V,
    start_yaw: f32,
    entry: usize,
    f: f32,
    form: Form,
    hit: crate::HitMask,
    blocked: bool,
}

impl Rampage {
    pub(super) fn request(&mut self, axis: V) {
        self.pending = Some(dir(axis));
    }

    pub(super) fn busy(&self) -> bool {
        self.pending.is_some() || self.cast.is_some()
    }

    pub(super) fn frame(&self) -> Option<f32> {
        self.cast.as_ref().map(|c| c.f)
    }

    pub(super) fn rushing(&self) -> bool {
        self.cast
            .as_ref()
            .is_some_and(|c| !c.blocked && (DRIVE..STOP).contains(&c.f))
    }

    pub(super) fn pose(&self, clips: &CastClips) -> Option<(usize, f32)> {
        let c = self.cast.as_ref()?;
        Some(clips.pose(c.form, c.entry, c.f, 7., END))
    }

    pub(super) fn tick(&mut self, a: &mut Arena, body: &mut Body, form: Form, available: bool) {
        if !available {
            return;
        }
        if let Some(axis) = self.pending.take() {
            let entry = if body.drop > 0.5 {
                1 + (body.phase * 4.).round() as usize % 4
            } else {
                0
            };
            let (pos, start_yaw) = (body.pos, body.yaw);
            *body = Body::new();
            body.pos = pos;
            body.yaw = start_yaw;
            self.cast = Some(Charge {
                axis,
                entry,
                start_yaw,
                f: 0.,
                form,
                hit: 0,
                blocked: false,
            });
            a.start(SHIFT, Kit::RAMPAGE_COOLDOWN, "RAMPAGE");
            self.audio.start();
        }
        let Some(c) = &mut self.cast else { return };
        let old = body.pos;
        let before = c.f;
        c.f += 60. * STEP;
        let turn = (facing(c.axis) - c.start_yaw + PI).rem_euclid(TAU) - PI;
        body.yaw = c.start_yaw + turn * smooth(c.f / 8.);
        let ds = (travel(c.f) - travel(before)) * c.form.scale();
        if ds > 0. && !c.blocked {
            let sweep = a.walls.move_circle(old, mul(c.axis, ds), RADIUS, HEIGHT);
            body.pos = sweep.pos;
            c.shoulder(a, old, body.pos, &mut self.audio);
            if sweep.hit.is_some() {
                // Land on the braking hands now. Discard all remaining travel,
                // including the skid, rather than sliding along the obstacle.
                c.blocked = true;
                c.f = c.f.max(BRAKE);
            }
        }
        c.effects(a, body, before, &mut self.audio);
        if c.f >= END {
            self.cast = None;
        }
    }
}

impl Charge {
    fn shoulder(&mut self, a: &mut Arena, old: V, pos: V, audio: &mut RampageSound) {
        let k = self.form.scale();
        let front = offset(pos, self.axis, 28. * k);
        let lateral = side(self.axis);
        for i in 0..a.foes.len() {
            let t = a.foes[i];
            if t.p == duel::ABSENT
                || self.hit & (1 << i) != 0
                || t.hidden
                || t.pass_through
                || t.z > 65. * k
                || dot(sub(t.p, old), self.axis) < -10. * k
                || near_segment(old, front, t.p) > Kit::RAMPAGE_HALF_WIDTH * k
                || !a.clear(old, t.p)
            {
                continue;
            }
            self.hit |= 1 << i;
            // Keep each target on its own side of the run. The right
            // shoulder wins a tie at the centre of the lane.
            let sign = if dot(sub(t.p, old), lateral) > 0. {
                1.
            } else {
                -1.
            };
            let out = dir(add(mul(lateral, sign), mul(self.axis, 0.34)));
            let hit = if t.structure {
                Strike::touch(self.axis)
            } else {
                Strike::blow(out, 3, 0., LAUNCH_CM)
            };
            a.strike(i, Kit::RAMPAGE_DAMAGE, LILAC, hit.from(old));
            if !a.dueling {
                a.push(i, out, crate::tempo::court(LAUNCH_CM));
            }
            audio.hit();
            let at = pt(mix(front, t.p, 0.6), 32. * k);
            a.fx.flash(at, 23. * k, WHITE);
            a.fx.burst(at, 13, LILAC, 173.);
            a.fx.shock(t.p, 52. * k, PURPLE, 0.18);
        }
    }

    fn effects(&self, a: &mut Arena, body: &Body, before: f32, audio: &mut RampageSound) {
        let f = self.f;
        let k = self.form.scale();
        let pos = body.pos;
        let axis = self.axis;
        let side = side(axis);
        let point = |x, y, z| pt(offset(offset(pos, axis, y * k), side, x * k), z * k);
        if before < BRAKE && f >= BRAKE {
            audio.brake();
            let p = point(-9., 32., 2.);
            a.fx.shock(xy(p), 58. * k, PURPLE, 0.22);
            a.fx.debris("shard", p, 11, [188, 162, 162], 119.);
        }
        if (DRIVE..=BRAKE + 1.).contains(&f) && f.fract() == 0. {
            let phase = (f - DRIVE) as usize % 13;
            if phase <= 1 {
                let name = if self.form == Form::Charged {
                    "boran-storm-rampage"
                } else {
                    "boran-rampage"
                };
                if let Some(track) = rig::palm_track(name) {
                    let [x, y, _] = track[f as usize][phase];
                    let palm = point(x, y, 2.);
                    a.fx.burst(palm, 5, LILAC, 76.);
                    a.fx.debris("shard", palm, 4, [179, 152, 144], 65.);
                }
                if f < BRAKE {
                    audio.step(phase == 1);
                }
            } else if matches!(phase, 6 | 7) {
                let heel = point(if phase == 6 { -12. } else { 12. }, -18., 2.);
                a.fx.debris("shard", heel, 3, [165, 146, 136], 61.);
            }
        }
        let force = smooth((f - 4.) / 6.) * smooth((55. - f) / 6.);
        if force <= 0. {
            return;
        }
        let lift = ((f - DRIVE) * TAU / 13.).sin();
        let origin = point(-15., 30., 31. + 4. * lift);
        a.fx.glow(origin, PURPLE, 0.72 * force);
    }
}
