//! AFOR combat UI. Coordinates are picture pixels, including in the web build.
use susuki::ui::{Colour, Ui};

pub const DARK: Colour = [3, 5, 22, 255];
pub const INK: Colour = [7, 9, 25, 255];
pub const PANEL: Colour = [16, 19, 43, 255];
pub const PAPER: Colour = [255, 242, 206, 255];
pub const GOLD: Colour = [255, 207, 120, 255];
pub const SEA: Colour = [138, 249, 226, 255];
pub const CORAL: Colour = [255, 144, 124, 255];
pub const BLUE: Colour = [180, 211, 252, 255];
pub const GREY: Colour = [156, 177, 213, 255];
pub const SLATE: Colour = [86, 101, 132, 255];

const ORIGIN: f32 = 272.;
const FONT: f32 = ORIGIN + 64. + 144.;
const SIZES: [f32; 8] = [7., 8., 9., 10., 11., 12., 14., 16.];

pub fn wide([w, h]: [f32; 2]) -> bool {
    // At 640 px the 324 px belt still has 158 px for hints on either side.
    w >= 640. && h >= 332.
}

fn advance(ch: char, size: f32, bold: bool) -> f32 {
    if ch == ' ' {
        size * 0.55
    } else if bold && ch.is_ascii_uppercase() {
        size
    } else {
        size * 0.854
    }
}

pub fn measure(text: &str, size: f32, bold: bool) -> f32 {
    text.chars()
        .map(|ch| advance(ch, size, bold))
        .sum::<f32>()
        .round()
}

fn glyph(ch: char) -> char {
    match ch {
        ' '..='~' => ch,
        '–' | '—' | '−' => '-',
        '×' => 'x',
        '•' | '◆' | '·' | '♦' => '*',
        '’' => '\'',
        'ş' => 's',
        'Ş' => 'S',
        'ı' => 'i',
        'İ' => 'I',
        'ç' => 'c',
        'Ç' => 'C',
        'ğ' => 'g',
        'Ğ' => 'G',
        'ö' => 'o',
        'Ö' => 'O',
        'ü' => 'u',
        'Ü' => 'U',
        _ => '?',
    }
}

