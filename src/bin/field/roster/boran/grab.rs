//! Primal Grab. The input window and the hand follow the 120 Hz physics
//! clock. Rendering only samples a pose and can never extend a capture.
use super::grab_sound::GrabSound;
use super::*;
use crate::strike::Group;

const CONTACT: f32 = 14.;
const LIFT: f32 = 28.;
const WINDUP: f32 = 14.;
const FPS: f32 = 60.;
const WINDOW: f32 = 60.;
pub(in crate::roster) const HOLD_TIME: f32 = WINDOW / FPS;
const REACH: f32 = 128.;
const STEP_IN: f32 = 34.;
pub(in crate::roster) const MAX_REACH: f32 = REACH + STEP_IN;
const LEAP_REACH: f32 = primal::RADIUS + crate::tempo::court(LEAP_KNOCKBACK_CM);
pub(in crate::roster) const COOLDOWN: f32 = 10.;
const THROW_CM: f32 = 1800.;
pub(in crate::roster) const DAMAGE: f32 = 22.;
pub(in crate::roster) const COLLISION: f32 = 16.;
// Cover the full arc even for a short opponent lifted in storm form.
pub(in crate::roster) const HIT_HEIGHT: f32 = 140.;
const NAMES: [&str; 6] = ["snatch", "hold", "throw", "miss", "letgo", "carry"];
const LAST: [f32; 6] = [28., 29., 32., 16., 16., 19.];
const CARRY: usize = 5;
const STRIDE: f32 = 96.;

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
enum Take {
    Snatch,
    Hold,
    Throw,
    Miss,
    LetGo,
}

