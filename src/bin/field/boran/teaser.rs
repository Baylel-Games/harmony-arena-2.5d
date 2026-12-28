//! Offline 60 Hz film. Run art/boran/teaser.mjs with the local soundtrack.
use super::*;
use motion::ease;
use susuki::cinematic::{Ease, Lens, Sequence, Shot, Track};

const LAST: usize = 1799;
const BLAST: usize = 754;
const SLAMS: [usize; 3] = [377, 1172, 1507];

pub(crate) fn capture(help: &str) {
    app::main_with(
        &["assets/boran", "out/boran/leap", "assets/roster"],
        "AFOR / Silver Storm",
        help,
        &|_| false,
        &make,
    );
}

fn make(args: &Args, assets: &Assets) -> Result<Setup, String> {
    for name in ["boran-leap", "boran-storm-leap"] {
        assets
            .def(name)
            .ok_or("Run node art/boran/leap.mjs before recording")?;
    }
    let mut clock = Sequence::new((LAST + 2) as f64 / 60.);
    clock.policy.gameplay = true;
    let reel = Reel {
        clock,
        n: 0,
        height: args.size.1 as f32,
        take: take(0),
        sounds: Default::default(),
    };
    Ok(Setup {
        tilt: 20.,
        scale: 2.,
        play: Some(Box::new(reel)),
        lighting: Some(
            [
                include_str!("../siege.wgsl"),
                include_str!("../arena.wgsl"),
                include_str!("../field_light.wgsl"),
                &storm_fx::SHADE.replace("fn shade(", "fn storm_shade("),
                include_str!("teaser.wgsl"),
            ]
            .join("\n"),
        ),
        ..Setup::new(meadow::arena().scene)
    })
}

struct Reel {
    clock: Sequence,
    n: usize,
    height: f32,
    take: Take,
    sounds: storm_sound::StormSound,
}

struct Take {
    clip: &'static str,
    frame: usize,
    form: Form,
    pos: V,
    lift: f32,
    lens: Lens,
    span: f32,
    speed: f32,
    impact: f32,
}

// Local clip frame, root travel, altitude, and speed. The two forms use
// precisely the same contact frames. Ground speed is tied to stride length.
fn movement(n: usize) -> (&'static str, f32, f32, f32, f32) {
    let f = n as f32;
    let sprint = |begin: f32, end: f32, cycles: f32, stop: f32| {
        let phase = (f - begin) * cycles / (end - begin);
        (
            "run",
            phase.rem_euclid(1.) * 36.,
            stop + 132. * (phase - cycles),
            0.,
            132. * cycles / (end - begin),
        )
    };
    let brake = |begin: f32, stop: f32| {
        let u = ((f - begin) / 17.).min(1.);
        (
            "brake",
            17. * u,
            stop - 17. * (1. - u).powi(3),
            0.,
            3. * (1. - u).powi(2),
        )
    };
    let drop = |end: f32, start: f32| {
        let u = ((f - end + 14.) / 14.).clamp(0., 1.);
        (
            "drop",
            14. * u,
            start - 11. * (1. - u.powi(4)),
            0.,
            3. * u.powi(3),
        )
    };
    let leap = |begin: f32, slam: f32, travel: f32, height: f32, stop: f32| {
        // Slow the middle of the arc, keep both contacts at full speed.
        let u = ((f - begin - 18.) / (slam - begin - 18.)).clamp(0., 1.);
        let t = u + 0.082 * (u * TAU).sin();
        let k = if f < begin + 18. {
            f - begin
        } else if f < slam {
            18. + 60. * t
        } else {
            (78. + f - slam).min(120.)
        };
        (
            "leap",
            k,
            stop + travel * (t - 1.),
            4. * height * t * (1. - t),
            0.,
        )
    };
    match n {
        0..=69 => ("idle", 85. + f * 0.5, -290., 0., 0.),
        70..=83 => drop(84., -279.),
        84..=250 => sprint(84., 251., 4., 249.),
        251..=267 => brake(251., 266.),
        268..=418 => leap(268., 377., 255., 95., -38.),
        419..=543 => (
            "walk",
            (0.25 + (f - 419.) / 62.5).fract() * 60.,
            (f - 419.) * 68. / 62.5 - 272.,
            0.,
            1.09,
        ),
        544..=557 => drop(558., -360.),
        558..=669 => sprint(558., 670., 3., -17.),
        670..=686 => brake(670., 0.),
        687..=713 => ("idle", 120. - (714. - f) * 0.46, 0., 0., 0.),
        714..=803 => ("awaken", f - 714., 0., 0., 0.),
        804..=864 => ("idle", 120. - (865. - f) * 0.47, 0., 0., 0.),
        865..=878 => drop(879., -316.),
        879..=1045 => sprint(879., 1046., 5., 344.),
        1046..=1062 => brake(1046., 361.),
        1063..=1213 => leap(1063., 1172., 327., 142., -38.),
        1214..=1227 => drop(1228., -310.),
        1228..=1379 => sprint(1228., 1380., 5., 350.),
        1380..=1396 => brake(1380., 367.),
        1397..=1548 => leap(1397., 1507., 235., 112., -38.),
        _ => ("idle", (f - 1549.) * 0.5, -38., 0., 0.),
    }
}

