//! Match transitions and rematch selection share layout across duels and groups.
use super::*;
use crate::realm as r;

pub(in crate::roster::duel) fn swords(ui: &mut Ui, x: f32, y: f32) {
    for s in [-1., 1.] {
        for i in -5..9 {
            let t = i as f32;
            ui.rect(x + s * t - 1., y - t - 1., 3., 3., r::DARK);
            ui.rect(x + s * t, y - t, 1., 2., r::BLUE);
            ui.rect(x + s * t, y - t - 1., 1., 1., r::PAPER);
        }
        for i in -3..=3 {
            let t = i as f32;
            ui.rect(x + s * (t - 5.), y + 5. + t, 1., 2., r::GOLD);
        }
        for i in 6..9 {
            let t = i as f32;
            ui.rect(x - s * t, y + t, 2., 2., r::GOLD);
        }
    }
}

fn lines(ui: &mut Ui, x: f32, y: f32, gap: f32, length: f32) {
    let a = [198, 140, 68, 0];
    let b = [198, 140, 68, 230];
    r::fade(ui, x - gap - length, y, length, 1., a, b);
    r::fade(ui, x + gap, y, length, 1., b, a);
    for s in [-1., 1.] {
        r::diamond(ui, x + s * gap, y, 2., r::GOLD);
    }
}

fn crest(ui: &mut Ui, x: f32, y: f32, tint: Colour) {
    for s in [-1., 1.] {
        for (i, len) in [30, 23, 16, 10].into_iter().enumerate() {
            for j in 0..len {
                let t = j as f32;
                let xx = x + s * (23. + 2. * t);
                let yy = y - 11. + 7. * i as f32 - (16. * (t / len as f32).powi(2)).round();
                ui.rect(xx, yy, 2., 8., [119, 54, 30, 255]);
                ui.rect(xx, yy, 2., 5., [236, 136, 51, 255]);
                ui.rect(xx, yy, 2., 3., r::GOLD);
                ui.rect(xx, yy, 2., 1., r::PAPER);
            }
        }
    }
    for (radius, c) in [
        (27., r::DARK),
        (25., [162, 79, 41, 255]),
        (23., r::GOLD),
        (21., r::PAPER),
        (19., r::DARK),
        (15., r::GOLD),
        (13., [157, 72, 37, 255]),
        (11., r::DARK),
        (8., tint),
        (5., r::PAPER),
    ] {
        r::diamond(ui, x, y, radius, c);
    }
    r::gem(ui, x, y - 29., 4., r::GOLD);
}

pub(super) fn banner(ui: &mut Ui, title: &str, sub: &str, ready: bool) {
    let [w, h] = ui.size;
    let x = (w / 2.).round();
    let y = if ready {
        (h * 0.33).round().max(85.)
    } else {
        (h / 2.).round()
    };
    let c = if title.contains("LOST") {
        r::CORAL
    } else {
        r::GOLD
    };
    let size = 18_f32.min(18. * (w - 100.) / r::measure(title, 18., true));
    let half = (r::measure(title, size, true).max(r::measure(sub, 9., false)) / 2. + 36.).max(95.);
    let hh = if sub.is_empty() { 21. } else { 30. };
    let mut clear = r::INK;
    clear[3] = 0;
    r::fade(ui, x - half - 45., y - hh, 45., 2. * hh, clear, r::INK);
    r::fade(ui, x + half, y - hh, 45., 2. * hh, r::INK, clear);
    ui.rect(x - half, y - hh, half * 2., hh * 2., r::INK);
    for yy in [y - hh, y + hh] {
        lines(ui, x, yy, 5., half + 32.);
        r::gem(ui, x, yy, 4., c);
    }
    r::title(
        ui,
        x,
        if sub.is_empty() { y } else { y - 8. },
        size,
        r::PAPER,
        title,
        0,
    );
    if sub.len() == 1 {
        r::title(ui, x, y + 13., 13., c, sub, 0);
    } else if !sub.is_empty() {
        r::body(ui, x, y + 13., 9., c, sub, 0);
    }
}

