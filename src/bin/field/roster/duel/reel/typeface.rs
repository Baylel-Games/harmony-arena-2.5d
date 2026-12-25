//! Block display lettering for the six names and the title. Each byte
//! is one row, left to right. Draw only the ink runs into Susuki's UI.
use super::graphics::*;
use super::*;
fn glyph(c: u8) -> ([u8; 9], i32) {
    let rows = match c {
        b'A' => [0x3c, 0x7e, 0xe7, 0xc3, 0xff, 0xff, 0xc3, 0xc3, 0xc3],
        b'B' => [0xfe, 0xff, 0xc3, 0xc3, 0xfe, 0xc3, 0xc3, 0xff, 0xfe],
        b'C' => [0x7f, 0xff, 0xc0, 0xc0, 0xc0, 0xc0, 0xc0, 0xff, 0x7f],
        b'D' => [0xfc, 0xfe, 0xc7, 0xc3, 0xc3, 0xc3, 0xc7, 0xfe, 0xfc],
        b'E' => [0xff, 0xff, 0xc0, 0xc0, 0xfe, 0xc0, 0xc0, 0xff, 0xff],
        b'F' => [0xff, 0xff, 0xc0, 0xc0, 0xfe, 0xc0, 0xc0, 0xc0, 0xc0],
        b'H' => [0xc3, 0xc3, 0xc3, 0xff, 0xff, 0xc3, 0xc3, 0xc3, 0xc3],
        b'I' => return ([0xe0; 9], 3),
        b'K' => [0xc7, 0xce, 0xdc, 0xf8, 0xf0, 0xf8, 0xdc, 0xce, 0xc7],
        b'L' => [0xc0, 0xc0, 0xc0, 0xc0, 0xc0, 0xc0, 0xc0, 0xff, 0xff],
        b'M' => [0xc3, 0xe7, 0xff, 0xff, 0xdb, 0xc3, 0xc3, 0xc3, 0xc3],
        b'N' => [0xc3, 0xe3, 0xf3, 0xfb, 0xdf, 0xcf, 0xc7, 0xc3, 0xc3],
        b'O' => [0x7e, 0xff, 0xc3, 0xc3, 0xc3, 0xc3, 0xc3, 0xff, 0x7e],
        b'R' => [0xfe, 0xff, 0xc3, 0xc3, 0xff, 0xfe, 0xdc, 0xce, 0xc7],
        b'S' => [0x7f, 0xff, 0xc0, 0xfe, 0xff, 0x03, 0x03, 0xff, 0xfe],
        b'T' => [0xff, 0xff, 0x18, 0x18, 0x18, 0x18, 0x18, 0x18, 0x18],
        b'U' => [0xc3, 0xc3, 0xc3, 0xc3, 0xc3, 0xc3, 0xc3, 0xff, 0x7e],
        b'Y' => [0xc3, 0xc3, 0xe7, 0x7e, 0x3c, 0x18, 0x18, 0x18, 0x18],
        b'\'' => return ([0xe0, 0xe0, 0x60, 0xc0, 0, 0, 0, 0, 0], 3),
        _ => [0; 9],
    };
    (rows, 8)
}
#[allow(clippy::too_many_arguments)]
pub(super) fn display(
    ui: &mut Ui,
    name: &str,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    col: Tint,
    sheen: f32,
) {
    let advance = name.bytes().map(|b| glyph(b).1 + 1).sum::<i32>() - 1;
    let size = w / advance as f32;
    let height = h / 9.;
    let right = x + w * 0.5;
    let left = x - w * 0.5;
    for layer in 0..3 {
        let mut pen = left;
        for c in name.bytes() {
            let (rows, len) = glyph(c);
            for (i, bits) in rows.into_iter().enumerate() {
                let row = i as f32;
                let top = (y + row * height).round();
                let bottom = (y + (row + 1.) * height).round();
                let bias = (4. - row) * h * 0.017;
                let mut j = 0;
                while j < len {
                    if bits & (128 >> j) == 0 {
                        j += 1;
                        continue;
                    }
                    let a = j;
                    while j < len && bits & (128 >> j) != 0 {
                        j += 1;
                    }
                    let l = (pen + a as f32 * size + bias).round();
                    let r = (pen + j as f32 * size + bias).round();
                    let hot = 1.
                        - sat(
                            (((l + r) * 0.5 - left) / (right - left) - sheen + row * 0.018).abs()
                                * 7.,
                        );
                    let lit = col.map(|v| {
                        ((v as f32 * (1.07 - 0.18 * row / 8.)).min(255.) + hot * 54.) as u8
                    });
                    let deep = col.map(|v| (v as f32 * 0.44) as u8);
                    match layer {
                        0 => ui.rect(l - 3., top - 2., r - l + 6., bottom - top + 9., DARK),
                        1 => ui.rect(l - 1., top + 3., r - l, bottom - top + 1., rgba(deep, 255)),
                        _ => ui.rect(l, top, r - l, bottom - top, rgba(lit, 255)),
                    }
                }
            }
            pen += (len + 1) as f32 * size;
        }
    }
}
