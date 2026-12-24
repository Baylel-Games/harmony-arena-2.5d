//! Original portraits and input glyphs share the same atlas and GPU draw as text.
use super::*;
use susuki::ui::{width, Colour};
const INK: Colour = [9, 14, 25, 244];
const MILK: Colour = [251, 240, 217, 255];
const SAND: Colour = [248, 195, 112, 255];
const PALE: Colour = [165, 179, 198, 255];
const EDGE: Colour = [65, 79, 99, 245];
const KEYS: [&str; 9] = ["LMB", "RMB", "C", "Q", "E", "R", "SHIFT", "SPACE", "TAB"];
const ICON: [usize; 9] = [0, 1, 2, 4, 5, 6, 7, 3, 8];

fn rgba(c: Tint, alpha: u8) -> Colour {
    [c[0], c[1], c[2], alpha]
}
fn mid(ui: &mut Ui, x: f32, y: f32, size: f32, c: Colour, name: &str) {
    ui.text(
        (x - width(name, size) * 0.5).round(),
        y.round(),
        size,
        c,
        name,
    );
}
fn diamond(ui: &mut Ui, x: f32, y: f32, r: i32, c: Colour) {
    for j in -r..=r {
        let d = (r - j.abs()) as f32;
        ui.rect(x - d, y + j as f32, 1. + 2. * d, 1., c)
    }
}
fn caps(ui: &mut Ui, x: f32, y: f32, span: f32, label: &str) {
    let delta = width(label, 1.) * 0.5 + 14.;
    for sign in [-1., 1.] {
        let a = x + sign * delta;
        let b = x + sign * span;
        ui.rect(a.min(b), y + 3., (a - b).abs(), 1., [183, 145, 86, 160]);
        diamond(ui, a, y + 3., 2, SAND);
    }
    mid(ui, x, y, 1., SAND, label)
}
impl Hero {
    fn speciality(self) -> &'static str {
        match self {
            Kumbaba => "SAND",
            Scorch => "FLAME",
            Abaraku => "VOID",
            Colossus => "FROST",
            Bekonto => "HUNT",
            StarBoy => "LIGHT",
        }
    }
    fn tip(self) -> &'static str {
        match self {
            Kumbaba => "Move to build momentum. Hold RMB to reflect a shot.",
            Scorch => "Jump, then hold Space again to fly. Aim R during the windup.",
            Abaraku => "Fire at the ground to open a void. Aim at it and press Shift or RMB.",
            Colossus => "Hold Space to charge. Release to leap, then aim and click to dive.",
            Bekonto => "1 Venom   2 Frost   3 Blast      R then click for each volley.",
            StarBoy => "Aim Q at the floor. Hold RMB to stay aloft, release to fire.",
        }
    }
    fn moves(self) -> [&'static str; 8] {
        match self {
            Kumbaba => [
                "Sand Blades",
                "Sandstorm Guard",
                "Sandwhirl",
                "Sand Eruption",
                "Mirage",
                "Sand Flurry",
                "Rush",
                "Cyclone",
            ],
            Scorch => [
                "Fireball",
                "Triple Volley",
                "Giant Fireball",
                "Bombardment",
                "Lava Wave",
                "Inferno Fist",
                "Flame Dash",
                "Rocket Flight",
            ],
            Abaraku => [
                "Void Beam",
                "Detonation",
                "Gravity Pull",
                "Void Shield",
                "Mirror Shade",
                "Eclipse",
                "Void Step",
                "Phase",
            ],
            Colossus => [
                "Frost Fists",
                "Shoulder Charge",
                "Glacier Bomb",
                "Ice Block",
                "Snowstorm",
                "Fault Line",
                "Boulder Roll",
                "Charged Leap",
            ],
            Bekonto => [
                "Repeater",
                "Impaler",
                "Sun Hounds",
                "Hunter Net",
                "Steel Traps",
                "Sky Volley",
                "Dodge Roll",
                "Double Jump",
            ],
            StarBoy => [
                "Twin Pulse",
                "Star Cannon",
                "Light Volley",
                "Lightpath",
                "Photon Barrage",
                "Divine Punishment",
                "Flicker",
                "Vertical Flicker",
            ],
        }
    }
    // Tooltips use the same eight positions as the input map. Prefer
    // actionable follow-ups to descriptions that repeat the skill name.
    fn advice(self, slot: usize) -> &'static str {
        (match self {
            Kumbaba => [
                "Hold for three cuts. In the air, throw six blades.",
                "Hold to reflect shots back to their source.",
                "Ride the wave. Aim along a line of enemies.",
                "Raise a line of sand pillars toward the cursor.",
                "Slip out of sight and leave a running decoy.",
                "Dash to the nearest open target and cut five times.",
                "Steer with WASD. Attack or jump to break out.",
                "Jump again in the air to rise on a cyclone.",
            ],
            Scorch => [
                "Hold to chain three fireball attacks.",
                "Aim at a target to bend both outer shots inward.",
                "Launch a heavy fireball that bursts on contact.",
                "Choose a point on the floor for four strikes.",
                "Send a wave forward. Rock spikes erupt on impact.",
                "Turn during the windup. The fist pierces targets.",
                "Dash in the direction of movement or aim.",
                "Jump, then hold Space again to burn fuel and fly.",
            ],
            Abaraku => [
                "Shoot the floor to grow a void. Seven direct hits stun.",
                "Aim at a void to detonate it. Three charges.",
                "Draw nearby enemies into the voids you placed.",
                "Gain a 60 point shield for up to four seconds.",
                "Leave a shade that echoes your beam. Up to two.",
                "Grow to giant size, then hold LMB to channel the ray.",
                "Aim at one of your voids and teleport to it.",
                "Hold in the air to phase. Jump from a void for height.",
            ],
            Colossus => [
                "Hold for a combo. Punch an ice block to launch it.",
                "Charge through enemies and break through masonry.",
                "Throw a bomb that shatters on impact.",
                "Raise cover. Face the block and punch it to launch.",
                "Carry a blizzard that chills nearby enemies.",
                "Send an advancing line of ice through the arena.",
                "Steer with WASD. Press Shift again to stop.",
                "Hold to preview your leap. Release, aim and click to dive.",
            ],
            Bekonto => [
                "Hold to fire. Change bolts with 1 Venom, 2 Frost, 3 Blast.",
                "Hold to draw. Fire into a wall for extra impact damage.",
                "Aim at a target. Three hounds hunt and bite in turn.",
                "Trap the first enemy caught in the net.",
                "Lay seven jaws. Crossing a live wire trips one.",
                "Click five times in the air. Each volley seeks all targets.",
                "Roll with WASD. Three charges and a short speed boost.",
                "Press Space again in the air for a second jump.",
            ],
            StarBoy => [
                "Hold to fire alternating pulses from both hands.",
                "Hold in the air to hover. Release to fire up to level four.",
                "Close the gap with a kick. Cancels a charged shot.",
                "Aim at the ground to rebound, then hold RMB to hover.",
                "Send eight photons. Flicker preserves the remaining shots.",
                "Aim at a target to launch a series of aerial strikes.",
                "Blink with WASD. Keeps your current cannon charge.",
                "Jump again to blink upward using a Flicker charge.",
            ],
        })[slot]
    }
    fn mark(self, ui: &mut Ui, i: usize, x: f32, y: f32, d: f32, c: Colour) {
        if i == 8 {
            ui.image([x, y, d, d], [40., 232., 32., 32.], c);
            return;
        }
        let n = ICON[i];
        ui.image(
            [x, y, d, d],
            [
                self as u8 as f32 * 144. + (n % 4) as f32 * 32.,
                168. + (n / 4) as f32 * 32.,
                32.,
                32.,
            ],
            c,
        )
    }
}
impl Field {
    pub(crate) fn picker(&mut self, ui: &mut Ui, input: &UiInput) {
        let [w, h] = ui.size;
        let cx = (w * 0.5).floor();
        let cy = (h * 0.5).floor();
        let short = h < 315.;
        let columns = if w < 515. && h >= 330. { 3 } else { 6 };
        let rows = 6 / columns;
        let gap = if w < 610. { 4. } else { 7. };
        let pad = if short { 12. } else { 24. };
        let budget = if short { 102. } else { 168. };
        let ww = (((w - pad * 2. + gap) / columns as f32 - gap)
            .min(((h - budget) / rows as f32 - 36.) * 0.86))
        .floor()
        .clamp(35., 160.);
        let portrait = (ww * 7. / 6.).floor();
        let hh = portrait + if short { 27. } else { 40. };
        let block = (hh + gap) * rows as f32 - gap;
        let top = (cy - block * 0.5 - if short { 0. } else { 9. }).round();
        let start = (cx - ((ww + gap) * columns as f32 - gap) * 0.5).round();
        let rect = |i: usize| {
            [
                start + (ww + gap) * (i % columns) as f32,
                top + (hh + gap) * (i / columns) as f32,
            ]
        };
        let r = &mut self.roster;
        let delta = if input.right {
            1
        } else if input.left {
            -1
        } else if input.down {
            columns as i32
        } else if input.up {
            -(columns as i32)
        } else {
            0
        };
        r.cursor = HEROES[(r.cursor as i32 + delta).rem_euclid(6) as usize];
        if let Some([px, py]) = input.pointer {
            if input.moved || input.click {
                for (i, &hero) in HEROES.iter().enumerate() {
                    let [x, y] = rect(i);
                    if (x..x + ww).contains(&px) && (y - 5.0..y + hh).contains(&py) {
                        r.cursor = hero;
                        if input.click {
                            r.queued = Some(hero)
                        }
                    }
                }
            }
        }
        if input.accept {
            r.queued = Some(r.cursor)
        }
        ui.rect(0., 0., w, h, [5, 10, 20, 222]);
        ui.rect(0., 0., w, h * 0.20, [7, 13, 24, 71]);
        ui.rect(0., h * 0.8, w, h * 0.2, [7, 13, 24, 88]);
        let ts = if short || w < 475. {
            2.
        } else if w > 949. && h > 490. {
            4.
        } else {
            3.
        };
        let title_y = (top * 0.48 - ts * 3.5 - 5.).max(4.).floor();
        mid(ui, cx, title_y, ts, MILK, "HARMONY ARENA");
        let caption = title_y + ts * 7. + if short { 5. } else { 11. };
        if top - caption > 10. {
            caps(ui, cx, caption, 146_f32.min(cx * 0.8), "CHOOSE YOUR HERO")
        }
        for (i, hero) in HEROES.into_iter().enumerate() {
            let sel = hero == r.cursor;
            let [x, mut y] = rect(i);
            let hue = hero.color();
            if sel {
                y -= if short { 3. } else { 5. }
            }
            let edge = if sel { SAND } else { EDGE };
            ui.rect(x + 2., y + 4., ww, hh, [0, 0, 0, 135]);
            ui.rect(x, y, ww, hh, INK);
            ui.image(
                [x + 1., y + 1., ww - 2., portrait],
                [i as f32 * 144., 0., 144., 168.],
                if sel { [255; 4] } else { [215, 218, 230, 255] },
            );
            let base = y + portrait;
            for k in 0..10 {
                ui.rect(
                    x + 1.,
                    base - 19. + 2. * k as f32,
                    ww - 2.,
                    2.,
                    [11, 16, 30, k * k * 2],
                )
            }
            ui.rect(
                x + 1.,
                base + 1.,
                ww - 2.,
                hh - 2. - portrait,
                rgba(hue, if sel { 42 } else { 14 }),
            );
            ui.frame(x, y, ww, hh, edge);
            if sel {
                ui.frame(x - 2., y - 2., ww + 4., hh + 4., [244, 195, 108, 167]);
                diamond(ui, x + ww * 0.5, y, 4, SAND);
                diamond(ui, x + ww * 0.5, y, 2, INK);
            }
            ui.rect(x + 5., y + 5., 15., 14., if sel { SAND } else { INK });
            mid(
                ui,
                x + 12.,
                y + 8.,
                1.,
                if sel { INK } else { MILK },
                &(i + 1).to_string(),
            );
            let name_size = if ww >= 110. && !short { 2. } else { 1. };
            mid(
                ui,
                x + ww * 0.5,
                base + if short { 4. } else { 6. },
                name_size,
                MILK,
                hero.name(),
            );
            if ww >= 51. {
                mid(
                    ui,
                    x + ww * 0.5,
                    y + hh - 12.,
                    1.,
                    rgba(hue, 255),
                    hero.speciality(),
                )
            }
            ui.rect(x + 1., y + hh - 2., ww - 2., 2., rgba(hue, 255));
        }
        let selected = r.cursor;
        let y = top + block + if short { 9. } else { 18. };
        let mut detail = None;
        if !short && rows == 1 && y + 82. < h {
            let d = if w > 700. { 22. } else { 16. };
            let space = (w / 10.).min(60.).floor();
            for i in 0..8 {
                let x = cx + space * (i as f32 - 3.5);
                let hot = input.pointer.is_some_and(|p| {
                    (p[0] - x).abs() < space * 0.43 && (y - 3.0..y + d + 15.).contains(&p[1])
                });
                if hot {
                    ui.frame(
                        x - space * 0.4,
                        y - 4.,
                        space * 0.8,
                        d + 19.,
                        rgba(selected.color(), 190),
                    );
                    detail = Some(i);
                }
                selected.mark(
                    ui,
                    i,
                    x - d * 0.5,
                    y,
                    d,
                    if hot {
                        MILK
                    } else {
                        rgba(selected.color(), 255)
                    },
                );
                mid(
                    ui,
                    x,
                    y + d + 4.,
                    1.,
                    if hot { SAND } else { PALE },
                    KEYS[i],
                );
            }
        }
        if let Some(i) = detail {
            if h - y > 101. {
                mid(
                    ui,
                    cx,
                    h - 59.,
                    1.,
                    rgba(selected.color(), 255),
                    selected.moves()[i],
                );
            }
        }
        let tip = detail.map_or_else(|| selected.tip(), |i| selected.advice(i));
        if width(tip, 1.) < w - 16. && h - y > 31. {
            mid(ui, cx, h - if short { 32. } else { 43. }, 1., MILK, tip)
        }
    }
    pub(crate) fn roster_ui(&self, ui: &mut Ui) {
        let [w, h] = ui.size;
        let r = &self.roster;
        let a = &r.a;
        let hero = a.hero;
        let tight = h < 295. || w < 490.;
        // Project after the final camera fit. Each spark stays at least one
        // physical pixel wide at a steep angle or during a wide rebound.
        if let Some((origin, end, level)) = r.light.aim_path.filter(|_| a.knock.is_none()) {
            let screen = |p: Point| ui.over(xy(p), p[2] / susuki::scene::SLICE_THICK);
            let start = screen(origin);
            let end = screen(end);
            let length = dist(start, end);
            let count = (length / 13.).ceil().max(1.);
            for j in 0..count as usize {
                let t = (j as f32 + (a.time * 2.7).fract()) / count;
                if t * length < 17. || (1. - t) * length < 14. {
                    continue;
                }
                let [px, py] = mix(start, end, t).map(f32::round);
                let bright = j % 4 == 0 && level == 4;
                let alpha = (115. + 110. * (PI * t).sin()) as u8;
                if bright {
                    diamond(ui, px, py, 2, rgba(GOLD, 104));
                    diamond(ui, px, py, 1, rgba(SUN, 242));
                } else {
                    ui.rect(px - 1., py - 1., 3., 3., rgba([67, 37, 8], 124));
                    ui.rect(px - 1., py - 1., 2., 2., rgba(SUN, alpha));
                }
            }
        }
        let color = hero.color();
        let ink = rgba(color, 255);
        let x = (w * 0.5).round();
        let snow = r.ice.whiteout();
        let darkness = r.voids.dark();
        if snow > 0. || darkness > 0. || a.hurt > 0. {
            let (c, strength) = if a.hurt > 0.1 {
                (PINK, a.hurt * 2.)
            } else if snow > 0. {
                (SNOW, snow)
            } else {
                (NIGHT, darkness)
            };
            for j in 0..28 {
                let b = j as f32;
                ui.frame(
                    b,
                    b,
                    w - b * 2.,
                    h - b * 2.,
                    rgba(c, (88. * (1. - b / 28.).powi(2) * strength) as u8),
                );
            }
        }
        let mut status = if a.notice > 0. { a.last } else { "" };
        let mut meter = a.meter;
        let subline = match hero {
            Kumbaba => {
                let (title, v) = self.ward.status();
                status = title;
                format!("MOMENTUM   {:>3}%", (v * 100.).round() as i32)
            }
            Scorch => {
                let (title, v, fuel) = self.combat.status();
                status = title;
                if !status.is_empty() {
                    meter = Meter { title, value: v }
                }
                format!("FUEL       {:>3}%", (fuel * 100.).round() as i32)
            }
            Bekonto => r.hunter.info(),
            Abaraku => r.voids.info(),
            Colossus => if a.z > 0. {
                "LMB   SKYFALL"
            } else {
                "HOLD SPACE   LEAP"
            }
            .into(),
            StarBoy => if a.z > 0. {
                "HOLD RMB   HOVER"
            } else {
                "Q  +  HOLD RMB"
            }
            .into(),
        };
        let y = if tight { 6. } else { 12. };
        let height = if tight { 36. } else { 46. };
        let w0 = (width(&subline, 1.) + height + 14.).max(156.);
        ui.rect(y, y, w0, height, INK);
        ui.image(
            [y + 2., y + 2., height - 4., height - 4.],
            [hero as u8 as f32 * 144., 232., 40., 40.],
            [255; 4],
        );
        ui.rect(y, y + height - 1., w0, 1., ink);
        let left = y + height + 5.;
        ui.text(left, y + 5., 1., ink, hero.name());
        let hp = if a.shield > 0. {
            format!("{}+{}", a.hp.ceil() as u32, a.shield.ceil() as u32)
        } else {
            format!("{} HP", a.hp.ceil() as u32)
        };
        ui.text(y + w0 - width(&hp, 1.) - 6., y + 5., 1., MILK, &hp);
        ui.bar(
            left - 1.,
            y + if tight { 14. } else { 17. },
            w0 - height - 10.,
            if tight { 7. } else { 9. },
            a.hp / hero.hp(),
            if a.hurt > 0.05 {
                [254, 92, 76, 255]
            } else {
                ink
            },
            EDGE,
        );
        if a.shield > 0. {
            ui.rect(
                left,
                y + 15.,
                (w0 - height - 12.) * sat(a.shield / 60.),
                2.,
                [232, 204, 255, 255],
            );
        }
        ui.text(left, y + height - 13., 1., PALE, &subline);
        if !a.dueling && w > w0 + 164. {
            let rx = w - y - 127.;
            ui.rect(
                rx,
                y,
                127.,
                if tight {
                    27.
                } else if self.hero == 0 {
                    50.
                } else {
                    39.
                },
                INK,
            );
            ui.text(rx + 6., y + 5., 1., MILK, "0  HEROES    H  NEXT");
            ui.text(
                rx + 6.,
                y + 16.,
                1.,
                if a.spar { [255, 133, 103, 255] } else { PALE },
                if a.spar {
                    "Y  SPARRING      ON"
                } else {
                    "Y  SPARRING     OFF"
                },
            );
            if !tight {
                ui.text(rx + 6., y + 27., 1., PALE, "BACKSPACE     RESET");
                if self.hero == 0 {
                    let hint = match a.masonry {
                        0 => "U  COVER        OFF",
                        cover::FULL => "U  COVER         ON",
                        _ => "U  COVER     REPAIR",
                    };
                    ui.text(
                        rx + 6.,
                        y + 38.,
                        1.,
                        if a.masonry == 0 { PALE } else { SAND },
                        hint,
                    );
                }
            }
        }
        let n = if hero == Kumbaba { 9 } else { 8 };
        let span = ((w - 16.) / n as f32)
            .min(if tight { 40. } else { 49. })
            .floor();
        let x0 = (x - span * n as f32 * 0.5).floor();
        let h0 = if tight { 36. } else { 47. };
        let row = (h - h0 - y).floor();
        // Compact labels clear the projected head and shoulders even when
        // melee, free camera rotation or a giant Eclipse stack hides a target.
        let thick = susuki::scene::SLICE_THICK;
        let [hx, top] = ui.over(
            a.p,
            (a.z + a.scale * if hero == Colossus { 110. } else { 99. }) / thick,
        );
        let bottom = ui.over(a.p, a.z / thick)[1];
        let extent = (if hero == Colossus { 42. } else { 32. }) * a.scale * ui.zoom;
        let mut previous: Option<V> = None;
        for f in &a.foes {
            if a.dueling || f.combo <= 0. && f.tag_left <= 0. {
                continue;
            }
            let [tx, ty] = ui.over(f.p, 94. / susuki::scene::SLICE_THICK);
            if tx < 0. || tx > w || ty < 0. || ty > row {
                continue;
            }
            let mut tx = tx.clamp(34., (w - 34.).max(34.));
            let mut ty = ty;
            let gap = if f.tag_left > 0. { 25. } else { 12. };
            if (tx - hx).abs() < extent + 34. && ty + gap > top && ty < bottom + 28. {
                if top - gap >= 24. {
                    ty = top - gap;
                } else {
                    let step = extent + 35.;
                    tx = (hx + if tx < hx { -step } else { step }).clamp(34., (w - 34.).max(34.));
                }
            }
            if let Some([px, py]) = previous {
                if (px - tx).abs() < 70. && (py - ty).abs() < 32. {
                    tx = (px + if px < w - 106. { 72. } else { -72. })
                        .clamp(34., (w - 34.).max(34.));
                }
            }
            let under_panel = tx < y + w0 + 35. || (w > w0 + 164. && tx > w - y - 162.);
            let low = if under_panel { y + height + 13. } else { 20. };
            let ty = ty.clamp(low, (row - 18.).max(low));
            previous = Some([tx, ty]);
            if f.combo > 0. {
                let name = format!("{:0.1} DMG", f.damage);
                let len = width(&name, 1.) + 10.;
                ui.rect(tx - len * 0.5, ty - 6., len, 13., INK);
                mid(ui, tx, ty - 3., 1., MILK, &name);
                if f.pop > 0. {
                    let val = if f.latest.fract() < 0.01 {
                        format!("{:0.0}", f.latest)
                    } else {
                        format!("{:0.1}", f.latest)
                    };
                    let size = if f.latest >= 20. && !tight { 2. } else { 1. };
                    let lift = 12. + 7. * size + 24. * (0.56 - f.pop);
                    let beside = ty - lift < low - 10.;
                    let xx = if beside {
                        tx + if tx < w * 0.5 {
                            39.
                        } else {
                            -39. - width(&val, size)
                        }
                    } else {
                        tx - width(&val, size) * 0.5
                    };
                    ui.label(
                        xx,
                        if beside {
                            ty - 4. - 10. * (0.56 - f.pop)
                        } else {
                            ty - lift
                        },
                        size,
                        rgba(color, (sat(f.pop * 6.) * 255.) as u8),
                        &val,
                    );
                }
            }
            if f.tag_left > 0. {
                let len = width(f.tag, 1.) + 10.;
                ui.rect(tx - len * 0.5, ty + 8., len, 12., ink);
                mid(ui, tx, ty + 10., 1., INK, f.tag);
            }
        }
        let mut hovered = None;
        let mut advice = None;
        for i in 0..n {
            let xx = x0 + i as f32 * span;
            let cx = xx + span * 0.5;
            let (remaining, duration) = match hero {
                Kumbaba => self.ward.recharge(i),
                Scorch => self.combat.skills.recharge(i),
                _ => (a.cd[i], a.total[i]),
            };
            let key = KEYS[i];
            let hot = self.roster.hover.is_some_and(|p| {
                (xx..xx + span).contains(&p[0]) && (row..row + h0).contains(&p[1])
            });
            if hot {
                hovered = Some(if i == 8 {
                    "Glass Cataclysm"
                } else {
                    advice = Some(hero.advice(i));
                    hero.moves()[i]
                })
            }
            let instant = duration <= 0.46 && remaining > 0.;
            let cold = remaining > 0. && duration > 0.46;
            let on = hot
                || instant
                || i == L && self.combat.held
                || i == B && self.input.hero.guard_held
                || i == JUMP && self.input.hero.space_held;
            let edge = if on {
                SAND
            } else if cold {
                EDGE
            } else {
                rgba(color, 205)
            };
            ui.rect(xx + 1., row, span - 2., h0, INK);
            let d = (h0 - 18.).min(span - 5.);
            ui.rect(
                xx + 2.,
                row + 1.,
                span - 4.,
                h0 - 16.,
                rgba(color, if on { 91 } else { 32 }),
            );
            hero.mark(
                ui,
                i,
                cx - d * 0.5,
                row + 2.,
                d,
                if cold { [88, 91, 105, 182] } else { MILK },
            );
            if cold {
                let text = if remaining >= 1. {
                    format!("{:0.0}", remaining.ceil())
                } else {
                    format!("{:0.1}", remaining)
                };
                mid(ui, cx, row + (h0 - 15.) * 0.5 - 3., 1., MILK, &text);
            }
            if let Some(q) = a.charges.get(i).copied().flatten() {
                ui.rect(xx + span - 12., row + 1., 10., 11., edge);
                mid(ui, xx + span - 7., row + 3., 1., INK, &q.to_string());
            }
            ui.frame(xx + 1., row, span - 2., h0, if on { edge } else { EDGE });
            ui.rect(
                xx + 2.,
                row + h0 - 15.,
                (span - 4.)
                    * if cold {
                        sat(1. - remaining / duration)
                    } else {
                        1.
                    },
                2.,
                edge,
            );
            mid(
                ui,
                cx,
                row + h0 - 10.,
                1.,
                if cold { PALE } else { MILK },
                if span < 34. && i == JUMP {
                    "SPC"
                } else if span < 34. && i == SHIFT {
                    "SHF"
                } else {
                    key
                },
            );
        }
        if let Some(age) = a.down_age() {
            ui.rect(x - 63., row - 28., 126., 22., INK);
            mid(
                ui,
                x,
                row - 22.,
                1.,
                SAND,
                &format!("RETURN IN    {:0.1}", (3. - age).max(0.)),
            );
            ui.rect(x - 60., row - 10., 120. * sat(age / 3.), 2., ink);
            return;
        }
        if a.lens.notice > 0. {
            let name = format!("K   CAMERA   {}", self.camera_motion.name());
            let ww = width(&name, 1.) + 16.;
            ui.rect(x - ww * 0.5, y, ww, 17., INK);
            mid(ui, x, y + 5., 1., SAND, &name);
        }
        if !meter.title.is_empty() {
            status = meter.title
        }
        if let Some(name) = hovered {
            status = name;
            meter = Meter::default();
        }
        if let Some(text) = advice.filter(|s| width(s, 1.) + 22. < w && h > 210.) {
            let space = (width(text, 1.).max(width(status, 1.)) + 22.).ceil();
            let start = (x - space * 0.5).floor();
            ui.rect(start, row - 37., space, 33., INK);
            ui.frame(start, row - 37., space, 33., EDGE);
            ui.rect(start, row - 37., 2., 33., ink);
            mid(ui, x, row - 31., 1., ink, status);
            mid(ui, x, row - 18., 1., MILK, text);
        } else if !status.is_empty() {
            let ww = (width(status, 1.) + 20.).max(114.);
            ui.rect(x - ww * 0.5, row - 21., ww, 17., INK);
            mid(ui, x, row - 17., 1., MILK, status);
            if !meter.title.is_empty() {
                ui.rect(x - ww * 0.5, row - 6., ww * sat(meter.value), 2., ink);
                if meter.title == "STAR CANNON" {
                    for i in 1..=4 {
                        let ready = meter.value >= i as f32 * 0.25 - 0.00001;
                        let at = x - ww * 0.5 + (ww - 4.) * 0.25 * i as f32;
                        diamond(ui, at.round(), row - 5., 2, if ready { MILK } else { EDGE });
                    }
                }
            }
        }
    }
    pub(crate) fn controls(&self) -> String {
        if self.roster.picking {
            return "Select a hero    1-6".into();
        }
        format!(
            "{}   WASD move   CTRL walk   F1-F6 heroes   F HUD   V view   K camera   Z/X rotate",
            self.roster.hero().name()
        )
    }
}
