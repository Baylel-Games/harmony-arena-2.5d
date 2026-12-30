//! The Weeping Grove, from its approach to the upper belfry.
//! The original environments are still available through echo-archive.
//! Scenery is deterministic and never draws from the combat RNG.
use super::super::road::*;
use super::*;
use susuki::scene::SLICE_THICK;

const SPIRIT: Tint = [104, 239, 213];

impl ViewArt<'_> {
    pub(super) fn grove(&mut self, map: &Layout) {
        self.canopy(map);
        self.grove_posts(map);
        match map.stage {
            WHISTLE => self.approach(),
            STITCH => self.amber_crossing(),
            HOLLOW => self.well(),
            WATCH => self.wardens(),
            MARSH => self.lantern_pools(),
            LOOM => self.bound_garden(),
            CLOISTER => self.offerings(),
            BASTION => self.chain_stair(),
            KNELL => self.high_belfry(),
            _ => unreachable!("Autumn Court uses its own original scenery"),
        }
        let tower = map.stage == KNELL;
        let burning = tower && self.game.monsters.first().is_some_and(|m| m.phase2);
        for (i, &(x, y, r)) in map.edges.iter().enumerate() {
            let blue = (matches!(map.stage, MARSH | LOOM) && i % 3 != 0) || (tower && !burning);
            self.stone_lamp(at(x, y), r / 25., blue);
        }
        self.falling_leaves(map.stage, burning);
    }

    fn stone_lamp(&mut self, p: V, s: f32, blue: bool) {
        let c = if blue { SPIRIT } else { SUN };
        let alpha = self.prop_opacity(p, s, 86., 18.);
        let flicker = (self.clock * 5.2 + p[0]).sin();
        self.prop(
            if blue {
                "echo-grove-spirit"
            } else {
                "echo-grove-lamp"
            },
            p,
            0.,
            s,
            0.,
            alpha,
        );
        self.star(p, 47. * s, s * (10. + flicker), c, alpha * 0.68);
        self.motes(p, 15. * s, 66. * s, 3, c);
    }

    // Susuki clips geometry below zero. Build up from the base of each
    // outcrop and move it down the camera axis so the top projects onto
    // the same point as the edge of the path. Keep the hero's fade test
    // in the coordinates of the walkable surface.
    fn on_stone(&mut self, id: &str, p: V, s: f32, yaw: f32, base: f32, cliff: bool) {
        let tower = id == "echo-grove-tower";
        let [x, y] = plan(p);
        // Above the far rail only the crown of the bank is visible.
        // A full cliff there would project across the path below it.
        let far_bank = !cliff
            && (y < 365. || (self.game.stage == BASTION && y < 545. && x > 225. && x < 1220.));
        let ledge = if cliff { 111. * base } else { 0. };
        let soil = if (tower && cliff) || far_bank {
            0.
        } else {
            18. * base
        };
        let elevation = ledge + soil;
        let foot = offset(
            p,
            polar(-self.game.f.angle),
            elevation / TILT.to_radians().tan(),
        );
        if cliff {
            self.prop(
                "echo-grove-cliff",
                foot,
                0.,
                base,
                if tower { yaw } else { 0. },
                1.,
            );
        }
        if soil > 0. {
            self.prop("echo-grove-shelf", foot, ledge, base, yaw, 1.);
        } else if far_bank && !tower {
            self.prop("echo-grove-bank", p, 0., base * 0.94, yaw, 1.);
        }
        let (height, width) = match id {
            "echo-grove-tower" => (208., 47.),
            "echo-shrine" => (126., 43.),
            "echo-grove-bare" => (135., 53.),
            _ => (137., 66.),
        };
        self.prop(
            id,
            foot,
            elevation,
            s,
            yaw,
            self.prop_opacity(p, s, height, width),
        );
    }

    fn temple_tower(&mut self, p: V, s: f32, yaw: f32) {
        let deep = match self.game.stage {
            BASTION => plan(p)[1] > 545.,
            KNELL => plan(p)[1] > 421.,
            _ => false,
        };
        self.on_stone("echo-grove-tower", p, s, yaw, s, deep);
    }

    // The dry eastern slope catches the most early light. Red crowns take
    // over at the court and bare boughs appear on the upper paths.
    fn canopy(&mut self, map: &Layout) {
        let mut rng = Rng(0x762e_e049 + map.stage as u64 * 6247);
        let stage = map.stage;
        let temple = stage >= CLOISTER || stage == WATCH;
        let t = self.clock;
        let gold = [0.35, 0.24, 0.16, 0.12, 0., 0.07, 0.05, 0.11, 0.06, 0.09][stage];
        let copper = if stage < DANCER { 0.33 } else { 0.25 };
        let dead = if stage < DANCER { 0.01 } else { 0.17 };
        for (k, (step, pad)) in [(116., 192.), (96., 112.), (87., 53.)]
            .into_iter()
            .enumerate()
        {
            map.border(step, pad, |p, yaw, _| {
                let [x, y] = plan(p);
                let front = smooth((p[1] - HOME[1] - 45.) / 174.);
                let offset_y = front * if temple { 116. } else { 93. };
                let p = add(p, [0., offset_y]);
                let pick = rng.f();
                let mut s = (0.89 + rng.f() * 0.57) * (1. - front * 0.15);
                let facing = rng.f() * TAU + 0.013 * (t * 1.6 + x).sin();
                let skip = rng.f();
                if (temple && k == 2 && (stage == KNELL || skip < 0.44))
                    || (stage == BASTION && y > 220. && y < 598. && x > 251. && x < 1198.)
                    || ((x - 720.).abs() < 163. && y > 632.)
                    || (stage == CLOISTER
                        && (x - 720.).abs() > 345.
                        && (x - 720.).abs() < 571.
                        && y < 260.
                        && y > 127.)
                    || (stage == BASTION && x > 935. && x < 1274. && y > 232. && y < 367.)
                    || map.within_rim(p)
                {
                    return;
                }
                if stage == KNELL {
                    s *= 0.86;
                    if y > 240. && y < 600. && skip < 0.46 {
                        return;
                    }
                }
                let tree = if pick < gold {
                    "echo-grove-ginkgo"
                } else if pick < gold + copper {
                    "echo-grove-copper"
                } else if pick > 1. - dead {
                    "echo-grove-bare"
                } else {
                    "echo-maple"
                };
                let ledge = matches!(stage, HOLLOW | LOOM | BASTION | KNELL) && plan(p)[1] > 435.;
                if y > 190. || k == 2 {
                    self.on_stone(tree, p, s, facing, 0.94 * s, ledge);
                } else {
                    self.ruin(tree, p, s, facing, 137., 66.);
                }
                if k == 2 && skip < 0.36 && y < 551. {
                    let close = add(p, mul(polar(yaw), 28.));
                    self.vow(close, 58. * s, 0.56 * s, x);
                }
            });
        }
        // Curved rails are short sections aligned to the actual edge.
        // Never close off the gate or the entrance staircase.
        map.border(94., 12., |p, yaw, span| {
            let [x, y] = plan(p);
            let section = match stage {
                WHISTLE => y > 595. || (x < 180. && y < 361.),
                STITCH => x < 155. || x > 1280. || y > 655.,
                HOLLOW => y < 230. || y > 564.,
                MARSH => y < 210. || y > 580.,
                LOOM => true,
                _ => temple,
            };
            if section && span > 45. {
                let s = (span / 96.).clamp(0.53, 1.31);
                self.ruin("echo-grove-rail", p, s, yaw, 47., 51.);
            }
        });
        map.border(64., 2., |p, yaw, _| {
            let [x, y] = plan(p);
            if rng.f() < (if temple { 0.35 } else { 0.79 }) && (x - 720.).abs() > 130. {
                self.prop("echo-grove-bank", p, 0., 0.68 + 0.56 * rng.f(), yaw, 1.);
            }
            if stage < CLOISTER && rng.f() < 0.28 {
                self.ruin(
                    "tg-bank1",
                    add(p, [0., if y < 280. { -11. } else { 8. }]),
                    0.57 + rng.f() * 0.32,
                    yaw,
                    43.,
                    42.,
                );
            }
        });
    }

    fn vow(&mut self, p: V, z: f32, s: f32, phase: f32) {
        let mut o = self.volume("echo-grove-vow", p, z - 95. * s, s, 0., 0);
        o.tilt_at = 95. / SLICE_THICK;
        o.roll = (self.clock * 2.7 + phase).sin() * 0.12;
        o.pitch = (self.clock * 1.73 + phase).cos() * 0.076;
        o.opacity = self.prop_opacity(p, 1., z, 12.);
        self.put(o);
    }
    fn falling_leaves(&mut self, stage: usize, burning: bool) {
        let mut rng = Rng(0xca01_57bd + stage as u64 * 7919);
        let t = self.clock;
        let ct = if stage == WHISTLE || burning { 91 } else { 65 };
        for j in 0..ct {
            let a = rng.f() * TAU;
            let u = (rng.f() + t * (0.104 + rng.f() * 0.117)).fract();
            let x = 43. + rng.f() * 1296. + u * 82. + 17. * (t * 1.42 + a).sin();
            let y = 87. + rng.f() * 641. + 14. * (u * 7.9 + a).sin();
            let p = at(x, y);
            let z = if burning {
                154. * u + 4.
            } else {
                153. * (1. - u) + 2.
            };
            let large = j % 4 == 0;
            let s = 0.62 + 0.42 * rng.f();
            let op = 0.84 * smooth((1. - u) * 6.) * smooth(u * 7.);
            let mut o = self.volume(
                if large {
                    "echo-grove-leaf"
                } else {
                    "echo-petal"
                },
                p,
                z,
                s,
                t * 1.75 + a,
                0,
            );
            o.pitch = 0.78 * (a + t * 3.4).sin();
            o.roll = (t * 2.1 - a).cos();
            o.opacity = op;
            if burning {
                o.flash = 0.47;
            }
            self.put(o);
        }
    }

    fn grove_posts(&mut self, map: &Layout) {
        for (i, &(p, r, tall)) in map.posts.iter().enumerate() {
            let [x, _] = plan(p);
            let side = if x < 720. { -1. } else { 1. };
            let (id, unit, h) = match (map.stage, tall) {
                (WHISTLE, true) => ("echo-shrine", 43., 126.),
                (WHISTLE, false) | (MARSH, false) => ("echo-broken-pier", 41., 86.),
                (STITCH, true) | (LOOM, true) => ("echo-pier", 41., 117.),
                (STITCH, false) | (HOLLOW, false) | (LOOM, false) => ("echo-grove-stele", 37., 88.),
                (HOLLOW, true) | (MARSH, true) => ("echo-shrine", 43., 126.),
                (WATCH, true) | (BASTION, true) => ("echo-grove-ram", 41., 108.),
                (CLOISTER, true) => ("echo-grove-tower", 47., 207.),
                _ => ("echo-grove-altar", 40., 88.),
            };
            let s = r / unit;
            self.ruin(id, p, s, side * 0.15, h, unit);
            if id == "echo-grove-altar" {
                let visible = self.prop_opacity(p, s, h, unit);
                for k in 0..7 {
                    let f = (self.clock * 0.51 + k as f32 * 0.143).fract();
                    let q = add(
                        p,
                        [12. * f * (self.clock * 2.1 + f * 6. + x).sin(), -12. * f],
                    );
                    self.spark(
                        q,
                        (74. + 61. * f) * s,
                        (2. + 4. * f) * s,
                        [202, 202, 183],
                        visible * 0.27 * (PI * f).sin(),
                    );
                }
            }
            let at_base = add(p, [side * r * 0.55, r * 0.81]);
            self.prop(
                "echo-grove-bank",
                at_base,
                0.,
                0.58 * s,
                0.16 * i as f32,
                1.,
            );
        }
    }

    fn approach(&mut self) {
        for side in [-1., 1.] {
            for (dx, y, s) in [
                (176., 89., 1.43),
                (291., 116., 1.19),
                (532., 174., 1.16),
                (628., 505., 1.13),
            ] {
                self.on_stone(
                    "echo-grove-ginkgo",
                    at(720. + side * dx, y),
                    s,
                    side * dx,
                    s * 0.88,
                    false,
                );
            }
            // A first pair of small votive cords at the foot of the path.
            for (dx, y) in [(228., 145.), (473., 617.)] {
                self.procession(720. + side * dx, y, side * 0.14, 0.93);
            }
        }
    }
    fn procession(&mut self, x: f32, y: f32, yaw: f32, s: f32) {
        let dir = [yaw.cos(), yaw.sin()];
        let p = at(x, y);
        for sign in [-1., 1.] {
            let end = offset(p, dir, sign * 72. * s);
            self.ruin("echo-reed-post", end, s * 1.36, yaw, 53., 9.);
        }
        self.prop(
            "echo-grove-cord",
            p,
            18. * s,
            s,
            yaw,
            self.prop_opacity(p, s, 49., 74.),
        );
    }

    fn amber_crossing(&mut self) {
        for (x, y) in [(550., 368.), (550., 446.), (890., 358.), (890., 415.)] {
            let p = at(x, y);
            self.prop("lantern", p, 0., 0.94, 0., 1.);
            self.spark(p, 30., 4., SUN, 0.85);
        }
        for y in [333., 437.] {
            for x in [1174., 1273.] {
                self.ruin("echo-grove-rail", at(x, y), 1.01, 0., 43., 50.);
            }
        }
        for (x, y, w) in [(429., 374., 46.), (1048., 359., 24.)] {
            for i in 0..11 {
                let u = (self.clock * 1.45 + i as f32 * 0.618).fract();
                let p = at(x + w * 0.57 * (i as f32 * 4.8).cos(), y + 10. * u);
                self.spark(
                    p,
                    (PI * u).sin() * 12.,
                    1.7 + u * 1.3,
                    [184, 244, 232],
                    0.84 * (1. - u),
                );
            }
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
                0.83,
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
            (1107., 367.),
            (388., 335.),
            (914., 352.),
        ] {
            self.prop(
                "tg-reed",
                at(x, y),
                0.,
                0.93,
                0.09 * (self.clock * 1.6 + x).sin(),
                1.,
            );
        }
        self.procession(321., 170., -0.09, 1.);
        self.procession(1112., 174., 0.14, 0.97);
    }

    fn well(&mut self) {
        for (x, y, s, yaw) in [
            (720., 291., 1.13, 0.),
            (584., 324., 0.82, -0.83),
            (854., 323., 0.82, 0.83),
        ] {
            self.procession(x, y, yaw, s);
        }
        for k in 0..31 {
            let f = (self.clock * 0.19 + k as f32 * 0.618).fract();
            let p = offset(
                at(720., 415.),
                polar(k as f32 * 2.404 + 0.44 * self.clock),
                60. + 76. * f,
            );
            self.spark(
                p,
                5. + f * 69.,
                1.9 + (k % 4) as f32 * 0.64,
                [221, 163, 242],
                (f * PI).sin() * 0.79,
            );
        }
        for s in [-1., 1.] {
            self.ruin(
                "echo-grove-bare",
                at(720. + s * 490., 170.),
                1.81,
                s * 0.71,
                139.,
                53.,
            );
            self.ruin(
                "echo-grove-stele",
                at(720. + s * 219., 124.),
                1.,
                s * 0.14,
                86.,
                37.,
            );
        }
    }
    fn wardens(&mut self) {
        for sign in [-1., 1.] {
            for (dx, y, scale) in [(295., 122., 1.15), (511., 172., 0.92), (613., 425., 1.13)] {
                self.temple_tower(at(720. + sign * dx, y), scale, sign * 0.15);
            }
            self.ruin(
                "echo-grove-ram",
                at(720. + sign * 498., 624.),
                0.86,
                sign * 0.34,
                108.,
                41.,
            );
            self.procession(720. + sign * 478., 209., 0., 1.);
        }
    }

    fn lantern_pools(&mut self) {
        let t = self.clock;
        // The small lights drift inside the four actual inlets. The clear
        // strips between them are the two traversable bamboo crossings.
        for (i, &(x, y, s)) in LANTERNS.iter().enumerate() {
            let a = i as f32 * 2.43;
            let f = t * 1.41 + a;
            let p = at(x + 5. * (a + t * 0.68).cos(), y + 3. * f.sin());
            let mut o = self.volume(
                "echo-grove-float",
                p,
                0.8 + 0.76 * f.sin(),
                s,
                a + 0.16 * (0.62 * t).cos(),
                0,
            );
            o.pitch = 0.07 * f.cos();
            self.put(o);
            self.star(p, 23. * s, 9. * s + f.sin(), SUN, 0.88);
            let u = (0.45 * t + i as f32 * 0.37).fract();
            self.rim(
                p,
                0.6,
                s * (12. + 20. * u),
                [232, 204, 137],
                0.47 * (1. - u),
            );
            for j in 0..3 {
                let b = j as f32;
                self.spark(
                    add(p, [2.8 * (f + b).sin(), (b * 6. + 8.) * s]),
                    0.64,
                    s * (3.6 - b * 0.82),
                    SUN,
                    0.58 - b * 0.17,
                );
            }
            if i % 2 == 0 {
                self.motes(p, 32., 53., 6, SPIRIT);
            }
        }
        for (x, y) in [
            (381., 290.),
            (507., 268.),
            (380., 546.),
            (477., 526.),
            (957., 196.),
            (872., 367.),
            (908., 296.),
            (1056., 574.),
            (942., 531.),
        ] {
            self.prop(
                "tg-lily",
                at(x, y),
                0.,
                0.79 + 0.16 * x.sin(),
                t * 0.06 + x,
                1.,
            );
        }
        for (x, y) in [
            (353., 271.),
            (483., 334.),
            (555., 272.),
            (338., 508.),
            (399., 564.),
            (524., 533.),
            (837., 355.),
            (872., 233.),
            (1001., 326.),
            (1031., 206.),
            (878., 562.),
            (1014., 597.),
            (1046., 528.),
        ] {
            self.prop(
                "tg-reed",
                at(x, y),
                0.,
                0.98,
                0.09 * (t * 1.6 + x).sin(),
                1.,
            );
        }
        for (x, y) in [
            (312., 353.),
            (323., 410.),
            (573., 373.),
            (561., 428.),
            (837., 420.),
            (844., 478.),
            (1061., 435.),
            (1068., 499.),
        ] {
            self.ruin("echo-reed-post", at(x, y), 0.78, 0., 50., 9.);
        }
        for (x, y) in [
            (299., 131.),
            (956., 127.),
            (1264., 149.),
            (67., 396.),
            (1372., 531.),
        ] {
            self.on_stone("echo-grove-bare", at(x, y), 1.63, x, 1.25, false);
        }
    }

    fn bound_garden(&mut self) {
        // Bind the trees on the far lips of the wells. The two shrine
        // gates on solid ground are the only portals a player can use.
        for (x, y, z, s) in [
            (528., 278., 108., 1.06),
            (612., 272., 89., 0.92),
            (926., 399., 97., 0.88),
            (1122., 405., 117., 1.1),
        ] {
            let p = at(x, y);
            self.on_stone("echo-grove-bare", p, s, x * 0.57, 0.52 * s, true);
            self.vow(add(p, [16., 21.]), z, 0.83, x);
        }
        for (a, b) in [
            ((528., 278., 88.), (612., 272., 76.)),
            ((926., 399., 76.), (1122., 405., 94.)),
        ] {
            let (x, y, z) = a;
            let (u, v, h) = b;
            let p = at(x, y);
            let q = at(u, v);
            // The rope model runs along its local X axis. Rotate around
            // the two knots at height 33, with the sag below the knots.
            let delta = sub(q, p);
            let d = len(delta);
            let scale = d.hypot(h - z) / 144.;
            let mut cord = self.volume(
                "echo-grove-cord",
                mix(p, q, 0.5),
                (z + h) * 0.5 - 33. * scale,
                scale,
                delta[1].atan2(delta[0]),
                0,
            );
            cord.tilt_at = 33. / SLICE_THICK;
            cord.roll = (z - h).atan2(d);
            self.put(cord);
        }
        for (x, y, w, h) in [(561., 372., 52., 106.), (1007., 421., 119., 39.)] {
            for i in 0..27 {
                let a = i as f32 * 2.39;
                let u = (0.155 * self.clock + i as f32 * 0.22).fract();
                let p = at(x + w * (a + u).cos(), y + h * (a + u).sin());
                let alpha = 0.86 * (u * PI).sin();
                self.spark(p, u * 79., 1.7 + (i % 3) as f32, SPIRIT, alpha);
                if i % 8 == 0 {
                    self.star(p, u * 79., 6.5, SPIRIT, alpha);
                }
            }
        }
        self.procession(1060., 165., 0., 1.14);
        self.procession(368., 140., 0., 1.16);
    }

    // z is the height of the eyelet. Swing around this fixed point.
    fn suspended_bell(&mut self, p: V, z: f32, s: f32, swing: f32, glow: Tint, pulse: f32) {
        let mut o = self.volume("echo-grove-bell", p, z - s * 85., s, 0., 0);
        o.tilt_at = 85. / SLICE_THICK;
        o.roll = swing;
        let alpha = self.prop_opacity(p, 1., z, 44. * s);
        o.opacity = alpha;
        self.put(o);
        self.star(
            add(p, [-s * 60. * swing.sin(), 0.]),
            z - s * 60. * swing.cos(),
            (8. + 15. * pulse) * s,
            glow,
            alpha * (0.52 + 0.43 * pulse),
        );
    }

    fn offerings(&mut self) {
        for side in [-1., 1.] {
            let near = at(720. + side * 327., 218.);
            let far = at(720. + side * 556., 224.);
            self.temple_tower(near, 1.02, 0.15 * side);
            self.temple_tower(far, 0.92, -0.13 * side);
            self.chain_span(pt(near, 119.), pt(far, 119.), 23., 0.7);
            self.suspended_bell(
                mix(near, far, 0.5),
                96.,
                0.91,
                side * 0.086 * (self.clock * 2.42).sin(),
                SUN,
                0.,
            );
            for u in [0.21, 0.79] {
                self.vow(
                    mix(near, far, u),
                    119. - 23. * (u * PI).sin(),
                    0.86,
                    u * 11.,
                );
            }
            for (dx, y, s) in [
                (172., 84., 1.04),
                (350., 665., 1.14),
                (540., 649., 1.18),
                (664., 529., 0.98),
            ] {
                self.on_stone(
                    "echo-shrine",
                    at(720. + side * dx, y),
                    s,
                    -side * 0.17,
                    s,
                    false,
                );
            }
            self.procession(720. + side * 436., 587., 0., 1.13);
        }
    }

    fn chain_stair(&mut self) {
        for ((x, y), (u, v)) in [
            ((122., 554.), (481., 505.)),
            ((978., 335.), (1315., 302.)),
            ((239., 122.), (486., 82.)),
            ((978., 116.), (1215., 137.)),
        ] {
            let a = at(x, y);
            let b = at(u, v);
            let back = y < 200.;
            let s = if back { 1.07 } else { 0.83 };
            for p in [a, b] {
                self.temple_tower(p, s, 0.);
            }
            self.chain_span(pt(a, 124. * s), pt(b, 124. * s), 29., 0.79);
            if back {
                self.procession((x + u) * 0.5, (y + v) * 0.5, 0., 1.2);
            } else {
                self.suspended_bell(
                    mix(a, b, 0.5),
                    124. * s - 29.,
                    0.79,
                    0.11 * (self.clock * 2.7 + x).sin(),
                    SUN,
                    0.,
                );
                for f in [0.23, 0.77] {
                    self.vow(mix(a, b, f), 124. * s - 29. * (f * PI).sin(), 0.8, x + f);
                }
            }
        }
        for (x, y) in [(1407., 514.), (226., 672.), (75., 173.), (1316., 653.)] {
            self.on_stone("echo-shrine", at(x, y), 1.22, x, 1.12, y > 512.);
        }
    }

    fn high_belfry(&mut self) {
        let t = self.clock;
        let boss = self.game.monsters.first();
        let second = boss.is_some_and(|m| m.phase2);
        let broken = boss.is_some_and(|m| m.broken);
        let light = if broken {
            AQUA
        } else if second {
            ORANGE
        } else {
            SUN
        };
        let windup = boss
            .and_then(|m| m.cast)
            .map_or(0., |c| smooth(c.progress()));
        let strike = boss.map_or(0., |m| sat(1. - m.strike_age / 0.85));
        let crown = at(720., 143.);
        for s in [-1., 1.] {
            let a = at(720. + s * 173., 108.);
            let b = at(720. + s * 392., 165.);
            let c = at(720. + s * 644., 280.);
            self.temple_tower(a, 1.18, -s * 0.16);
            self.temple_tower(b, 1.07, -s * 0.34);
            self.temple_tower(c, 1.41, -s * 0.61);
            self.chain_span(pt(crown, 136.), pt(a, 158.), 13., 0.89);
            self.chain_span(pt(a, 158.), pt(b, 129.), 35., 0.86);
            self.chain_span(pt(b, 129.), pt(c, 169.), 47., 0.94);
            for (p, q, z, h, sag) in [(a, b, 158., 129., 35.), (b, c, 129., 169., 47.)] {
                self.suspended_bell(
                    mix(p, q, 0.5),
                    0.5 * (z + h) - sag,
                    0.79,
                    0.13 * (t * 2.86 + s).sin(),
                    light,
                    strike,
                );
                for f in [0.23, 0.77] {
                    self.vow(
                        mix(p, q, f),
                        z + (h - z) * f - sag * (f * PI).sin(),
                        0.71,
                        f * 8. + s,
                    );
                }
            }
            for (dx, y, unit) in [(692., 537., 1.16), (442., 705., 0.89), (251., 746., 0.94)] {
                self.temple_tower(at(720. + s * dx, y), unit, s * 0.32);
            }
            for (x, y, u, v) in [
                (491., 336., 760., 300.),
                (479., 514., 760., 638.),
                (172., 686., 337., 851.),
            ] {
                self.chain_span(
                    pt(at(720. + x * s, y), 54.),
                    pt(at(720. + u * s, v), 47.),
                    28.,
                    0.86,
                );
            }
        }
        self.suspended_bell(
            crown,
            136.,
            1.49,
            (0.078 + 0.127 * windup + 0.25 * strike) * (t * 2.86).sin(),
            light,
            strike,
        );
        self.lamp(crown, 23., 141., light, 0.49 + 0.52 * windup);
        if strike > 0. {
            self.rim(crown, 21., 64. + 112. * (1. - strike), light, strike * 0.82);
        }
    }
}
