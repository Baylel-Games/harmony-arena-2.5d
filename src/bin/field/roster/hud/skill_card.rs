//! Same inspection card in the picker and in combat. Positions are in
//! picture pixels so an enlarged window keeps the game's pixel grid.
use super::super::skill_info::SkillInfo;
use super::*;
#[path = "inspection.rs"]
mod inspection;

const CORAL: Colour = [255, 139, 113, 255];
const AQUA: Colour = [131, 221, 255, 255];
const MINT: Colour = [138, 248, 225, 255];
const GOLD: Colour = [255, 211, 135, 255];
const PLATE: Colour = [11, 18, 32, 253];
const CLOCK: &[&str] = &[
    "  ###  ", " #   # ", "#  #  #", "#  ## #", "#     #", " #   # ", "  ###  ",
];

pub(super) struct Card {
    hero: Hero,
    slot: usize,
    title: &'static str,
    stats: SkillInfo,
    help: &'static str,
    pub(super) left: f32,
    pub(super) progress: Option<Progress>,
}

impl Card {
    pub(super) fn new(hero: Hero, slot: usize) -> Self {
        Self {
            hero,
            slot,
            title: hero.moves()[slot],
            stats: hero.skill_info()[slot],
            help: hero.advice(slot),
            left: 0.,
            progress: None,
        }
    }

    pub(super) fn followup(&mut self, title: &'static str, help: &'static str) {
        self.title = title;
        self.help = help;
        self.stats = self.hero.followup_info(self.slot);
    }

