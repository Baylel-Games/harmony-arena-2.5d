//! In-match tooltips sit beside the fighter. Their pointer follows the hotbar.
use super::*;
use crate::realm as r;

const SPAN: f32 = 257.;
const HEADER: f32 = 34.;
const STATS: f32 = 32.;
const TEXT: f32 = 8.;
const PAD: f32 = 8.;

const SWORD: [u8; 8] = [1, 3, 6, 12, 88, 48, 88, 128];
const RANGE: [u8; 8] = [15, 3, 5, 9, 16, 160, 192, 240];
const SHIELD: [u8; 8] = [24, 126, 255, 153, 153, 90, 60, 24];
const TIMER: [u8; 8] = [60, 66, 144, 144, 152, 128, 66, 60];

fn symbol(ui: &mut Ui, x: f32, cy: f32, bits: [u8; 8], tint: Colour) {
    for (dy, row) in bits.into_iter().enumerate() {
        for dx in 0..8 {
            if row & (128 >> dx) != 0 {
                ui.rect(x + dx as f32, cy - 4. + dy as f32, 1., 1., tint);
            }
        }
    }
}

fn fit(text: &str, room: f32, cap: f32) -> f32 {
    (1..=cap as u8)
        .rev()
        .find(|&n| r::measure(text, n as f32, false) <= room)
        .unwrap_or(1) as f32
}

fn left_edge(cx: f32, width: f32) -> f32 {
    let mid = (width * 0.5).round();
    // Mirror around the fighter. For the two innermost keys, reserve just
    // enough space for the pointer to land exactly over the selected key.
    let x = if cx < mid {
        (cx + 22.).min(mid - 42.).max(cx + 8.) - SPAN
    } else {
        (cx - 22.).max(mid + 42.).min(cx - 8.)
    };
    x.clamp(10., width - SPAN - 10.).round()
}

fn word_color(word: &str) -> Colour {
    let plain = word.trim_matches(|c: char| !c.is_alphanumeric());
    let matches = |words: &[&str]| words.iter().any(|w| plain.eq_ignore_ascii_case(w));
    if plain.starts_with(|c: char| c.is_ascii_digit()) || matches(&["stun", "stuns"]) {
        r::GOLD
    } else if matches(&["shield", "heal", "heals", "health"]) {
        r::SEA
    } else {
        r::PAPER
    }
}

// Use the same rounded advances for line breaking and drawing. The compact
// wording keeps the numeric duration in the source kit and on the stun line.
fn description(help: &str) -> Vec<(&str, f32, usize)> {
    let mut line = 0;
    let mut dx = PAD;
    let blank = r::measure(" ", TEXT, false);
    let mut words = Vec::new();
    let mut stun = false;
    for word in help.split_whitespace() {
        if stun && word == "for" {
            stun = false;
            continue;
        }
        stun = word == "Stun";
        let width = r::measure(word, TEXT, false);
        if dx + width > SPAN - PAD && dx > PAD {
            line += 1;
            dx = PAD;
        }
        words.push((word, dx, line));
        dx += width + blank;
    }
    words
}

impl Card {
    pub(in crate::roster::hud) fn combat(&self, ui: &mut Ui, [cx, bottom]: V, subtitle: &str) {
        let x = left_edge(cx, ui.size[0]);
        let words = description(self.help);
        let lines = words.last().map_or(1, |(_, _, i)| i + 1);
        let learn = self.progress.filter(|p| !p.has(self.slot)).map(|p| {
            if self.slot == R && p.level() < progression::ULT_LEVEL {
                format!("REQUIRES LEVEL {}", progression::ULT_LEVEL)
            } else if p.available_for(self.hero, self.slot) {
                format!("CLICK OR CTRL + {} TO LEARN", KEYS[self.slot])
            } else if self.slot == JUMP {
                "JUMP READY   /   SPECIAL LOCKED".to_owned()
            } else {
                "NEEDS 1 SKILL POINT".to_owned()
            }
        });
        let height =
            HEADER + STATS + 7. + 13. * lines as f32 + if learn.is_some() { 17. } else { 0. };
        let y = bottom - height;
        r::plate(ui, x - 2., y - 2., SPAN + 4., height + 6., r::DARK);
        r::plate(ui, x, y, SPAN, height, [9, 13, 34, 255]);
        r::plate(
            ui,
            x + 1.,
            y + 1.,
            SPAN - 2.,
            HEADER + 1.,
            [20, 24, 48, 255],
        );
        r::fade(
            ui,
            x + 3.,
            y + 3.,
            128.,
            HEADER - 3.,
            [191, 109, 73, 62],
            [170, 75, 16, 0],
        );
        r::frame(ui, x, y, SPAN, height, r::GOLD);
        ui.rect(x + 6., y + 2., SPAN - 12., 1., [144, 103, 70, 255]);
        self.combat_header(ui, x, y, subtitle);
        self.combat_stats(ui, x, y + HEADER);
        for (word, dx, line) in words {
            let cy = y + HEADER + STATS + 10. + 13. * line as f32;
            r::body(ui, x + dx, cy, TEXT, word_color(word), word, -1);
        }
        if let Some(note) = learn {
            ui.rect(x + 5., bottom - 19., SPAN - 10., 1., r::SLATE);
            r::body(ui, x + SPAN * 0.5, bottom - 10., 8., r::GOLD, &note, 0);
        }
        r::gem(ui, cx.clamp(x + 7., x + SPAN - 7.), bottom, 4., r::GOLD);
    }

