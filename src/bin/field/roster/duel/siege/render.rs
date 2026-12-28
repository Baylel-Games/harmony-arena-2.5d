//! World art is composited in the same depth pass as the fighters. The
//! static fringe is deterministic and culled before it ever emits slices.
use super::super::camera::View;
use super::*;

const TIDE: Tint = [71, 237, 226];
const EMBER: Tint = [255, 103, 71];
const TEAMS: [Tint; 2] = [TIDE, EMBER];
const GOLD: Tint = [255, 195, 83];
const LEAF: Tint = [108, 255, 158];

struct Painter<'a> {
    scene: &'a mut Scene,
    fx: &'a Effects,
    center: V,
    size: V,
    right: V,
    forward: V,
    zoom: f32,
    rise: f32,
    time: f32,
    feet: &'a [V],
    local: usize,
}
impl Painter<'_> {
    fn visible(&self, p: V, margin: f32) -> bool {
        let d = mul(sub(p, self.center), self.zoom);
        let y = dot(d, self.forward);
        dot(d, self.right).abs() < self.size[0] * 0.5 + margin * self.zoom
            && y < self.size[1] * 0.5 + margin * self.zoom
            && y > -self.size[1] * 0.5 - margin * self.zoom
    }
    fn fade(&self, p: V, r: f32, h: f32) -> f32 {
        if self.feet.iter().any(|f| {
            let d = sub(p, *f);
            let behind = dot(d, self.forward);
            dot(d, self.right).abs() < r && behind > -12. && behind < h * self.rise
        }) {
            0.37
        } else {
            1.
        }
    }
    fn put(&mut self, mut o: Object) {
        if o.opacity < 0.015 || o.scale < 0.009 {
            return;
        }
        o.pos = mix(self.center, o.pos, self.zoom);
        o.alt *= self.zoom * self.rise;
        o.scale *= self.zoom;
        self.scene.objects.push(o);
    }
    fn piece(&mut self, id: &str, at: Point, scale: f32, angle: f32, tint: Tint, alpha: f32) {
        self.put(self.fx.obj(id, at, scale, angle, tint, alpha));
    }
    fn plant(&mut self, id: &str, p: V, scale: f32, angle: f32) {
        if !self.visible(p, 100.) {
            return;
        }
        let mut o = self.fx.obj(id, pt(p, 0.), scale, angle, WHITE, 1.);
        o.speed = 0.;
        o.phase = (self.time * 0.68 + p[0] * 0.01).rem_euclid(0.5);
        if matches!(
            id,
            "tg-fir"
                | "tg-crown0"
                | "tg-crown1"
                | "tg-standard-sun"
                | "tg-standard-tide"
                | "tg-ward"
                | "tg-old-gate"
        ) {
            let (r, h) = if id == "tg-old-gate" {
                (86., 131.)
            } else {
                (39., 94.)
            };
            o.opacity = self.fade(p, r * scale, h * scale);
        }
        self.put(o);
    }
    fn line(&mut self, a: Point, b: Point, c: Tint, alpha: f32) {
        let span = sub(xy(b), xy(a));
        let height = b[2] - a[2];
        let length = len(span).hypot(height);
        if length < 1. {
            return;
        }
        let s = length / 100.;
        let mut ray = self.fx.obj(
            "ray",
            raise(mix3(a, b, 0.5), -1.5 * s),
            s,
            facing(span),
            c,
            alpha,
        );
        ray.tilt_at = 1.;
        ray.pitch = -height.atan2(len(span));
        ray.roll = 0.001;
        self.put(ray)
    }
    fn fringe(&mut self) {
        let banks = ["tg-bank0", "tg-bank1", "tg-bank2"];
        // Cool conifers mark north. The south road follows a copper grove.
        let crowns = |north| {
            if north {
                [
                    "tg-fir",
                    "tg-crown0",
                    "tg-fir",
                    "tg-fir",
                    "tg-crown0",
                    "tg-crown1",
                    "tg-crown0",
                ]
            } else {
                [
                    "tg-crown1",
                    "tg-crown0",
                    "tg-crown1",
                    "tg-fir",
                    "tg-crown0",
                    "tg-crown1",
                    "tg-fir",
                ]
            }
        };
        // Follow the playable edge. Two staggered rows make a continuous
        // forest at normal zoom, with a different skyline at every bend.
        for i in 0..2 {
            let s = sign(i);
            let crowns = crowns(i == 0);
            let flag = ["tg-standard-tide", "tg-standard-sun"][i ^ self.local];
            let lamp = ["tg-lamp-tide", "tg-lamp-sun"][i ^ self.local];
            let fringe = (HALF[0] / 71.).floor() as i32;
            for j in -fringe..=fringe {
                let k = j as f32 * 2.384 + s;
                let x = j as f32 * 71. + 13. * k.sin();
                let limit = HALF[1].min(CORNER - x.abs());
                let p = at(x, s * limit);
                if !self.visible(p, 265.) {
                    continue;
                }
                let id = (j + fringe + 1) as usize;
                // Keep the siege circle readable behind the foreground canopy
                // at the normal 33-degree tilt, including a rotated camera.
                let gap = (x.abs() - OUTER_CAMP[0]).abs();
                let canopy = 1. - 0.41 * smooth(sat((292. - gap) / 130.));
                self.plant(
                    crowns[id % 7],
                    add(p, [11. * k.sin(), s * (32. + 19. * k.cos())]),
                    (1.2 + 0.29 * k.cos()) * canopy,
                    k,
                );
                self.plant(
                    crowns[(id * 3 + 1) % 7],
                    add(p, [39., s * (104. + 41. * k.sin())]),
                    (1.58 + 0.4 * k.sin()) * canopy,
                    -k,
                );
                if id % 3 != 1 {
                    self.plant(
                        banks[id % 3],
                        add(p, [-6., s * (-10. + 14. * k.sin())]),
                        0.84 + 0.19 * k.sin(),
                        k,
                    );
                }
                if id.is_multiple_of(4) {
                    self.plant("tg-flowers", add(p, [31., -s * 75.]), 1.25, k);
                }
            }
            let yard = ((CORNER - HALF[0]) / 69.).ceil() as i32;
            for j in -yard..=yard {
                let k = j as f32 * 2.991 + s;
                let y = j as f32 * 69.;
                let id = (j + yard + 2) as usize;
                self.plant(
                    crowns[(id + 3) % 7],
                    at(s * (HALF[0] + 37. + 19. * k.cos()), y),
                    1.29 + 0.26 * k.sin(),
                    k,
                );
                self.plant(banks[id % 3], at(s * (HALF[0] - 7.), y + 20.), 1.02, k);
            }
            for a in [-1., 1.] {
                self.plant(flag, at(s * (SPAWN + 122.), a * 154.), 1.22, -s * 0.41);
                self.plant(lamp, at(s * 4156., a * 227.), 1.06, 0.41);
                self.plant(flag, at(s * 3696., a * 1207.), 1.08, a * 0.23);
                self.plant(lamp, at(s * 3072., a * 1320.), 0.86, 0.);
                self.plant(flag, at(s * 2055., a * 1787.), 0.91, 0.2 * s);
                for j in 0..(FORK / 116.).ceil() as usize {
                    let k = 1.736 * j as f32 + s * 2. + a;
                    let x = 89. + j as f32 * 116. + 21. * k.cos();
                    let p = at(s * x, a * (lane_y(x) + 195. + 41. * k.sin()));
                    self.plant(
                        if a < 0. && j % 3 != 0 {
                            "tg-bluebells"
                        } else {
                            "tg-flowers"
                        },
                        p,
                        0.97 + 0.42 * k.sin(),
                        k,
                    );
                    if j % 3 != 1 {
                        let inner = at(s * x, a * (lane_y(x) - 173. - 35. * k.sin()));
                        self.plant(
                            if a < 0. { "tg-bluebells" } else { "tg-flowers" },
                            inner,
                            0.84 + 0.29 * k.cos(),
                            -k,
                        );
                    }
                    if j % 4 == 2 {
                        self.plant(banks[j % 3], add(p, [32., a * 44.]), 0.92, k);
                    }
                }
            }
        }
        for (i, (center, r)) in groves().enumerate() {
            if !self.visible(center, r + 160.) {
                continue;
            }
            let delta = sub(center, HOME);
            let crowns = crowns(delta[1] < 0.);
            let sealed = delta[1] == 0.;
            if sealed {
                let s = delta[0].signum();
                self.plant("tg-old-gate", add(center, [0., 36.]), 1.26, 0.15 * s);
                for (j, off) in [
                    [-83., -73.],
                    [0., -82.],
                    [82., -66.],
                    [-108., 6.],
                    [108., 18.],
                ]
                .into_iter()
                .enumerate()
                {
                    self.plant(
                        crowns[j],
                        add(center, mul(off, 1.5)),
                        if j < 3 { 1.35 } else { 1.04 },
                        s * j as f32 * 2.7,
                    );
                }
            }
            for j in 0..21 {
                let a = j as f32 * 2.399 + i as f32 * 1.572;
                let d = if j < 9 {
                    j as f32 * 0.085
                } else {
                    0.77 + 0.12 * a.sin()
                };
                let p = offset(center, polar(a), r * d);
                if j < 9 {
                    if sealed {
                        continue;
                    }
                    self.plant(
                        crowns[(i + j * 2) % 7],
                        p,
                        1.08 + 0.22 * a.sin() + 0.26 * (1. - d),
                        a,
                    );
                } else {
                    self.plant(banks[j % 3], p, 1.06 + 0.19 * a.sin(), a);
                    if (i + j) % 3 == 1 {
                        self.plant(
                            if delta[1] < 0. {
                                "tg-bluebells"
                            } else {
                                "tg-flowers"
                            },
                            offset(p, polar(a), 29.),
                            1.13,
                            -a,
                        );
                    }
                }
            }
        }
        for (i, (center, r)) in islands().enumerate() {
            if !self.visible(center, r + 120.) {
                continue;
            }
            for j in 0..13 {
                let a = j as f32 * 2.31 + i as f32 * 1.257;
                self.plant(
                    "tg-lily",
                    offset(center, polar(a), r * (0.39 + 0.34 * a.sin())),
                    0.58 + 0.25 * a.cos(),
                    a,
                );
            }
            for j in 0..18 {
                let a = j as f32 * TAU / 18. + i as f32 * 2.895;
                let p = offset(center, polar(a), r - 4.);
                if shore_distance(p) < -14. {
                    continue;
                }
                if j % 3 != 0 {
                    self.plant(banks[(i + j) % 3], p, 0.74 + 0.22 * a.cos(), a);
                }
                self.plant(
                    "tg-reed",
                    add(p, [19. * a.sin(), -19. * a.cos()]),
                    0.87 + 0.31 * a.sin(),
                    a,
                );
            }
        }
        for x in [-CROSS, 0., CROSS] {
            for dx in [-160.5, 160.5] {
                for dy in [-226.5, 226.5] {
                    self.plant("tg-crook", at(x + dx, dy), 1.06, 0.);
                }
                for dy in [-72., 72.] {
                    self.plant("tg-crook", at(x + dx, dy), 0.66, 0.);
                }
                if self.visible(at(x + dx, 0.), 360.) {
                    for (a, b) in [(-226.5, -72.), (-72., 72.), (72., 226.5)] {
                        let m = at(x + dx, (a + b) * 0.5);
                        self.line(
                            pt(at(x + dx, a), if a < -90. { 24. } else { 15. }),
                            pt(m, 10.),
                            [148, 116, 76],
                            0.84,
                        );
                        self.line(
                            pt(m, 10.),
                            pt(at(x + dx, b), if b > 90. { 24. } else { 15. }),
                            [162, 131, 84],
                            0.84,
                        );
                    }
                }
            }
        }
    }

    fn clearing(&mut self, id: usize, occupied: bool) {
        let p = camp_center(id);
        if !self.visible(p, 235.) {
            return;
        }
        let s = sign(camp_side(id));
        let a = sign(id % 2);
        let totem = add(p, [134. * s, 39. * a]);
        if occupied {
            self.plant("tg-ward", totem, 1.08, 0.);
        } else {
            self.piece("tg-ward", pt(totem, 0.), 1.08, 0., [115, 125, 133], 0.8);
        }
        self.plant("tg-bank1", add(p, [-s * 142., 44. * a]), 0.94, 1.2);
        let bloom = if a < 0. { "tg-bluebells" } else { "tg-flowers" };
        self.plant(bloom, add(p, [109. * s, 76. * a]), 1.18, 0.);
        self.plant(bloom, add(p, [-122. * s, 71. * a]), 1.08, 1.3);
        self.plant("tg-bank2", add(p, [151. * s, 66. * a]), 0.73, 2.1);
        self.plant(bloom, add(p, [175. * s, 53. * a]), 1.13, 0.8);
        self.plant("tg-flowers", add(p, [-157. * s, 15. * a]), 0.85, 1.8);
        if occupied {
            self.piece("sight", pt(p, 1.), 1.86, self.time * 0.21, GOLD, 0.47);
            for j in 0..6 {
                let k = j as f32 * 2.4 + self.time * 1.3;
                let q = offset(totem, polar(k), 16. + k.sin() * 7.);
                self.piece(
                    "tg-lucent",
                    pt(q, 39. + 17. * (k * 1.7).sin()),
                    0.47,
                    k,
                    GOLD,
                    0.80,
                );
            }
        }
    }

    fn globe(&mut self, g: globes::Globe, now: u32) {
        if !self.visible(g.p, 79.) {
            return;
        }
        let age = now - g.born;
        let hue = if age >= globes::RESERVED {
            LEAF
        } else {
            TEAMS[g.team ^ self.local]
        };
        let pulse = (self.time * 5.).sin();
        let opacity = if age > globes::LIFETIME - 72 {
            0.71 + 0.29 * (self.time * 17.).sin()
        } else {
            1.
        };
        self.piece(
            "sight",
            pt(g.p, 1.2),
            0.56,
            self.time * 1.2,
            hue,
            0.94 * opacity,
        );
        self.piece(
            "tg-seed",
            pt(g.p, 11. + pulse * 4.),
            1.,
            self.time * 1.75,
            WHITE,
            opacity,
        );
        for j in 0..4 {
            let a = self.time * 2.5 + j as f32 * PI * 0.5;
            self.piece(
                "tg-lucent",
                pt(offset(g.p, polar(a), 16.), 25. + a.sin() * 11.),
                0.47,
                a,
                LEAF,
                opacity,
            );
        }
    }

    fn spring(&mut self, fountain: Fountain, recharging: bool) {
        let p = fountain.p;
        if !self.visible(p, 103.) {
            return;
        }
        if !fountain.alive() {
            self.piece("tg-ruin", pt(p, 0.), 0.66, p[1], WHITE, 1.);
            return;
        }
        let side = fountain.team ^ self.local;
        let alpha = self.fade(p, 42., 74.);
        let mut basin = self.fx.obj(
            ["tg-spring-tide", "tg-spring-sun"][side],
            pt(p, 0.),
            1.,
            0.,
            if recharging { [158, 177, 201] } else { WHITE },
            alpha,
        );
        basin.flash = fountain.flash as f32 * 0.07;
        self.put(basin);
        // A spent spring is only dimmed for the viewer who used it.
        // Keep the team enamel visible even while the jets are off.
        let tone = if side == 0 { LEAF } else { EMBER };
        let pulse = (self.time * 3.2 + p[0]).sin();
        let high = if recharging { 39. } else { 46. + 2. * pulse };
        self.piece(
            "tg-spring-cross",
            pt(p, high),
            if recharging { 0.7 } else { 1. },
            facing(self.forward),
            if recharging { [130, 157, 167] } else { tone },
            alpha,
        );
        if recharging {
            return;
        }
        let mut water = self
            .fx
            .obj("tg-spring-water", pt(p, 17.), 1., 0., WHITE, alpha);
        water.speed = 0.;
        water.phase = (self.time + p[0] * 0.013).rem_euclid(1.);
        self.put(water);
        self.piece(
            "nova",
            pt(p, high - 4.),
            0.69,
            self.time,
            tone,
            alpha * (0.32 + 0.12 * pulse),
        );
    }

    fn sanctuary(&mut self, team: usize) {
        let p = base(team);
        if !self.visible(p, HEAL_ZONE + 28.) {
            return;
        }
        let tone = if team == self.local { LEAF } else { EMBER };
        self.piece(
            "rim",
            pt(p, 1.3),
            HEAL_ZONE / 104.,
            0.,
            tone,
            0.68 + 0.18 * (self.time * 3.).sin(),
        );
        for i in 0..8 {
            let a = i as f32 * PI / 4.;
            let t = (self.time * 0.64 + i as f32 * 0.38).fract();
            let q = offset(p, polar(a), HEAL_ZONE - 9.);
            self.piece(
                "tg-lucent",
                pt(q, 4. + t * 38.),
                0.64,
                a,
                tone,
                (PI * t).sin() * 0.88,
            );
        }
    }

    fn tower(&mut self, post: Post, vulnerable: bool) {
        let core = post.core();
        let p = post.p;
        if !self.visible(p, 212.) {
            return;
        }
        let team = post.team ^ self.local;
        let hue = TEAMS[team];
        if !post.alive() {
            self.piece(
                "tg-ruin",
                pt(p, 0.),
                if core { 1.46 } else { 1. },
                p[1],
                WHITE,
                1.,
            );
            return;
        }
        // Debris belongs to this post's health state, not to a timer.
        // No detached objects survive a correction, reset or collapse.
        let stage = post.damage_stage();
        for j in 0..stage * 2 {
            let a = p[0] * 0.27 + j as f32 * 2.4;
            let scale = 0.43 + 0.075 * (j % 4) as f32;
            let radius = if core { 63. } else { 41. } + 4. * (j % 3) as f32;
            let q = offset(p, polar(a), radius);
            if core && j % 2 == 0 {
                let mut chip = self.fx.obj("shard", pt(q, 1.), scale * 0.68, a, hue, 0.92);
                chip.pitch = 1.18;
                self.put(chip);
            } else {
                self.piece("rubble", pt(q, 0.2), scale, a, WHITE, 1.);
            }
        }
        let flicker = (self.time * 2.7 + p[0] * 0.37).sin();
        let dim = self.fade(
            p,
            if core { 78. } else { 57. },
            if core { 179. } else { 145. },
        );
        let id = if core {
            ["tg-dais-tide", "tg-dais-sun"]
        } else {
            ["tg-watch-tide", "tg-watch-sun"]
        };
        let mut o = self.fx.obj(id[team], pt(p, 0.), 1., 0., WHITE, dim);
        o.flash = post.flash as f32 * 0.058;
        self.put(o);
        let gem = ["tg-prism-tide", "tg-prism-sun"][team];
        let rotation = self.time * 0.90 * sign(team) + p[1];
        let sz = if core { 2.27 } else { 1.03 };
        let high = if core {
            57. + 4. * flicker
        } else {
            92. + 2.7 * flicker
        };
        let bright = post.shot as f32 / 16.;
        let mut crystal = self.fx.obj(
            gem,
            pt(p, high),
            sz * (1. + bright * 0.12),
            rotation,
            WHITE,
            dim,
        );
        crystal.flash = bright * 0.68 + post.flash as f32 * 0.025;
        self.put(crystal);
        let beam_y = high + sz * 20.;
        if core {
            for s in [-1., 1.] {
                let mut orbit =
                    self.fx
                        .obj("ring", pt(p, beam_y), 1.08, s * rotation, hue, 0.64 * dim);
                orbit.pitch = s * 0.48;
                orbit.roll = 0.11;
                self.put(orbit);
            }
            // The six satellites fall away one by one, leaving
            // an open arc where the missing prisms used to orbit.
            for i in 0..6 - stage {
                let a = rotation + i as f32 * TAU / 6.;
                self.piece(
                    gem,
                    pt(offset(p, polar(a), 50.), beam_y + 19. * (a * 2.).cos() - 7.),
                    0.38,
                    rotation * 1.6,
                    hue,
                    dim,
                );
            }
            if !vulnerable {
                self.piece("rim", pt(p, 1.3), 0.84, -rotation, hue, dim * 0.45);
                for i in 0..3 {
                    self.piece(
                        "sweep",
                        pt(p, 51. + 7. * flicker),
                        1.42,
                        i as f32 * TAU / 3. + rotation,
                        hue,
                        0.21 * dim,
                    );
                }
            }
        }
        let count = if core { 11 } else { 5 };
        for j in 0..count {
            let phase = (self.time * 0.57 + 0.13 * j as f32).fract();
            let a = rotation + 2.4 * j as f32;
            let q = offset(p, polar(a), (14. + 6. * (3. * a).cos()) * sz);
            self.piece(
                "mote",
                pt(q, high + 54. * sz * phase),
                0.7 + 0.54 * phase,
                a,
                hue,
                (PI * phase).sin() * dim,
            );
        }
        self.piece(
            "nova",
            pt(p, beam_y - 26. * sz),
            sz * (0.43 + 0.21 * bright),
            rotation,
            hue,
            (0.32 + 0.16 * flicker + 0.47 * bright) * dim,
        );
        if post.shot > 0 {
            self.piece(
                "sight",
                pt(p, beam_y),
                1.13 - 0.8 * bright,
                rotation,
                hue,
                bright * dim,
            );
        }
    }

    fn unit(&mut self, u: Unit) {
        if (!u.alive() && u.fallen == 0) || !self.visible(u.p, 65.) {
            return;
        }
        let walk = ((u.dist / 71.).fract() * 12.) as usize;
        let frame = if u.swing > 0 {
            12 + (((1. - u.swing as f32 / u.kind.swing_ticks() as f32) * 6.) as usize).min(5)
        } else {
            walk
        };
        let jungle = u.owner.is_some() || u.team == NEUTRAL;
        let hue = if u.team == NEUTRAL {
            GOLD
        } else {
            TEAMS[u.team ^ self.local]
        };
        let (model, scale) = match u.kind {
            UnitKind::Warden => (["tg-elder"; 2], 1.13),
            UnitKind::Sprout => (["tg-sprout"; 2], 0.82),
            UnitKind::Catapult => (["tg-catapult"; 2], 1.),
            UnitKind::Mega => (["tg-mega-tide", "tg-mega-sun"], 1.32),
            UnitKind::Captain => (["tg-captain-tide", "tg-captain-sun"], 1.1),
            UnitKind::Archer => (["tg-archer-tide", "tg-archer-sun"], 0.87),
            UnitKind::Warrior => (["tg-guard-tide", "tg-guard-sun"], 0.94),
        };
        let mut o = self.fx.obj(
            model[(u.team & 1) ^ self.local],
            pt(u.p, 0.),
            scale,
            u.yaw,
            WHITE,
            1.,
        );
        o.phase = (frame as f32 + 0.12) / 12.;
        o.speed = 0.;
        o.flash = u.flash as f32 * 0.083;
        if u.held > 0 {
            o.tint = [178, 206, 227];
        }
        if u.flash > 0 {
            o.pitch = -(PI * u.flash as f32 / 8.).sin() * 0.22;
        }
        if u.fallen > 0 {
            // Drop backwards into the road, then dissolve the last pixels.
            // This tail has no target, health bar, collision or attack.
            let t = 1. - u.fallen as f32 / FADE as f32;
            let turn = smooth(t * 1.76);
            o.pos = offset(u.p, polar(u.yaw), -17. * turn);
            o.alt = 3. * (PI * turn).sin() + 5. * turn;
            o.flash = 0.82 * sat(1. - t * 5.);
            o.pitch = 1.45 * turn;
            o.tilt_at = 3.;
            o.opacity = 1. - smooth((t - 0.27) / 0.72);
            o.scale *= 1. - 0.37 * smooth(t);
            self.put(o);
            for k in 0..4 {
                let ray = polar(u.yaw + k as f32 * 2.4);
                let at = offset(u.p, ray, t * 22.);
                self.piece(
                    "tg-lucent",
                    pt(at, 7. + t * (21. + 4. * k as f32)),
                    0.49 * (1. - t),
                    0.,
                    hue,
                    1. - t,
                );
            }
            return;
        }
        // Contact patches keep the feet planted even on bright paving.
        let width = o.scale * if jungle { 1.48 } else { 1. };
        if jungle {
            self.piece(
                "sight",
                pt(u.p, 1.),
                0.53 * width,
                self.time * 0.78,
                hue,
                0.89,
            );
            if u.owner.is_some() {
                self.piece(
                    "tg-lucent",
                    pt(u.p, 68. * o.scale),
                    0.92,
                    self.time,
                    hue,
                    1.,
                );
            }
        }
        if u.globe {
            self.piece(
                "tg-seed",
                pt(u.p, if u.kind.heavy() { 57. * scale } else { 46. }),
                0.47,
                self.time,
                WHITE,
                1.,
            );
        }
        self.piece("tg-contact", pt(u.p, 0.06), width, u.yaw, WHITE, 0.25);
        self.piece(
            "tg-contact",
            pt(u.p, 0.11),
            width * 0.68,
            u.yaw,
            WHITE,
            0.32,
        );
        self.put(o);
        if u.kind.heavy() {
            self.piece(
                "sight",
                pt(u.p, 1.3),
                if u.kind == UnitKind::Mega { 0.58 } else { 0.36 },
                -self.time * 0.75,
                [245, 193, 90],
                0.84,
            );
        }
        if !u.kind.ranged() && (6..=12).contains(&u.swing) {
            let p = offset(u.p, polar(u.yaw), 14.);
            let mut arc = self.fx.obj(
                "sweep",
                pt(p, 20.),
                0.36,
                u.yaw + PI * 0.5 + (9. - u.swing as f32) * 0.22,
                hue,
                0.68,
            );
            arc.pitch = 0.47;
            self.put(arc);
        }
    }
    fn shot(&mut self, b: Missile, players: &[Box<Field>]) {
        let tower = b.kind == EventKind::Tower;
        let boulder = b.kind == EventKind::Boulder;
        let height = match b.target {
            Target::Hero(t) => players[t].roster.a.z + 39.,
            Target::Unit(_) | Target::Wild(_) | Target::Sapling { .. } => 25.,
            Target::Post(_) => 43.,
            Target::Fountain(_) => 26.,
        };
        let arc = |v: f32| {
            raise(
                mix3(b.start, pt(b.to, height), v),
                if boulder {
                    83.
                } else if tower {
                    14.
                } else {
                    26.
                } * (v * PI).sin(),
            )
        };
        let v = b.age as f32 / b.travel as f32;
        let now = arc(v);
        if !self.visible(xy(now), 98.) {
            return;
        }
        let hue = if b.team == NEUTRAL {
            GOLD
        } else {
            TEAMS[b.team ^ self.local]
        };
        let tail = arc((v - 0.16).max(0.));
        self.line(tail, now, hue, 0.91);
        if boulder {
            self.piece("tg-shot", now, 1., self.time * 6., WHITE, 1.);
            self.piece("nova", pt(xy(now), now[2] - 9.), 0.46, self.time, hue, 0.78);
        } else if tower {
            for i in 0..4 {
                let p = arc((v - i as f32 * 0.04).max(0.));
                self.piece(
                    "orb",
                    pt(xy(p), p[2] - 7.),
                    0.63 - 0.11 * i as f32,
                    0.,
                    if i == 0 { WHITE } else { hue },
                    1. - 0.16 * i as f32,
                );
            }
            self.piece(
                "nova",
                pt(xy(now), now[2] - 13.),
                0.51,
                self.time * 6.,
                hue,
                0.95,
            );
        } else {
            self.piece("tg-lucent", pt(xy(now), now[2] - 1.), 0.76, 0., hue, 0.99);
        }
    }
    fn burst(&mut self, e: Event, now: u32) {
        let p = e.p;
        let dt = (now - e.frame) as f32 / 60.;
        if !self.visible(p, 171.) {
            return;
        }
        let hue = TEAMS[(e.team & 1) ^ self.local];
        match e.kind {
            EventKind::Globe | EventKind::Drink | EventKind::Capture(_) => {
                let heal = !matches!(e.kind, EventKind::Capture(_));
                let c = if heal { LEAF } else { hue };
                let r = if heal { 76. } else { 123. };
                self.piece("ring", pt(p, 2.), 0.41 + dt * r / 31., 0., c, 1. - dt);
                for i in 0..13 {
                    let a = i as f32 * 2.399 + dt * 1.8;
                    self.piece(
                        "tg-lucent",
                        pt(
                            offset(p, polar(a), r * (0.22 + dt * 0.62)),
                            dt * (98. + 37. * a.sin()),
                        ),
                        0.82,
                        a,
                        c,
                        1. - dt,
                    );
                }
            }
            EventKind::Destroy | EventKind::Shatter | EventKind::Dry => {
                let frac = sat(dt);
                let r = match e.kind {
                    EventKind::Shatter => 1.9,
                    EventKind::Dry => 0.59,
                    _ => 1.,
                };
                self.piece(
                    "ring",
                    pt(p, 2.),
                    r * (0.8 + frac * 2.6),
                    0.,
                    hue,
                    1. - frac,
                );
                self.piece(
                    "nova",
                    pt(p, 31.),
                    r * 3.0 * (1. - frac),
                    self.time * 4.,
                    hue,
                    (1. - frac * 2.).max(0.),
                );
                for j in 0..27 {
                    let a = j as f32 * 2.4;
                    let vel = (j as f32 * 5.7).sin() * 0.45 + 0.55;
                    let z = 68. * r.min(1.) + dt * (150. + vel * 122. - 481. * dt);
                    if z < 0. {
                        continue;
                    }
                    let q = offset(p, polar(a), r * (16. + dt * (86. + vel * 78.)));
                    let mut shard = self.fx.obj(
                        "shard",
                        pt(q, z),
                        0.32 + 0.34 * vel,
                        a + dt * 6.,
                        if j % 3 == 0 { hue } else { [168, 161, 142] },
                        1. - frac * frac,
                    );
                    shard.pitch = dt * 7. + a;
                    self.put(shard);
                }
            }
            EventKind::Fracture { core } if dt < 0.58 => {
                let start = (e.frame % 61) as f32 * 0.85;
                let r = if core { 33. } else { 23. };
                for j in 0..7 {
                    let a = start + j as f32 * 2.4;
                    let vel = (j as f32 * 5.3).sin() * 0.5 + 0.5;
                    let high = if core { 91. } else { 66. };
                    let z = high + dt * (59. + vel * 121. - 690. * dt);
                    if z <= 0. {
                        continue;
                    }
                    let q = offset(p, polar(a), r + dt * (48. + vel * 75.));
                    let glass = core || j % 4 == 0;
                    let mut chip = self.fx.obj(
                        if glass { "shard" } else { "rubble" },
                        pt(q, z),
                        (0.32 + vel * 0.32) * if glass { 0.62 } else { 1. },
                        a - dt * 5.,
                        if glass { hue } else { WHITE },
                        (1. - dt * 1.5).min(z / 17.),
                    );
                    chip.pitch = a + dt * 9.;
                    self.put(chip);
                }
            }
            EventKind::Breach if dt < 0.92 => {
                // Scatter the same three arcs that shield the locked core.
                let f = dt / 0.92;
                let eased = 1. - (1. - f).powi(3);
                let angle = self.time * 0.90 * sign((e.team & 1) ^ self.local) + p[1];
                for j in 0..3 {
                    let a = angle + j as f32 * TAU / 3.;
                    let mut arc = self.fx.obj(
                        "sweep",
                        pt(p, 51. + 59. * eased),
                        1.42 + 0.94 * eased,
                        a,
                        hue,
                        0.68 * (1. - f),
                    );
                    arc.pitch = eased * 0.48;
                    self.put(arc);
                }
                for j in 0..12 {
                    let a = angle + j as f32 * TAU / 12.;
                    let z = 52. + 68. * eased + (a * 3.).sin() * 26.;
                    self.piece(
                        "tg-lucent",
                        pt(offset(p, polar(a), 50. + 74. * eased), z),
                        0.91,
                        a,
                        hue,
                        1. - f,
                    );
                }
            }
            EventKind::Revive | EventKind::Fall if dt < 0.72 => {
                self.piece(
                    "sight",
                    pt(p, 1.7),
                    0.43 + dt * 1.42,
                    self.time * 3.,
                    hue,
                    1. - dt * 1.3,
                );
                for i in 0..9 {
                    let a = i as f32 * TAU / 9. + dt;
                    self.piece(
                        "tg-lucent",
                        pt(offset(p, polar(a), 27.), dt * 124.),
                        0.54,
                        a,
                        hue,
                        1. - dt * 1.35,
                    );
                }
            }
            EventKind::Guard | EventKind::Parry | EventKind::Stone | EventKind::Boulder
                if dt < 0.25 =>
            {
                self.piece(
                    "nova",
                    pt(p, 17.),
                    0.6 + dt * 1.23,
                    self.time * 7.,
                    if e.kind == EventKind::Guard { SUN } else { hue },
                    1. - dt * 4.,
                );
            }
            EventKind::Sword | EventKind::Arrow if dt < 0.145 => {
                self.piece(
                    "nova",
                    pt(p, 11.),
                    0.37 + dt * 1.1,
                    self.time * 5.,
                    hue,
                    1. - dt * 6.8,
                );
            }
            _ => {}
        }
    }
}

