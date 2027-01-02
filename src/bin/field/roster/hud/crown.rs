//! Draw player-specific status outside the arena camera. The health rails and
//! critical feedback are shared between the duel and the two-lane map.
use super::{Progress, Roster, Varek};
use crate::realm as r;
use susuki::ui::{Colour, Ui};

const NIGHT: Colour = r::INK;
const SHIELD: Colour = [202, 198, 255, 255];
const TWIN_WIDTH: f32 = 168.;
const ARENA_WIDTH: f32 = 194.;
const MARGIN: f32 = 10.;
const START: f32 = MARGIN + 45.;

/// The full-width strip leaves room for both portraits and the centre clock.
/// Narrow screens keep the existing two-row compact controls.
pub(in crate::roster) fn wide(ui: &Ui) -> bool {
    r::wide(ui.size)
}

fn tint(mut c: Colour, alpha: u8) -> Colour {
    c[3] = alpha;
    c
}

fn fade(ui: &mut Ui, x: f32, end: f32, y: f32, h: f32, color: Colour) {
    let clear = tint(color, 0);
    if end > x {
        r::fade(ui, x, y, end - x, h, color, clear)
    } else {
        r::fade(ui, end, y, x - end, h, clear, color)
    }
}

pub(in crate::roster) fn bar(
    ui: &mut Ui,
    [x, y, w, h]: [f32; 4],
    pct: f32,
    foe: bool,
    mirror: bool,
    hurt: bool,
) {
    let bright = if foe {
        [255, 175, 146, 255]
    } else {
        [134, 252, 233, 255]
    };
    let mid = if foe {
        [255, 116, 104, 255]
    } else {
        [51, 211, 185, 255]
    };
    let deep = if foe {
        [170, 69, 76, 255]
    } else {
        [26, 153, 143, 255]
    };
    let rim = if foe {
        [137, 79, 81, 255]
    } else {
        [52, 116, 114, 255]
    };
    ui.rect(x - 2., y, w + 4., h, r::DARK);
    ui.rect(x, y - 2., w, h + 4., r::DARK);
    ui.rect(x - 1., y - 1., w + 2., h + 2., r::DARK);
    ui.frame(x - 1., y - 1., w + 2., h + 2., rim);
    ui.rect(x, y, w, h, [33, 36, 59, 255]);
    let fill = (w * pct.clamp(0., 1.))
        .round()
        .max(if pct > 0. { 1. } else { 0. });
    if fill > 0. {
        let l = if mirror { x + w - fill } else { x };
        let r = if mirror { l } else { l + fill - 1. };
        ui.rect(l, y, fill, h, if hurt { bright } else { mid });
        ui.rect(l, y, fill, 1., if hurt { [255; 4] } else { bright });
        ui.rect(l, y + h - 1., fill, 1., deep);
        ui.rect(r, y, 1., h, r::PAPER);
    }
    let marks = if w > 90. {
        10
    } else if h == 4. {
        4
    } else {
        5
    };
    for k in 1..marks {
        let tick = (w * k as f32 / marks as f32).round();
        let px = if mirror { x + w - tick - 1. } else { x + tick };
        ui.rect(px, y + h - 2., 1., 2., [0, 4, 26, 156]);
        if h >= 7. {
            ui.rect(px, y, 1., 1., [0, 4, 26, 103]);
        }
    }
}

fn shield_glyph(ui: &mut Ui, x: f32, y: f32) {
    for (i, bits) in [
        0x010u16, 0x07c, 0x1ff, 0x139, 0x139, 0x139, 0x0ba, 0x0ba, 0x054, 0x038, 0x010,
    ]
    .into_iter()
    .enumerate()
    {
        for j in 0..9 {
            if bits & (1 << j) != 0 {
                ui.rect(x + j as f32, y + i as f32, 1., 1., SHIELD);
            }
        }
    }
}

pub(in crate::roster) fn edge(_w: f32) -> f32 {
    MARGIN + ARENA_WIDTH + 1.
}

fn fit(s: &str, w: f32, size: f32, bold: bool) -> f32 {
    let len = r::measure(s, size, bold);
    if len <= w {
        size
    } else {
        (size * w / len).floor().max(6.)
    }
}