fn action(
    ui: &mut Ui,
    input: &UiInput,
    x: f32,
    y: f32,
    w: f32,
    key: &str,
    text: &str,
    primary: bool,
) -> bool {
    let hot = input
        .pointer
        .is_some_and(|[px, py]| (x..x + w).contains(&px) && (y - 17. ..y + 17.).contains(&py));
    let fg = if hot {
        r::PAPER
    } else if primary {
        r::GOLD
    } else {
        r::BLUE
    };
    let color = if hot {
        [90, 52, 36, 255]
    } else if primary {
        [66, 36, 32, 255]
    } else {
        [20, 26, 51, 255]
    };
    r::plate(ui, x - 2., y - 19., w + 4., 38., r::DARK);
    r::plate(ui, x, y - 17., w, 34., color);
    r::frame(
        ui,
        x,
        y - 17.,
        w,
        34.,
        if hot || primary { fg } else { r::SLATE },
    );
    let kw = (r::measure(key, 7., false) + 10.).max(21.);
    let size = 10_f32.min(10. * (w - kw - 20.) / r::measure(text, 10., true));
    let start = x + (w - kw - 8. - r::measure(text, size, true)) * 0.5;
    r::key(ui, start, y, kw, key, fg);
    r::title(ui, start + kw + 8., y, size, fg, text, -1);
    hot && input.click
}

pub(super) struct Response {
    pub pick: Option<Hero>,
    pub vote: bool,
    pub action: u8,
}

