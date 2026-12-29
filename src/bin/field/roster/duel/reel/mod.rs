//! 40 second in-engine reel. Susuki owns the clock, cuts, shot transforms
//! and score. Only the edit decisions and the players' inputs live here.
use super::camera::View;
use super::*;
use susuki::cinematic::{Ease, Sequence, Shot, Track};
mod blocking;
mod graphics;
use blocking::CUTS;
mod accents;
mod typeface;

pub(super) const FRAMES: u32 = 2400;
const SCORE: &[u8] = include_bytes!("../../../../../../assets/trailer/score.pcm");
pub(super) struct Reel {
    pub clock: Sequence,
    pub frame: u32,
    pub camera: View,
    pub size: V,
    fight: Duel,
    boards: Boards,
    cut: usize,
    pending: usize,
    speed: Track<f32>,
    push: Track<f32>,
    orbit: Track<f32>,
    lift: Track<f32>,
    impact: f32,
    actor_split: usize,
    trace: bool,
    last_change: u32,
    last_beat: u32,
    hits: Vec<accents::Contact>,
}
impl Reel {
    pub fn new(assets: &Assets, size: V) -> Result<Self, String> {
        let mut clock = Sequence::new((FRAMES + 1) as f64 / 60.).with_score(SCORE);
        clock.policy.gameplay = true;
        clock.policy.hud = true;
        clock.policy.input = false;
        for &(f, cue) in &CUTS[1..] {
            clock = clock.cue(f as f64 / 60., cue);
        }
        let (fight, boards) = blocking::place(assets, 0)?;
        Ok(Self {
            clock,
            frame: 0,
            size,
            camera: View::default(),
            fight,
            boards,
            cut: 0,
            pending: 0,
            speed: blocking::speed(0),
            push: Track::new(1.),
            orbit: Track::new(0.65)
                .at(1.19, 0.12, Ease::Smooth)
                .at(2., -0.2, Ease::Smooth),
            lift: Track::new(34.).at(1.7, 18., Ease::Smooth),
            impact: 0.,
            actor_split: 0,
            trace: std::env::var_os("ARENA_TAKE_LOG").is_some(),
            last_change: 0,
            last_beat: 0,
            hits: Vec::new(),
        })
    }
    pub fn cue(&mut self, name: &str) {
        if let Some(i) = CUTS.iter().position(|&(_, s)| s == name) {
            self.pending = i;
        }
    }
    fn cut_to(&mut self, i: usize, assets: &Assets) {
        (self.fight, self.boards) = blocking::place(assets, i).expect("preloaded roster");
        self.cut = i;
        self.last_change = self.frame;
        self.hits.clear();
        self.speed = blocking::speed(i);
        self.impact = 0.;
        let sign = blocking::cast(i).2;
        let (arc, start, finish, height) = match i {
            1 => (0.14, 0.18, -0.23, 26.),
            2 => (-0.19, -0.32, 0.19, 29.),
            3 => (0.33, 0.05, -0.38, 34.),
            4 => (-0.28, 0.17, 0.44, 42.),
            5 => (0.47, 0.25, -0.18, 20.),
            6 => (-0.09, -0.2, 0.31, 32.),
            _ => (0., 0., 0., 24.),
        };
        use Ease::*;
        self.orbit = if i < 7 {
            Track::new(sign * 1.12)
                .at(0.75, sign * 0.68, Smooth)
                .at(1.32, arc, Smooth)
                .at(2.46, start, Smooth)
                .at(4.94, finish, Smooth)
        } else {
            Track::new(0.24 * sign).at(1.7, -0.24 * sign, Smooth)
        };
        self.lift = if i < 7 {
            Track::new(17.)
                .at(0.83, 20., Smooth)
                .at(1.55, height, Smooth)
                .at(3.2, height + 5., Smooth)
                .at(5., height - 7., Smooth)
        } else {
            Track::new(25.).at(1.66, 16., Smooth)
        };
        self.push = Track::new(1.2)
            .at(0.15, 1.02, Smooth)
            .at(0.76, 1., Linear)
            .at(1.48, 0.93, Smooth)
            .at(2.35, 1.1, Smooth)
            .at(2.95, 0.94, Smooth)
            .at(4.42, 1.09, Smooth)
            .at(5., 1.24, Smooth);
    }
    fn relative(&self) -> u32 {
        self.frame.saturating_sub(CUTS[self.cut].0)
    }
    pub fn tick(&mut self, scene: &mut Scene, assets: &Assets, dt: f32) {
        self.frame = ((self.clock.time() + dt) * 60.).round().max(1.) as u32;
        if self.pending != self.cut {
            self.cut_to(self.pending, assets)
        }
        self.hits
            .retain(|h| self.frame.saturating_sub(h.start) < 31);
        let f = self.relative();
        let t = f as f32 / 60.;
        let until = self.speed.sample(t).round().max(1.) as u32;
        self.impact = (self.impact - dt * 4.4).max(0.);
        while self.fight.frame < until {
            let k = blocking::inputs(self.cut, self.fight.frame);
            let before = self.fight.players.each_ref().map(|p| p.roster.a.hp);
            self.fight.step(&mut self.boards, assets, k);
            let after = self.fight.players.each_ref().map(|p| p.roster.a.hp);
            let damage = (before[0] - after[0]).max(before[1] - after[1]);
            if damage > 0. {
                for i in 0..2 {
                    if before[i] > after[i] {
                        self.contact(i, before[i] - after[i]);
                    }
                }
                let punch = (damage / 51.).clamp(0.15, 1.);
                self.impact = self.impact.max(punch);
                if punch > 0.35 {
                    self.last_beat = self.frame;
                }
            }
            if self.trace && (damage > 0. || self.fight.frame.is_multiple_of(30)) {
                let a = self.fight.players.each_ref().map(|p| &p.roster.a);
                println!("T {:04} cut {} src {:3} hp {:.0} {:.0} hit {:.1} xy {:.0} {:.0} {:.0} {:.0} z {:.0} {:.0} {} / {}",self.frame,self.cut,self.fight.frame,after[0],after[1],damage,
                    a[0].p[0],a[0].p[1],a[1].p[0],a[1].p[1],a[0].z,a[1].z,a[0].last,a[1].last);
            }
        }
        self.compose(t, dt);
        self.camera
            .paint(&mut self.fight, &mut self.boards, assets, scene);
        self.actor_split = self.boards.boards[0]
            .objects
            .iter()
            .filter(|o| o.opacity > 0.)
            .count();
    }
    fn compose(&mut self, t: f32, dt: f32) {
        let size = self.size;
        let tall = size[1] > size[0] * 1.18;
        let unit = if tall {
            (size[0] / 542.).min(size[1] / 962.)
        } else {
            (size[0] / 962.).min(size[1] / 542.)
        };
        let is_card = (1..=6).contains(&self.cut);
        let sign = blocking::cast(self.cut).2;
        let f = self.relative();
        let mut angle = self.orbit.sample(t);
        let mut tilt = self.lift.sample(t);
        let mut hard = self.last_change == self.frame
            || f <= 1
            || matches!((self.cut, f), (1, 205) | (2, 261));
        match self.cut {
            1 if f >= 195 => {
                hard |= f == 195;
                let u = smooth((f - 195) as f32 / 105.);
                angle = -0.68 + 0.65 * u;
                tilt = 31. - 11. * u;
            }
            2 if (95..146).contains(&f) => {
                let u = ((f - 95) as f32) / 51.;
                tilt += 19. * (PI * u).sin();
            }
            3 if f > 102 => {
                let u = smooth((f - 102) as f32 / 92.);
                angle = 0.25 - 1.11 * u + 1.39 * smooth((f as f32 - 192.) / 105.);
                tilt = 34. + 9. * u - 18. * smooth((f as f32 - 207.) / 80.);
            }
            4 if (107..161).contains(&f) => {
                hard |= f == 107;
                angle = -0.88 + (f - 107) as f32 / 105.;
                tilt = 16.;
            }
            4 if f >= 161 => {
                hard |= f == 161;
                let u = smooth((f - 161) as f32 / 123.);
                angle = 0.82 - u * 0.98;
                tilt = 34. + 16. * (u * PI).sin();
            }
            5 if f > 72 => {
                let u = smooth((f - 72) as f32 / 93.);
                angle = 0.47 - 0.64 * u + 0.57 * smooth((f as f32 - 176.) / 121.);
                tilt = 20. + 12. * u - 10. * smooth((f as f32 - 211.) / 80.);
            }
            6 if f > 165 => {
                hard |= f == 166;
                angle = -0.29 + 1.04 * smooth((f - 165) as f32 / 139.);
                tilt = 32. + 16. * (PI * (f - 165) as f32 / 139.).sin();
            }
            _ => {}
        }
        if tall {
            // Turn the line of action into the depth of the stage. Screen
            // cropping would cut the projectile away from either its owner
            // or its victim, particularly for Fault Line and Sky Volley.
            let pan = if is_card {
                smooth((f as f32 - 36.) / 37.)
            } else {
                1.
            };
            let turn = match self.cut {
                0 => 1.15 - 0.18 * t,
                1 => 1.16 - 0.065 * t,
                2 => -1.11 + 0.12 * (t * 1.35).sin(),
                3 => 0.76 + 0.34 * (t * 1.6).sin(),
                4 => -1.05 + 0.19 * (t * 1.5).sin(),
                5 => 1.06 + 0.14 * (t * 1.28).sin(),
                6 => -1.08 + 0.22 * (t * 1.4).sin(),
                7 => -0.94 + 0.27 * t,
                8 => 1.12 - 0.14 * t,
                _ => 1.09 + 0.095 * t,
            };
            angle += (turn - angle) * pan;
            tilt += (42. + (tilt - 33.) * 0.52 - tilt) * pan;
            if self.cut == 4 && (107..161).contains(&f) {
                angle = -0.96 + (f - 107) as f32 / 113.;
                tilt = 17.;
            }
        }
        let (squash, rise) = tilt.to_radians().sin_cos();
        let mut view = View {
            angle,
            tilt,
            ..View::default()
        };
        let [a, b] = self.fight.players.each_ref().map(|p| &p.roster.a);
        let pa = a.p;
        let pb = b.p;
        let midpoint = mix(pa, pb, 0.5);
        let ay =
            ((pa[0] - midpoint[0]) * angle.sin() + (pa[1] - midpoint[1]) * angle.cos()) * squash;
        let by = -ay;
        let top = (ay - (a.z + 99. * a.scale) * rise).min(by - (b.z + 99. * b.scale) * rise);
        let bottom = (ay - a.z * rise).max(by - b.z * rise);
        let height = (top + bottom) * 0.5
            - if matches!(self.cut, 1 | 2 | 9) {
                19.
            } else {
                5.
            };
        let center = add(midpoint, screen_to_world([0., height / squash], angle));
        let [dx, dy] = sub(pa, pb);
        let span = (dx * angle.cos() - dy * angle.sin()).abs();
        let vertical = bottom - top;
        let cap = match self.cut {
            0 => 2.79,
            1 => 2.39,
            2 => 2.25,
            3 => 2.89,
            4 => 2.38,
            5 => 1.85,
            6 => 2.73,
            7 => 2.73,
            8 => 2.47,
            9 => 2.07,
            _ => 1.7,
        };
        let pull = if self.cut == 2 && t > 2.65 {
            smooth((t - 2.65) * 2.1) * 90.
        } else {
            0.
        };
        let padding = if a.scale > 1.5 { 225. } else { 112. };
        let zoom = if tall {
            (462. / (span + padding * 0.86 + pull * 0.4))
                .min(767. / (vertical + 65. + pull))
                .min(cap * 1.25)
        } else {
            (843. / (span + padding + pull))
                .min(421. / (vertical + 55. + pull))
                .min(cap)
        };
        let zoom =
            zoom * if is_card {
                self.push.sample(t).min(1.055)
            } else {
                1.
            } * unit;
        let reveal = if is_card {
            1. - smooth((t - 0.84) / 0.42)
        } else {
            0.
        };
        let close = if tall {
            match self.cut {
                2 => 3.81,
                3 => 3.94,
                4 => 3.74,
                5 => 3.54,
                _ => 4.21,
            }
        } else if self.cut == 2 {
            3.28
        } else {
            3.60
        } * self.push.sample(t)
            * unit
            / a.scale;
        let offset = screen_to_world(
            [
                if tall {
                    if self.cut == 4 {
                        -68. * unit / close
                    } else {
                        0.
                    }
                } else {
                    sign * size[0] * 0.22 / close
                },
                -(43. * a.scale * rise
                    + a.z * rise
                    + if tall {
                        if self.cut == 5 {
                            191. * unit / close
                        } else {
                            167. * unit / close
                        }
                    } else {
                        0.
                    })
                    / squash,
            ],
            angle,
        );
        view.center = mix(center, add(pa, offset), reveal);
        view.zoom = zoom + (close - zoom) * reveal;
        if self.cut == 4 && (107..161).contains(&f) {
            let u = smooth((f - 107) as f32 / 54.);
            view.zoom = (2.44 + u * 0.62) * unit * if tall { 1.45 } else { 1. };
            view.center = add(
                pa,
                screen_to_world(
                    [if tall { -12. } else { -68. }, -(a.z + 27.) * rise / squash],
                    angle,
                ),
            );
        }
        if !hard {
            let w = 1.
                - (-dt
                    * if reveal > 0. || self.cut == 4 && f < 165 {
                        30.
                    } else {
                        17.
                    })
                .exp();
            view.center = mix(self.camera.center, view.center, w);
            view.zoom = self.camera.zoom + (view.zoom - self.camera.zoom) * w;
        }
        // A snap-back or knockback may move further than the camera
        // damping in a frame. Clamp it in screen coordinates after easing.
        if reveal <= 0.01 && !(self.cut == 4 && (107..161).contains(&f)) {
            let (s, c) = angle.sin_cos();
            let [u, v] = sub(view.center, midpoint);
            let safe_w = (size[0] * 0.5 - 53. * unit) / view.zoom;
            let safe_h = (size[1] * 0.5 - 34. * unit) / view.zoom;
            let pad = (0.5 * span + 42. * a.scale.max(b.scale)).max(1.);
            let want = (vertical * 0.5 + 9.).max(1.);
            view.zoom = view
                .zoom
                .min((size[0] * 0.5 - 53. * unit) / pad)
                .min((size[1] * 0.5 - 34. * unit) / want);
            let x_allow = (safe_w - pad).max(0.);
            let y_allow = (safe_h - want).max(0.);
            let mid = (top + bottom) * 0.5;
            let x = (u * c - v * s).clamp(-x_allow, x_allow);
            let y = ((u * s + v * c) * squash).clamp(mid - y_allow, mid + y_allow);
            view.center = add(midpoint, screen_to_world([x, y / squash], angle));
        }
        // A brief reverse angle follows the receiver through the landing.
        // Cut back to both combatants on the next attack. A normal match
        // always uses the shared wide camera and never has these inserts.
        let insert = match self.cut {
            1 if (172..205).contains(&f) => Some((172, 33., 2.45, -1.)),
            2 if (224..261).contains(&f) => Some((224, 37., 2.55, 1.)),
            _ => None,
        };
        if let Some((from, duration, scale, side)) = insert {
            let u = smooth((f - from) as f32 / duration);
            let dir = if tall { 0.79 } else { 0.31 };
            view.angle = side * (dir - 0.42 * u);
            view.tilt = if self.cut == 1 {
                21. + 13. * u
            } else {
                24. - 6. * u
            };
            let (squash, rise) = view.tilt.to_radians().sin_cos();
            let at = (b.z + 24. + 9. * (1. - u)) * rise;
            view.center = add(
                pb,
                screen_to_world([side * (27. - 23. * u), -at / squash], view.angle),
            );
            view.zoom = (scale + u * 0.44) * unit * if tall { 1.20 } else { 1. };
        }
        // Stay wide for the cast, then show the seam closing behind the
        // target. The following cut goes straight into the two ultimates.
        if self.cut == 8 && f >= 62 {
            let u = smooth((f - 62) as f32 / 38.);
            view.angle = if tall {
                0.51 - 0.60 * u
            } else {
                -0.07 - 0.45 * u
            };
            view.tilt = 29. - 6. * u;
            let (squash, rise) = view.tilt.to_radians().sin_cos();
            let lead = if tall { -8. } else { -34. + 17. * u };
            view.center = add(
                pb,
                screen_to_world([lead, -(b.z + 40.) * rise / squash], view.angle),
            );
            view.zoom = (3.40 + 0.46 * u) * unit * if tall { 1.16 } else { 1. };
        }
        self.camera = view;
    }
    pub fn direct(&self, scene: &Scene, shot: &mut Shot) {
        // Shot instances are temporary. Keyframed exposure and camera shake
        // change only this edit and never alter combat or subsequent takes.
        shot.camera.angle = self.camera.angle;
        shot.camera.tilt = self.camera.tilt;
        shot.camera.center = app::whole(self.camera.center);
        let shake = self.impact * self.impact * 4.7;
        shot.camera.shake = [
            (shot.time * 157.).sin() * shake,
            (shot.time * 209.).cos() * shake,
        ];
        if (1..=6).contains(&self.cut) && self.relative() < 49 {
            for j in self.actor_split..scene.objects.len() {
                shot.hide(j)
            }
            if let Some(fighter) = shot.actor(scene, 0) {
                fighter.object.flash += 0.12 * (1. - smooth(self.relative() as f32 / 10.));
            }
        }
        self.motes(shot);
        if self.cut == 10 {
            shot.hide_world = true;
        }
    }
    pub fn light(&self, frame: &mut Frame) {
        self.camera.lights(&self.fight, frame);
        self.glow(frame);
        let tint = self.fight.players[0].roster.hero().color();
        let g = &mut frame.globals;
        g.game_fx[0] = u32::from_be_bytes([0, tint[0], tint[1], tint[2]]) as f32;
        g.game_fx[1] = self.frame as f32 / 60.;
        g.game_fx[2] = if (1..=6).contains(&self.cut) {
            1. - smooth((self.relative() as f32 - 43.) / 24.)
        } else {
            0.
        };
    }
}
