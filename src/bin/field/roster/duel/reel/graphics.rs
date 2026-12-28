//! Portraits, impact frames and titles all use the same GPU picture as
//! the match. The supplied Harmony portraits and skill icons share an atlas.
mod vertical;
use super::typeface::display;
use super::*;
use susuki::ui::{width, Colour};
pub(super) const DARK: Colour = [6, 10, 19, 255];
const CREAM: Tint = [255, 249, 223];
const BRASS: Tint = [255, 188, 77];
pub(super) fn rgba(c: Tint, a: u8) -> Colour {
    [c[0], c[1], c[2], a]
}
fn caption(ui: &mut Ui, name: &str, x: f32, y: f32, s: f32, spacing: f32, c: Colour) {
    let mut at = x - 0.5 * (width(name, s) + (name.len() as f32 - 1.) * spacing);
    for letter in name.as_bytes().chunks(1) {
        ui.text(
            at.round(),
            y.round(),
            s,
            c,
            std::str::from_utf8(letter).unwrap(),
        );
        at += s * 6. + spacing;
    }
}
// Clip a moving portrait to the angled cut, retaining the proportions
// of the original painting. Raster strips keep the edge pixel sharp.
fn portrait(ui: &mut Ui, hero: Hero, x: f32, l: f32, r: f32, slope: f32, scale: f32) {
    let w = scale * 144.;
    let h = scale * 168.;
    for i in 0..180 {
        let y = 3. * i as f32;
        let bias = slope * (270. - y);
        let x0 = (l + bias).max(x - w * 0.5).round();
        let x1 = (r + bias).min(x + w * 0.5).round();
        if x1 <= x0 {
            continue;
        }
        let u = (x0 - x) / scale + 72. + hero as u8 as f32 * 144.;
        let v = (y - 270. + h * 0.5) / scale;
        ui.image(
            [x0, y, x1 - x0, 3.],
            [u, v, (x1 - x0) / scale, 3. / scale],
            [255; 4],
        );
    }
}
fn slash(ui: &mut Ui, x: f32, w: f32, col: Colour) {
    for i in 0..135 {
        let y = i as f32 * 4.;
        ui.rect(x + 0.21 * (270. - y), y, w, 4., col);
    }
}
fn sparks(ui: &mut Ui, time: f32, colour: Tint, intensity: f32) {
    for i in 0..65 {
        let seed = ((i * 677 + 157) % 881) as f32 / 881.;
        let age = (seed + time * (0.25 + seed * 0.29)).fract();
        let x = (i * 313 % 990) as f32 + age * 102. - 34.;
        let y = 570. - age * 600.;
        let size = if i % 4 == 0 { 3. } else { 1. };
        let alpha = (225. * (age * PI).sin() * intensity) as u8;
        ui.rect(
            x,
            y,
            size,
            size,
            rgba(if i % 3 == 0 { CREAM } else { colour }, alpha),
        );
        if i % 7 == 1 {
            ui.rect(x - 1., y + size, 1., 7., rgba(colour, alpha / 2));
        }
    }
}
fn ultimate(hero: Hero) -> &'static str {
    match hero {
        Scorch => "INFERNO FIST",
        Colossus => "FAULT LINE",
        Kumbaba => "SAND FLURRY",
        Bekonto => "SKY VOLLEY",
        Abaraku => "ECLIPSE",
        StarBoy => "DIVINE PUNISHMENT",
        Elder => "ANCIENT FOREST",
        Saya => "BICYCLE KICK",
        Varek => "DOOM BELL",
        Ghoul => "DEATH WAIL",
        Boran => "WRATH OF THE STORM",
        WindDancer => "KINETIC BLAST",
    }
}
fn hero_card(ui: &mut Ui, hero: Hero, dir: f32, f: f32) {
    let depart = smooth((f - 55.) / 17.);
    let enter = smooth(f / 9.);
    if depart >= 1. {
        return;
    }
    let col = hero.color();
    let mut accent = col;
    for c in &mut accent {
        *c = (*c as f32 * 0.91 + 23.) as u8;
    }
    let x = dir * (depart * 621. + (1. - enter) * 187.);
    let center = 480. + 225. * dir + x;
    let edge = 480. - 29. * dir + x;
    let (l, r) = if dir > 0. {
        (edge, 1024. + x)
    } else {
        (-64. + x, edge)
    };
    slash(ui, l, r - l, DARK);
    portrait(ui, hero, center, l, r, 0.21, 4.62 - 0.37 * smooth(f / 69.));
    // Keep eyes and the silhouette clear, carrying the backdrop into ink.
    for j in 0..135 {
        let y = j as f32 * 4.;
        let left = l + 0.21 * (270. - y);
        let fade = smooth((y - 159.) / 257.);
        ui.rect(left, y, r - l, 4., rgba([6, 10, 19], (255. * fade) as u8));
    }
    slash(ui, edge - 6., 10., DARK);
    slash(ui, edge - 1., 3., rgba(accent, 255));
    slash(ui, edge - 14. * dir, 1., rgba(accent, 155));
    slash(ui, edge - 19. * dir, 2., rgba(accent, 75));
    let name = hero.name();
    let width = if name.len() <= 6 {
        322.
    } else if name.len() == 7 {
        362.
    } else {
        399.
    };
    let text_x = center - 15. * dir + dir * 68. * (1. - smooth(f / 15.));
    let line_x = text_x - 13.;
    let h = if hero == Colossus { 61. } else { 66. };
    display(ui, name, text_x, 315., width, h, CREAM, (f - 12.) / 23.);
    let move_name = ultimate(hero);
    let extent = width.min(306.) * (1. - depart) * smooth(f / 16.);
    ui.rect(line_x - extent / 2., 401., extent, 2., rgba(accent, 255));
    let delta = (move_name.len() as f32 * 15. + 38.) / 2.;
    ui.image(
        [line_x - delta, 414., 32., 32.],
        [hero as u8 as f32 * 144. + 64., 200., 32., 32.],
        rgba(accent, 255),
    );
    caption(ui, move_name, line_x + 22., 423., 2., 3., rgba(accent, 255));
    for n in 0..3 {
        let dx = dir * (36. + n as f32 * 12.);
        ui.slant(
            edge + dx + 41.,
            56.,
            7.,
            17.,
            5.,
            rgba(accent, if n == 0 { 255 } else { 117 }),
        );
    }
    sparks(ui, f / 60., accent, 0.79);
}
fn crown(ui: &mut Ui, x: f32, y: f32, k: f32, col: Colour) {
    for sign in [-1., 1.] {
        let p = |dx: f32, dy: f32| [x + dx * sign * k, y + dy * k];
        ui.line(p(5., -4.), p(23., -22.), 5. * k, col);
        ui.line(p(22., -22.), p(21., 0.), 5. * k, col);
        ui.line(p(22., 0.), p(0., 19.), 5. * k, col);
        ui.line(p(29., -9.), p(66., -9.), 4. * k, col);
        ui.line(p(29., -1.), p(53., -1.), 4. * k, col);
        ui.line(p(23., 7.), p(38., 7.), 4. * k, col);
    }
    for i in -5..=5 {
        let d = (5 - i32::abs(i)) as f32;
        ui.rect(
            x - d * k,
            y + (i as f32 - 7.) * k,
            (d * 2. + 1.) * k,
            k,
            rgba(CREAM, 255),
        );
    }
}
fn brand(ui: &mut Ui, f: f32, end: bool) {
    let t = smooth(f / 10.);
    let size = if end { 1.0 } else { 0.83 };
    let k = size * (1. + 0.26 * (1. - t) + 0.04 * sat(f / 135.));
    let x = 480.;
    let y = if end { 239. } else { 266. };
    let top = y - 78. * k;
    crown(ui, x, top - 49. * k, k, rgba(BRASS, 255));
    display(
        ui,
        "AFOR",
        x,
        y - 80. * k,
        430. * k,
        110. * k,
        CREAM,
        (f - 10.) / 26.,
    );
    caption(
        ui,
        "ANCIENT FIGHTERS OF THE REALM",
        x,
        y + 53. * k,
        2. * k,
        3. * k,
        rgba(BRASS, 255),
    );
    for side in [-1., 1.] {
        for j in 0..3 {
            let d = side * (260. + (j as f32) * 23.) * k;
            ui.slant(
                x + d - 22.,
                y + 43. * k,
                14. * k,
                34. * k,
                11. * k,
                rgba(BRASS, 255 - 68 * j),
            );
        }
    }
    if end {
        let z = smooth((f - 8.) / 16.);
        caption(
            ui,
            "ONLINE  1V1",
            x,
            389.,
            3.,
            5. + (1. - z) * 10.,
            rgba(CREAM, (255. * z) as u8),
        );
        for s in [-1., 1.] {
            let a = x + s * 154.;
            ui.rect(a.min(a + s * 84. * z), 399., 84. * z, 2., rgba(BRASS, 220));
        }
    }
}
fn end_card(ui: &mut Ui, f: f32) {
    ui.rect(0., 0., 960., 540., DARK);
    let heroes = [Scorch, Colossus, Kumbaba, Bekonto, Abaraku, StarBoy];
    for (i, h) in heroes.into_iter().enumerate() {
        let x = i as f32 * 160. + 80.;
        let phase = smooth((f - i as f32 * 1.6) / 13.);
        let y = 0.21;
        let dx = if i % 2 == 0 { 20. } else { -20. };
        ui.alpha = phase;
        let adjust = [-11., -2., 16., 12., 16., 45.][i];
        portrait(
            ui,
            h,
            x + adjust + dx * (1. - smooth(f / 150.)),
            x - 80. - if i == 0 { 62. } else { 0. },
            x + 80. + if i == 5 { 62. } else { 0. },
            y,
            3.42 + 0.2 * sat(f / 175.),
        );
        if i != 0 {
            slash(ui, x - 82., 4., DARK);
        }
    }
    ui.alpha = 1.;
    ui.rect(0., 0., 960., 540., rgba([3, 8, 18], 148));
    ui.fade([0., 0., 960., 220.], DARK, 0.68, 0.05, true);
    ui.fade([0., 305., 960., 235.], DARK, 0.3, 1., true);
    sparks(ui, 0.8 + f / 60., BRASS, 0.91);
    if f > 5. {
        brand(ui, f - 5., true);
    }
    ui.rect(
        0.,
        0.,
        960.,
        540.,
        rgba([2, 4, 11], (255. * smooth((f - 159.) / 20.)) as u8),
    );
}

