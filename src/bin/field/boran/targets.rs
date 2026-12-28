//! The health bar follows the lifted body. The ground shadow stays at its feet.
use super::{
    app, blast, clap, cry, facing, motion::ease, primal, Demo, Form, Motion, Object, Scene, Ui,
};
use susuki::app::Play;
const SIZE: f32 = 0.81;

impl Demo {
    pub(super) fn draw_targets(&self, scene: &mut Scene) {
        if self.shake {
            if let Some(f) = self.cry.frame() {
                for (i, k) in cry::BEATS.into_iter().chain([cry::ROAR]).enumerate() {
                    let elapsed = f - k;
                    if (0. ..6.).contains(&elapsed) {
                        scene.shake.decay = 22.;
                        let strength = [0.78, 1.02, 1.32, 2.38][i];
                        scene
                            .shake
                            .kick((strength * self.zoom).min(8.) * (-0.41 * elapsed).exp());
                    }
                }
            }
            if let Some(f) = self.leap.frame() {
                let age = f - primal::LAND;
                if (0. ..9.).contains(&age) {
                    scene.shake.decay = 18.;
                    scene
                        .shake
                        .kick((3.1 * self.zoom).min(10.) * (-0.31 * age).exp());
                }
            }
            if let Some((_, _, f, _)) = self.clap.effect() {
                let age = f - clap::CONTACT;
                if (0. ..7.).contains(&age) {
                    scene.shake.decay = 22.;
                    scene
                        .shake
                        .kick((2.3 * self.zoom).min(8.) * (-0.39 * age).exp());
                }
            }
            if let Some(age) = self.combo.contact_age().filter(|age| *age < 4.) {
                scene.shake.decay = 26.;
                scene
                    .shake
                    .kick((1.05 * self.zoom).min(4.) * (-0.72 * age).exp());
            }
            if let Some((2, f)) = self.combo.attack() {
                if (15.0..21.).contains(&f) {
                    scene.shake.decay = 19.;
                    scene
                        .shake
                        .kick((1.5 * self.zoom).min(6.) * (-0.41 * (f - 15.)).exp());
                }
            }
            if let Form::Awaken(t) = self.storm.form {
                let age = t - blast::IMPACT;
                if (0. ..0.12).contains(&age) {
                    scene.shake.decay = 17.;
                    scene
                        .shake
                        .kick((2.3 * self.zoom).min(9.) * (-19. * age).exp());
                }
            }
        }
        let (Some(court), Some(def)) = (&self.court, self.daruma) else {
            return;
        };
        let focus = self.focus();
        let center = app::whole(focus);
        for t in &court.targets {
            let since = t.since.unwrap_or(2.);
            if t.hp <= 0. && since > 0.28 {
                continue;
            }
            let delta = [self.body.pos[0] - t.pos[0], self.body.pos[1] - t.pos[1]];
            let flash = (1. - since / 0.18).max(0.);
            let mut pitch = -0.52 * (since * 31.).sin() * (-since * 8.).exp();
            let mut roll = 0.0001;
            let mut pivot = 0.;
            if let Some(age) = t.launch_age {
                // Rotate around the belly on the way up. Rock over the
                // base on landing, with a much smaller return swing.
                let u = (age / blast::AIRTIME).min(1.);
                let arc = 4. * u * (1. - u);
                let landed = (age - blast::AIRTIME).max(0.);
                pivot = 23. * arc;
                roll += 0.24 * arc * (u * 4.2).sin();
                pitch += (u - 0.68) * arc - 0.36 * (38. * landed).sin() * (-14. * landed).exp();
            }
            let alive = if t.hp > 0. {
                1.
            } else {
                1. - ease(since, 0.07, 0.28)
            };
            scene.objects.push(Object {
                def,
                motion: Motion::Free,
                pos: std::array::from_fn(|i| center[i] + (t.pos[i] - focus[i]) * self.zoom),
                alt: t.height() * self.tilt.to_radians().cos().max(0.) * self.zoom,
                turn: facing(delta),
                scale: SIZE * self.zoom,
                speed: 0.,
                flash: 0.83 * flash,
                roll,
                pitch,
                tilt_at: pivot,
                tint: [
                    if t.slow > 0. { 212 } else { 255 },
                    (255. - 114. * flash - 58. * (t.slow > 0.) as u8 as f32) as u8,
                    255,
                ],
                opacity: alive,
                ..Object::default()
            });
        }
    }

