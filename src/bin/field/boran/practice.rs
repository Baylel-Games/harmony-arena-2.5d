//! Same input and substeps for the playable court and --scene boran-combo.
use super::*;

impl Demo {
    // Inverse projection through the chest, with the same camera and zoom
    // as draw(). A press over a visible daruma uses its feet, never a search
    // for other enemies in the attack sector.
    pub(super) fn aim(&self, pointer: Option<V>) -> Option<f32> {
        let p = pointer?;
        let (s, c) = self.angle.sin_cos();
        let (squash, up) = self.tilt.to_radians().sin_cos();
        let focus = self.focus();
        let relative = |at: V| {
            let dx = at[0] - focus[0];
            let dy = at[1] - focus[1];
            [
                (p[0] - self.view[0] * 0.5) / self.zoom - (dx * c - dy * s),
                (p[1] - self.view[1] * 0.5) / self.zoom - (dx * s + dy * c) * squash,
            ]
        };
        if let Some(court) = &self.court {
            if let Some(t) = court
                .targets
                .iter()
                .filter(|t| t.hp > 0.)
                .filter_map(|t| {
                    let [x, y] = relative(t.pos);
                    let height = (27. * up + 10. * squash).max(14.);
                    let score =
                        (x / 19.).powi(2) + ((y + (24. + t.height()) * up) / height).powi(2);
                    (score <= 1.).then_some((score, t.pos))
                })
                .min_by(|a, b| a.0.total_cmp(&b.0))
            {
                let v = std::array::from_fn(|i| t.1[i] - self.body.pos[i]);
                if v[0].hypot(v[1]) > 1. {
                    return Some(facing(v));
                }
            }
        }
        let [x, y] = relative(self.body.pos);
        let y = (y + 42. * up * self.storm.form.scale()) / squash;
        (x.hypot(y) * self.zoom > 5.).then(|| facing(screen_to_world([x, y], self.angle)))
    }

    pub(super) fn control(
        &mut self,
        direction: V,
        aim: Option<f32>,
        walk: bool,
        held: bool,
        dt: f32,
    ) {
        let mut left = dt.min(0.1);
        while left > 0.000001 {
            let tick = self.combo.split(left.min(STEP));
            let input = fists::Input {
                direction,
                aim,
                walk,
                held,
                charged: self.storm.form == Form::Charged,
                scale: self.storm.form.scale(),
            };
            let punching = self.combo.tick(
                &mut self.body,
                &self.world,
                self.court.as_mut(),
                input,
                self.storm.busy() || self.clap.busy() || self.leap.busy() || self.cry.busy(),
                tick,
            );
            let clapping = !punching && self.clap.busy();
            let jumping = !punching && self.leap.busy();
            let crying = !punching && self.cry.busy();
            if crying {
                self.cry.stride(&mut self.body, &self.world, direction, walk, tick);
            } else if !punching && !clapping && !jumping {
                self.storm
                    .advance(&mut self.body, &self.world, direction, walk, tick);
            }
            if let Some(court) = &mut self.court {
                court.update(self.storm.form, self.body.pos, tick);
            }
            self.clap.tick(
                &mut self.body,
                &self.world,
                self.court.as_mut(),
                self.storm.form,
                clapping,
                tick,
            );
            self.leap.tick(
                &mut self.body,
                &self.world,
                self.court.as_mut(),
                self.storm.form,
                jumping,
                tick,
            );
            self.cry.tick(&mut self.body, self.storm.form, crying, tick);
            left -= tick;
        }
        let open = self.combo.active()
            || self.clap.busy()
            || self.leap.busy()
            || self.cry.frame().is_some_and(|f| f > 32.);
        // Keep the entire sweep in the picture across combo links.
        let rate = if open { 15. } else { 5. };
        self.wide += ((open as u8 as f32) - self.wide) * (1. - (-dt * rate).exp());
    }

    // Three takes through the interactive controller. Empty court, one
    // nearby target after a run, then both targets in the awakened form.
    pub(super) fn demo_cry(&mut self, dt: f32) {
        let n = (self.time * 60.).round() as usize;
        let (take, f) = ((n / 180) % 3, n % 180);
        let u = motion::ease(f as f32, 0., 160.);
        let (a, tilt) = match take {
            0 => (-0.44 + 0.69 * u, 17.),
            1 => (-1.42 + 0.86 * u, 29.),
            _ => (0.62 - 1.06 * u, 21.),
        };
        self.angle = a + self.offset;
        self.tilt = self.fixed_tilt.unwrap_or(tilt);
        let start = if take == 1 { 36 } else { 17 };
        if f == 0 {
            self.body = Body::new();
            self.storm = Storm::default();
            self.combo = Default::default();
            self.cry = Default::default();
            self.wide = 0.;
            self.low = 0.;
            self.court = (take != 0).then(|| blast::Court::new(HOME));
            if take == 1 {
                self.body.pos[1] -= 94.;
                if let Some(court) = &mut self.court {
                    court.targets[1].pos[0] = HOME[0] + cry::radius(self.storm.form) + 20.;
                    court.targets[1].previous = court.targets[1].pos;
                }
            }
            if take == 2 {
                self.storm.form = Form::Charged;
            }
        }
        if f == start {
            self.cry.request(self.body.pos, self.storm.form, self.court.as_ref());
        }
        let movement = if take == 1 && f >= 120 {
            [0.85, 0.52]
        } else if take == 1 && f < start {
            [0., 1.]
        } else {
            [0.; 2]
        };
        self.control(movement, Some(0.), false, false, dt);
        self.low += (self.body.drop - self.low) * (1. - (-dt * 9.).exp());
    }