// Each composition has a start frame and an exclusive out point. Endpoints
// are [azimuth in radians, tilt, vertical field in art units, lead, headroom].
fn camera(n: usize) -> [f32; 5] {
    let (a, b, from, to) = match n {
        0..=41 => (
            0,
            42,
            [-0.41, 12., 73., 6., 66.],
            [-0.11, 14., 48., 2., 66.],
        ),
        42..=62 => (
            42,
            63,
            [0.65, 19., 61., -22., 22.],
            [0.84, 16., 53., -19., 26.],
        ),
        63..=83 => (
            63,
            84,
            [-0.6, 22., 155., 15., 46.],
            [-0.91, 12., 138., 21., 34.],
        ),
        84..=166 => (
            84,
            167,
            [-1.76, 13., 136., 30., 35.],
            [-1.14, 11., 116., 14., 32.],
        ),
        167..=208 => (
            167,
            209,
            [-0.22, 15., 107., 6., 31.],
            [0.18, 13., 94., -4., 37.],
        ),
        209..=267 => (
            209,
            268,
            [-2.8, 43., 161., 28., 14.],
            [-1.62, 24., 149., 25., 41.],
        ),
        268..=334 => (
            268,
            335,
            [-1.27, 14., 155., 35., 43.],
            [-0.57, 10., 203., 16., 66.],
        ),
        335..=367 => (
            335,
            368,
            [0.14, 11., 154., 0., 73.],
            [0.56, 14., 169., -8., 58.],
        ),
        368..=418 => (
            368,
            419,
            [0.41, 31., 213., -10., 33.],
            [-0.02, 21., 164., 0., 36.],
        ),
        419..=481 => (
            419,
            482,
            [0.42, 11., 126., -9., 44.],
            [0.2, 12., 115., -4., 46.],
        ),
        482..=543 => (
            482,
            544,
            [-0.86, 15., 87., 14., 48.],
            [-0.3, 12., 66., 5., 58.],
        ),
        544..=627 => (
            544,
            628,
            [-2.22, 17., 159., 28., 36.],
            [-3.05, 26., 215., 4., 9.],
        ),
        628..=695 => (
            628,
            696,
            [2.97, 49., 234., -12., -8.],
            [0.56, 41., 261., -14., 27.],
        ),
        696..=745 => (
            696,
            746,
            [0.065, 16., 66., -3., 59.],
            [-0.14, 11., 86., 2., 52.],
        ),
        746..=803 => (
            746,
            804,
            [-0.21, 29., 257., 0., 42.],
            [0.22, 19., 201., 0., 58.],
        ),
        804..=878 => (
            804,
            879,
            [0.59, 12., 178., -7., 65.],
            [-0.38, 11., 166., 8., 65.],
        ),
        879..=962 => (
            879,
            963,
            [0.39, 17., 159., -7., 48.],
            [1.68, 13., 172., -28., 47.],
        ),
        963..=1004 => (
            963,
            1005,
            [1.44, 11., 89., -12., 18.],
            [1.19, 12., 92., -19., 27.],
        ),
        1005..=1062 => (
            1005,
            1063,
            [2.08, 54., 221., -37., 16.],
            [2.98, 39., 231., -4., 22.],
        ),
        1063..=1119 => (
            1063,
            1120,
            [2.52, 30., 247., -37., 32.],
            [1.21, 12., 248., -29., 87.],
        ),
        1120..=1166 => (
            1120,
            1167,
            [1.2, 12., 215., -19., 92.],
            [-0.24, 13., 213., 7., 65.],
        ),
        1167..=1213 => (
            1167,
            1214,
            [-0.12, 49., 284., 1., 14.],
            [-0.64, 25., 220., 18., 48.],
        ),
        1214..=1297 => (
            1214,
            1298,
            [-0.6, 11., 192., 20., 45.],
            [-1.45, 12., 153., 17., 44.],
        ),
        1298..=1338 => (
            1298,
            1339,
            [-1.28, 15., 88., 8., 62.],
            [-0.96, 12., 106., 20., 55.],
        ),
        1339..=1396 => (
            1339,
            1397,
            [-0.46, 12., 149., 14., 44.],
            [0.19, 17., 207., -4., 57.],
        ),
        1397..=1464 => (
            1397,
            1465,
            [-1.32, 14., 208., 46., 58.],
            [-0.13, 11., 204., 4., 88.],
        ),
        1465..=1499 => (
            1465,
            1500,
            [-2.8, 58., 271., 17., 13.],
            [-3.15, 71., 318., 0., 4.],
        ),
        1500..=1590 => (
            1500,
            1591,
            [0.44, 29., 276., -12., 34.],
            [-0.21, 12., 170., 4., 63.],
        ),
        _ => (
            1591,
            1800,
            [0.62, 12., 177., -72., 64.],
            [0.23, 11., 159., -66., 65.],
        ),
    };
    let t = (n - a) as f32 / (b - a) as f32;
    let k = 0.46 * t + 0.54 * Ease::Smooth.sample(t);
    std::array::from_fn(|i| from[i] + (to[i] - from[i]) * k)
}
fn take(n: usize) -> Take {
    let (clip, idx, y, z, speed) = movement(n);
    let form = match n {
        0..=713 => Form::Base,
        714..=803 => Form::Awaken(idx / 60.),
        _ => Form::Charged,
    };
    let f = n as f32;
    let pos = [HOME[0], HOME[1] + y * form.scale()];
    let [angle, tilt, mut span, x, h] = camera(n);
    let theta = tilt.to_radians();
    let lift = z * theta.cos() * form.scale();
    let impact = SLAMS
        .iter()
        .rev()
        .find(|&&k| k <= n)
        .map_or(5., |&k| (n - k) as f32 / 60.);
    let burst = (f - BLAST as f32) / 60.;
    let kick = |x: f32| {
        if x >= 0. {
            (1. - ease(x, 0., 0.38)) * (-5. * x).exp()
        } else {
            0.
        }
    };
    let shock = 0.25 * kick((f - 286.) / 60.)
        + 0.25 * kick((f - 1081.) / 60.)
        + 0.3 * kick((f - 1415.) / 60.)
        + kick(impact)
        + kick(burst)
        + 0.4 * kick(burst + 8. / 60.);
    let mut shake = [(f * 1.78).sin() * 7., (f * 2.35).cos() * 11.].map(|v| v * shock);
    if clip == "run" {
        shake[1] += 1.7 * (idx * TAU / 36.).cos();
    }
    let zoom = Track::new(0.)
        .at(0.10, 1., Ease::Smooth)
        .at(0.66, 0., Ease::Smooth);
    span += zoom.sample(burst + 0.06) * 46. + zoom.sample(impact) * 26.;
    let follow = if (1465..1500).contains(&n) {
        0.41
    } else {
        0.84
    };
    let offset = screen_to_world([x, -(h + lift * follow) / theta.sin()], angle);
    let center = std::array::from_fn(|i| pos[i] + offset[i]);
    Take {
        clip,
        frame: idx.floor() as usize,
        form,
        pos,
        lift,
        span,
        speed,
        impact,
        lens: Lens {
            center,
            angle,
            tilt,
            shake,
        },
    }
}

