//! Scenery and mechanisms for the ascent. The scene clock is independent
//! of the run's random stream. No decorative draws affect wave choices.
use super::super::{mechanics::*, road::*};
use super::*;

impl ViewArt<'_> {
    // The fragments start at the hanging links' own positions. Solve the
    // first ground contact, then let each ring bounce once and settle.
    pub(super) fn scatter(link: &mut Object, j: usize, u: f32, seconds: f32) {
        let a = j as f32 * 2.4 + link.turn;
        let g = 965.;
        let v = 146. + 59. * (a * 2.1).cos();
        let impact = (v * v + 2. * g * link.alt).sqrt();
        let land = (v + impact) / g;
        let after = (seconds - land).max(0.);
        let slide = seconds.min(land) + 0.3 * after.min(0.21);
        let spin = if j % 2 == 0 { 1. } else { -1. };
        link.alt = if seconds < land {
            link.alt + seconds * (v - 0.5 * g * seconds)
        } else {
            (after * (0.28 * impact - 0.5 * g * after)).max(0.)
        };
        link.pos = offset(link.pos, polar(a), slide * (102. + 73. * (u * PI).sin()));
        link.turn += spin * slide * 5.;
        link.pitch += slide * 8.;
        link.roll += spin * slide * 10.;
        link.flash = 0.84 * sat(1. - seconds * 4.);
    }

    pub(super) fn shatter(&mut self, e: &Flash, t: f32, bell: V, right: bool) {
        let sign = if right { 1. } else { -1. };
        let from = pt(add(bell, [42. * sign, 6.]), 92.);
        let bob = 4. * ((self.clock - e.time) * 2.7 + sign).sin();
        let to = pt(add(bell, [143. * sign, 72.]), 32. + bob);
        self.wrist_chain(
            from,
            to,
            1.,
            true,
            1. - smooth((t - 0.68) / 0.32),
            Some(e.time),
        );
        let pulse = sat(1. - t * 1.7);
        self.rim(
            e.p,
            3.,
            13. + (e.size - 13.) * (2. - t) * t,
            e.col,
            (1. - t) * 0.87,
        );
        self.rim(e.p, 6., 89. - 80. * pulse, WHITE, pulse * 0.83);
        self.star(e.p, 28., 26. * pulse, WHITE, pulse);
        self.lamp(e.p, 48., 202., e.col, 2.4 * pulse);
        for j in 0..14 {
            let a = tau_step(j, 14) + sign * 0.37;
            let d = polar(a);
            let radius = 30. + (1. - pulse * pulse) * (65. + 40. * (a * 5.).cos());
            let z = 14. + 38. * (pulse * PI).sin();
            let p = offset(e.p, d, radius);
            let q = offset(p, d, -radius * 0.42 * pulse);
            self.beam(pt(q, z), pt(p, z), 2.3, e.col, pulse);
            self.spark(p, z, 3.8 * pulse, SUN, pulse);
        }
    }

    // The toll hits an annulus. Its center stays clear and the two edges
    // stay on the collision radii, unlike a moving low shockwave.
    pub(super) fn toll(&mut self, e: &Flash, t: f32) {
        let glow = 1. - t;
        let h = 3. + 16. * (t * PI).sin();
        for r in [e.size - DIAL_HALF, e.size + DIAL_HALF] {
            self.rim(e.p, 3., r, e.col, glow);
            self.rim(e.p, h, r, SUN, glow * 0.69);
        }
        let count = if e.size == DIAL_INNER { 24 } else { 42 };
        for j in 0..count {
            let a = tau_step(j, count);
            let d = polar(a);
            let p = offset(e.p, d, e.size);
            let spread = mul(d, DIAL_HALF);
            self.beam(
                pt(sub(p, spread), 5.),
                pt(add(p, spread), 5.),
                3.,
                ORANGE,
                glow,
            );
            self.star(p, h * (1.6 + (a * 9.).cos()), 10. * glow, SUN, glow * 0.91);
        }
    }

    pub(super) fn ascent(&mut self, map: &Layout) {
        match map.stage {
            MARSH => self.marsh(map),
            LOOM => self.loom(map),
            CLOISTER => self.cloister(map),
            BASTION => self.foundry(map),
            KNELL => self.cathedral(map),
            _ => {}
        }
    }

    fn marsh(&mut self, map: &Layout) {
        let t = self.clock;
        let mut rng = Rng(0x10ac_a491);
        let rose = [246, 143, 233];
        // Keep a little open water between each mass of willows.
        for (x, y, s) in [
            (113., 267., 1.6),
            (107., 174., 1.4),
            (201., 171., 1.5),
            (288., 154., 1.19),
            (443., 150., 1.39),
            (499., 147., 1.15),
            (539., 116., 1.13),
            (897., 111., 1.18),
            (998., 93., 1.49),
            (1180., 110., 1.51),
            (1298., 184., 1.55),
            (1381., 306., 1.45),
            (1393., 486., 1.49),
            (1285., 617., 1.19),
            (1251., 683., 1.05),
            (928., 687., 0.96),
            (455., 717., 1.28),
            (231., 670., 1.21),
            (164., 633., 1.18),
            (73., 519., 1.31),
        ] {
            let p = at(x, y);
            self.ruin("echo-willow", p, s, rng.f() * TAU, 127., 62.);
            self.motes(p, 55. * s, 80., 3, rose);
        }
        map.border(60., 9., |p, yaw, _| {
            self.ruin(
                "echo-rushes",
                p,
                0.64 + rng.f() * 0.72,
                yaw + rng.f(),
                43.,
                31.,
            );
            if rng.f() < 0.63 {
                let q = offset(p, polar(yaw), -33.);
                self.prop("echo-lily", q, 1.3, 0.39 + rng.f() * 0.42, yaw, 0.92);
            }
        });
        for (x, y, s, yaw) in [
            (466., 266., 1.05, 0.35),
            (925., 283., 1.14, -0.72),
            (1340., 142., 0.94, 0.73),
            (343., 92., 0.93, -0.18),
        ] {
            let p = at(x, y);
            let bob = (t * 1.86 + x * 0.06).sin() * 2.2;
            let mut boat = self.volume("echo-skiff", p, 3.8 + bob, s, yaw, 0);
            boat.pitch = 0.047 * (t * 1.4 + y).sin();
            boat.roll = 0.036 * (t * 1.13 + x).cos();
            self.put(boat);
            let lamp = add(p, [-19. * s * yaw.cos(), -19. * s * yaw.sin()]);
            self.star(lamp, 49. * s + bob, 11., rose, 0.81);
            self.motes(lamp, 31., 75., 6, rose);
        }
        for (x, y, wide, tall, n) in [
            (410., 510., 85., 38., 13),
            (968., 551., 83., 24., 10),
            (396., 286., 40., 18., 4),
            (981., 220., 43., 23., 6),
            (905., 366., 37., 14., 5),
            (1026., 713., 46., 26., 6),
            (122., 585., 27., 21., 5),
        ] {
            for j in 0..n {
                let b = tau_step(j, n);
                let r = rng.f().sqrt();
                let p = at(x + wide * b.cos() * r, y + tall * b.sin() * r);
                let scale = 0.35 + 0.48 * rng.f();
                self.prop(
                    "echo-lily",
                    p,
                    1.6 + (t * 1.7 + b).sin(),
                    scale,
                    b + 0.04 * t.sin(),
                    1.,
                );
                if j % 5 == 1 {
                    self.star(p, 11. * scale, 4., rose, 0.87);
                }
            }
        }
        // Knotted lines along the pool lips. Keep them on the water
        // side to leave both approaches and wind trails open.
        for (x, y, span, slope) in [
            (388., 313., 118., 0.27),
            (356., 476., 86., -0.44),
            (859., 390., 74., 0.34),
            (893., 511., 132., 0.03),
        ] {
            let mut last = at(x, y);
            for j in 0..=2 {
                let dx = j as f32 * span / 2.;
                let p = at(x + dx, y + dx * slope);
                self.prop("echo-reed-post", p, 0., 0.9, 0., 1.);
                if j > 0 {
                    let mid = mix(last, p, 0.5);
                    self.beam(pt(last, 22.), pt(mid, 13.), 2.3, [180, 134, 91], 0.92);
                    self.beam(pt(mid, 13.), pt(p, 22.), 2.3, [180, 134, 91], 0.92);
                }
                last = p;
            }
        }
        for &(x, y, r) in map.edges {
            let p = at(x, y);
            self.ruin("echo-shoji", p, r / 37., 0., 109., 36.);
            self.star(p, r * 1.78, 11., rose, 0.69);
        }
        for &(p, r, tall) in map.posts {
            if tall {
                self.ruin("echo-shoji", p, r / 36., -0.18, 109., 37.);
                self.star(p, r * 1.78, 15., rose, 0.87);
                self.motes(p, r, 105., 7, rose);
            } else {
                self.ruin("tg-ruin", p, r / 33., 0.18, 70., 33.);
                self.ruin("tg-bluebells", add(p, [7., 12.]), 0.97, 0., 26., 27.);
            }
            self.ruin("echo-rushes", add(p, [-12., 13.]), 0.75, 0.64, 41., 31.);
        }
        for j in 0..41 {
            let x = 114. + rng.f() * 1203.;
            let y = 124. + rng.f() * 526.;
            let f = (rng.f() + t * 0.19).fract();
            let p = at(x + 17. * (f * PI + j as f32).sin(), y - 23. * f);
            self.spark(
                p,
                8. + 25. * f,
                2.1,
                if j % 3 == 0 { rose } else { AQUA },
                0.87 * (f * PI).sin(),
            );
        }
    }

    fn loom(&mut self, map: &Layout) {
        let t = self.clock;
        let mut rng = Rng(0xcd71_9804);
        map.border(132., 23., |p, yaw, span| {
            if span < 65. {
                return;
            }
            let [_, y] = plan(p);
            if y < 274. {
                self.ruin("echo-beam-loom", p, (span / 132.).min(1.13), yaw, 106., 64.);
            } else {
                self.ruin("tg-parapet", p, (span / 111.).min(1.29), yaw, 38., 56.);
                if rng.f() > 0.44 {
                    self.ruin("echo-bobbin", p, 0.84, yaw + 1.1, 68., 46.);
                }
            }
        });
        // The spinning reels sit below the unwalkable lips of the shafts.
        for (x, y, scale, sign) in [
            (567., 288., 1.05, 1.),
            (567., 435., 1.09, -1.),
            (937., 425., 0.98, 1.),
            (1084., 413., 1.18, -1.),
            (186., 608., 1.41, 1.),
            (1299., 577., 1.73, -1.),
            (350., 103., 1.69, 1.),
            (1088., 119., 1.56, -1.),
        ] {
            let p = at(x, y);
            self.prop("echo-reel", p, 0., scale, t * 2.08 * sign, 1.);
            self.star(p, 29. * scale, 8., AQUA, 0.69);
            self.motes(p, 36. * scale, 50., 4, AQUA);
        }
        // Strands of dyed yarn wind round the two bobbin pairs. They stay
        // inside the pits, so a red combat strand is always unambiguous.
        for (x, y, xx, yy) in [(567., 288., 567., 435.), (937., 425., 1084., 413.)] {
            let a = at(x, y);
            let b = at(xx, yy);
            let axis = side(towards(a, b));
            for s in [-1., 1.] {
                for j in 0..3 {
                    let d = s * (36. + j as f32 * 4.);
                    let p = pt(offset(a, axis, d), 12.);
                    let q = pt(offset(b, axis, d), 12.);
                    self.beam(p, q, 2., if j == 0 { SUN } else { FROST }, 0.71);
                    let u = (t * 0.51 + j as f32 * 0.33).fract();
                    let at = mix3(p, q, if s < 0. { u } else { 1. - u });
                    self.spark(xy(at), at[2], 2.7, AQUA, 0.78);
                }
            }
        }
        for (x, y, s) in [
            (83., 209., 1.14),
            (188., 178., 1.),
            (492., 116., 1.38),
            (924., 154., 1.19),
            (1223., 198., 1.04),
            (1335., 251., 1.24),
            (1373., 392., 1.11),
            (158., 522., 1.07),
            (303., 711., 1.11),
            (1215., 676., 1.14),
        ] {
            self.ruin("echo-spindle", at(x, y), s, 0., 122., 36.);
        }
        for &(p, r, tall) in map.posts {
            if tall {
                self.ruin("echo-spindle", p, r / 36., 0., 122., 36.);
                self.star(p, 106. * (r / 36.), 13., AQUA, 0.84);
            } else {
                self.ruin("echo-bobbin", p, r / 43., -0.18, 73., 48.);
            }
        }
        for &(x, y, r) in map.edges {
            let p = at(x, y);
            self.ruin("tg-lamp-tide", p, r / 20., 0., 66., 19.);
            self.star(p, r * 2., 12., FROST, 0.69);
            self.motes(p, 16., 53., 5, AQUA);
        }
    }

    fn cloister(&mut self, map: &Layout) {
        let mut rng = Rng(0xf385_9403);
        map.border(98., 29., |p, yaw, span| {
            let [x, y] = plan(p);
            if y < 206. && (x - 720.).abs() > 135. {
                self.ruin(
                    "echo-apse",
                    p,
                    (span / 96.).clamp(0.87, 1.23),
                    yaw,
                    139.,
                    55.,
                );
            } else {
                self.ruin(
                    "tg-parapet",
                    p,
                    (span / 98.).clamp(0.6, 1.34),
                    yaw,
                    37.,
                    48.,
                );
                if rng.f() < 0.59 {
                    self.ruin("tg-flowers", p, 1.08, yaw, 42., 32.);
                }
            }
        });
        for sign in [-1., 1.] {
            for (dx, y, s) in [
                (154., 108., 1.43),
                (271., 162., 1.27),
                (587., 286., 1.16),
                (689., 458., 1.10),
                (549., 605., 1.14),
                (269., 674., 1.1),
            ] {
                let p = at(720. + sign * dx, y);
                self.ruin("echo-apse", p, s, -sign * 0.47, 139., 56.);
            }
            for (dx, y, s) in [
                (343., 229., 1.15),
                (506., 243., 0.97),
                (666., 405., 1.18),
                (431., 612., 0.79),
            ] {
                let p = at(720. + sign * dx, y);
                self.ruin("echo-cypress", p, s, -sign * 0.52, 170., 44.);
                self.motes(p, 39., 63., 4, SUN);
            }
            for (dx, y, s, yaw) in [(422., 234., 1.16, 0.07), (646., 341., 1.11, 0.69)] {
                let p = at(720. + sign * dx, y);
                self.ruin("echo-rose-window", p, s, -sign * yaw, 171., 61.);
                self.star(p, 94. * s, 9., SUN, 0.81);
            }
            for (dx, y) in [
                (322., 210.),
                (626., 345.),
                (553., 570.),
                (289., 629.),
                (154., 732.),
            ] {
                let p = at(720. + sign * dx, y);
                self.ruin("echo-crypt", p, 0.95, sign * 0.27, 77., 46.);
                self.motes(p, 21., 96., 5, ORANGE);
            }
            for (dx, y) in [(96., 115.), (382., 249.), (626., 484.), (322., 589.)] {
                let p = at(720. + sign * dx, y);
                self.ruin("tg-standard-sun", p, 1.21, -sign * 0.52, 93., 26.);
            }
        }
        for &(p, r, tall) in map.posts {
            if tall {
                self.ruin("echo-vigil", p, r / 37., 0., 137., 38.);
                self.star(p, 125. * (r / 37.), 17., FROST, 0.9);
                self.motes(p, 25., 151., 9, FROST);
            } else {
                self.ruin("echo-crypt", p, r / 39., 0., 77., 46.);
                self.star(p, 75., 8., SUN, 0.62);
            }
        }
        for &(x, y, r) in map.edges {
            self.torch(x, y, r / 20.);
        }
        let t = self.clock;
        for i in 0..48 {
            let f = (rng.f() + t * 0.13).fract();
            let x = 173. + 1090. * rng.f() + f * 31.;
            let y = 184. + 416. * rng.f();
            let p = at(x + 14. * (f * TAU + i as f32).sin(), y);
            self.spark(p, 117. * (1. - f), 1.9, SUN, (PI * f).sin() * 0.73);
        }
    }

    fn foundry(&mut self, map: &Layout) {
        let t = self.clock;
        let mut rng = Rng(0xa67b_3019);
        map.border(110., 13., |p, yaw, span| {
            if span > 57. {
                let s = (span / 110.).clamp(0.65, 1.35);
                self.ruin("echo-palisade", p, s, yaw, 48., 55.);
            }
        });
        // Paired wheels share tangential speed along the two channels.
        for (x, y, s, sign) in [
            (129., 546., 1.24, 1.),
            (259., 533., 1., -1.),
            (441., 492., 0.74, 1.),
            (1012., 342., 0.67, 1.),
            (1186., 296., 1.17, -1.),
            (1314., 303., 1.05, 1.),
            (1057., 117., 0.96, 1.),
            (332., 731., 1.17, -1.),
        ] {
            let p = at(x, y);
            self.prop("echo-cog", p, 0.8, s, sign * t * 0.71 / s + sign * 0.05, 1.);
            self.spark(p, 28. * s, 5., ORANGE, 0.87);
        }
        for (x, y, sign) in [(258., 127., 1.), (1223., 232., 1.), (194., 602., -1.)] {
            let p = at(x, y);
            let dir = if sign < 0. { PI } else { 0. };
            self.ruin("echo-derrick", p, 1.08, dir, 156., 95.);
            let hoist = 0.5 + 0.5 * (t * 1.41 + x).sin();
            let z = 8. + hoist * 41.;
            let q = add(p, [sign * 83., (t * 2.15).sin() * 3.]);
            self.beam(pt(q, 127.), pt(q, z + 67.), 3.8, [199, 154, 95], 1.);
            let mut bucket = self.volume("echo-ladle", q, z, 0.9, dir, 0);
            bucket.roll = 0.08 * (t * 1.41 + x).cos();
            self.put(bucket);
            self.star(q, z + 42., 11., ORANGE, 0.76);
            self.motes(q, 22., 95., 6, ORANGE);
        }
        for (x, y, s) in [
            (88., 201., 1.21),
            (483., 92., 1.37),
            (923., 135., 1.19),
            (1080., 124., 0.94),
            (1357., 445., 1.28),
            (1411., 599., 1.07),
            (1273., 686., 1.07),
            (318., 683., 0.92),
            (62., 393., 1.21),
        ] {
            let p = at(x, y);
            self.ruin("echo-kiln", p, s, 0., 128., 42.);
            self.star(p, 130. * s, 19., ORANGE, 0.94);
            for j in 0..7 {
                let v = (rng.f() + t * 0.58).fract();
                let q = add(
                    p,
                    [18. * (rng.f() - 0.5) + 27. * v, 7. * (j as f32 * 2.7).cos()],
                );
                self.spark(q, (128. + 76. * v) * s, (1. - v) * 4. + 0.7, ORANGE, 1. - v);
            }
        }
        for &(p, r, tall) in map.posts {
            if tall {
                self.ruin("echo-kiln", p, r / 47., 0., 130., 47.);
                self.motes(p, 31., 158., 11, ORANGE);
                self.star(p, 128. * r / 47., 18., ORANGE, 0.91);
            } else {
                self.ruin("echo-anvil", p, r / 40., 0.25, 74., 41.);
            }
        }
        for &(x, y, r) in map.edges {
            self.torch(x, y, r / 20.);
        }
        for j in 0..45 {
            let f = (rng.f() + t * 0.31).fract();
            let x = if j % 2 == 0 {
                182. + rng.f() * 316.
            } else {
                995. + rng.f() * 365.
            };
            let p = at(
                x + 37. * f,
                if j % 2 == 0 {
                    482. + 33. * rng.f()
                } else {
                    316. + 39. * rng.f()
                },
            );
            self.spark(p, 98. * f, 2.4, ORANGE, (f * PI).sin());
        }
    }

    // A suspended span between two fixed world-space anchors. Each loop
    // follows the tangent of the sagging chain, with alternating planes.
    pub(super) fn chain_span(&mut self, a: Point, b: Point, sag: f32, size: f32) {
        let line = sub(xy(b), xy(a));
        let n = (len(line).hypot(b[2] - a[2]) / (33. * size))
            .round()
            .max(1.) as usize;
        let s = len(line).hypot(b[2] - a[2]) / (n as f32 * 33.);
        for i in 0..n {
            let u = (i as f32 + 0.5) / n as f32;
            let p = mix3(a, b, u);
            let z = p[2] - sag * (u * PI).sin();
            let dz = b[2] - a[2] - sag * PI * (u * PI).cos();
            let mut link = self.volume("echo-shackle", xy(p), z - 24. * s, s, facing(line), 0);
            link.pitch = len(line).atan2(dz);
            link.tilt_at = 16.;
            link.roll = 0.08;
            if i % 2 == 0 {
                link.turn += PI * 0.5;
                link.roll = link.pitch;
                link.pitch = 0.;
            }
            self.put(link);
        }
    }

    fn cathedral(&mut self, map: &Layout) {
        let t = self.clock;
        let boss = self.game.monsters.first();
        let second = boss.is_some_and(|m| m.phase2);
        let broken = boss.is_some_and(|m| m.broken);
        let sky = if broken {
            AQUA
        } else if second {
            ORANGE
        } else {
            [177, 149, 255]
        };
        let rush = boss
            .and_then(|m| m.cast)
            .map_or(0., |c| smooth(c.progress()));
        let strike = boss.map_or(0., |m| sat(1. - m.strike_age / 0.85));
        for s in [-1., 1.] {
            for (dx, y, r) in [
                (112., 104., 1.01),
                (282., 133., 0.79),
                (462., 187., 1.19),
                (633., 247., 1.51),
                (676., 564., 1.25),
                (434., 703., 1.04),
            ] {
                let p = at(720. + s * dx, y);
                self.ruin("echo-pinnacle", p, r, -s * 0.41, 193., 39.);
                self.star(p, 188. * r, 10., sky, 0.85);
            }
            self.chain_span(
                pt(at(720., 119.), 143.),
                pt(at(720. + 282. * s, 133.), 121.),
                39.,
                0.83,
            );
            self.chain_span(
                pt(at(720. + 282. * s, 133.), 121.),
                pt(at(720. + 633. * s, 247.), 193.),
                47.,
                0.88,
            );
            for (x, y, xx, yy) in [
                (491., 336., 760., 300.),
                (479., 514., 760., 638.),
                (172., 686., 337., 851.),
            ] {
                self.chain_span(
                    pt(at(720. + x * s, y), 54.),
                    pt(at(720. + xx * s, yy), 47.),
                    28.,
                    0.86,
                );
            }
        }
        for &(x, y, r) in map.edges {
            let p = at(x, y);
            let s = r / 39.;
            self.ruin("echo-anchor", p, s, 0., 137., 42.);
            self.star(p, s * 96., 12. + rush * 8., sky, 0.81);
            self.motes(p, 19., 106., 6, sky);
        }
        // Pivot at the crown rather than sliding the whole bell on the floor.
        let p = at(720., 123.);
        let mut bell = self.volume("echo-carillon", p, 4., 1.08, 0., 0);
        bell.tilt_at = 98.;
        bell.roll = (0.077 + 0.12 * rush + 0.31 * strike) * (t * 2.86).sin();
        self.put(bell);
        self.star(p, 70., 17. + 18. * strike, sky, 0.91);
        self.lamp(p, 23., 141., sky, 0.49 + 0.52 * rush);
        if strike > 0. {
            self.rim(p, 21., 64. + 112. * (1. - strike), sky, strike * 0.82);
        }
        let mut rng = Rng(0x9efe_7120);
        for j in 0..66 {
            let speed = if second { 0.148 } else { 0.071 };
            let f = (rng.f() + t * speed).fract();
            let a = rng.f() * TAU + 0.13 * f;
            let p = offset(HOME, polar(a), 411. + rng.f() * 221.);
            let opacity = 0.71 * (PI * f).sin();
            if j % 5 == 1 {
                self.star(p, 139. * f, 5.3, sky, opacity);
            } else {
                self.spark(p, 156. * f, 1.8, sky, opacity);
            }
        }
    }
}
