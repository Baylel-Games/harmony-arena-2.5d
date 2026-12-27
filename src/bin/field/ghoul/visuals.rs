//! Shared by the courtyard, Arena and Twin Gates. Sample the live pose at
//! draw time so snapshots only need the cast, summons and short-lived hits.
use crate::ghoul_kit::*;
use crate::{facing, Assets, Motion, Object, Scene, PI, TAU, V};
#[path = "fx.rs"]
pub(crate) mod fx;
#[path = "rake.rs"]
mod rake;
pub(crate) use fx::{particle, Burst, Kind};

pub(crate) fn add(a: V, b: V) -> V {
    [a[0] + b[0], a[1] + b[1]]
}
pub(crate) fn sub(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1]]
}
pub(crate) fn mul(v: V, k: f32) -> V {
    [v[0] * k, v[1] * k]
}
pub(crate) fn len(v: V) -> f32 {
    v[0].hypot(v[1])
}
pub(crate) fn unit(v: V) -> V {
    mul(v, 1. / len(v).max(0.0001))
}
pub(crate) fn dir(yaw: f32) -> V {
    [-yaw.sin(), yaw.cos()]
}

pub(crate) fn sample(n: usize, u: f32, looped: bool) -> usize {
    if looped {
        ((u.rem_euclid(1.) * n as f32) as usize) % n
    } else {
        (u.clamp(0., 1.) * (n - 1) as f32).round() as usize
    }
}

pub(crate) fn actor(
    sc: &mut Scene,
    a: &Assets,
    clip: &str,
    u: f32,
    looped: bool,
    pos: V,
    z: f32,
    yaw: f32,
) {
    let def = a.def(clip).unwrap();
    let f = sample(a.defs[def].paints[0].frames.len(), u, looped);
    sc.objects.push(Object {
        def,
        pos,
        turn: yaw,
        alt: z,
        roll: 0.0001,
        phase: f as f32 / 60.,
        speed: 0.,
        motion: Motion::Free,
        ..Default::default()
    });
}

pub(crate) trait Sockets {
    fn joint(
        &self,
        id: &str,
        u: f32,
        looping: bool,
        slot: usize,
        p: V,
        z: f32,
        yaw: f32,
    ) -> [f32; 3];
}

pub(crate) struct Visuals<'a> {
    pub socket: &'a dyn Sockets,
    pub pose: (&'static str, f32, bool, f32, f32),
    pub pos: V,
    pub yaw: f32,
    pub time: f32,
    pub action: usize,
    pub elapsed: f32,
    pub shadow: f32,
    pub stride: f32,
    pub goal: V,
    pub summon: V,
    pub fx: &'a [Burst],
}

impl Visuals<'_> {
    /// World coordinates for the floor, mouth, claw and newest impact.
    pub(crate) fn lighting(&self, pet: Option<(V, f32)>) -> [[f32; 4]; 7] {
        let (clip, u, lo, z, yaw) = self.pose;
        let bone = |index| self.socket.joint(clip, u, lo, index, self.pos, z, yaw);
        let eye = bone(0);
        let claw = bone(if self.action == 1 { 2 } else { 1 });
        let rake = if matches!(self.action, 1 | 2) {
            smooth(0.1, 0.28, self.elapsed) * (1. - smooth(0.34, 0.52, self.elapsed))
        } else {
            0.
        };
        let hit = self
            .fx
            .iter()
            .rev()
            .find(|e| e.kick() > 0.)
            .map_or([0.; 4], |e| e.light());
        [
            [self.pos[0], self.pos[1], z, self.time],
            [self.action as f32, self.elapsed, self.yaw, self.shadow],
            [self.goal[0], self.goal[1], self.summon[0], self.summon[1]],
            pet.map_or([0.; 4], |(p, flash)| [p[0], p[1], 1., flash]),
            [eye[0], eye[1], eye[2], WAIL_RADIUS],
            [claw[0], claw[1], claw[2], rake],
            hit,
        ]
    }
}