// Both heroes share this layout. Only the positions and meter fill are mirrored.
fn fighter(ui: &mut Ui, roster: &Roster, foe: bool, width: f32) {
    let a = &roster.a;
    let hero = roster.hero();
    let w = ui.size[0];
    let x = if foe { w - MARGIN - width } else { MARGIN };
    let span = width - 52.;
    let start = if foe { x + 7. } else { START };
    let end = start + span;
    let accent = if foe { r::CORAL } else { r::SEA };
    let trim = if foe { r::CORAL } else { r::GOLD };
    let border = if foe {
        [104, 80, 100, 255]
    } else {
        [53, 69, 99, 255]
    };
    r::plate(ui, x - 1., 9., width + 2., 50., [2, 4, 22, 201]);
    r::plate(ui, x, 10., width, 48., [8, 12, 32, 237]);
    r::frame(ui, x, 10., width, 48., border);
    let (left, right) = (x + 6., x + width - 6.);
    if foe {
        fade(ui, right, left, 10., 1., trim);
    } else {
        fade(ui, left, right, 10., 1., trim);
    }

    let px = if foe { x + width - 39. } else { x + 5. };
    r::plate(ui, px - 3., 14., 40., 40., r::DARK);
    r::plate(ui, px - 2., 15., 38., 38., trim);
    r::plate(ui, px - 1., 16., 36., 36., NIGHT);
    r::portrait(ui, hero as usize, px, 17., 34.);
    r::frame(ui, px, 17., 34., 34., r::DARK);
    for dx in [0., 33.] {
        for dy in [0., 33.] {
            ui.rect(px + dx, 17. + dy, 1., 1., NIGHT);
        }
    }
    r::gem(ui, px + 17., 52., 4., trim);

    let name = hero.name();
    let hp = a.hp.ceil() as u32;
    let max = a.max_hp().ceil() as u32;
    let mut health = format!("{hp} / {max}");
    let mut cap = 8.;
    // Keep both numbers for long names such as SILVER STORM.
    if r::measure(name, 7., true) + 4. + r::measure(&health, cap, false) > span {
        health = format!("{hp}/{max}");
        cap = 7.;
    }
    let available = span - r::measure(&health, cap, false) - 4.;
    let (name_x, hp_x, side) = if foe {
        (end, start, 1)
    } else {
        (start, end, -1)
    };
    if r::measure(name, 7., true) <= available {
        r::title(
            ui,
            name_x,
            20.,
            fit(name, available, 9., true),
            r::PAPER,
            name,
            side,
        );
    } else {
        r::body(
            ui,
            name_x,
            20.,
            fit(name, available, 7., false),
            r::PAPER,
            name,
            side,
        );
    }
    r::body(ui, hp_x, 20., cap, accent, &health, -side);
    bar(
        ui,
        [start, 28., span, 7.],
        a.hp / a.max_hp(),
        foe,
        foe,
        a.hurt > 0.05,
    );
    if a.total_shield() > 0. {
        let amount = (span * roster.shield_fraction()).round().clamp(1., span);
        ui.rect(
            if foe { end - amount } else { start },
            25.,
            amount,
            2.,
            SHIELD,
        );
    }
}

fn pips(ui: &mut Ui, start: f32, cy: f32, count: i32) {
    for i in 0..3 {
        let x = start + 9. * i as f32;
        let active = i < count;
        r::diamond(ui, x, cy, 4., NIGHT);
        r::diamond(ui, x, cy, 3., if active { r::GOLD } else { r::SLATE });
        r::diamond(
            ui,
            x,
            cy,
            2.,
            if active {
                [177, 108, 39, 255]
            } else {
                r::PANEL
            },
        );
        if active {
            r::diamond(ui, x, cy, 1., r::PAPER);
        }
    }
}

// A long action hint or recent XP gain can use the space beneath the panel
// without shifting the portrait, health, progress or cast targets.
fn note(ui: &mut Ui, x: f32, text: &str, color: Colour) -> f32 {
    let w = r::measure(text, 7., false) + 12.;
    r::plate(ui, x, 61., w, 14., tint(NIGHT, 235));
    r::body(ui, x + 6., 68., 7., color, text, -1);
    x + w + 3.
}