impl Reel {
    fn zoom(&self) -> f32 {
        self.height / self.take.span
    }
    fn point(&self, point: V) -> V {
        let c = self.take.lens.center;
        let rounded = app::whole(c);
        std::array::from_fn(|i| rounded[i] + (point[i] - c[i]) * self.zoom())
    }

    fn opponents(&self, assets: &Assets, shot: &mut Shot) {
        let (impact, players): (usize, &[(&str, V)]) = match self.n {
            544..=803 => (
                BLAST,
                &[
                    ("shadow", [-98., 4.]),
                    ("saya", [97., 5.]),
                    ("hunt", [76., -79.]),
                ],
            ),
            1465..=1590 => (
                1507,
                &[
                    ("star", [-108., -2.]),
                    ("ice", [107., 21.]),
                    ("shadow", [49., -124.]),
                ],
            ),
            _ => return,
        };
        let dt = (self.n as f32 - impact as f32) / 60.;
        for &(name, side) in players {
            let time = (dt - 0.032).max(0.);
            let u = (time / 0.61).min(1.);
            let repel = 1. + 2.45 * (1. - (1. - u).powi(2));
            let pos = std::array::from_fn(|i| HOME[i] + side[i] * repel);
            let name = format!("{name}-{}", if time > 0. { "knock" } else { "idle" });
            let def = assets.def(&name).unwrap();
            let count = assets.defs[def].paints[0].frames.len();
            let a = shot.spawn(Object {
                def,
                motion: Motion::Free,
                pos: self.point(pos),
                scale: self.zoom(),
                alt: self.zoom() * 48. * 4. * u * (1. - u),
                roll: 0.0001,
                turn: facing(side.map(|x| -x)),
                speed: 0.,
                flash: if time > 0. {
                    0.85 * (1. - ease(time, 0., 0.12))
                } else {
                    0.
                },
                ..Default::default()
            });
            a.frame = Some(if time > 0. {
                ((count - 1) as f32 * u).round() as usize
            } else {
                self.n / 2 % count
            });
            a.shadow = true;
        }
    }
}

