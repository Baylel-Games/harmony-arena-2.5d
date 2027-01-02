//! A free, steerable four-limb jump. Storm Vault redirects in midair.
//! Frame numbers match art/boran/brace.mjs and the ankle / palm plants.
use super::{brace_sound::BraceSound, *};

const LIFT: f32 = 10.;
const LAND: f32 = 46.;
const FINISH: f32 = 60.;
const PLANT: f32 = 30.;
const RELEASE: f32 = 44.;

pub(super) struct Clips {
    spring: CastClips,
    dive: [[usize; 9]; 2],
}

impl Clips {
    pub(super) fn load(assets: &Assets) -> Result<Self, String> {
        BraceSound::preload();
        let mut dive = [[0; 9]; 2];
        for (row, name) in dive.iter_mut().zip(["boran-brace", "boran-storm-brace"]) {
            for (i, dst) in row.iter_mut().enumerate() {
                let key = if i == 0 {
                    name.into()
                } else {
                    format!("{name}-{}", i - 1)
                };
                *dst = assets.def(&key).ok_or_else(|| format!("Missing {key}"))?;
            }
        }
        Ok(Self {
            spring: CastClips::load(assets, "spring")?,
            dive,
        })
    }
}

#[derive(Clone, Copy)]
enum Take {
    Jump {
        velocity: V,
    },
    Vault {
        start_z: f32,
        start: V,
        delta: V,
        peak: f32,
    },
}

#[derive(Clone, Copy)]
struct Cast {
    take: Take,
    f: f32,
    entry: usize,
    form: Form,
    start_yaw: f32,
    turn: f32,
}

impl Cast {
    fn height(self) -> f32 {
        match self.take {
            Take::Jump { .. } => {
                let t = sat((self.f - LIFT) / (LAND - LIFT));
                4. * 60. * t * (1. - t)
            }
            Take::Vault { start_z, peak, .. } => {
                let t = sat(self.f / PLANT);
                start_z * (1. - t) + 4. * peak * t * (1. - t)
            }
        }
    }
}

#[derive(Default, Clone)]
pub(super) struct Brace {
    pending: bool,
    cast: Option<Cast>,
    pub(super) audio: BraceSound,
}

fn turn(yaw: f32, axis: V) -> f32 {
    (facing(axis) - yaw + PI).rem_euclid(TAU) - PI
}

impl Brace {
    pub(super) fn busy(&self) -> bool {
        self.pending || self.cast.is_some()
    }

    pub(super) fn airborne(&self) -> bool {
        self.cast
            .is_some_and(|c| matches!(c.take, Take::Jump { .. }) && c.f > LIFT && c.f < LAND)
    }

    pub(super) fn height(&self) -> f32 {
        self.cast.map_or(0., Cast::height)
    }

    pub(super) fn effect(&self) -> Option<(f32, f32)> {
        let c = self.cast?;
        let Take::Vault { .. } = c.take else {
            return None;
        };
        Some((c.f - PLANT, c.height()))
    }

    pub(super) fn pose(&self, clips: &Clips) -> Option<(usize, f32)> {
        let c = self.cast?;
        Some(match c.take {
            Take::Jump { .. } => clips.spring.pose(c.form, c.entry, c.f, 7., FINISH),
            Take::Vault { .. } => {
                let row = &clips.dive[usize::from(c.form == Form::Charged)];
                if c.f.round() < 6. {
                    (row[c.entry + 1], c.f / 5.)
                } else {
                    (row[0], c.f / RELEASE)
                }
            }
        })
    }