    pub(super) fn draw(&self, ui: &mut Ui, anchor: V, subtitle: &str) {
        let [w, h] = ui.size;
        let [cx, bottom] = anchor;
        if w < 290. || bottom < 76. {
            return;
        }
        let wide = w >= 460. && bottom >= 130.;
        let span = (w - 12.).min(if wide { 354. } else { 310. });
        let lines = wrap(self.help, span - 22.);
        let header = if wide { 43. } else { 35. };
        let strip = if wide { 40. } else { 34. };
        let height = header + strip + 13. + 11. * lines.len() as f32;
        let x = (cx - span / 2.).clamp(5., w - span - 5.).round();
        let y = (bottom.min(h - 5.) - height).max(3.).round();
        let right = x + span;
        let accent = rgba(self.hero.color(), 255);
        ui.rect(x + 2., y + 3., span, height, [0, 0, 0, 150]);
        ui.rect(x, y, span, height, PLATE);
        ui.fade([x, y, span, header], accent, 0.16, 0., false);
        ui.frame(x, y, span, height, EDGE);
        ui.rect(x, y, span, 2., accent);
        ui.rect(x, y + 2., 2., 5., accent);
        ui.rect(right - 2., y + 2., 2., 5., accent);
        let d = header - 12.;
        ui.rect(x + 7., y + 7., d, d, [8, 14, 25, 240]);
        ui.frame(x + 7., y + 7., d, d, rgba(self.hero.color(), 145));
        crate::realm::ability(ui, self.hero as usize, self.slot, x + 8., y + 8., d - 2.);
        let start = x + d + 15.;
        let stats = self.stats;
        let cooldown = stats.cooldown.at(Default::default());
        let cd_width = (width(&cooldown, 1.) + 12.).max(74.);
        let clock = right - cd_width - 7.;
        let title_size = if wide && width(self.title, 2.) < clock - start - 4. {
            2.
        } else {
            1.
        };
        ui.text(
            start,
            y + if title_size == 2. { 7. } else { 9. },
            title_size,
            MILK,
            self.title,
        );
        let key_y = y + header - 15.;
        let key_len = ui.key(start, key_y - 2., KEYS[self.slot]);
        let bonus = self.progress.map(Progress::bonus).unwrap_or_default();
        let mut sub_x = start + key_len + 7.;
        if let Some(progress) = self.progress {
            let level = format!("LV {}  +{}%", progress.level(), bonus.percent());
            sub_x += ui.text(sub_x, key_y, 1., MINT, &level) + 10.;
        }
        if self.left > 0. {
            let time = (self.left * 10.).ceil() / 10.;
            let timer = format!("{time:.1}s LEFT");
            if sub_x + width(&timer, 1.) < clock - 2. {
                ui.text(sub_x, key_y, 1., GOLD, &timer);
            }
        } else if self.progress.is_none() {
            ui.text(sub_x, key_y, 1., PALE, subtitle);
        }
        let center = clock + (cd_width / 2.).floor();
        ui.rect(clock, y + 6., cd_width, header - 10., [48, 40, 35, 229]);
        ui.icon(center - 30., y + 9., GOLD, CLOCK);
        ui.text(center - 18., y + 9., 1., GOLD, "COOLDOWN");
        let big = wide && width(&cooldown, 2.) + 4. < cd_width;
        mid(
            ui,
            center,
            y + if big { 20. } else { header - 15. },
            if big { 2. } else { 1. },
            MILK,
            &cooldown,
        );

        let top = y + header;
        let damage = stats.damage.at(bonus);
        let effect = stats.value.at(bonus);
        let range = stats.range.at(Default::default());
        let label = stats.effect.at(Default::default());
        let stats = [
            (
                if self.progress.is_some() {
                    "Damage"
                } else {
                    "Base DMG"
                },
                damage.as_ref(),
                CORAL,
            ),
            ("Range", range.as_ref(), AQUA),
            (label.as_ref(), effect.as_ref(), MINT),
        ];
        // A multi-hit sequence gains decimal places as levels increase.
        // Give that cell space before distributing the rest of the strip.
        let minimum = stats.map(|(label, value, _)| {
            if value.is_empty() {
                0.
            } else {
                width(label, 1.).max(width(value, 1.)) + 10.
            }
        });
        let space = span - 12.;
        let count = minimum.iter().filter(|&&m| m > 0.).count() as f32;
        let equal = space / count;
        let slack = space - minimum.iter().sum::<f32>();
        let mut cursor = x + 6.;
        for ((label, value, tint), min) in stats.into_iter().zip(minimum) {
            if value.is_empty() {
                continue;
            }
            let step = if minimum.iter().all(|&m| m <= equal) {
                equal
            } else {
                min + slack / count
            };
            let left = cursor.round();
            cursor += step;
            let center = left + (step * 0.5).floor();
            ui.rect(
                left + 1.,
                top + 1.,
                step.floor() - 2.,
                strip - 2.,
                [22, 32, 49, 255],
            );
            ui.fade(
                [left + 1., top + 1., step.floor() - 2., strip - 2.],
                tint,
                0.,
                0.10,
                true,
            );
            mid(ui, center, top + 5., 1., PALE, label);
            let scale = if width(value, 2.) <= step - 8. {
                2.
            } else {
                ((step - 5.) / width(value, 1.)).min(1.)
            };
            let at = top + (strip + 12. - 7. * scale) * 0.5;
            mid(ui, center, at, scale, tint, value);
        }
        for (i, line) in lines.iter().enumerate() {
            ui.text(
                x + 11.,
                top + strip + 7. + 11. * i as f32,
                1.,
                [220, 228, 238, 255],
                line,
            );
        }
        diamond(ui, cx.clamp(x + 6., right - 6.), y + height - 1., 3, accent);
    }
}

fn wrap(mut text: &str, span: f32) -> Vec<&str> {
    let count = ((span + 1.) / 6.).floor() as usize;
    let mut lines = Vec::new();
    while let Some((limit, _)) = text.char_indices().nth(count) {
        let split = text[..limit].rfind(' ').filter(|&n| n > 0).unwrap_or(limit);
        lines.push(&text[..split]);
        text = text[split..].trim_start();
    }
    lines.push(text);
    lines
}