    fn combat_header(&self, ui: &mut Ui, x: f32, y: f32, subtitle: &str) {
        r::ability(ui, self.hero as usize, self.slot, x + 9., y + 6., 22.);
        r::frame(ui, x + 8., y + 5., 24., 24., r::GOLD);
        let start = x + 38.;
        let cooldown = self.stats.cooldown.at(Default::default());
        let cw = 64_f32.max(r::measure(&cooldown, 7., false) + 22.);
        let clock = x + SPAN - cw;
        let size = fit(self.title, clock - start - 4., 10.);
        r::body(ui, start, y + 12., size, r::PAPER, self.title, -1);
        let key = KEYS[self.slot];
        let kw = r::measure(key, 7., false) + 6.;
        ui.rect(start, y + 19., kw, 11., r::GOLD);
        r::body(ui, start + kw * 0.5, y + 24., 7., r::INK, key, 0);
        let sub = start + kw + 6.;
        let caption = self.progress.map_or_else(
            || subtitle.to_owned(),
            |p| {
                let bonus = p.bonus().percent();
                if bonus == 0. {
                    format!("LV {}", p.level())
                } else {
                    format!("LV {}   +{}%", p.level(), bonus)
                }
            },
        );
        r::body(
            ui,
            sub,
            y + 24.,
            fit(&caption, clock - sub - 4., 7.),
            MINT,
            &caption,
            -1,
        );

        ui.rect(clock, y + 7., 1., HEADER - 13., r::SLATE);
        let center = clock + (cw * 0.5).round();
        let cy = y + if self.left > 0. { 11. } else { 17. };
        let size = fit(&cooldown, cw - 20., 11.);
        symbol(
            ui,
            center - (r::measure(&cooldown, size, false) / 2.).round() - 10.,
            cy,
            TIMER,
            r::GOLD,
        );
        r::body(ui, center + 7., cy, size, r::PAPER, &cooldown, 0);
        if self.left > 0. {
            let time = format!("{:.1}s LEFT", (self.left * 10.).ceil() / 10.);
            r::body(
                ui,
                center,
                y + 25.,
                fit(&time, cw - 5., 7.),
                r::GOLD,
                &time,
                0,
            );
        }
    }

    fn combat_stats(&self, ui: &mut Ui, x: f32, top: f32) {
        let bonus = self.progress.map(Progress::bonus).unwrap_or_default();
        let damage = self.stats.damage.at(bonus);
        let range = self.stats.range.at(Default::default());
        let label = self
            .stats
            .effect
            .at(Default::default())
            .to_ascii_uppercase();
        let effect = self.stats.value.at(bonus);
        let cells = [
            (
                if self.progress.is_some() {
                    "DAMAGE"
                } else {
                    "BASE DMG"
                },
                damage.as_ref(),
                CORAL,
                Some(SWORD),
            ),
            ("RANGE", range.as_ref(), AQUA, Some(RANGE)),
            (
                label.as_str(),
                effect.as_ref(),
                MINT,
                (label == "SHIELD").then_some(SHIELD),
            ),
        ];
        // Three equal columns for single values. A multi-hit sequence may
        // borrow room from shorter fields before we shrink the digits.
        let min = cells.map(|(name, value, _, icon)| {
            if value.is_empty() {
                0.
            } else {
                let label = r::measure(name, 7., false) + if icon.is_some() { 12. } else { 0. };
                8. + label.max(r::measure(value, 7., false))
            }
        });
        let space = SPAN - 6.;
        let count = min.iter().filter(|&&m| m > 0.).count().max(1) as f32;
        let equal = space / count;
        let even = min.iter().all(|&m| m <= equal);
        let extra = (space - min.iter().sum::<f32>()) / count;
        let mut cursor = x + 3.;
        for ((name, value, color, icon), minimum) in cells.into_iter().zip(min) {
            if value.is_empty() {
                continue;
            }
            let col = cursor.round();
            cursor += if even { equal } else { minimum + extra };
            let width = cursor.round() - col - 1.;
            let center = col + ((width + 1.) * 0.5).round();
            ui.rect(col, top, width, STATS, [20, 24, 44, 255]);
            ui.fade([col, top, width, STATS], color, 0., 0.12, true);
            let room = if icon.is_some() {
                width - 18.
            } else {
                width - 6.
            };
            let cap = fit(name, room, 7.);
            let offset = if let Some(sign) = icon {
                symbol(
                    ui,
                    center - (r::measure(name, cap, false) * 0.5).round() - 7.,
                    top + 9.,
                    sign,
                    color,
                );
                6.
            } else {
                0.
            };
            r::body(
                ui,
                center + offset,
                top + 9.,
                cap,
                [215, 227, 255, 255],
                name,
                0,
            );
            r::body(
                ui,
                center,
                top + 23.,
                fit(value, width - 6., 10.),
                color,
                value,
                0,
            );
        }
        ui.rect(x + 3., top, space, 1., [90, 73, 97, 255]);
        ui.rect(x + 3., top + STATS, space, 1., [46, 64, 90, 255]);
    }
}
