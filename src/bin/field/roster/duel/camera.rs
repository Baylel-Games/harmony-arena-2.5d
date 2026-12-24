use super::*;

/// A local presentation transform only. It never feeds viewport-dependent
/// positions back into the authoritative states.
#[derive(Clone, Copy)]
pub(super) struct View {
    pub center: V,
    pub angle: f32,
    pub tilt: f32,
    pub zoom: f32,
    pub viewer: Option<usize>,
}
impl Default for View {
    fn default() -> Self {
        Self {
            center: HOME,
            angle: 0.,
            tilt: TILT,
            zoom: 1.,
            viewer: None,
        }
    }
}
impl View {
    pub fn fit(&mut self, duel: &Duel, size: V, dt: f32, snap: bool) {
        let mut min = [f32::INFINITY; 2];
        let mut max = [f32::NEG_INFINITY; 2];
        let (s, c) = self.angle.sin_cos();
        let (squash, rise) = self.tilt.to_radians().sin_cos();
        for (i, p) in duel.players.iter().enumerate() {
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
    pub fn paint(&self, duel: &mut Duel, boards: &mut Boards, assets: &Assets, scene: &mut Scene) {
        scene.objects.clear();
        let center = app::whole(self.center);
        if scene.lights.len() == 1 {
            scene.lights.push(scene.lights[0]);
        }
        for (i, p) in duel.players.iter_mut().enumerate() {
            let src = &mut boards.boards[i];
            p.tilt = self.tilt;
            p.paint(src, assets);
            p.reveal_fighters(src, self.angle);
            p.tilt = TILT;
            let vanished = p.ward.concealed() && !p.roster.knocked_out();
            let hidden = vanished && self.viewer.is_some_and(|viewer| viewer != i);
            for (slot, obj) in src.objects.iter().enumerate() {
                if hidden && slot <= p.hero + POOL {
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
    }
    pub fn lights(&self, duel: &Duel, frame: &mut Frame) {
        let g = &mut frame.globals;
        g.view[3] = self.zoom;
        g.ground = [0.; 4];
        g.bg = [0.; 4];
        g.light[0] = -0.54;
        g.light[1] = 0.60;
        let feet: [V; 2] = std::array::from_fn(|i| {
            let p = &duel.players[i];
            if (p.ward.concealed() && self.viewer != Some(i))
                || p.ward.phasing()
                || p.roster.knocked_out()
            {
                [1.; 2]
            } else {
                p.position
            }
        });
        let packed = feet[1][0].round() + feet[1][1].round() * 2048.;
        g.ground2 = [feet[0][0], feet[0][1], -packed, 0.];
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
    }
}