pub(in crate::roster) fn target_prompt(
    ui: &mut Ui,
    hero: Hero,
    slot: usize,
    mode: CastMode,
    pointer: Option<V>,
) {
    let bar = BarLayout::new(hero, ui.size);
    let tint = if mode == CastMode::Click {
        GOLD
    } else {
        [195, 176, 255, 255]
    };
    let (x, tile) = if bar.styled {
        (bar.center(slot) - (belt::WIDTH * 0.5).floor(), belt::WIDTH)
    } else {
        (bar.x0 + bar.span * slot as f32, bar.span)
    };
    ui.frame(x, bar.row - 1., tile, bar.h0 + 2., tint);
    ui.rect(x + 1., bar.row - 2., tile - 2., 2., tint);
    if pointer.is_some_and(|p| bar.slot(p).is_some()) {
        return;
    }
    let confirm = if mode == CastMode::Click {
        "LMB TO CAST".to_owned()
    } else {
        format!("RELEASE {}", KEYS[slot])
    };
    let text = format!("{}   /   {}   /   RMB CANCEL", hero.moves()[slot], confirm);
    let span = width(&text, 1.) + 18.;
    let start = ((ui.size[0] - span) / 2.).floor();
    let top = bar.row - 43.;
    ui.rect(start, top, span, 18., INK);
    ui.frame(start, top, span, 18., tint);
    ui.text(start + 9., top + 5., 1., tint, &text);
    if let Some([px, py]) = pointer {
        for s in [-1., 1.] {
            for t in [-1., 1.] {
                let x = px + 11. * s;
                let y = py + 11. * t;
                ui.line([x, y], [x - 5. * s, y], 2., tint);
                ui.line([x, y], [x, y - 5. * t], 2., tint);
            }
        }
    }
}

#[test]
fn combat_inspection_matches_the_bar_and_keeps_all_tips_in_view() {
    let mut ui = Ui::default();
    ui.clear([800., 450.]);
    let mut silver = Card::new(Varek, C);
    let mut complete = Progress::complete();
    complete.gain(0, 330);
    silver.progress = Some(complete);
    silver.combat(&mut ui, [339., 384.], Varek.name());
    // The top rule is inset three pixels on each side of the 257 x 99 card.
    assert!(ui
        .quads
        .iter()
        .any(|q| q.rect == [104., 285., 251., 1.] && q.colour == crate::realm::GOLD));
    assert!(ui
        .quads
        .iter()
        .any(|q| q.rect == [338., 383., 2., 2.] && q.colour == crate::realm::PAPER));
    for hero in HEROES {
        for (i, &slot) in hero.slots().iter().enumerate() {
            let mut card = Card::new(hero, slot);
            for progress in [None, Some(Progress::default()), Some(complete)] {
                ui.clear([640., 332.]);
                card.progress = progress;
                card.left = 3.2;
                let cx = BarLayout::new(hero, ui.size).center(i);
                card.combat(&mut ui, [cx, 240.], hero.name());
                for quad in &ui.quads {
                    let [x, y, w, h] = quad.rect;
                    assert!(
                        x >= 0. && y >= 0. && x + w <= 640. && y + h <= 250.,
                        "{hero:?} {slot} outside tooltip area: {:?}",
                        quad.rect
                    );
                }
            }
        }
    }
}

#[test]
fn silver_stake_displays_levelled_damage_range_and_shield_on_separate_tints() {
    let mut ui = Ui::default();
    let mut card = Card::new(Varek, C);
    let mut progress = Progress::default();
    progress.gain(0, 1520);
    card.progress = Some(progress);
    for size in [[320., 180.], [800., 450.]] {
        ui.clear(size);
        let wide = crate::realm::wide(size);
        if wide {
            card.combat(&mut ui, [size[0] * 0.5 - 65., size[1] - 75.], "");
        } else {
            card.draw(&mut ui, [size[0] * 0.5, size[1] - 50.], "");
        }
        let pitch = if wide { 18. } else { 6. };
        let glyphs = |tint: Colour| -> String {
            ui.quads
                .iter()
                .filter(|q| q.uv[2] == (if wide { 18. } else { 5. }) && q.colour == tint)
                .map(|q| (b' ' + (q.uv[0] / pitch) as u8) as char)
                .collect()
        };
        let level = progress.bonus();
        assert_eq!(glyphs(CORAL), card.stats.damage.at(level));
        assert_eq!(glyphs(AQUA), card.stats.range.at(level));
        assert_eq!(
            glyphs(MINT),
            format!(
                "LV{}+{}%{}",
                progress.level(),
                level.percent(),
                card.stats.value.at(level)
            )
        );
        // An opaque wash of the text colour would hide the digits.
        assert!(!ui.quads.iter().any(|q| {
            q.uv[2] == 0. && q.rect[2] > 10. && [CORAL, AQUA, MINT].contains(&q.colour)
        }));
    }
}