    // The preview uses the same skill controller as C. Keep both actors
    // inside the hit circle and separate them along the camera's right axis.
    pub(super) fn demo_leap(&mut self, dt: f32) {
        let n = (self.time * 60.).round() as usize;
        let (take, f) = ((n / 135) % 4, n % 135);
        let t = motion::ease(f as f32, 0., 134.);
        let (angle, tilt, travel) = match take {
            0 => (-1.11 - 0.31 * t, 18., 342.),
            1 => (-2.85 - 0.65 * t, 38., primal::RANGE),
            2 => (-0.17 - 0.32 * t, 19., 173.),
            _ => (-2.23 + 0.48 * t, 26., 488.),
        };
        let start = if take == 1 { 32 } else { 18 };
        self.angle = angle + self.offset;
        // A fixed --tilt also overrides the engine's projection. Keep the
        // lens, jump and HUD on that same projection throughout the take.
        self.tilt = self.fixed_tilt.unwrap_or(tilt);
        if f == 0 {
            self.body = Body::new();
            self.storm = Storm::default();
            self.combo = Default::default();
            self.clap = Default::default();
            self.leap = Default::default();
            if take == 3 {
                self.storm.form = Form::Charged;
            }
            if take == 1 {
                self.body.pos[1] -= 105.;
            }
            self.low = 0.;
            self.wide = 0.;
            let mut court = blast::Court::new(HOME);
            for (target, x) in court.targets.iter_mut().zip([-105., 105.]) {
                let offset =
                    screen_to_world([x, if x < 0. { 19. } else { -12. }], self.angle - 0.12);
                target.pos = [HOME[0] + offset[0], HOME[1] + travel + offset[1]];
                target.previous = target.pos;
            }
            court.moving = take == 1;
            self.court = Some(court);
        }
        if f == start {
            self.leap.request([HOME[0], HOME[1] + travel]);
        }
        let movement = if take == 1 && f < start {
            [0., 1.]
        } else {
            [0.; 2]
        };
        self.control(movement, Some(0.), false, false, dt);
        self.low += (self.body.drop - self.low) * (1. - (-dt * 9.).exp());
    }

    // Four cuts through the live combat path. Each take starts fresh,
    // from a stationary windup to a running cast and a charged wide shot.
    pub(super) fn demo_clap(&mut self, dt: f32) {
        let n = (self.time * 60.).round() as usize;
        let (take, f) = ((n / 120) % 4, n % 120);
        if f == 0 {
            self.body = Body::new();
            self.storm = Storm::default();
            self.combo = Default::default();
            self.clap = Default::default();
            self.court = None;
            if take == 3 {
                self.storm.form = Form::Charged;
            }
            if take >= 2 {
                // One strafing target on the flank, the other at range.
                let mut court = blast::Court::spar(HOME, 0.);
                for (target, [x, y]) in court.targets.iter_mut().zip([[-162., 125.], [85., 288.]]) {
                    target.pos = [HOME[0] + x, HOME[1] + y];
                    target.previous = target.pos;
                }
                court.moving = true;
                self.court = Some(court);
            }
            if take == 2 {
                self.body.pos[1] -= 102.;
            }
            self.low = 0.;
        }
        let t = motion::ease(f as f32, 0., 119.);
        let (a, tilt) = match take {
            0 => (-0.31 - 0.23 * t, 16.),
            1 => (-1.42 + 0.32 * t, 22.),
            2 => (-2.85 - 0.35 * t, 48.),
            _ => (-2.01 - 0.54 * t, 29.),
        };
        self.angle = a + self.offset;
        self.tilt = self.fixed_tilt.unwrap_or(tilt);
        let start = if take == 2 { 32 } else { 17 };
        if f == start {
            self.clap.request(0.);
        }
        let movement = if take == 2 && f < start {
            [0., 1.]
        } else {
            [0.; 2]
        };
        self.control(movement, Some(0.), false, false, dt);
        self.wide = 1.;
        self.low += (self.body.drop - self.low) * (1. - (-dt * 9.).exp());
    }

    pub(super) fn demo_combo(&mut self, dt: f32) {
        let n = (self.time * 60.).round() as usize;
        let f = n as f32;
        let (angle, tilt) = match n {
            0..=170 => (-0.82 - 0.50 * motion::ease(f, 0., 170.), 17.),
            171..=317 => (-2.51 - 0.7 * motion::ease(f, 171., 317.), 38.),
            318..=410 => (0.09 - 0.15 * motion::ease(f, 318., 410.), 25.),
            _ => (2.43 + 0.96 * motion::ease(f, 411., 600.), 31.),
        };
        self.tilt = self.fixed_tilt.unwrap_or(tilt);
        self.angle = angle + self.offset;
        if n == 0 {
            self.court = None;
        }
        if n == 171 || n == 318 {
            self.body = Body::new();
            self.combo = Default::default();
            self.court = Some(blast::Court::spar(HOME, 0.));
            if n == 171 {
                self.body.pos[1] -= 83.;
            }
            self.low = 0.;
            self.wide = 0.;
        }
        if n == 318 {
            self.storm.request();
        }
        let movement = match n {
            171..=203 => [0., 1.],
            204..=219 => [1., 0.],
            220..=254 => [-1., 0.],
            255..=272 => [1., 0.],
            _ => [0., 0.],
        };
        let held = matches!(n,12..=158|204..=276|415..=561);
        let yaw = if (204..=276).contains(&n) {
            facing([HOME[0] - self.body.pos[0], HOME[1] + 86. - self.body.pos[1]])
        } else {
            0.
        };
        self.control(movement, Some(yaw), false, held, dt);
        // Frame each take once, independent of the run-to-strike zoom.
        self.wide = if (318..411).contains(&n) { 0. } else { 1. };
        self.low += (self.body.drop - self.low) * (1. - (-dt * 9.).exp());
    }
}
