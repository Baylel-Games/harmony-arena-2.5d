//! Draw the large ESC panel in the same logical pixels as its input layout.
use super::{glyph, inside, r, Colour, Layout, Ui, UiInput, COOL, CYAN, GOLDEN, ROSE, V};

pub(super) const RULE: Colour = [46, 54, 84, 255];
pub(super) const EDGE: Colour = [83, 96, 129, 255];
pub(super) const EVEN: Colour = [23, 29, 54, 255];
pub(super) const ODD: Colour = [17, 23, 44, 255];

pub(super) fn panel(ui: &mut Ui, w: f32, h: f32) {
    r::plate(ui, -2., -2., w + 4., h + 5., [2, 4, 17, 220]);
    r::plate(ui, 0., 0., w, h, [9, 13, 33, 255]);
    for step in 0..32 {
        let top = (step as f32 * (h - 8.) / 32.).round();
        let bottom = ((step + 1) as f32 * (h - 8.) / 32.).round();
        let alpha = (255. * (1. - step as f32 / 31.)) as u8;
        ui.rect(1., top + 4., w - 2., bottom - top, [24, 30, 55, alpha]);
    }
    r::frame(ui, 0., 0., w, h, [122, 91, 62, 255]);
    ui.rect(5., 0., w - 10., 1., r::GOLD);
    for x in [0., w - 1.] {
        ui.rect(x, 5., 1., 16., r::GOLD);
        ui.rect(x, h - 21., 1., 16., r::GOLD);
    }
    r::gem(ui, w / 2., h - 1., 4., r::GOLD);
}

pub(super) fn tab(ui: &mut Ui, x: f32, w: f32, text: &str, active: bool, hot: bool) {
    let cx = x + w * 0.5;
    if active {
        r::title(
            ui,
            cx,
            26.,
            11.,
            if hot { r::PAPER } else { r::GOLD },
            text,
            0,
        );
        ui.rect(x + 3., 41., w - 6., 1., r::GOLD);
        r::diamond(ui, cx, 41., 3., r::GOLD);
    } else {
        r::body(
            ui,
            cx,
            26.,
            10.,
            if hot { r::SEA } else { r::BLUE },
            text,
            0,
        );
    }
}

pub(super) fn highlight(ui: &mut Ui, x: f32, y: f32, w: f32, h: f32, c: Colour, alpha: u8) {
    let [red, green, blue, _] = c;
    let edge = [red, green, blue, alpha / 8];
    let center = [red, green, blue, alpha];
    let half = (w / 2.).floor();
    r::fade(ui, x, y, half, h, edge, center);
    r::fade(ui, x + half, y, w - half, h, center, edge);
}

pub(super) fn cap(ui: &mut Ui, rect: [f32; 4], text: &str, c: Colour, hot: bool, size: f32) {
    let [x, y, w, h] = rect;
    r::plate(ui, x - 1., y - 1., w + 2., h + 2., r::DARK);
    r::plate(ui, x, y, w, h, [19, 27, 51, 255]);
    let primary = c == r::GOLD && h > 23.;
    if primary {
        highlight(
            ui,
            x + 1.,
            y + 1.,
            w - 2.,
            h - 2.,
            [191, 83, 29, 255],
            if hot { 194 } else { 124 },
        );
    } else if hot {
        highlight(ui, x + 1., y + 1., w - 2., h - 2., c, 64);
    }
    let rim = if primary {
        r::PAPER
    } else if hot {
        c
    } else {
        EDGE
    };
    r::frame(ui, x, y, w, h, rim);
    let sz = size.min(size * (w - 7.) / r::measure(text, size, false).max(1.));
    r::body(
        ui,
        (x + w / 2.).floor(),
        (y + h / 2.).round(),
        sz,
        if hot { r::PAPER } else { c },
        text,
        0,
    );
}

pub(super) fn button(
    l: Layout,
    ui: &mut Ui,
    input: &UiInput,
    cx: f32,
    y: f32,
    size: V,
    c: Colour,
    text: &str,
) -> bool {
    if !l.wide {
        return super::button(ui, input, cx, y, size, c, text);
    }
    let [w, h] = size;
    let x = (cx - w / 2.).round();
    let hot = inside(input, x, y, w, h);
    let tint = match c {
        GOLDEN => r::GOLD,
        COOL => r::BLUE,
        CYAN => r::SEA,
        ROSE => r::CORAL,
        _ => c,
    };
    cap(
        ui,
        [x, y, w, h],
        text,
        tint,
        hot,
        if tint == r::GOLD { 10. } else { 9. },
    );
    hot && input.click
}

pub(super) fn slider(ui: &mut Ui, l: Layout, i: usize, name: &str, value: u8, active: bool) {
    let hue = [r::GOLD, r::SEA, [196, 171, 255, 255]][i];
    let y = l.rows + i as f32 * l.stride;
    let h = l.stride - 4.;
    let cy = y + h / 2.;
    let w = l.w - l.margin * 2.;
    ui.rect(l.margin, y, w, h, if i % 2 == 0 { EVEN } else { ODD });
    if active {
        ui.rect(l.margin, y, w, h, [hue[0], hue[1], hue[2], 23]);
        ui.rect(l.margin, y, 2., h, hue);
    }
    glyph(ui, l.margin + 12., cy - 5., i, hue);
    r::body(
        ui,
        l.margin + 33.,
        cy,
        10.,
        if active { r::PAPER } else { r::BLUE },
        name,
        -1,
    );

    let [left, right] = l.track;
    let thumb = left + ((right - left) * value as f32 / 100.).round();
    r::plate(ui, left - 3., cy - 6., right - left + 6., 12., r::DARK);
    ui.rect(left, cy - 3., right - left, 6., RULE);
    if value > 0 {
        ui.rect(left, cy - 3., thumb - left, 6., hue);
        ui.rect(left, cy + 1., thumb - left, 2., [12, 14, 36, 68]);
    }
    for j in 1..20 {
        let x = left + ((right - left) * j as f32 / 20.).round();
        ui.rect(x, cy - 3., 1., 6., [6, 9, 23, 120]);
    }
    r::gem(ui, thumb, cy, 7., if active { r::PAPER } else { hue });
    let text = format!("{value}%");
    r::body(
        ui,
        l.w - l.margin - 11.,
        cy,
        10.,
        if value == 0 { r::CORAL } else { hue },
        &text,
        1,
    );
}