fn curtain(ui: &mut Ui, f: f32, c: Tint) {
    if f.abs() > 9. {
        return;
    }
    let edge = 480. + f * 100.;
    if f <= 0. {
        slash(ui, -620., (edge + 1000.).max(0.), rgba(c, 213));
    } else {
        slash(ui, edge - 212., 1540., rgba(c, 164));
    }
    slash(ui, edge - 315., 623., DARK);
    slash(ui, edge - 336., 13., rgba(c, 251));
    slash(ui, edge + 309., 38., rgba(c, 255));
    slash(ui, edge + 347., 6., rgba(CREAM, 235));
    slash(ui, edge + 357., 3., rgba(c, 202));
}
impl Reel {
    pub fn graphics(&self, ui: &mut Ui) {
        if ui.size[1] > ui.size[0] * 1.18 {
            vertical::graphics(self, ui);
            return;
        }
        let first = ui.quads.len();
        let f = self.relative() as f32;
        let t = self.frame as f32 / 60.;
        let color = self.fight.players[0].roster.hero().color();
        if self.impact > 0.38 && self.frame.abs_diff(self.last_beat) < 6 {
            ui.rect(
                0.,
                0.,
                960.,
                540.,
                rgba(CREAM, (self.impact.powi(3) * 50.) as u8),
            );
        }
        match self.cut {
            0 => {
                if f > 48. {
                    ui.rect(
                        0.,
                        0.,
                        960.,
                        540.,
                        rgba([2, 5, 14], (177. * smooth((f - 48.) / 10.)) as u8),
                    );
                    brand(ui, f - 48., false);
                }
                sparks(ui, t, BRASS, 0.86);
                if f < 13. {
                    ui.rect(
                        0.,
                        0.,
                        960.,
                        540.,
                        rgba([3, 5, 12], (255. * (1. - smooth(f / 13.))) as u8),
                    );
                }
            }
            1..=6 => {
                if f < 73. {
                    hero_card(
                        ui,
                        self.fight.players[0].roster.hero(),
                        blocking::cast(self.cut).2,
                        f,
                    );
                }
            }
            10 => end_card(ui, f),
            _ => {}
        }
        if self.cut > 0 && self.cut < 7 {
            curtain(ui, f, color);
        }
        if let Some(&(to, _)) = CUTS.get(self.cut + 1) {
            let next = blocking::cast(self.cut + 1).0[0].color();
            let delta = self.frame as f32 - to as f32;
            if self.cut < 6 && delta <= 0. {
                curtain(ui, delta, next);
            }
        }
        if (7..=10).contains(&self.cut) && f < 8. {
            ui.rect(
                0.,
                0.,
                960.,
                540.,
                rgba(CREAM, (215. * (1. - smooth(f / 8.))) as u8),
            );
        }
        let [w, h] = ui.size;
        let k = (w / 962.).min(h / 542.);
        let dx = (w - 960. * k) * 0.5;
        let dy = (h - 540. * k) * 0.5;
        for q in &mut ui.quads[first..] {
            let [x, y, a, b] = q.rect;
            let x0 = (x * k + dx).round();
            let y0 = (y * k + dy).round();
            q.rect = [
                x0,
                y0,
                ((x + a) * k + dx).round() - x0,
                ((y + b) * k + dy).round() - y0,
            ];
        }
        ui.rect(0., 0., w, dy + 17. * k, DARK);
        ui.rect(0., h - dy - 17. * k, w, dy + 17. * k, DARK);
        if dx > 1. {
            ui.rect(0., 0., dx, h, DARK);
            ui.rect(w - dx, 0., dx, h, DARK);
        }
    }
}
