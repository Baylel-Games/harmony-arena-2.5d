use super::*;

// Camera input belongs to the local player. Never include it in a command,
// rollback snapshot or the shared simulation. Window resizing keeps the same
// field of view at a given aspect ratio, independently of native pixel density.
#[derive(Default)]
pub(super) struct FreeCamera {
    pub input: UiInput,
    center: Option<V>,
    drag: Option<V>,
    // F changes the player's preference. Death temporarily permits panning
    // without changing that preference for the next life.
    manual: bool,
    down: bool,
    round: u16,
}

impl FreeCamera {
    fn pan(&mut self, size: V, input: UiInput) -> V {
        let drag = self.drag.take();
        let Some(p) = input.pointer else { return O };
        if input.pan_held {
            self.drag = Some(p);
            return drag.map_or(O, |last| sub(last, p));
        }
        // Don't continue scrolling on the frame the mouse is released.
        if drag.is_some() {
            return O;
        }
        let edge = (size[0].min(size[1]) * 0.028).clamp(6., 24.);
        let direction: V = std::array::from_fn(|i| {
            smooth(1. - (size[i] - p[i]) / edge) - smooth(1. - p[i] / edge)
        });
        let speed = size[0].min(size[1] * 16. / 9.) * 1.12;
        mul(limited(O, direction, 1.), speed * input.dt.clamp(0., 0.05))
    }

    pub fn place(&mut self, view: &mut View, size: V, player: &Field, twin: bool, round: u16) {
        let input = std::mem::take(&mut self.input);
        if input.toggle_follow {
            self.manual = !self.manual;
        }
        let down = player.roster.a.hp <= 0.;
        // Recenter once on respawn even in manual mode, then honor F again.
        let reset = round != self.round || (!down && (self.down || !self.manual));
        self.round = round;
        self.down = down;
        view.viewport = size;
        view.zoom = play_zoom(size);
        let (squash, rise) = view.tilt.to_radians().sin_cos();
        let squash = squash.max(0.1);
        let Some(center) = self.center.filter(|_| !reset) else {
            // Follow the hero's chest even above a corner of the map.
            self.drag = None;
            let lift = (35. + player.roster.height()) * rise / squash;
            view.center = add(player.position, screen_to_world([0., -lift], view.angle));
            self.center = Some(view.center);
            return;
        };
        let [dx, dy] = self.pan(size, input);
        let delta = screen_to_world([dx / view.zoom, dy / (squash * view.zoom)], view.angle);
        let at = add(center, delta);

        // A rotated corner combines both world margins along a screen axis.
        // Project them back and fit the pair inside 62% of each half-screen.
        let half = if twin {
            siege::HALF
        } else {
            [meadow::LIMIT; 2]
        };
        let (s, c) = view.angle.sin_cos();
        let (s, c) = (s.abs(), c.abs());
        let x = 0.5 * size[0] / view.zoom;
        let y = 0.5 * size[1] / (squash * view.zoom);
        let extent = [c * x + s * y, s * x + c * y];
        let fit_x = x / (c * extent[0] + s * extent[1]).max(1.);
        let fit_y = y / (s * extent[0] + c * extent[1]).max(1.);
        view.center = std::array::from_fn(|i| {
            let margin = (0.62 * fit_x.min(fit_y) * extent[i]).min(half[i] * 0.68);
            let limit = half[i] - margin;
            // After leaving follow mode outside the pan bounds, allow motion back
            // in without snapping the camera or scrolling farther out.
            at[i].clamp(
                (HOME[i] - limit).min(center[i]),
                (HOME[i] + limit).max(center[i]),
            )
        });
        self.center = Some(view.center);
    }

