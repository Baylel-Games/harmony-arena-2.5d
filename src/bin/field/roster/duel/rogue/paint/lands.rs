//! Old Road set dressing and the moving parts of the room mechanisms.
use super::super::{mechanics::*, road::*};
use super::*;

impl ViewArt<'_> {
    pub(super) fn road_environment(&mut self, map: &Layout) {
        // Autumn Court defines the palette of the entire Grove and uses
        // exactly the same architecture and lighting in both art sets.
        if self.game.environment == Environment::Grove && map.stage != DANCER {
            self.grove(map);
            if has_gate(map.stage) {
                self.north_gate("echo-grove-gate");
            }
            self.devices(map);
            return;
        }
        match map.stage {
            WHISTLE => self.terrace(map),
            STITCH => self.flooded_causeway(map),
            HOLLOW => self.vault(map),
            WATCH => self.rampart(map),
            DANCER => self.autumn(map),
            MARSH..=KNELL => self.ascent(map),
            _ => return,
        }
        if map.stage != STITCH && map.stage < MARSH {
            for &(x, y, r) in map.edges {
                let s = r / 20.;
                if map.stage == HOLLOW {
                    let p = at(x, y);
                    self.prop("tg-lamp-tide", p, 0., s, 0., 1.);
                    self.star(p, 39. * s, 13. * s, AQUA, 0.66);
                    self.motes(p, 15., 78., 6, AQUA);
                } else {
                    self.torch(x, y, s);
                }
            }
        }
        if has_gate(map.stage) {
            self.north_gate(match map.stage {
                WHISTLE => "echo-farm-gate",
                HOLLOW => "echo-vault-gate",
                WATCH => "echo-iron-gate",
                MARSH => "echo-reed-gate",
                LOOM => "echo-silk-gate",
                CLOISTER => "echo-cloister-gate",
                BASTION => "echo-press-gate",
                _ => "echo-arch",
            });
        }
        self.devices(map);
    }

    fn terrace(&mut self, map: &Layout) {
        let t = self.clock;
        let mut rng = Rng(0x5782_cf33);
        // Fences follow the contour rather than a rectangular play area.
        map.border(102., 12., |p, yaw, span| {
            if span > 50. {
                self.ruin(
                    "echo-fence",
                    p,
                    (span / 96.).clamp(0.65, 1.32),
                    yaw,
                    37.,
                    48.,
                );
            }
        });
        map.border(52., 43., |p, _, _| {
            let s = 0.85 + rng.f() * 0.64;
            let name = if rng.f() < 0.73 {
                "echo-wheat"
            } else {
                "tg-bank1"
            };
            self.ruin(
                name,
                p,
                s,
                rng.f() * 2. - 1. + 0.06 * (t * 2.7 + p[0]).sin(),
                30.,
                33.,
            );
        });
        map.border(97., 118., |p, _, _| {
            let s = 1.04 + rng.f() * 0.66;
            if rng.f() < 0.62 {
                self.ruin("echo-ash-tree", p, s, rng.f() * 5., 139., 61.);
            } else {
                self.ruin("echo-wheat", p, s, rng.f(), 32., 36.);
            }
        });
        map.border(59., -9., |p, _, _| {
            let name = if rng.f() < 0.31 {
                "tg-bluebells"
            } else {
                "tg-flowers"
            };
            self.prop(name, p, 0., 0.57 + rng.f() * 0.46, rng.f() * 5., 1.);
        });
        for side in [-1., 1.] {
            for (dx, y, s) in [
                (228., 71., 1.4),
                (315., 61., 1.88),
                (498., 117., 1.62),
                (609., 159., 1.28),
                (679., 227., 1.35),
                (731., 357., 1.64),
                (668., 667., 1.57),
            ] {
                self.ruin(
                    "echo-ash-tree",
                    at(720. + side * dx, y),
                    s,
                    rng.f() * 4.,
                    139.,
                    62.,
                );
            }
            for (dx, y) in [(181., 134.), (504., 242.), (445., 599.), (262., 646.)] {
                self.prop("tg-bank0", at(720. + side * dx, y), 0., 0.93, side, 1.);
                self.prop(
                    "tg-flowers",
                    at(720. + side * (dx - 21.), y + 9.),
                    0.,
                    1.12,
                    -side,
                    1.,
                );
            }
            self.ruin(
                "tg-standard-tide",
                at(720. + side * 107., 114.),
                0.97,
                side * -0.6,
                93.,
                26.,
            );
        }
        for (i, &(p, r, tall)) in map.posts.iter().enumerate() {
            if tall {
                let s = r / 39.;
                let opacity = self.prop_opacity(p, s, 154., 69.);
                self.prop("echo-mill", p, 0., s, 0., opacity);
                let mut o = self.volume("echo-sails", add(p, [0., 43. * s]), 11. * s, s, 0., 0);
                o.phase = t * 0.79 + i as f32 * 0.94;
                o.roll = 0.;
                o.opacity = opacity;
                self.put(o);
                for sign in [-1., 1.] {
                    self.prop("tg-flowers", add(p, [sign * 34., 23.]), 0., 0.69, sign, 1.);
                }
            } else {
                self.ruin("echo-hay", p, r / 34., 0.21 * (i as f32 - 2.5), 61., 35.);
                self.prop("echo-wheat", add(p, [21., -17.]), 0., 0.58, 0.44, 1.);
            }
        }
        // Wind-driven seed heads pick up the direction of the mill sails.
        for _ in 0..44 {
            let u = (rng.f() + t * 0.087).fract();
            let x = 1361. - u * 1280.;
            let y = 134. + rng.f() * 525. + 7. * (x * 0.016 + t).sin();
            let z = 8. + rng.f() * 48. + 9. * (u * 7. + t).sin();
            let p = at(x, y);
            self.beam(
                pt(p, z),
                pt(add(p, [-6., 2.]), z + 1.),
                1.52,
                [255, 237, 157],
                0.78 * (u * PI).sin(),
            );
        }
    }

    fn vault(&mut self, map: &Layout) {
        let mut rng = Rng(0xf86a_ae12);
        map.border(74., 59., |p, _, _| {
            let s = (0.68 + rng.f() * 0.68) * if p[1] > HOME[1] + 98. { 0.44 } else { 1. };
            let yaw = rng.f() * 3.;
            self.ruin("echo-vault-wall", p, s, yaw, 111., 40.);
            if rng.f() < 0.37 {
                self.ruin(
                    "echo-shard",
                    add(p, [27., 37.]),
                    s * 0.64,
                    0.21 + yaw,
                    118.,
                    38.,
                );
            }
        });
        map.border(93., 128., |p, _, _| {
            self.ruin(
                "echo-vault-wall",
                p,
                (1.06 + rng.f() * 0.91) * if p[1] > HOME[1] + 98. { 0.44 } else { 1. },
                rng.f() * 4.,
                111.,
                44.,
            );
        });
        map.border(81., 17., |p, yaw, _| {
            if rng.f() < 0.84 {
                self.ruin("tg-ruin", p, 0.83, yaw, 50., 38.);
            }
        });
        for &(p, r, tall) in map.posts {
            let s = if tall { r / 37. } else { r / 41. };
            self.ruin("echo-shard", p, s, rng.f() * 4., 120., 46.);
            self.motes(p, 39., 89., 10, LILAC);
            self.star(
                p,
                107. * s,
                8. + 2. * (self.clock * 2. + p[0]).sin(),
                [195, 145, 255],
                0.69,
            );
        }
        for sign in [-1., 1.] {
            self.ruin(
                "tg-standard-tide",
                at(720. + sign * 107., 109.),
                1.07,
                -sign * 0.38,
                91.,
                29.,
            );
            for (dx, y) in [(73., 277.), (181., 370.), (181., 439.), (70., 523.)] {
                let p = at(720. + sign * dx, y);
                self.ruin("tg-crook", p, 0.69, sign * 0.77, 45., 21.);
                self.spark(p, 24., 3.4, AQUA, 0.9);
            }
            // An unbroken chain disappears down the shaft on either side.
            for link in 0..10 {
                let base = at(720. + sign * 73., 280. + link as f32 * 8.6);
                self.prop(
                    "echo-link",
                    base,
                    0.,
                    0.68,
                    PI * 0.11 * (link % 2) as f32,
                    0.72 * (1. - link as f32 * 0.093),
                );
            }
        }
        for _ in 0..52 {
            let age = (rng.f() + 0.27 * self.clock).fract();
            let p = at(606. + rng.f() * 222. + age * 14., 351. + rng.f() * 116.);
            self.spark(
                p,
                age * 94.,
                1.25 + rng.f() * 1.84,
                if rng.f() < 0.47 { AQUA } else { LILAC },
                0.77 * (PI * age).sin(),
            );
        }
    }

    fn rampart(&mut self, map: &Layout) {
        let t = self.clock;
        let mut rng = Rng(0xa6c2_f699);
        map.border(117., 18., |p, yaw, span| {
            if span > 50. {
                self.ruin(
                    "echo-crenel",
                    p,
                    (span / 116.).clamp(0.65, 1.33),
                    yaw,
                    53.,
                    59.,
                );
            }
        });
        for sign in [-1., 1.] {
            for (dx, y, s) in [
                (183., 106., 1.21),
                (362., 121., 1.),
                (618., 180., 1.28),
                (634., 639., 1.19),
                (332., 702., 0.83),
            ] {
                let p = at(720. + sign * dx, y);
                self.ruin("echo-watchtower", p, s, -sign * 0.21, 113., 44.);
                self.ruin(
                    "tg-standard-sun",
                    add(p, [-sign * 34., 4.]),
                    1.26,
                    -sign * 0.61,
                    94.,
                    25.,
                );
            }
            for (dx, y) in [(97., 105.), (526., 222.), (536., 577.)] {
                self.ruin(
                    "tg-standard-sun",
                    at(720. + sign * dx, y),
                    1.2,
                    -sign * 0.34,
                    90.,
                    28.,
                );
            }
            for j in 0..18 {
                let x = 720. + sign * (548. + j as f32 * 9.);
                let y = 401. + 13. * (j as f32 * 0.175).sin();
                self.prop(
                    "echo-link",
                    at(x, y),
                    2.,
                    0.84,
                    PI * 0.5 + j as f32 * 0.08,
                    0.91,
                );
            }
        }
        for &(p, r, tall) in map.posts {
            if tall {
                self.ruin("echo-warden", p, r / 43., 0., 130., 53.);
                self.star(add(p, [0., 34.]), 34., 9., ORANGE, 0.69);
            } else {
                self.ruin("echo-forge", p, r / 42., 0., 83., 42.);
                let fade = self.prop_opacity(p, 1., 119., 39.);
                for j in 0..15 {
                    let u = (t * 1.41 + j as f32 * 0.618).fract();
                    let q = offset(p, polar(j as f32 * 2.39 + u * 0.44), 21. * (1. - u));
                    self.spark(
                        q,
                        73. + u * 37.,
                        (1. - u) * 10. + 2.,
                        if j % 3 == 0 { SUN } else { ORANGE },
                        0.86 * fade * (1. - u),
                    );
                }
                self.star(p, 80., 21. + (t * 7.).cos() * 2., SUN, 0.72 * fade);
                self.motes(p, 31., 132., 12, ORANGE);
            }
        }
        // Embers hang over the moat and blow in through the two cutouts.
        map.border(45., 26., |base, _, _| {
            let u = (t * 0.46 + rng.f()).fract();
            let p = add(base, [u * 32. + (t * 3. + base[1]).sin() * 5., u * 9.]);
            self.spark(
                p,
                u * 138.,
                1.6 + rng.f() * 2.,
                if rng.f() < 0.4 { ORANGE } else { SUN },
                (u * PI).sin(),
            );
        });
    }

    fn autumn(&mut self, map: &Layout) {
        let mut rng = Rng(0xb716_cca5);
        for (pad, step) in [(191., 112.), (118., 91.), (64., 81.)] {
            map.border(step, pad, |p, _, _| {
                let s = 0.85 + rng.f() * 0.72;
                let yaw = rng.f() * 6.;
                // Pull foreground crowns below the line of lanterns.
                let front = smooth((p[1] - HOME[1] - 75.) / 144.);
                let pos = add(p, [0., front * 85.]);
                self.ruin("echo-maple", pos, s * (1. - front * 0.14), yaw, 138., 61.);
            });
        }
        for sign in [-1., 1.] {
            for (dx, y, s) in [
                (104., 55., 1.11),
                (165., 63., 1.38),
                (286., 102., 1.43),
                (632., 355., 1.24),
                (269., 807., 1.37),
                (513., 737., 1.49),
            ] {
                self.ruin(
                    "echo-maple",
                    at(720. + sign * dx, y),
                    s,
                    rng.f() * 5.,
                    136.,
                    61.,
                );
            }
            for (dx, y, scale) in [(593., 352., 1.08), (492., 610., 0.77)] {
                self.ruin(
                    "echo-shrine",
                    at(720. + sign * dx, y),
                    scale,
                    -sign * 0.21,
                    124.,
                    46.,
                );
            }
            for (dx, y) in [(265., 147.), (475., 224.), (460., 617.), (143., 713.)] {
                self.ruin(
                    "tg-standard-sun",
                    at(720. + sign * dx, y),
                    1.14,
                    -sign * 0.51,
                    93.,
                    27.,
                );
                self.ruin(
                    "tg-parapet",
                    at(720. + sign * dx, y + 6.),
                    1.04,
                    -sign * 0.48,
                    37.,
                    48.,
                );
            }
            for (dx, y) in [
                (74., 101.),
                (204., 118.),
                (408., 181.),
                (518., 266.),
                (602., 447.),
                (378., 679.),
                (184., 726.),
            ] {
                self.ruin(
                    "tg-bank1",
                    at(720. + sign * dx, y),
                    1.,
                    rng.f() * 6.,
                    43.,
                    42.,
                );
            }
        }
        let arch = at(720., 117.);
        self.prop("echo-belfry", arch, 0., 1.14, 0., 1.);
        for s in [-1., 1.] {
            self.star(add(arch, [s * 34., 9.]), 68., 9.7, SUN, 0.57);
        }
        for _ in 0..75 {
            let time = self.clock;
            let phase = rng.f() * 6.28;
            let u = (rng.f() + time * (0.095 + 0.12 * rng.f())).fract();
            let x = rng.f() * 1212. + 96. + u * 86. + 13. * (time * 1.57 + phase).sin();
            let y = 100. + rng.f() * 566. + 19. * (u * 6. + phase).sin();
            let z = 128. * (1. - u) + 2.;
            self.prop(
                "echo-petal",
                at(x, y),
                z,
                0.55 + 0.54 * rng.f(),
                time * 2.3 + phase,
                0.93 * smooth((1. - u) * 5.) * smooth(u * 7.),
            );
        }
    }

    fn devices(&mut self, map: &Layout) {
        let t = self.clock;
        match map.stage {
            WHISTLE | MARSH => {
                for (i, p) in winds(map.stage).into_iter().enumerate() {
                    if self.game.devices.wind_wait[i] > 0. {
                        continue;
                    }
                    for j in 0..11 {
                        let f = j as f32;
                        let u = (t * 0.71 + f * 0.618).fract();
                        let x = 43. * (f * 3.86 + t * 0.5).cos();
                        let at = add(p, [x, 44. - u * 88.]);
                        self.beam(
                            pt(at, 4. + u * 28.),
                            pt(add(at, [0., -13.]), 10. + u * 29.),
                            1.8,
                            AQUA,
                            (u * PI).sin() * 0.76,
                        );
                    }
                }
                if self.game.devices.tailwind > 0. {
                    let p = self.game.f.position;
                    self.motes(p, 23., 58., 9, AQUA);
                }
            }
            HOLLOW | LOOM => {
                let loom = map.stage == LOOM;
                for (i, p) in gates(map.stage).into_iter().enumerate() {
                    let gate = add(p, [0., -23.]);
                    let fade = self.prop_opacity(gate, 1., 99., 66.);
                    self.prop(
                        if self.game.environment == Environment::Grove {
                            "echo-grove-door"
                        } else if loom {
                            "echo-warp"
                        } else {
                            "echo-portal"
                        },
                        gate,
                        0.,
                        1.,
                        0.,
                        fade.max(0.57),
                    );
                    if self.game.devices.rift_wait > 0. {
                        continue;
                    }
                    self.lamp(p, 6., 104., if loom { FROST } else { [130, 79, 238] }, 0.63);
                    for j in 0..17 {
                        let u = (t * 0.38 + j as f32 * 0.618).fract();
                        let a = j as f32 * 2.39 + t * (1. - 2. * i as f32);
                        let q = offset(p, polar(a), RIFT_RADIUS * (1.12 - 0.44 * u));
                        self.spark(
                            q,
                            u * 88.,
                            2. + 1.4 * u,
                            if j % 3 == 1 {
                                AQUA
                            } else if loom {
                                FROST
                            } else {
                                [223, 178, 255]
                            },
                            (PI * u).sin() * 0.92,
                        );
                    }
                }
            }
            CLOISTER if matches!(self.game.state, Screen::Landing | Screen::Fight) => {
                for (p, wait) in SEALS.into_iter().zip(self.game.devices.seal_wait) {
                    if wait > 0. {
                        continue;
                    }
                    self.lamp(p, 4., 98., FROST, 0.63);
                    self.motes(p, SEAL_RADIUS, 51., 10, FROST);
                    for i in 0..6 {
                        let a = t * 0.73 + tau_step(i, 6);
                        let q = offset(p, polar(a), SEAL_RADIUS * 0.68);
                        self.star(q, 10. + 6. * (2. * a).sin(), 4.3, FROST, 0.77);
                    }
                    if self.game.state == Screen::Fight && dist(p, self.game.f.position) < 134. {
                        self.rim(p, 2., FROST_RANGE, FROST, 0.45);
                    }
                }
            }
            WATCH | BASTION if self.game.state == Screen::Fight => {
                for (p, plate) in grates(map.stage).into_iter().zip(self.game.devices.plates) {
                    if plate.warning() {
                        self.motes(p, 63., 39., 9, DANGER);
                    }
                    if plate.raised() {
                        self.lamp(p, 7., 100., ORANGE, 0.64);
                        let rise = plate.rise();
                        for j in 0..3 {
                            for i in 0..4 {
                                let dx = PLATE_HALF * ((i as f32 + 0.5) * 0.5 - 1.);
                                let dy = PLATE_DEPTH * ((j as f32 + 0.5) * 2. / 3. - 1.);
                                let q = add(p, [dx, dy]);
                                self.prop("echo-spike", q, 0., rise, 0., 0.92);
                            }
                        }
                    }
                }
            }
            DANCER if matches!(self.game.state, Screen::Landing | Screen::Fight) => {
                for (i, p) in CHIMES.into_iter().enumerate() {
                    if self.game.devices.rung[i] {
                        continue;
                    }
                    let aligned = self.game.monsters.iter().any(|m| {
                        m.cast.is_some_and(|c| {
                            c.act == Clap
                                && near_segment(c.from, c.to, p)
                                    <= actors::CLAP_RADIUS + CHIME_RADIUS
                        })
                    });
                    let z = 10. + 3. * (t * 2.9 + i as f32).sin();
                    self.prop(
                        "echo-chime",
                        p,
                        z,
                        1.,
                        0.24 * (t * 3. + i as f32).sin(),
                        self.prop_opacity(p, 1., 55., 17.).max(0.44),
                    );
                    self.spark(p, z + 42., 3., SUN, 0.86);
                    if aligned {
                        self.star(p, 47., 18. + 4. * (t * 11.).sin(), SUN, 0.88);
                        self.rim(p, 2., CHIME_RADIUS + 4., SUN, 0.89);
                    }
                    self.motes(p, CHIME_RADIUS, 53., 6, SUN);
                }
            }
            _ => {}
        }
    }
}