    pub(super) fn request(&mut self, a: &mut Arena) {
        // Consume a buffered jump once, never let it turn into a dive by itself.
        a.casts.clear();
        if !self.busy() {
            self.pending = true;
        } else if self.airborne() && !a.basic_jump_only && a.ready(JUMP) {
            let c = self.cast.as_mut().unwrap();
            let start_z = c.height();
            c.entry = ((c.f - LIFT) / 5.).round().clamp(0., 7.) as usize;
            c.f = 0.;
            // Capture the world point on the second tap. Releasing WASD or
            // moving the pointer cannot redirect the committed flight.
            let goal = limited(a.p, a.goal, clap::RANGE * c.form.scale());
            let delta = sub(goal, a.p);
            let peak = 70. + 27. * (len(delta) / clap::RANGE).sqrt();
            c.take = Take::Vault {
                start_z,
                start: a.p,
                delta,
                peak,
            };
            c.start_yaw = a.yaw;
            c.turn = if len(delta) > 0.01 {
                turn(a.yaw, dir(delta))
            } else {
                0.
            };
            self.audio.vault();
            a.relics.vault_from = a.p;
            a.start(JUMP, a.value(JUMP), "STORM VAULT");
        }
    }

    pub(super) fn tick(&mut self, a: &mut Arena, body: &mut Body, form: Form, available: bool) {
        if !available {
            return;
        }
        if self.pending {
            self.pending = false;
            let (pos, start_yaw) = (body.pos, body.yaw);
            let entry = if body.drop > 0.5 {
                1 + (body.phase * 4.).round() as usize % 4
            } else {
                0
            };
            *body = Body::new();
            body.pos = pos;
            body.yaw = start_yaw;
            self.cast = Some(Cast {
                take: Take::Jump {
                    velocity: mul(a.mv, a.speed),
                },
                f: 0.,
                entry,
                form,
                start_yaw,
                turn: turn(start_yaw, a.steer()),
            });
            a.uses[JUMP] += 1;
        }
        let Some(c) = &mut self.cast else { return };
        let prev = c.f;
        c.f += 60. * STEP;
        let done = match &mut c.take {
            Take::Jump { velocity } => {
                if c.f <= LIFT {
                    body.yaw = c.start_yaw + smooth(c.f / LIFT) * c.turn;
                    *velocity = mul(a.mv, a.speed);
                    if c.f >= LIFT {
                        self.audio.jump();
                        a.fx.debris("shard", pt(body.pos, 1.), 5, [159, 143, 145], 58.);
                    }
                } else if prev < LAND {
                    // Carry forward takeoff momentum but allow air steering.
                    *velocity = mix(*velocity, mul(a.mv, a.speed), 1. - (-17. * STEP).exp());
                    if a.mv != O {
                        body.yaw += turn(body.yaw, a.mv).clamp(-8. * STEP, 8. * STEP);
                    }
                    body.pos = a
                        .walls
                        .move_circle(body.pos, mul(*velocity, STEP), RADIUS, HEIGHT)
                        .pos;
                    if c.f >= LAND {
                        self.audio.land(false);
                        a.fx.debris("shard", pt(body.pos, 1.), 8, [182, 159, 146], 89.);
                        a.fx.shock(body.pos, 34. * form.scale(), LILAC, 0.17);
                    }
                }
                c.f >= FINISH
            }
            Take::Vault { start, delta, .. } => {
                body.yaw = c.start_yaw + smooth(c.f / 7.) * c.turn;
                if prev < PLANT {
                    // Accelerate out of the coil and commit to the new heading.
                    // A sweep per substep handles cover raised during flight.
                    let t = sat(c.f / PLANT);
                    let u = 0.32 * t + 0.68 * smooth(t);
                    let goal = add(*start, mul(*delta, u));
                    let step = sub(goal, body.pos);
                    let sweep = a.walls.move_circle(body.pos, step, RADIUS, HEIGHT);
                    if sweep.hit.is_some() {
                        body.pos = sweep.pos;
                        *start = body.pos;
                        *delta = O;
                    } else {
                        body.pos = goal;
                    }
                }
                if prev < PLANT && c.f >= PLANT {
                    self.audio.land(true);
                    if a.special(JUMP) {
                        a.leave_trail(a.relics.vault_from, body.pos, 16., 20., 2., false);
                    }
                    a.fx.debris(
                        "shard",
                        pt(offset(body.pos, polar(body.yaw), 30. * form.scale()), 1.),
                        13,
                        [176, 147, 170],
                        121.,
                    );
                }
                c.f >= RELEASE
            }
        };
        if done {
            self.cast = None
        }
    }
}