pub(super) fn screen<const N: usize>(
    ui: &mut Ui,
    input: &UiInput,
    title: &str,
    choices: &[Hero],
    mut selected: Hero,
    ready: bool,
    host: bool,
    hint: &str,
    summary: &str,
    duel: Option<[(Hero, u8, &str); 2]>,
    taken: [bool; N],
) -> Response {
    let [w, h] = ui.size;
    let x = (w / 2.).round();
    let height = h.min(500.);
    let y = |k: f32| ((h - height) * 0.5 + k * height).round();
    let tint = match title {
        "VICTORY" => r::SEA,
        "DEFEAT" => r::CORAL,
        _ => r::PAPER,
    };
    let mut response = Response {
        pick: None,
        vote: false,
        action: 0,
    };
    ui.rect(0., 0., w, h, [5, 7, 26, 190]);
    let begin = y(0.35);
    for i in 0..24 {
        let q = i as f32;
        let y0 = begin + q * height * 0.009;
        ui.rect(
            0.,
            y0,
            w,
            (height * 0.009).ceil(),
            [6, 7, 24, (q * 11.) as u8],
        );
    }
    ui.rect(0., y(0.565), w, h - y(0.565), [6, 7, 24, 255]);
    for i in 1..96 {
        let xx = ((i * 317) % 997) as f32 * w / 997.;
        let yy = ((i * i * 73) % 479) as f32 * height / 950.;
        ui.rect(xx, yy, 1., 1., [255, 211, 144, 148]);
    }
    crest(ui, x, y(0.13), tint);
    let fs = (height * 0.085).min(39.);
    let ty = y(0.265);
    r::title(ui, x, ty + 3., fs, [157, 71, 35, 255], title, 0);
    r::title(
        ui,
        x,
        ty,
        fs,
        if title == "DEFEAT" {
            r::CORAL
        } else {
            r::PAPER
        },
        title,
        0,
    );
    lines(
        ui,
        x,
        ty,
        r::measure(title, fs, true) * 0.5 + 14.,
        (w * 0.09).min(80.),
    );
    let cy = y(0.405);
    let span = (w * 0.26).min(216.);
    ui.rect(x - span, cy - 22., span * 2., 44., [8, 10, 31, 231]);
    for yy in [cy - 23., cy + 22.] {
        lines(ui, x, yy, 8., span - 8.);
    }
    r::gem(ui, x, cy + 22., 4., r::GOLD);
    if let Some(pair) = duel {
        swords(ui, x, cy);
        for (i, (hero, score, tag)) in pair.into_iter().enumerate() {
            let sign = if i == 0 { -1. } else { 1. };
            let col = if i == 0 { r::SEA } else { r::CORAL };
            let name = hero.name();
            let xx = x + sign * (span * 0.5 + 14.);
            let size = 11_f32.min(11. * (span - 58.) / r::measure(name, 11., true));
            r::title(ui, xx, cy - 7., size, r::PAPER, name, 0);
            r::body(ui, xx, cy + 10., 8., col, tag, 0);
            r::title(ui, x + sign * 32., cy, 22., col, &score.to_string(), 0);
            let d = (height * 0.34).min(w * 0.213).floor();
            let cx = x + sign * (span + (w * 0.5 - span) * 0.46);
            let floor = y(0.465);
            for j in 0..22 {
                let t = j as f32 / 22.;
                let radius = (0.13 + 0.29 * t) * d;
                ui.rect(
                    cx - radius,
                    t * floor,
                    2. * radius,
                    (floor / 22.).ceil(),
                    [col[0], col[1], col[2], (8. + t * 22.) as u8],
                );
            }
            for j in 0..7 {
                let k = j as f32;
                r::plate(
                    ui,
                    cx - d * 0.44 + 3. * k,
                    floor - 12. + k,
                    d * 0.88 - 6. * k,
                    24. - 2. * k,
                    [col[0], col[1], col[2], 22],
                );
            }
            r::plate(ui, cx - d * 0.25, floor - 4., d * 0.5, 9., [5, 7, 24, 174]);
            r::idle(ui, hero as usize, cx - d * 0.5, floor - d * 0.88, d);
        }
    } else {
        r::body(
            ui,
            x,
            cy,
            10_f32.min(10. * (2. * span - 14.) / r::measure(summary, 10., false)),
            r::PAPER,
            summary,
            0,
        );
    }
    let head = y(0.556);
    lines(ui, x, head, r::measure(hint, 9., false) / 2. + 16., 42.);
    r::body(ui, x, head, 9., r::GOLD, hint, 0);
    let step = ((w - 52.) / choices.len() as f32)
        .min(height * 0.105)
        .floor();
    let d = step - 8.;
    let row = y(0.658) - d / 2.;
    let center = |i: usize| x + (i as f32 + 0.5 - choices.len() as f32 / 2.) * step;
    let hovered = choices.iter().enumerate().position(|(i, _)| {
        !ready
            && !taken[i]
            && input.pointer.is_some_and(|[px, py]| {
                (px - center(i)).abs() < step / 2. && (row - 3. ..row + d + 16.).contains(&py)
            })
    });
    if let Some(i) = hovered.filter(|_| input.click) {
        selected = choices[i];
        response.pick = Some(selected);
    }
    for (i, &hero) in choices.iter().enumerate() {
        let cx = center(i);
        let l = cx - d / 2.;
        let active = selected == hero;
        let hover = hovered == Some(i);
        let edge = if active {
            r::GOLD
        } else if hover {
            r::SEA
        } else {
            r::SLATE
        };
        r::plate(ui, l - 3., row - 3., d + 6., d + 6., r::DARK);
        r::portrait(ui, hero as usize, l, row, d);
        if !active && !hover {
            ui.rect(l, row, d, d, [5, 7, 21, if taken[i] { 196 } else { 51 }]);
        }
        ui.frame(l - 1., row - 1., d + 2., d + 2., edge);
        if active {
            ui.frame(l - 2., row - 2., d + 4., d + 4., r::GOLD);
            r::gem(ui, cx, row + d + 1., 5., r::GOLD);
        }
        r::body(
            ui,
            cx,
            row + d + 13.,
            7.,
            if active || hover { edge } else { r::GREY },
            if taken[i] { "-" } else { hero.shortcut() },
            0,
        );
    }
    let name = selected.name();
    lines(
        ui,
        x,
        y(0.798),
        r::measure(name, 11., true) * 0.5 + 15.,
        74.,
    );
    r::title(ui, x, y(0.798), 11., r::PAPER, name, 0);
    let by = y(0.902);
    let left = x - if host { 235. } else { 165. };
    if ready {
        r::body(ui, left + 96., by, 9., r::SEA, "REMATCH CONFIRMED", 0);
    } else if action(ui, input, left, by, 192., "BACKSPACE", "REMATCH", true) {
        response.vote = true;
    }
    if host && action(ui, input, left + 204., by, 128., "F8", "LOBBY", false) {
        response.action = 2;
    }
    if action(
        ui,
        input,
        if host { x + 109. } else { x + 39. },
        by,
        126.,
        "F9",
        "LEAVE",
        false,
    ) {
        response.action = 3;
    }
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rematch_clicks_respect_locked_heroes_and_votes() {
        let click = |at: V, ready: bool, host: bool, locked: bool| {
            let mut ui = Ui::default();
            ui.clear([800., 450.]);
            let input = UiInput {
                pointer: Some(at),
                click: true,
                ..Default::default()
            };
            screen(
                &mut ui,
                &input,
                "VICTORY",
                &HEROES,
                Kumbaba,
                ready,
                host,
                "CHOOSE YOUR FIGHTER",
                "3V3  2 K  1 D",
                None,
                HEROES.map(|hero| locked && hero == Varek),
            )
        };
        let face = [518., 296.];
        assert_eq!(click(face, false, false, false).pick, Some(Varek));
        assert_eq!(click(face, true, false, false).pick, None);
        assert_eq!(click(face, false, true, true).pick, None);
        assert!(click([330., 406.], false, false, false).vote);
        assert!(!click([330., 406.], true, false, false).vote);
        assert_eq!(click([430., 406.], false, true, false).action, 2);
        assert_eq!(click([500., 406.], true, false, false).action, 3);
    }
}