impl Play for Reel {
    fn sequence(&mut self) -> Option<&mut Sequence> {
        Some(&mut self.clock)
    }
    fn auto(&mut self, scene: &mut Scene, _: &Assets, _: f32, _: f32) {
        self.n = (self.clock.time() * 60.).round() as usize;
        self.take = take(self.n);
        let lamp = &mut scene.lights[0];
        lamp.pos = self.point(self.take.pos);
        lamp.radius = 140. * self.zoom() * self.take.form.scale();
    }
    fn update(&mut self, sc: &mut Scene, assets: &Assets, _: &Keys, a: f32, dt: f32) {
        self.auto(sc, assets, a, dt);
    }
    fn direct(&self, _: &Scene, assets: &Assets, shot: &mut Shot) {
        let t = &self.take;
        shot.hide_world = true;
        shot.camera = Lens {
            center: app::whole(self.focus()),
            ..t.lens
        };
        let prefix = if t.form == Form::Base {
            "boran-"
        } else {
            "boran-storm-"
        };
        let name = format!("{prefix}{}", t.clip);
        let def = assets.def(&name).unwrap();
        let a = shot.spawn(Object {
            def,
            motion: Motion::Free,
            pos: self.point(t.pos),
            turn: 0.,
            alt: t.lift * self.zoom(),
            scale: self.zoom() * t.form.scale(),
            roll: 0.0001,
            speed: 0.,
            ..Default::default()
        });
        a.frame = Some(t.frame % assets.defs[def].paints[0].frames.len());
        a.shadow = true;
        self.opponents(assets, shot);
    }
    fn has_sound(&self) -> bool {
        true
    }
    fn sound(&mut self, _: &Scene, sound: &mut susuki::sound::Sound, _: f32) {
        self.sounds.update(self.take.form, sound);
    }
    fn frame(&mut self, frame: &mut Frame) {
        let t = &self.take;
        let g = &mut frame.globals;
        let time = self.n as f32 / 60.;
        let power = t.form.power();
        let zoom = self.zoom();
        g.cam[..2].copy_from_slice(&self.focus());
        g.view[3] = zoom;
        g.light[..2].copy_from_slice(&[-0.54, 0.60]);
        g.ground = [0.; 4];
        g.bg = [0.; 4];
        g.ground2 = [0., 0., -1., 0.];
        g.world[2] = 3.;
        g.pushers[10] = [t.pos[0], t.pos[1], 1. - ease(t.lift, 0., 44.), 0.];
        let pos = self.point(t.pos);
        storm_fx::draw(g, pos, zoom, time, t.form, t.clip == "idle");
        let delta = [pos[0] - g.cam[0].round(), pos[1] - g.cam[1].round()];
        let feet = [
            (delta[0] * g.cam[2] - delta[1] * g.cam[3]) / zoom,
            (delta[1] * g.cam[2] + delta[0] * g.cam[3]) * g.view[2] / zoom,
        ];
        g.blink[94] = [time, power, t.impact.min(2.), t.lift];
        g.blink[95] = [feet[0], feet[1], t.lens.angle, t.pos[1] - HOME[1]];
        g.blink[96] = [
            t.speed,
            if t.clip == "run" {
                t.frame as f32 / 36.
            } else {
                -1.
            },
            t.span,
            (self.n >= 1591) as u8 as f32,
        ];
    }
    fn done(&self) -> bool {
        self.n >= LAST
    }
    fn report(&self, _: bool) -> bool {
        println!("Silver Storm / {} frames", self.n + 1);
        self.zoom().is_finite()
    }
    fn focus(&self) -> V {
        self.take.lens.center
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn aerial_contacts_and_awakening_match_the_score() {
        for n in 0..=LAST {
            let t = take(n);
            assert!(t.span > 0. && t.lift >= 0. && t.lens.center.iter().all(|v| v.is_finite()));
        }
        for f in SLAMS {
            assert_eq!(take(f).frame, 78);
            assert_eq!(take(f).lift, 0.);
            assert!(take(f - 1).lift > 0.);
            assert_eq!(take(f).impact, 0.);
        }
        assert_eq!(take(BLAST).form, Form::Awaken(blast::IMPACT));
    }
}