#[derive(Clone, Copy)]
pub(crate) enum State {
    Running,
    // The scripted courtyard films retain the original one-shot explosions.
    #[cfg_attr(
        not(all(feature = "ghoul", not(target_arch = "wasm32"))),
        allow(dead_code)
    )]
    Hit(usize),
    Fading,
}

#[derive(Clone, Copy)]
pub(crate) struct Imp {
    pub pos: V,
    pub yaw: f32,
    pub goal: V,
    pub state: State,
    pub age: f32,
    pub phase: f32,
}

impl Imp {
    pub(crate) fn finished(self) -> bool {
        match self.state {
            State::Running => false,
            State::Hit(_) => self.age >= POP,
            State::Fading => self.age >= FADE,
        }
    }

    pub(crate) fn draw(&self, sc: &mut Scene, a: &Assets, socket: &dyn Sockets, speed: f32) {
        if self.finished() {
            return;
        }
        let imp = self;
        let (clip, u, opacity, flash) = match imp.state {
            State::Running => ("imp-run", imp.phase, (imp.age / 0.08).min(1.), 0.),
            State::Hit(_) => {
                let t = imp.age / POP;
                let flash = 0.3 * (1. - smooth(0., 0.23, t))
                    + 0.86 * smooth(0.38, 0.65, t) * (1. - smooth(0.65, 1., t));
                ("imp-burst", t, 1. - smooth(0.65, 1., t), flash)
            }
            State::Fading => ("imp-burst", 0.4 * imp.age / FADE, 1. - imp.age / FADE, 0.),
        };
        actor(
            sc,
            a,
            clip,
            u,
            matches!(imp.state, State::Running),
            imp.pos,
            0.,
            imp.yaw,
        );
        if let Some(body) = sc.objects.last_mut() {
            body.opacity = opacity;
            body.flash = flash;
        }
        // Keep the ember on the belly through the leap, tuck and burst.
        let running = matches!(imp.state, State::Running);
        let [x, y, z] = socket.joint(clip, u, running, 0, imp.pos, 0., imp.yaw);
        let size = 1.15 + 0.15 * (imp.phase * TAU).cos() + flash;
        particle(
            sc,
            a,
            "fx-mote",
            [x, y],
            z - 3. * size,
            imp.yaw,
            size,
            [75, 255, 225],
            opacity,
        );
        particle(
            sc,
            a,
            "fx-orb",
            [x, y],
            z - 7.,
            imp.yaw,
            0.46,
            [33, 244, 218],
            opacity * 0.26,
        );

        let forward = dir(imp.yaw);
        for k in 0..4 {
            let (at, h, fade) = match imp.state {
                State::Running => {
                    // Each mote stays in world space while the runner
                    // pulls away, then floats up and evaporates.
                    let t = (k as f32 + (imp.age * speed / 8.).fract()) * 0.25;
                    let back = 32. * t;
                    if back > speed * imp.age {
                        continue;
                    }
                    let origin = sub(imp.pos, mul(forward, back));
                    let phase = imp.phase - back / IMP_STRIDE;
                    let [x, y, h] = socket.joint("imp-run", phase, true, 0, origin, 0., imp.yaw);
                    ([x, y], h + 8. * t, 1. - t)
                }
                State::Hit(_) => {
                    let angle = imp.yaw + TAU * (k as f32 * 0.25 + u * 0.45);
                    let radius = 15. * (1. - smooth(0., 0.45, u)) + 27. * smooth(0.48, 1., u);
                    let p = add([x, y], mul(dir(angle), radius));
                    (p, z + radius * (k as f32 - 1.) * 0.43, 1. - u)
                }
                State::Fading => break,
            };
            particle(
                sc,
                a,
                "fx-mote",
                at,
                h,
                imp.yaw,
                0.38 + 0.38 * fade,
                [96, 245, 234],
                opacity * fade,
            );
        }
    }
}