fn progression(ui: &mut Ui, p: Progress, now: u32) -> f32 {
    let (earned, cost) = p.xp_bar();
    let span = TWIN_WIDTH - 52.;
    let fill = (span * earned as f32 / cost as f32).round();
    ui.rect(START - 1., 37., span + 2., 4., r::DARK);
    ui.rect(START, 38., span, 2., [50, 61, 90, 255]);
    if earned > 0 {
        ui.rect(START, 38., fill.max(1.), 2., [239, 162, 81, 255]);
        ui.rect(START, 38., fill.max(1.), 1., [255, 231, 164, 255]);
    }
    let fresh = p.leveled.is_some_and(|t| now.saturating_sub(t) < 96);
    let lv = format!("LV {}", p.level());
    r::body(
        ui,
        START,
        49.,
        7.,
        if fresh { r::PAPER } else { r::GOLD },
        &lv,
        -1,
    );
    let mut x = START + r::measure(&lv, 7., false);
    let bonus = p.bonus().percent();
    if bonus > 0. {
        let text = format!("+{bonus}%");
        x = (x + 5.).max(START + 26.);
        r::body(ui, x, 49., 7., r::SEA, &text, -1);
        x += r::measure(&text, 7., false);
    }
    x + 5.
}

pub(super) fn player(
    ui: &mut Ui,
    roster: &Roster,
    subline: &str,
    level: Option<(Progress, u32)>,
) -> f32 {
    let twin = level.is_some();
    let width = if twin { TWIN_WIDTH } else { ARENA_WIDTH };
    fighter(ui, roster, false, width);
    let end = MARGIN + width - 7.;
    let cy = if twin { 49. } else { 46. };
    let left = if let Some((p, now)) = level {
        progression(ui, p, now)
    } else {
        START
    };
    let mut right = end;

    // WHIP is the idle count. Its named follow-ups still take priority.
    let combo = if roster.hero() == Varek {
        subline
            .strip_prefix("WHIP ")
            .and_then(|s| s.split_ascii_whitespace().next()?.parse::<i32>().ok())
    } else {
        None
    };
    let mut next_note = MARGIN;
    let shield = roster.a.total_shield().ceil() as u32;
    if shield > 0 {
        let label = format!("{shield} SHIELD");
        let len = r::measure(&label, 7., false);
        let hint = if combo.is_some() {
            54.
        } else {
            r::measure(subline, 7., false)
        };
        if !twin && hint + len + 5. <= end - left {
            r::body(ui, end, cy, 7., r::BLUE, &label, 1);
            right -= len + 5.;
        } else {
            let digits = shield.to_string();
            let need = r::measure(&digits, 7., false) + 13.;
            if end - left >= need + if combo.is_some() { 32. } else { 0. } {
                right -= need + 5.;
                shield_glyph(ui, right + 5., cy - 5.);
                r::body(ui, end, cy, 7., SHIELD, &digits, 1);
            } else {
                next_note = note(ui, next_note, &label, SHIELD);
            }
        }
    }
    if let Some(count) = combo {
        if twin {
            pips(ui, right - 23., cy, count);
        } else {
            r::body(ui, START, cy, 7., r::GOLD, "WHIP", -1);
            pips(ui, START + 31., cy, count);
        }
    } else if !subline.is_empty() {
        let len = r::measure(subline, 7., false);
        if len <= right - left {
            r::body(
                ui,
                if twin { right } else { left },
                cy,
                7.,
                r::GOLD,
                subline,
                if twin { 1 } else { -1 },
            );
        } else {
            next_note = note(ui, next_note, subline, r::GOLD);
        }
    }
    if let Some((p, now)) = level {
        let recent = p.recent.filter(|(t, _)| now.saturating_sub(*t) < 76);
        let hover = roster.hover.is_some_and(|[x, y]| {
            (MARGIN..MARGIN + width).contains(&x) && (10. ..58.).contains(&y)
        });
        if recent.is_some() || hover {
            let (earned, cost) = p.xp_bar();
            let count = format!("{earned}/{cost} XP");
            if let Some((_, amount)) = recent {
                next_note = note(ui, next_note, &format!("+{amount} XP"), r::GOLD);
            }
            note(ui, next_note, &count, r::BLUE);
        }
    }
    width
}