    pub fn place_match<const N: usize>(
        &mut self,
        view: &mut View,
        size: V,
        duel: &Contest<N>,
        local: usize,
    ) {
        let (map, left, winner) = match (&duel.siege, duel.phase) {
            (Some(map), Phase::Finish(left, winner)) => (map, left, winner),
            (Some(map), Phase::Won(winner)) => (map, 0, winner),
            _ => {
                return self.place(
                    view,
                    size,
                    &duel.players[local],
                    duel.siege.is_some(),
                    duel.round,
                )
            }
        };
        // Both cores fall on a draw. Show the local team's in that case.
        let side = match winner {
            0 => 1,
            1 => 0,
            _ => local & 1,
        };
        let core = map.posts[side * siege::PER_SIDE + siege::CORE].p;
        self.input = UiInput::default();
        self.drag = None;
        view.viewport = size;
        view.zoom = play_zoom(size);
        let lift = 50. / view.tilt.to_radians().tan();
        let goal = add(core, screen_to_world([0., -lift], view.angle));
        // Cut across distant lanes before the short burst is gone. For a
        // nearby core, ease from the last live view on the simulation clock.
        let from = self.center.unwrap_or(goal);
        view.center = if dist(from, goal) * view.zoom > size[0].min(size[1]) * 0.35 {
            goal
        } else {
            mix(from, goal, smooth((FINISH - left) as f32 / 12.))
        };
    }
}