fn print(ui: &mut Ui, x: f32, cy: f32, size: f32, c: Colour, text: &str, align: i32, bold: bool) {
    if size <= 0. || text.is_empty() {
        return;
    }
    let n = SIZES.iter().position(|&s| s >= size.round()).unwrap_or(7);
    let scale = size.round().max(1.) / SIZES[n];
    let row = FONT + ((n + if bold { 8 } else { 0 }) * 24) as f32;
    let top = (cy - size * 0.5).round() - (3. * scale).round();
    let mut left = (x - (align + 1) as f32 * measure(text, size, bold) * 0.5).round();
    for letter in text.chars() {
        let ch = glyph(letter);
        if ch != ' ' {
            let uv = [(ch as u8 - 32) as f32 * 18., row, 18., 24.];
            let rect = [
                left.round(),
                top,
                (18. * scale).round(),
                (24. * scale).round(),
            ];
            if c != INK && c != DARK {
                let mut shadow = rect;
                shadow[1] += if size >= 16. { 2. } else { 1. };
                ui.image(shadow, uv, [2, 3, 18, c[3].min(220)]);
            }
            ui.image(rect, uv, c);
        }
        left += advance(letter, size, bold);
    }
}
pub fn body(ui: &mut Ui, x: f32, cy: f32, size: f32, c: Colour, text: &str, align: i32) {
    print(ui, x, cy, size, c, text, align, false)
}
pub fn title(ui: &mut Ui, x: f32, cy: f32, size: f32, c: Colour, text: &str, align: i32) {
    print(ui, x, cy, size, c, text, align, true)
}
pub fn plate(ui: &mut Ui, x: f32, y: f32, w: f32, h: f32, c: Colour) {
    let n = if w.min(h) >= 30. {
        3
    } else if w.min(h) >= 12. {
        2
    } else {
        0
    };
    for d in 0..n {
        let inset = (n - d) as f32;
        for yy in [y + d as f32, y + h - 1. - d as f32] {
            ui.rect(x + inset, yy, w - 2. * inset, 1., c);
        }
    }
    ui.rect(x, y + n as f32, w, h - 2. * n as f32, c);
}
pub fn frame(ui: &mut Ui, x: f32, y: f32, w: f32, h: f32, c: Colour) {
    let n = if w.min(h) >= 30. {
        3
    } else if w.min(h) >= 12. {
        2
    } else {
        0
    };
    let inset = n as f32;
    for yy in [y, y + h - 1.] {
        ui.rect(x + inset, yy, w - 2. * inset, 1., c);
    }
    for xx in [x, x + w - 1.] {
        ui.rect(xx, y + inset.max(1.), 1., h - 2. * inset.max(1.), c);
    }
    for i in 1..n {
        let d = i as f32;
        for xx in [x + inset - d, x + w - 1. - inset + d] {
            for yy in [y + d, y + h - 1. - d] {
                ui.rect(xx, yy, 1., 1., c);
            }
        }
    }
}
pub fn fade(ui: &mut Ui, x: f32, y: f32, w: f32, h: f32, from: Colour, to: Colour) {
    let n = w.ceil().clamp(1., 24.) as usize;
    for i in 0..n {
        let p = (i as f32 / n as f32 * w).round();
        let q = ((i + 1) as f32 / n as f32 * w).round();
        let t = (i as f32 + 0.5) / n as f32;
        let c =
            std::array::from_fn(|k| (from[k] as f32 * (1. - t) + to[k] as f32 * t).round() as u8);
        ui.rect(x + p, y, q - p, h, c);
    }
}
pub fn diamond(ui: &mut Ui, x: f32, y: f32, radius: f32, c: Colour) {
    let n = radius.round() as i32;
    for dy in (1 - n)..n {
        let half = (n - dy.abs()) as f32;
        ui.rect(x - half, y + dy as f32, half * 2., 1., c);
    }
}
pub fn gem(ui: &mut Ui, x: f32, y: f32, radius: f32, c: Colour) {
    diamond(ui, x, y, radius + 1., DARK);
    diamond(ui, x, y, radius, c);
    diamond(ui, x, y, radius - 1., INK);
    diamond(ui, x, y, radius - 2., c);
    if radius >= 3. {
        ui.rect(x - 1., y - 1., 2., 2., PAPER);
    }
}
pub fn key(ui: &mut Ui, x: f32, cy: f32, w: f32, text: &str, c: Colour) {
    plate(ui, x - 1., cy - 8., w + 2., 17., DARK);
    plate(ui, x, cy - 7., w, 14., PANEL);
    frame(ui, x, cy - 7., w, 14., [103, 120, 155, 255]);
    ui.rect(x + 2., cy + 5., w - 4., 1., [48, 58, 87, 255]);
    let size = ((w - 3.) / measure(text, 10., false) * 10.).floor().min(7.);
    body(ui, x + w * 0.5, cy, size, c, text, 0);
}
pub fn portrait(ui: &mut Ui, id: usize, x: f32, y: f32, size: f32) {
    ui.image(
        [x, y, size, size],
        [(id * 64) as f32, ORIGIN, 64., 64.],
        [255; 4],
    );
}
pub fn map_portrait(ui: &mut Ui, id: usize, x: f32, y: f32, size: f32) {
    let row = if size == 10. { ORIGIN } else { ORIGIN + 10. };
    ui.image(
        [x, y, size, size],
        [1056. + id as f32 * size, row, size, size],
        [255; 4],
    );
}
pub fn idle(ui: &mut Ui, id: usize, x: f32, y: f32, size: f32) {
    ui.image(
        [x, y, size, size],
        [(id * 144) as f32, ORIGIN + 64., 144., 144.],
        [255; 4],
    );
}
// Four-by-two source sheets are baked in input order. Each 1728px row
// holds six complete sets, with no gaps or per-hero remapping.
const ICONS: f32 = FONT + 16. * 24.;
const ICON_SIZE: usize = 36;
const ICONS_PER_ROW: usize = 48;
pub fn ability(ui: &mut Ui, id: usize, slot: usize, x: f32, y: f32, size: f32) {
    debug_assert!(id < crate::roster::arena_heroes().len() && slot < 8);
    let tile = id * 8 + slot;
    let u = (tile % ICONS_PER_ROW * ICON_SIZE) as f32;
    let v = ICONS + (tile / ICONS_PER_ROW * ICON_SIZE) as f32;
    ui.image(
        [x, y, size, size],
        [u, v, ICON_SIZE as f32, ICON_SIZE as f32],
        [255; 4],
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_hero_has_eight_distinct_full_colour_ability_tiles() {
        let atlas = include_bytes!(concat!(env!("OUT_DIR"), "/arena.rgba"));
        let stride = ICONS_PER_ROW * ICON_SIZE * 4;
        let mut tiles = std::collections::HashSet::new();
        let mut ui = Ui::default();
        // Ui puts the active font above the installed game art.
        ui.image([0., 0., 1., 1.], [0., 0., 1., 1.], [255; 4]);
        let art_top = ui.quads[0].uv[1] as usize;
        for (id, &hero) in crate::roster::arena_heroes().iter().enumerate() {
            assert_eq!(id, hero as usize);
            for slot in 0..8 {
                ui.clear([800., 450.]);
                ability(&mut ui, id, slot, 5., 8., 33.);
                assert_eq!(ui.quads.len(), 1);
                let q = &ui.quads[0];
                assert_eq!(q.colour, [255; 4]);
                let [u, v, w, h] = q.uv;
                assert_eq!([w, h], [36., 36.]);
                let x = u as usize;
                let y = v as usize - art_top;
                assert_eq!(x, (id % 6 * 8 + slot) * 36);
                assert_eq!(y, 864 + id / 6 * 36);
                let mut tile = Vec::new();
                for row in y..y + ICON_SIZE {
                    let start = row * stride + x * 4;
                    tile.extend_from_slice(&atlas[start..start + ICON_SIZE * 4]);
                }
                assert!(tile.chunks_exact(4).all(|p| p[3] == 255));
                assert!(tile
                    .chunks_exact(4)
                    .any(|p| p[..3].iter().any(|&v| v > 200)));
                assert!(
                    tiles.insert(tile),
                    "duplicate art for {hero:?}, slot {slot}"
                );
            }
        }
        assert_eq!(tiles.len(), 96);
    }
}