pub(in crate::roster) fn rival(ui: &mut Ui, roster: &Roster, info: &str, colour: Colour) {
    fighter(ui, roster, true, ARENA_WIDTH);
    let end = ui.size[0] - START;
    let start = ui.size[0] - MARGIN - ARENA_WIDTH + 7.;
    let shield = roster.a.total_shield().ceil() as u32;
    let shield_text;
    let role = if shield > 0 {
        shield_text = format!("{shield} SHIELD");
        &shield_text
    } else {
        roster.hero().speciality()
    };
    let room = end - start - r::measure(role, 7., false) - 5.;
    let color = if info == "VS BOT" { r::CORAL } else { colour };
    // A long relay region can otherwise cover the shield count.
    let compact;
    let info = if r::measure(info, 6., false) > room && info.starts_with("RELAY ") {
        let ms = info
            .trim_end_matches("MS")
            .trim_end()
            .split_ascii_whitespace()
            .next_back()
            .unwrap_or("");
        compact = format!("RELAY {ms} MS");
        &compact
    } else {
        info
    };
    r::body(ui, start, 46., fit(info, room, 7., false), color, info, -1);
    r::body(ui, end, 46., 7., r::BLUE, role, 1);
}

pub(in crate::roster) fn timer(ui: &mut Ui, round: u16, seconds: u16, score: [u8; 2]) {
    let cx = (ui.size[0] * 0.5).round();
    let core = [7, 9, 27, 248];
    let dim = tint(core, 236);
    for (i, d) in [-1., 1.].into_iter().enumerate() {
        r::fade(
            ui,
            cx + if i == 0 { -45. } else { 0. },
            0.,
            45.,
            38.,
            if i == 0 { dim } else { core },
            if i == 0 { core } else { dim },
        );
        fade(ui, cx + d * 45., cx + d * 90., 0., 38., dim);
        fade(ui, cx, cx + d * 90., 37., 1., r::GOLD);
        let c = if i == 0 { r::SEA } else { r::CORAL };
        for j in 0..2 {
            let x = cx + d * (34. + 14. * j as f32);
            if j < score[i] {
                r::gem(ui, x, 23., 5., c);
            } else {
                r::diamond(ui, x, 23., 5., r::GREY);
                r::diamond(ui, x, 23., 4., r::INK);
            }
        }
        let sx = cx + d * 58.;
        r::diamond(ui, sx, 23., 2., c);
        fade(ui, sx, sx + d * 31., 23., 1., c);
    }
    r::gem(ui, cx, 38., 3., r::GOLD);
    let timer = if (1..=10).contains(&seconds) {
        r::CORAL
    } else {
        r::PAPER
    };
    r::body(ui, cx, 8., 7., r::GOLD, &format!("ROUND {round}"), 0);
    r::title(ui, cx, 23., 16., timer, &format!("{seconds:02}"), 0);
}

pub(in crate::roster) fn pointer(ui: &mut Ui, x: f32, y: f32, local: bool) {
    let x = x.round();
    let y = y.round();
    let tone = if local { r::SEA } else { r::CORAL };
    for k in 0..6 {
        let size = 11. - k as f32 * 2.;
        ui.rect(x - size, y - 10. + k as f32 * 2., size * 2., 3., NIGHT);
    }
    for k in 0..5 {
        let size = 9. - k as f32 * 2.;
        ui.rect(x - size, y - 9. + k as f32 * 2., size * 2., 2., tone);
    }
    ui.rect(x - 6., y - 9., 12., 1., r::PAPER);
    if local {
        r::diamond(ui, x, y - 14., 4., NIGHT);
        r::diamond(ui, x, y - 14., 3., r::GOLD);
    }
}

pub(in crate::roster) fn impact(ui: &mut Ui, cx: f32, y: f32, cap: f32, tint: Colour, msg: &str) {
    let edge = [4, 5, 20, tint[3]];
    let x = cx.round().clamp(0., ui.size[0]);
    let y = y.round();
    for (dx, dy) in [(-1., 0.), (1., 0.), (0., -1.), (0., 1.)] {
        r::title(ui, x + dx, y + dy, cap, edge, msg, 0);
    }
    r::title(ui, x, y + 1., cap, [205, 106, 47, tint[3]], msg, 0);
    r::title(ui, x, y, cap, tint, msg, 0);
}