impl<const N: usize> Battlefield<N> {
    pub(in crate::roster::duel) fn paint(&self, view: &View, d: &Contest<N>, scene: &mut Scene) {
        let (s, c) = view.angle.sin_cos();
        let (k, rise) = view.tilt.to_radians().sin_cos();
        let feet: [V; N] = std::array::from_fn(|i| {
            if self.down(i) || (view.viewer != Some(i) && d.players[i].ward.concealed()) {
                ABSENT
            } else {
                d.players[i].position
            }
        });
        let mut paint = Painter {
            scene,
            fx: &d.players[0].roster.a.fx,
            center: app::whole(view.center),
            size: view.viewport,
            right: [c, -s],
            forward: [s * k, c * k],
            zoom: view.zoom,
            rise,
            time: self.time as f32 / 60.,
            feet: &feet,
            local: view.viewer.unwrap_or(0) & 1,
        };
        paint.fringe();
        for team in 0..2 {
            paint.sanctuary(team);
        }
        for &well in &self.fountains {
            let recharging = view
                .viewer
                .is_some_and(|viewer| well.team == paint.local && self.fountain_cd[viewer] > 0);
            paint.spring(well, recharging);
        }
        for (i, p) in self.posts.iter().enumerate() {
            paint.tower(*p, self.vulnerable(i));
        }
        for (i, &timer) in self.camp_timer.iter().enumerate() {
            paint.clearing(i, timer == 0);
        }
        for u in self.units.iter().chain(&self.wild) {
            paint.unit(*u);
        }
        for &g in &self.globes {
            paint.globe(g, self.time);
        }
        for (i, &p) in feet.iter().enumerate() {
            if p == ABSENT || !paint.visible(p, 85.) {
                continue;
            }
            let a = &d.players[i].roster.a;
            let at_base = dist(p, base(i & 1)) <= HEAL_ZONE && a.hp < a.max_hp();
            if self.regen[i] == 0 && self.fountain_hot[i] == 0 && !at_base {
                continue;
            }
            for j in 0..5 {
                let rate = if at_base { 2.5 } else { 1.4 };
                let age = (paint.time * rate + j as f32 * 0.20).fract();
                let a = j as f32 * 2.399 + paint.time;
                paint.piece(
                    "tg-lucent",
                    pt(offset(p, polar(a), 22.), 4. + age * 64.),
                    0.61,
                    a,
                    LEAF,
                    0.91 * (1. - age),
                );
            }
        }
        for b in &self.shots {
            if b.kind != EventKind::Sword {
                paint.shot(*b, &d.players);
            }
        }
        for e in &self.events {
            paint.burst(*e, self.time);
        }
        if let Some(i) = view.viewer {
            if let Some(t) = self.selected[i] {
                if let Some(p) = self.body(t) {
                    let scale = match t {
                        Target::Post(j) if self.posts[j].core() => 1.68,
                        Target::Post(_) => 1.,
                        Target::Fountain(_) => 0.85,
                        _ => 0.43,
                    };
                    paint.piece(
                        "sight",
                        pt(p, 1.8),
                        scale,
                        paint.time * 1.35,
                        [255, 212, 98],
                        0.90,
                    );
                }
            }
        }
    }
}
