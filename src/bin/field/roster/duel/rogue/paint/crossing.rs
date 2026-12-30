//! The causeway uses AFOR's stacked volumes. Everything, including the ivy,
//! the opening gate and the moving spray, stays in court coordinates.
use super::*;
use road::at;

impl ViewArt<'_> {
    pub(super) fn prop_opacity(&self, p: V, s: f32, height: f32, width: f32) -> f32 {
        let dir = polar(-self.game.f.angle);
        let fade = |q: V| {
            let d = sub(p, q);
            let across = dot(d, side(dir)).abs();
            let behind = dot(d, dir) * TILT.to_radians().tan();
            if behind < 0. || behind > height * s || across > width * s + 22. {
                return 1.;
            }
            let x = sat((across - width * s * 0.62) / (width * s * 0.38 + 22.));
            let y = sat((behind - height * s + 46.) / 46.);
            0.18 + 0.82 * smooth(x.max(y))
        };
        let mut alpha = fade(self.game.f.position);
        for m in self.game.monsters.iter().filter(|m| m.alive()) {
            alpha = alpha.min(fade(m.body()))
        }
        alpha
    }
    pub(super) fn ruin(&mut self, id: &str, p: V, s: f32, yaw: f32, height: f32, width: f32) {
        let alpha = self.prop_opacity(p, s, height, width);
        self.prop(id, p, 0., s, yaw, alpha);
    }
    pub(super) fn torch(&mut self, x: f32, y: f32, s: f32) {
        let p = at(x, y);
        self.prop("tg-lamp-sun", p, 0., s, 0., 1.);
        let flicker = (self.clock * 5.2 + x).sin() * 0.13;
        self.star(p, 39. * s, (11. + 2. * flicker) * s, SUN, 0.56);
        self.motes(p, 14., 66., 4, ORANGE);
    }
    pub(super) fn flooded_causeway(&mut self, map: &road::Layout) {
        // Stable variations are independent of combat and reward randomness.
        let mut rng = Rng(0x86a9_3fd1);
        let mut fir = |art: &mut Self, x: f32, y: f32, s: f32| {
            let pine = rng.f() < 0.25;
            let name = if pine { "pine@2.2" } else { "tg-fir" };
            let yaw = (rng.f() - 0.5) * 2.7;
            art.ruin(
                name,
                at(x, y),
                s * if pine { 0.86 } else { 1. },
                yaw,
                if pine { 121. } else { 90. },
                36.,
            );
        };
        for s in [-1., 1.] {
            let x = |d: f32| 720. + d * s;
            for row in 0..3 {
                for i in 0..14 {
                    let n = i as f32 * 58. + 19.;
                    let d = n + (i as f32 * 3.13 + row as f32).cos() * 19.;
                    let y = (d - 215.).max(0.) * 0.22 + 79. - row as f32 * 53.;
                    fir(
                        self,
                        x(d),
                        y,
                        1.20 + 0.52 * (i as f32 * 2.4 + row as f32).sin().abs(),
                    );
                }
            }
            for (dx, y, size) in [
                (562., 177., 1.5),
                (635., 215., 1.6),
                (703., 276., 1.8),
                (697., 372., 1.55),
                (728., 406., 1.46),
                (685., 441., 1.33),
                (731., 481., 1.59),
                (689., 572., 1.62),
                (643., 656., 1.54),
                (569., 725., 1.72),
                (718., 648., 1.68),
                (718., 739., 1.82),
            ] {
                fir(self, x(dx), y, size)
            }
            for i in 0..14 {
                let u = i as f32;
                let d = 117. + u * 46.;
                let y = 85. + (d - 222.).max(0.) * 0.21;
                let bank = match i % 3 {
                    0 => "tg-bank0",
                    1 => "tg-bank1",
                    _ => "tg-bank2",
                };
                self.prop(bank, at(x(d), y), 0., 1.04, s * u, 1.);
                if i % 2 == 0 {
                    self.prop("tg-bluebells", at(x(d + 19.), y + 11.), 0., 1.1, u, 1.)
                }
                let foot = 749. - (d - 170.).max(0.) * 0.26 + 11. * (u * 7.7).sin();
                self.ruin(bank, at(x(d), foot), 1.2, u, 38., 45.);
                if i % 3 == 0 {
                    self.prop(
                        "tg-flowers",
                        at(x(d + 23.), foot - 21.),
                        0.,
                        1.,
                        0.4 * u,
                        1.,
                    )
                }
                if i % 3 != 1 {
                    fir(self, x(d), foot + 62., 1.17 + 0.44 * (u * 0.7).cos().abs())
                }
                fir(self, x(d + 19.), foot + 146., 1.53);
            }
            for (d, y, z) in [
                (144., 112., 1.3),
                (265., 132., 1.18),
                (469., 181., 1.24),
                (169., 724., 1.18),
            ] {
                self.ruin("tg-parapet", at(x(d), y), z, 0., 39., 50.);
            }
            for (d, y) in [(340., 151.), (353., 696.), (595., 597.)] {
                self.ruin("tg-ruin", at(x(d), y), 0.94, s * 0.3, 50., 38.)
            }
            for (d, y) in [(118., 131.), (546., 650.)] {
                self.ruin("tg-standard-tide", at(x(d), y), 1.13, -s * 0.53, 94., 25.)
            }
            for (d, y) in [
                (83., 129.),
                (442., 197.),
                (592., 219.),
                (660., 370.),
                (647., 503.),
                (526., 641.),
                (186., 722.),
            ] {
                self.prop("tg-flowers", at(x(d), y), 0., 1., s, 1.)
            }
            for (d, y) in [(664., 412.), (686., 340.), (540., 716.), (289., 763.)] {
                self.prop("tg-lily", at(x(d), y), 0., 0.98, s, 1.);
            }
            for (d, y) in [(84., 142.), (569., 253.), (608., 553.), (108., 709.)] {
                self.torch(x(d), y, 1.13)
            }
        }
        for (x, y) in [
            (128., 361.),
            (128., 450.),
            (286., 401.),
            (1136., 340.),
            (1306., 340.),
            (1136., 433.),
            (1306., 433.),
        ] {
            self.prop("tg-crook", at(x, y), 0., 0.78, 0., 1.);
        }
        for (x, y) in [(550., 368.), (550., 446.), (890., 358.), (890., 415.)] {
            let p = at(x, y);
            self.prop("lantern", p, 0., 1.04, 0., 1.);
            self.spark(p, 30., 4., SUN, 0.85);
            self.motes(p, 16., 53., 3, SUN);
        }
        for (x, y) in [(369., 332.), (488., 337.), (998., 317.), (1089., 318.)] {
            self.prop("tg-bank1", at(x, y), 0., 0.87, 0., 1.);
            self.prop("tg-bluebells", at(x - 9., y + 4.), 0., 0.85, x, 1.);
        }
        for (x, y) in [
            (359., 458.),
            (398., 475.),
            (479., 459.),
            (353., 400.),
            (513., 400.),
            (949., 383.),
            (1098., 389.),
            (1047., 424.),
            (965., 431.),
        ] {
            self.prop(
                "tg-lily",
                at(x, y),
                0.,
                0.86,
                0.08 * (self.clock + x).sin(),
                1.,
            );
        }
        for (x, y) in [
            (341., 476.),
            (315., 425.),
            (493., 484.),
            (531., 452.),
            (927., 432.),
            (1061., 452.),
            (1094., 430.),
            (1107., 367.),
            (388., 335.),
            (914., 352.),
        ] {
            self.prop(
                "tg-reed",
                at(x, y),
                0.,
                0.95,
                0.12 * (self.clock * 1.6 + x).sin(),
                1.,
            );
        }
        for (x, y, w) in [(429., 374., 46.), (1048., 359., 24.)] {
            // The cascades spill from the upper bank into the basins.
            for i in 0..10 {
                let u = (self.clock * 1.45 + i as f32 * 0.618).fract();
                let p = at(x + w * 0.6 * (i as f32 * 4.8).cos(), y + 10. * u);
                self.spark(
                    p,
                    (PI * u).sin() * 12.,
                    1.7 + u * 1.3,
                    [184, 244, 232],
                    0.84 * (1. - u),
                )
            }
        }
        for (i, &(p, r, tall)) in map.posts.iter().enumerate() {
            let name = if tall {
                "echo-pier"
            } else {
                "echo-broken-pier"
            };
            self.ruin(
                name,
                p,
                r / 41.,
                if i % 2 == 0 { 0.03 } else { -0.05 },
                if tall { 115. } else { 85. },
                43.,
            );
            self.prop(
                "tg-flowers",
                add(p, [r * 0.62, r * 0.83]),
                0.,
                0.73,
                0.77 * i as f32,
                1.,
            );
        }
    }
    pub(super) fn north_gate(&mut self, arch: &str) {
        let gate = at(720., 117.);
        let open = match self.game.state {
            Screen::Clear => smooth(self.game.time / 1.05),
            Screen::Offer => 1.,
            _ => 0.,
        };
        self.prop(arch, gate, 0., 1.18, 0., 1.);
        self.prop("echo-grille", gate, 0.96 + open * 100., 1.18, 0., 1. - open);
        if open > 0. {
            self.rim(road::GATE, 2., 58. * open, AQUA, 0.96);
            self.star(
                gate,
                64.,
                (18. + 4. * (self.clock * 4.).sin()) * open,
                AQUA,
                0.94,
            );
            self.lamp(gate, 12., 167., AQUA, 1.76 * open);
            self.motes(gate, 34., 118., 20, AQUA);
        }
    }
}