    pub(super) fn shield_hud(&self, ui: &mut Ui) {
        if self.cry.shield() <= 0. {
            return;
        }
        let [w, h] = ui.size;
        let font = (h / 330.).round().clamp(1., 3.);
        let label = format!("{:.0} SHIELD", self.cry.shield());
        let width = (label.len() as f32 * 6. + 19.) * font;
        let x = ((w - width) * 0.5).round();
        let y = 10. * font;
        ui.rect(x, y, width, 15. * font, [18, 12, 39, 229]);
        let icon = [158, 218, 255, 255];
        for (i, len) in [7., 7., 7., 7., 5., 3., 1.].into_iter().enumerate() {
            ui.rect(
                x + (7.5 - len * 0.5) * font,
                y + (3. + i as f32) * font,
                len * font,
                font,
                icon,
            );
        }
        ui.label(
            x + 15. * font,
            y + 3. * font,
            font,
            [226, 223, 255, 255],
            &label,
        );
        ui.rect(x, y + 13. * font, width, 2. * font, [68, 48, 107, 255]);
        ui.rect(
            x,
            y + 13. * font,
            width * self.cry.remaining() / cry::DURATION,
            2. * font,
            icon,
        );
        if !self.scripted {
            ui.label(
                x + width * 0.5 - 33.,
                y + 15. * font + 5.,
                1.,
                [228, 223, 255, 255],
                "H  TEST HIT",
            );
        }
    }

    pub(super) fn target_hud(&self, ui: &mut Ui) {
        let Some(court) = &self.court else { return };
        let [w, h] = ui.size;
        let (s, c) = self.angle.sin_cos();
        let focus = self.focus();
        let (squash, up) = self.tilt.to_radians().sin_cos();
        let k = self.zoom;
        let glyph = (h / 330.).round().clamp(1., 3.);
        let width = (29. * k).round().clamp(42., 124.);
        for t in &court.targets {
            let dx = t.pos[0] - focus[0];
            let dy = t.pos[1] - focus[1];
            let x = (w * 0.5 + (dx * c - dy * s) * k).round();
            let top = (76. * up + 8. * squash).max(23.) * SIZE + t.height() * up;
            let y = (h * 0.5 + ((dy * c + dx * s) * squash - top) * k - 10.).round();
            if x + width < 0. || x - width > w || y > h + 110. {
                continue;
            }
            let age = t.since.unwrap_or(2.);
            let left = (x - width * 0.5).round();
            if t.hp > 0. {
                let tall = (glyph * 2.5).ceil();
                ui.rect(left - 2., y - 2., width + 4., tall + 4., [18, 12, 30, 235]);
                ui.rect(left, y, width, tall, [72, 38, 64, 255]);
                let lag = t.damage * (1. - ease(age, 0.10, 0.6));
                ui.rect(
                    left,
                    y,
                    (width * (t.hp + lag).min(blast::HP) / blast::HP).round(),
                    tall,
                    [244, 213, 255, 255],
                );
                ui.rect(
                    left,
                    y,
                    (width * t.hp / blast::HP).round(),
                    tall,
                    [255, 102, 108, 255],
                );
                let air = t.air_left();
                if air > 0. || t.slow > 0. {
                    let (text, remaining) = if air > 0. {
                        ("AIRBORNE", air / blast::AIRTIME)
                    } else {
                        ("SLOWED", t.slow / clap::DURATION)
                    };
                    let len = 6. * glyph * text.len() as f32;
                    let top = y + tall + 3.;
                    ui.rect(
                        x - 0.5 * len - 3.,
                        top,
                        len + 6.,
                        9. * glyph + 2.,
                        [23, 10, 47, 238],
                    );
                    ui.label(
                        x - 0.5 * len,
                        top + glyph,
                        glyph,
                        [232, 194, 255, 255],
                        text,
                    );
                    ui.rect(
                        x - 0.5 * len,
                        top + 9. * glyph,
                        len * remaining,
                        2.,
                        [177, 104, 255, 255],
                    );
                }
            }
            if age < 0.84 {
                let rise = 15. * (1. - (-age * 5.).exp());
                let alpha = 255. * (1. - ease(age, 0.54, 0.84));
                let font = glyph + 1.;
                let damage = if t.damage.fract().abs() < 0.001 {
                    format!("-{:.0}", t.damage)
                } else {
                    format!("-{:.1}", t.damage)
                };
                let tx = (x - font * damage.len() as f32 * 3.).round();
                let ty = (y - 10. * font - rise * k).round();
                for (u, v) in [(0., -1.), (-1., 0.), (1., 0.), (0., 1.)] {
                    ui.text(tx + u, ty + v, font, [32, 10, 46, alpha as u8], &damage);
                }
                ui.label(tx, ty, font, [248, 226, 255, alpha as u8], &damage);
            }
        }
    }
}