pub(super) struct Clips {
    defs: [[usize; NAMES.len()]; 2],
    palms: [[&'static [[[f32; 3]; 2]]; NAMES.len()]; 2],
}

impl Clips {
    pub(super) fn load(assets: &Assets) -> Result<Self, String> {
        let mut defs = [[0; NAMES.len()]; 2];
        let mut palms = [[&[][..]; NAMES.len()]; 2];
        for (row, prefix) in ["boran-", "boran-storm-"].iter().enumerate() {
            for (i, name) in NAMES.iter().enumerate() {
                let key = format!("{prefix}{name}");
                defs[row][i] = assets.def(&key).ok_or_else(|| format!("Missing {key}"))?;
                let track =
                    rig::palm_track(&key).ok_or_else(|| format!("Missing palm for {key}"))?;
                if track.len() != LAST[i] as usize + 1 {
                    return Err(format!("Wrong palm timing for {key}"));
                }
                palms[row][i] = track;
            }
        }
        Ok(Self { defs, palms })
    }
}

#[derive(Clone)]
struct Cast {
    take: Take,
    frame: f32,
    start_yaw: f32,
    yaw: f32,
    aim: V,
    step: f32,
    follow: Option<usize>,
    row: usize,
    slot: Option<usize>,
    held: f32,
    gait: Option<f32>,
    queued: Option<V>,
    last_hand: Point,
}

fn swivel(from: f32, to: f32, t: f32) -> f32 {
    from + ((to - from + PI).rem_euclid(TAU) - PI) * smooth(t)
}

impl Cast {
    // Let the lift and the set-down play through. In between, the hand
    // and both feet use the same distance-driven loaded stride.
    fn pose(&self) -> (usize, f32) {
        if self.take == Take::Hold {
            if let Some(phase) = self.gait {
                return (CARRY, phase * (LAST[CARRY] + 1.));
            }
        }
        (self.take as usize, self.frame)
    }

    fn carry(&mut self, a: &Arena, body: &mut Body, scale: f32) {
        if a.mv == O {
            self.gait = None;
            return;
        }
        let turn = (facing(a.mv) - self.yaw + PI).rem_euclid(TAU) - PI;
        self.yaw += turn.clamp(-16. * STEP, 16. * STEP);
        let speed = if a.speed < 100. {
            rig::motion::WALK_SPEED
        } else {
            rig::motion::RUN_SPEED
        };
        let delta = mul(a.mv, speed * scale * STEP);
        let p = a.walls.move_circle(body.pos, delta, RADIUS, HEIGHT).pos;
        let ds = dist(p, body.pos);
        body.pos = p;
        self.gait = (ds > 0.001).then(|| {
            let phase = self.gait.unwrap_or(0.);
            if self.take == Take::Hold {
                (phase + ds / (scale * STRIDE)).fract()
            } else {
                phase
            }
        });
    }

    fn palm(&self, clips: &Clips, body: &Body, scale: f32) -> Point {
        let (take, f) = self.pose();
        let track = clips.palms[self.row][take];
        let [x, y, z] = mix3(
            track[f.floor() as usize][0],
            track[f.ceil() as usize % track.len()][0],
            f.fract(),
        );
        let d = polar(body.yaw);
        pt(
            offset(offset(body.pos, d, y * scale), side(d), x * scale),
            z * scale,
        )
    }

    fn set(&mut self, take: Take) {
        self.take = take;
        self.frame = 0.;
    }

    // Select only a hero launched by this caster. Keep the normal forward
    // cone but allow the full knockback arc, even near the edge of the leap.
    fn leap_target(a: &Arena, p: V, aim: V) -> Option<usize> {
        a.foes
            .iter()
            .enumerate()
            .filter(|(i, t)| {
                if t.leap_left <= 0. || !a.hero_target(*i) || t.hidden || t.pass_through {
                    return false;
                }
                let v = sub(t.p, p);
                len(v) <= LEAP_REACH && dot(v, aim) >= len(v) * 0.62 && a.clear(p, t.p)
            })
            .min_by(|(i, t), (j, u)| {
                let cost = |at: V| dist(p, at) + 1.35 * dot(sub(at, p), side(aim)).abs();
                (Some(*j) == a.target)
                    .cmp(&(Some(*i) == a.target))
                    .then_with(|| cost(t.p).total_cmp(&cost(u.p)))
            })
            .map(|(i, _)| i)
    }

    fn target(&self, a: &Arena, p: V, scale: f32) -> Option<usize> {
        if let Some(i) = self.follow {
            let t = a.foes.get(i)?;
            // Recheck the selected hero and line of sight at contact. Never
            // transfer the extra reach to a bystander or a grounded hero.
            return (t.leap_left > 0.
                && a.hero_target(i)
                && !t.hidden
                && !t.pass_through
                && dist(p, t.p) <= LEAP_REACH - self.step + 0.1
                && a.clear(p, t.p))
            .then_some(i);
        }
        let limit = REACH * scale;
        a.foes
            .iter()
            .enumerate()
            .filter(|(i, t)| {
                if !a.hero_target(*i)
                    || t.hidden
                    || t.structure
                    || t.lane_unit
                    || t.z > 65. * scale
                    || t.pass_through
                    || dist(p, t.p) > limit
                    || !a.clear(p, t.p)
                {
                    return false;
                }
                let v = sub(t.p, p);
                dot(v, self.aim) >= len(v) * 0.62 && dot(v, side(self.aim)).abs() <= 64. * scale
            })
            .min_by(|(_, t), (_, u)| {
                let cost = |at: V| dist(p, at) + 1.35 * dot(sub(at, p), side(self.aim)).abs();
                cost(t.p).total_cmp(&cost(u.p))
            })
            .map(|(i, _)| i)
    }
}

#[derive(Clone, Default)]
pub(in crate::roster) struct Grab {
    pending: Option<V>,
    cast: Option<Cast>,
    anchor: Option<(usize, Carried)>,
    practice: Option<Flight>,
    pub(super) audio: GrabSound,
}

impl Grab {
    pub(in crate::roster) fn busy(&self) -> bool {
        self.pending.is_some() || self.cast.is_some()
    }

    pub(in crate::roster) fn hold_left(&self) -> Option<f32> {
        let c = self.cast.as_ref()?;
        (c.slot.is_some()
            && c.queued.is_none()
            && matches!(c.take, Take::Snatch | Take::Hold | Take::LetGo))
        .then_some((WINDOW - c.held).max(0.) / FPS)
    }

    pub(super) fn carried(&self) -> Option<(usize, Carried)> {
        self.anchor
    }
    pub(super) fn request(&mut self, aim: V) {
        self.pending = Some(aim);
    }
    pub(super) fn recast(&mut self, aim: V) {
        if self.hold_left().is_some() {
            self.cast.as_mut().unwrap().queued = Some(aim);
        }
    }
    pub(super) fn interrupt(&mut self) {
        self.pending = None;
        self.cast = None;
        self.anchor = None;
    }
    pub(in crate::roster) fn reject(&mut self) {
        if let Some(c) = &mut self.cast {
            if c.slot.take().is_some() {
                c.set(Take::Miss);
                self.audio.miss();
            }
        }
        self.anchor = None;
    }
    pub(in crate::roster) fn impact(&mut self) {
        self.audio.impact();
    }

    pub(super) fn pose(&self, clips: &Clips) -> Option<(usize, f32)> {
        let c = self.cast.as_ref()?;
        let (i, frame) = c.pose();
        let frame = frame.round() % (LAST[i] + 1.);
        Some((clips.defs[c.row][i], frame / LAST[i]))
    }

    pub(super) fn tick(
        &mut self,
        a: &mut Arena,
        body: &mut Body,
        clips: &Clips,
        form: Form,
        available: bool,
    ) {
        if let Some(flight) = &mut self.practice {
            if flight.tick(a, &mut self.audio) {
                self.practice = None;
            }
        }
        if !available {
            return;
        }
        let scale = form.scale();
        if let Some(aim) = self.pending.take() {
            let p = body.pos;
            let follow = Cast::leap_target(a, p, aim);
            let aim = follow.map_or(aim, |i| towards(p, a.foes[i].p));
            let yaw = body.yaw;
            *body = Body::new();
            body.pos = p;
            body.yaw = yaw;
            // Do not lunge through a hero standing at point blank range.
            let step = a
                .foes
                .iter()
                .enumerate()
                .filter(|(i, t)| {
                    a.hero_target(*i)
                        && !t.hidden
                        && !t.above(65. * scale)
                        && dot(sub(t.p, p), aim) > 0.
                        && dot(sub(t.p, p), side(aim)).abs() < 40. * scale
                })
                .fold(STEP_IN * scale, |step, (_, t)| {
                    step.min((dist(p, t.p) - 48. * scale).max(0.))
                });
            self.cast = Some(Cast {
                take: Take::Snatch,
                frame: 0.,
                start_yaw: yaw,
                yaw,
                aim,
                step,
                follow,
                row: usize::from(form == Form::Charged),
                slot: None,
                held: 0.,
                gait: None,
                queued: None,
                last_hand: pt(p, 40.),
            });
            a.start(E, COOLDOWN, "PRIMAL GRAB");
            self.audio.start();
        }
        let Some(c) = &mut self.cast else { return };
        let dt = STEP * FPS;
        let before = c.frame;
        if let Some(i) = c
            .follow
            .filter(|_| c.take == Take::Snatch && before < CONTACT)
        {
            // Play the reach twice as fast. For a late press, fit the
            // remaining motion into the ticks before the victim lands.
            let left = a.foes.get(i).map_or(0., |t| t.leap_left);
            let ticks = ((left / STEP).floor() - 1.).max(1.);
            c.frame = (before + (dt * 2.).max((CONTACT - before) / ticks)).min(CONTACT);
        } else {
            c.frame += dt;
        }
        if c.slot.is_some() {
            c.held += dt;
            if c.queued.is_none() && c.take != Take::Throw {
                c.carry(a, body, scale);
            }
        }
        let mut done = false;
        match c.take {
            Take::Snatch => {
                if c.frame <= CONTACT {
                    c.yaw = swivel(c.start_yaw, facing(c.aim), c.frame / 9.);
                }
                let advance = |frame: f32| c.step * smooth((frame - 5.) / 9.);
                let delta = mul(c.aim, advance(c.frame) - advance(before));
                body.pos = a.walls.move_circle(body.pos, delta, RADIUS, HEIGHT).pos;
                if c.frame == CONTACT {
                    c.slot = c.target(a, body.pos, scale);
                    if let Some(i) = c.slot {
                        a.foes[i].vel = O;
                        // Confirmation against evasion, guard and other captures
                        // happens in the same substep as all other heroes.
                        if !a.dueling {
                            a.foes[i].leap_left = 0.;
                            self.audio.catch();
                        }
                    } else {
                        c.set(Take::Miss);
                        self.audio.miss();
                    }
                } else if c.frame >= LIFT {
                    c.set(Take::Hold);
                }
            }
            Take::Hold => {
                c.frame %= 30.;
                // Ease down in the last 150 ms. A late press still wins.
                if c.held >= WINDOW - 9. && c.queued.is_none() {
                    c.set(Take::LetGo);
                }
            }
            Take::Throw => {
                c.yaw = swivel(c.start_yaw, facing(c.aim), c.frame / 12.);
                if c.frame == WINDUP {
                    if let Some(i) = c.slot.take() {
                        self.audio.release();
                        let hit = Strike::blow(c.aim, 3, 0., THROW_CM).once(Group::PrimalThrow);
                        a.strike(i, DAMAGE, LILAC, hit.from(body.pos));
                        if !a.dueling {
                            self.practice = Some(Flight::new(i, c.aim, a.foes[i].z));
                        }
                    }
                }
                done = c.frame >= LAST[Take::Throw as usize];
            }
            Take::LetGo => {
                if c.queued.is_some() {
                    // A last-instant recast pulls the arm back up through
                    // the lowering poses instead of snapping to shoulder height.
                    c.frame = (before - dt * 2.).max(0.);
                    if c.frame == 0. {
                        c.set(Take::Hold);
                    }
                }
                if c.held >= WINDOW && c.queued.is_none() {
                    if let Some(i) = c.slot.take() {
                        if !a.dueling {
                            a.foes[i].z = 0.;
                        }
                        a.say("RELEASED");
                    }
                }
                done = c.frame >= LAST[Take::LetGo as usize];
            }
            Take::Miss => done = c.frame >= LAST[Take::Miss as usize],
        }
        if c.take == Take::Hold {
            if let Some(axis) = c.queued.take() {
                c.start_yaw = c.yaw;
                c.aim = axis;
                c.set(Take::Throw);
                self.audio.windup();
                a.say("HURL");
            }
        }
        body.yaw = c.yaw;
        let hand = c.palm(clips, body, scale);
        let windup = if c.take == Take::Throw {
            sat(c.frame / WINDUP)
        } else {
            0.
        };
        self.anchor = c.slot.map(|i| {
            (
                i,
                Carried {
                    hand,
                    age: c.held / FPS,
                    yaw: c.yaw,
                    windup,
                },
            )
        });
        if !a.dueling {
            if let Some((i, grip)) = self.anchor {
                let p = a
                    .walls
                    .move_circle(body.pos, sub(xy(grip.hand), body.pos), 15., HEIGHT)
                    .pos;
                let t = &mut a.foes[i];
                t.p = p;
                t.z = (grip.hand[2] - trapped::DUMMY_GRIP).max(0.);
                t.vel = O;
                t.stun = t.stun.max(STEP);
            }
        }
        grab_fx::trail(
            a,
            c.take == Take::Snatch,
            c.take == Take::Throw,
            c.frame,
            c.last_hand,
            hand,
            c.aim,
            c.slot.is_some() && c.held == 0.,
        );
        c.last_hand = hand;
        if done {
            self.cast = None;
        }
    }

    pub(in crate::roster) fn confirmed(&mut self) {
        self.audio.catch();
    }
}

// Dummies don't own a live Roster. Advance the same launch distances
// and arc locally and sweep every step so narrow contacts never tunnel.
#[derive(Clone)]
struct Flight {
    slot: usize,
    dir: V,
    age: f32,
    start_z: f32,
    struck: bool,
}
impl Flight {
    fn new(slot: usize, dir: V, start_z: f32) -> Self {
        Self {
            slot,
            dir,
            age: 0.,
            start_z,
            struck: false,
        }
    }
    fn tick(&mut self, a: &mut Arena, audio: &mut GrabSound) -> bool {
        let i = self.slot;
        let weight = 0.20 + THROW_CM / 3000.;
        let duration = 0.47 + 0.16 * weight;
        let old = a.foes[i].p;
        self.age += STEP;
        let t = sat(self.age / duration);
        let z = self.start_z * (1. - t * t) + 4. * (34. + 59. * weight) * t * (1. - t);
        let step = tempo::court(THROW_CM) * (t - sat((self.age - STEP) / duration));
        let m = a.walls.move_circle(old, mul(self.dir, step), 15., HEIGHT);
        if !self.struck {
            a.foes[i].p = m.pos;
            let other = (0..a.foes.len())
                .filter(|&j| {
                    j != i
                        && a.hero_target(j)
                        && (a.foes[j].z - z).abs() <= HIT_HEIGHT
                        && near_segment(old, m.pos, a.foes[j].p) <= 34.
                        && a.clear(old, a.foes[j].p)
                })
                .min_by(|&j, &k| dist(old, a.foes[j].p).total_cmp(&dist(old, a.foes[k].p)));
            if let Some(j) = other {
                a.strike(
                    i,
                    COLLISION,
                    LILAC,
                    Strike::touch(self.dir).sounding(HitSound::Heavy),
                );
                a.strike(
                    j,
                    COLLISION,
                    LILAC,
                    Strike::blow(self.dir, 1, 145., 0.).sounding(HitSound::Heavy),
                );
            }
            if other.is_some() || m.hit.is_some() {
                self.struck = true;
                grab_fx::impact(a, pt(m.pos, z + 26.));
                audio.impact();
            }
        }
        let t0 = a.foes[i].z;
        let p = a.foes[i].p;
        a.foes[i].z = z;
        a.foes[i].vel = O;
        a.foes[i].stun = a.foes[i].stun.max(STEP);
        if self.age > STEP && !self.struck {
            a.fx.streak(pt(old, t0 + 28.), pt(p, z + 28.), 3., LILAC, 0.9);
        }
        if t >= 1. {
            a.fx.shock(p, 54., LILAC, 0.28);
            a.fx.debris("shard", pt(p, 2.), 12, LILAC, 88.);
            if !self.struck {
                audio.impact();
            }
            return true;
        }
        false
    }
}