/// A local presentation transform only. It never feeds viewport-dependent
/// positions back into the authoritative states.
#[derive(Clone, Copy)]
pub(super) struct View {
    pub center: V,
    pub viewport: V,
    pub angle: f32,
    pub tilt: f32,
    pub zoom: f32,
    pub viewer: Option<usize>,
    pub ids: [usize; MAX_PLAYERS],
}
impl Default for View {
    fn default() -> Self {
        Self {
            center: HOME,
            viewport: [800., 450.],
            angle: 0.,
            tilt: TILT,
            zoom: 1.,
            viewer: None,
            ids: std::array::from_fn(|i| i),
        }
    }
}
impl View {
    pub fn fit<const N: usize>(&mut self, duel: &Contest<N>, size: V, dt: f32, snap: bool) {
        self.viewport = size;
        if let Some(map) = &duel.siege {
            let team = self.viewer.unwrap_or(0);
            let f = &duel.players[team];
            let a = &f.roster.a;
            let follow = if snap { 1. } else { 1. - (-dt * 12.6).exp() };
            let (squash, rise) = self.tilt.to_radians().sin_cos();
            let desired = (size[1] / 555.)
                .clamp(0.65, 1.08)
                .min((size[0] / 880.).max(0.37));
            let out = if a.z > 96. { (a.z - 96.) * 0.00072 } else { 0. };
            let mut center = f.position;
            if map.down(team) && map.respawn[team] < 90 {
                let t = smooth(1. - map.respawn[team] as f32 / 90.);
                center = mix(center, siege::Battlefield::<N>::spawn_point(team), t);
            }
            if let Phase::Finish(n, w) = duel.phase {
                if w < 2 {
                    center = mix(
                        center,
                        map.posts[(1 - w as usize) * siege::PER_SIDE + siege::CORE].p,
                        smooth((FINISH - n) as f32 / 32.),
                    );
                }
            }
            let vertical = (38. + a.z.max(0.) * 0.65) * rise / squash;
            let look = if a.vel == O {
                O
            } else {
                limited(O, mul(a.vel, 0.12), 42.)
            };
            self.zoom += (desired * (1. - out.min(0.28)) - self.zoom) * follow;
            // Keep the outside of the wall in the margin. A limited
            // correction still leaves room to see above a jumping hero.
            let (s, c) = self.angle.sin_cos();
            let hx = 0.5 * size[0] / self.zoom;
            let hy = 0.5 * size[1] / (squash * self.zoom);
            let visible = [c.abs() * hx + s.abs() * hy, s.abs() * hx + c.abs() * hy];
            let mut goal = add(
                add(center, look),
                screen_to_world([0., -vertical], self.angle),
            );
            let correction = std::array::from_fn(|i| {
                let bound = (siege::HALF[i] - 0.79 * visible[i]).max(0.);
                let d = goal[i] - HOME[i];
                d.clamp(-bound, bound) - d
            });
            let screen = screen_to_world(correction, -self.angle);
            let bounded = [
                screen[0].clamp(-hx * 0.49, hx * 0.49),
                screen[1].clamp(-hy * 0.34, hy * 0.34),
            ];
            goal = add(goal, screen_to_world(bounded, self.angle));
            self.center = if dist(self.center, goal) > 620. {
                goal
            } else {
                mix(self.center, goal, follow)
            };
            return;
        }
        let mut min = [f32::INFINITY; 2];
        let mut max = [f32::NEG_INFINITY; 2];
        let (s, c) = self.angle.sin_cos();
        let (squash, rise) = self.tilt.to_radians().sin_cos();
        for (i, p) in duel.players.iter().enumerate() {
            if N > 2 && p.roster.a.hp <= 0. && duel.players.iter().any(|q| q.roster.a.hp > 0.) {
                continue;
            }
            // The rival can follow the illusion, never the vanished player's
            // actual movements. The neutral cinematic camera can see both.
            let hidden = self.viewer.is_some_and(|viewer| viewer != i)
                && p.ward.concealed()
                && !p.roster.knocked_out();
            let at = if hidden {
                let Some(at) = p.ward.decoy() else { continue };
                at
            } else {
                p.position
            };
            let [x, y] = sub(at, HOME);
            let u = x * c - y * s;
            let v = (y * c + x * s) * squash;
            let a = &p.roster.a;
            let radius = 45. * a.scale.max(1.);
            min[0] = min[0].min(u - radius);
            max[0] = max[0].max(u + radius);
            let z = if hidden { 0. } else { a.z.max(0.) };
            min[1] = min[1].min(v - (z + 100. * a.scale) * rise - 15.);
            max[1] = max[1].max(v + 20.);
        }
        // A knocked-out spectator cannot follow the real body of a vanished survivor.
        if !min[0].is_finite() {
            return;
        }
        let room = [
            (size[0] - 109.).max(200.),
            (size[1] - if size[1] < 295. { 94. } else { 125. }).max(124.),
        ];
        let span = sub(max, min);
        let zoom = (room[0] / span[0])
            .min(room[1] / span[1])
            .clamp(0.055, 1.12);
        let [x, y] = mix(min, max, 0.5);
        let goal = add(HOME, screen_to_world([x, y / squash], self.angle));
        let f = if snap { 1. } else { 1. - (-dt * 17.).exp() };
        self.zoom = (self.zoom + (zoom - self.zoom) * f).min(zoom);
        self.center = mix(self.center, goal, f);
        // Keep both subjects inside the safe area even during rapid leaps.
        let [dx, dy] = sub(self.center, goal);
        let head = [
            (room[0] / self.zoom - span[0]).max(0.) * 0.5,
            (room[1] / self.zoom - span[1]).max(0.) * 0.5 / squash,
        ];
        self.center = add(
            goal,
            screen_to_world(
                [
                    (dx * c - dy * s).clamp(-head[0], head[0]),
                    (dy * c + dx * s).clamp(-head[1], head[1]),
                ],
                self.angle,
            ),
        );
    }
    pub fn paint<const N: usize>(
        &self,
        duel: &mut Contest<N>,
        boards: &mut Stages<N>,
        assets: &Assets,
        scene: &mut Scene,
    ) {
        scene.objects.clear();
        let center = app::whole(self.center);
        if !scene.lights.is_empty() && scene.lights.len() < N {
            scene.lights.resize(N, scene.lights[0]);
        }
        // Never reveal invisible opponents by fading a plant around them.
        let subjects = duel.players.each_ref().map(|p| {
            if p.ward.concealed() || p.ward.phasing() || p.roster.knocked_out() {
                (ABSENT, 0.)
            } else {
                (p.position, p.roster.height() + 44.)
            }
        });
        for (i, p) in duel.players.iter_mut().enumerate() {
            let src = &mut boards.boards[i];
            p.tilt = self.tilt;
            p.paint(src, assets);
            let pool_len = src.objects.len();
            p.draw_carried(src, assets);
            p.reveal_fighters(src, self.angle);
            p.reveal_grove(src, assets, self.angle, &subjects);
            if self.viewer == Some(i) && !p.roster.a.fx.owner_aim.is_empty() {
                let rise = self.tilt.to_radians().cos();
                src.objects.extend(p.roster.a.fx.owner_aim.iter().cloned().map(|mut o| {
                    o.alt *= rise;
                    o
                }));
            }
            p.tilt = TILT;
            let vanished = p.ward.concealed() && !p.roster.knocked_out();
            let hidden = vanished
                && self.viewer.is_some_and(|viewer| {
                    viewer != i && (duel.siege.is_none() || (viewer ^ i) & 1 != 0)
                });
            for (slot, obj) in src.objects.iter().enumerate() {
                if hidden && (slot <= p.hero + POOL || slot >= pool_len) {
                    continue;
                }
                if obj.opacity <= 0. {
                    continue;
                }
                let mut o = obj.clone();
                if self.viewer == Some(i) && vanished && slot == p.hero {
                    o.opacity = 0.84;
                }
                o.pos = mix(center, o.pos, self.zoom);
                o.scale *= self.zoom;
                o.alt *= self.zoom;
                scene.objects.push(o);
            }
            // Articulated parts and aiming guides are local to this view.
            src.objects.truncate(pool_len);
            if vanished && !hidden {
                if let Some(mut weapon) = p.ward.private_blade.clone() {
                    weapon.pos = mix(center, weapon.pos, self.zoom);
                    weapon.scale *= self.zoom;
                    weapon.alt *= self.zoom * self.tilt.to_radians().cos();
                    scene.objects.push(weapon);
                }
            }
            if let Some(light) = scene.lights.get_mut(i) {
                light.pos = mix(center, p.position, self.zoom);
                light.radius = 118. * self.zoom;
                light.strength = if p.ward.concealed() { 0. } else { 1.65 };
            }
        }
        if let Some(map) = &duel.siege {
            map.paint(self, duel, scene);
        }
    }
    pub fn lights<const N: usize>(&self, duel: &Contest<N>, frame: &mut Frame) {
        let g = &mut frame.globals;
        g.view[3] = self.zoom;
        g.ground = [0.; 4];
        g.bg = [0.; 4];
        g.light[0] = -0.54;
        g.light[1] = 0.60;
        let missing = if duel.siege.is_some() {
            ABSENT
        } else {
            [1.; 2]
        };
        let feet: [V; N] = std::array::from_fn(|i| {
            let p = &duel.players[i];
            if (p.ward.concealed()
                && self.viewer.is_some_and(|viewer| {
                    viewer != i && (duel.siege.is_none() || (viewer ^ i) & 1 != 0)
                }))
                || p.ward.phasing()
                || p.roster.knocked_out()
            {
                missing
            } else {
                p.position
            }
        });
        if N > 2 || duel.siege.is_some() {
            // The valley crosses zero on both axes. Use the final six
            // uniforms for full coordinates, as read by group_markers.
            g.world[2] = N as f32;
            let first = g.pushers.len() - MAX_PLAYERS;
            g.pushers[first..].fill([0.; 4]);
            for (i, p) in feet.iter().enumerate() {
                let shown = *p != missing
                    && duel.players[i].roster.a.hp > 0.
                    && duel.siege.as_ref().is_none_or(|m| !m.down(i));
                let own = self.viewer == Some(i);
                let tint = if duel.siege.is_some() {
                    (i ^ self.viewer.unwrap_or(0)) & 1
                } else {
                    self.ids[i]
                };
                g.pushers[first + i] = [
                    p[0],
                    p[1],
                    if shown { 1. } else { 0. },
                    (tint + if own { 8 } else { 0 }) as f32,
                ];
            }
        }
        // Only visible casters contribute to the shared floor and air pass.
        let mut count = 0;
        for (i, p) in duel.players.iter().enumerate() {
            if feet[i] != missing
                && p.roster.hero() == Ghoul
                && p.roster.a.hp > 0.
                && duel.siege.as_ref().is_none_or(|map| !map.down(i))
            {
                g.player_fx[count] = p.roster.ghoul_lighting();
                count += 1;
            }
        }
        g.world[3] = count as f32;
        let packed = feet[1][0].round() + feet[1][1].round() * 2048.;
        g.ground2 = [feet[0][0], feet[0][1], -packed, 0.];
        if let Some(map) = &duel.siege {
            g.ground2 = [feet[0][0], feet[0][1], -4194304., 0.];
            g.game_fx[1] = map.time as f32 / 60.;
            g.game_fx[2] = (self.viewer.unwrap_or(0) & 1) as f32;
        }
        for f in &duel.players {
            let (mut glow, hue) = f.roster.glow();
            let fire = &f.combat.fire;
            if fire.glow[3] > g.ground[3] {
                g.ground = fire.glow
            }
            if !f.roster.hero().new_kit() || fire.flash[3] > glow[3] {
                glow = fire.flash;
                if glow[3] > g.bg[3] {
                    g.bg = glow;
                    g.ground2[3] = 0.;
                }
            } else if glow[3] > g.bg[3] {
                g.bg = glow;
                g.ground2[3] = u32::from_be_bytes([0, hue[0], hue[1], hue[2]]) as f32;
            }
        }
        for f in &duel.players {
            f.roster.draw_star_light(frame);
        }
    }
}
