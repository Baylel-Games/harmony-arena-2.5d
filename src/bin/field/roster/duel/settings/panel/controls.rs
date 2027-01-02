use super::*;
use crate::roster::hud::KEYS;
use susuki::ui::fit;

const MODES: [CastMode; 3] = [CastMode::Click, CastMode::Release, CastMode::Quick];
const LILAC: Colour = [190, 166, 255, 255];
const CHECK: [&str; 7] = [
    "       ##",
    "      ###",
    "     ### ",
    "##  ###  ",
    "######   ",
    " ####    ",
    "  ##     ",
];

fn tint(mode: CastMode) -> Colour {
    match mode {
        CastMode::Click => GOLDEN,
        CastMode::Release => LILAC,
        CastMode::Quick => CYAN,
    }
}

fn hint(mode: CastMode) -> &'static str {
    match mode {
        CastMode::Click => "Press the key, aim, then left-click to cast.",
        CastMode::Release => "Hold the key to aim. Release it to cast.",
        CastMode::Quick => "Cast immediately when you press the key.",
    }
}

fn cycle(index: usize, count: usize, input: &UiInput) -> usize {
    (index + if input.right { 1 } else { count - 1 }) % count
}

impl Settings {
    // Choosing a profile here never queues a hero switch, including in live matches.
    fn profiles(&mut self, ui: &mut Ui, input: &UiInput, l: Layout) -> Option<Hero> {
        let (top, span, size) = if l.wide {
            (54., 35.5, 30.)
        } else if l.small {
            (25., 20., 17.)
        } else {
            (48., 28., 24.)
        };
        let global = l.w - l.margin * 2. - span * HEROES.len() as f32;
        if self.focus == 0 && (input.left || input.right) {
            let i = self.profile.map_or(0, |h| h as usize + 1);
            self.profile = cycle(i, HEROES.len() + 1, input)
                .checked_sub(1)
                .map(|i| HEROES[i]);
        }
        let mut hover = None;
        for i in 0..=HEROES.len() {
            let hero = i.checked_sub(1).map(|j| HEROES[j]);
            let (x, w) = if i == 0 {
                (l.margin, global - 3.)
            } else {
                (l.margin + global + span * i as f32 - size, size)
            };
            let x = x.round();
            let hot = !self.keyboard && inside(input, x, top, w, size);
            if hot {
                hover = hero;
                if input.click {
                    self.focus = 0;
                    self.profile = hero;
                }
            }
            let selected = self.profile == hero;
            if l.wide {
                let focus = hot || (self.keyboard && self.focus == 0 && selected);
                let tint = if selected {
                    r::GOLD
                } else if hot {
                    r::SEA
                } else {
                    style::EDGE
                };
                if let Some(h) = hero {
                    if selected {
                        style::highlight(ui, x - 10., top - 4., size + 20., size + 8., tint, 43);
                    }
                    ui.rect(x - 1., top - 1., size + 2., size + 3., r::DARK);
                    r::portrait(ui, h as usize, x, top, size);
                    if !selected && !hot {
                        ui.rect(x, top, size, size, [3, 5, 25, 45]);
                    }
                    ui.frame(x, top, size, size, if focus { r::PAPER } else { tint });
                    if self.casting.heroes.contains_key(h.name()) && !selected {
                        r::gem(ui, x + size - 4., top + size - 4., 2., r::SEA);
                    }
                } else {
                    let c = if selected { r::GOLD } else { r::BLUE };
                    style::cap(ui, [x, top + 1., w - 3., size - 2.], "GLOBAL", c, focus, 9.);
                }
                if selected {
                    r::gem(ui, (x + w / 2.).round(), top + size, 4., r::GOLD);
                }
                continue;
            }
            let color = if selected {
                GOLDEN
            } else if hot {
                CYAN
            } else {
                EDGE
            };
            if let Some(hero) = hero {
                hero.portrait(ui, [x, top, w, size]);
                if !hot && !selected {
                    ui.rect(x, top, w, size, [6, 13, 26, 72]);
                }
                if self.casting.heroes.contains_key(hero.name()) {
                    ui.rect(x + w - 5., top + size - 5., 5., 5., INK);
                    ui.rect(x + w - 4., top + size - 4., 3., 3., CYAN);
                }
            } else {
                ui.rect(x, top, w, size, if selected { GOLDEN } else { ROW });
                label(
                    ui,
                    x + w / 2.,
                    top + (size - 7.) / 2.,
                    1.,
                    if selected { INK } else { BONE },
                    "GLOBAL",
                );
            }
            ui.frame(x, top, w, size, color);
            if selected {
                ui.rect(
                    x,
                    top + size + 1.,
                    w,
                    2.,
                    if self.keyboard && self.focus == 0 {
                        BONE
                    } else {
                        GOLDEN
                    },
                );
            }
        }
        hover
    }

    pub(super) fn controls(&mut self, ui: &mut Ui, input: &UiInput, l: Layout, context: Context) {
        let hover = self.profiles(ui, input, l);
        let profile = self.profile;
        let hero = profile.is_some();
        let (head, top, step, bh) = if l.wide {
            (105., 117., 31., 27.)
        } else if l.small {
            (48., 58., 14., 15.)
        } else {
            (84., 99., 27., 23.)
        };
        let widths = match (l.wide, l.small, hero) {
            (true, _, true) => [62., 80., 78., 64.],
            (true, _, false) => [88., 98., 98., 0.],
            (_, false, true) => [48., 68., 68., 48.],
            (_, false, false) => [70., 80., 82., 0.],
            (_, true, true) => [37., 53., 43., 43.],
            (_, true, false) => [54., 63., 59., 0.],
        };
        let start = l.w - l.margin - widths.iter().sum::<f32>();
        let count = if hero { 4 } else { 3 };
        self.column = self.column.min(count - 1);
        let all = CAST_KEYS + 1;
        if (1..=all).contains(&self.focus) && (input.left || input.right) {
            self.column = cycle(self.column, count, input);
        }
        let heading = profile.map_or("ALL HEROES", Hero::name);
        if l.wide {
            r::title(ui, l.margin + 2., head, 9., r::GOLD, heading, -1);
        } else {
            ui.text(l.margin + 4., head, 1., GOLDEN, heading);
        }
        let mut message = if self.keyboard && self.focus == 0 {
            "Left and right select a profile."
        } else if self.keyboard && self.focus > all {
            "Left and right switch settings tabs."
        } else if profile.is_some_and(|h| self.casting.heroes.contains_key(h.name())) {
            "Click Custom to restore a global setting."
        } else if hero {
            "Choose a mode to override a global setting."
        } else {
            "Select a portrait to customize that hero."
        };
        let mut action = None;
        for row in 1..=all {
            let at = top + (row - 1) as f32 * step + if l.wide && row == all { 8. } else { 0. };
            let height = if l.wide {
                if row == all {
                    21.
                } else {
                    29.
                }
            } else {
                step - if l.small { 1. } else { 3. }
            };
            let y = at + ((height - 7.) * 0.5).floor();
            let slot = C + row - 1;
            let mode = (row != all).then(|| {
                profile.map_or_else(
                    || self.casting.global[slot - C],
                    |h| self.cast_mode(h, slot),
                )
            });
            if let Some(mode) = mode {
                let name = profile.map_or_else(|| mode.label(), |h| h.moves()[slot]);
                if !self.keyboard && inside(input, l.margin, at, start - l.margin, height) {
                    // The compact layout may shorten long spell names.
                    message = if hero { name } else { hint(mode) };
                }
                if l.wide {
                    let focused = if self.keyboard {
                        self.focus == row
                    } else {
                        inside(input, l.margin, at, l.w - l.margin * 2., height)
                    };
                    let bg = if row % 2 == 1 {
                        style::EVEN
                    } else {
                        style::ODD
                    };
                    ui.rect(l.margin, at, l.w - 2. * l.margin, height, bg);
                    if focused {
                        ui.rect(
                            l.margin,
                            at,
                            l.w - 2. * l.margin,
                            height,
                            [170, 105, 154, 34],
                        );
                        ui.rect(l.margin, at, 2., height, LILAC);
                    }
                    let cy = at + 15.;
                    let mut left = l.margin + 8.;
                    if let Some(h) = profile {
                        ui.rect(left - 1., at + 3., 23., 23., r::DARK);
                        r::ability(ui, h as usize, slot, left, at + 4., 21.);
                        ui.frame(left - 1., at + 3., 23., 23., style::EDGE);
                        left += 32.;
                    }
                    r::key(
                        ui,
                        left,
                        cy,
                        38.,
                        KEYS[slot],
                        if focused { r::GOLD } else { r::PAPER },
                    );
                    let x = left + 47.;
                    let size =
                        9_f32.min(9. * (start - x - 5.) / r::measure(name, 9., false).max(1.));
                    r::body(
                        ui,
                        x,
                        cy,
                        size,
                        if hero { r::PAPER } else { tint(mode) },
                        name,
                        -1,
                    );
                } else {
                    ui.rect(l.margin, at, start - l.margin - 2., height, ROW);
                    let left = l.margin + 4.;
                    let key_w = ui.key(left, y - 2., KEYS[slot]);
                    let x = left + key_w + 5.;
                    ui.text(
                        x,
                        y,
                        1.,
                        if hero { BONE } else { tint(mode) },
                        &fit(name, 1., start - x - 4.),
                    );
                }
            } else if l.wide {
                r::body(ui, l.margin + 8., at + 10., 8., r::BLUE, "SET ALL KEYS", -1);
            } else {
                ui.text(l.margin + 4., y, 1., BONE, "SET ALL KEYS");
            }
            let mut x = start;
            for (col, &cell_width) in widths[..count].iter().enumerate() {
                let w = cell_width - 2.;
                let mid = x + w / 2.;
                let choice = MODES.get(col).copied();
                let color = choice.map_or(COOL, tint);
                let text = if l.small {
                    ["CLICK", "RELEASE", "QUICK", "SOURCE"][col]
                } else {
                    ["CLICK", "ON RELEASE", "QUICK CAST", "SOURCE"][col]
                };
                if row == 1 {
                    if l.wide {
                        r::body(ui, mid, head, 7., color, text, 0);
                    } else {
                        label(ui, mid, head, 1., color, text);
                    }
                    let label_top = head - if l.wide { 6. } else { 2. };
                    if !self.keyboard && inside(input, x, label_top, w, 11.) {
                        message = choice.map_or("Each key can use a custom or global mode.", hint);
                    }
                }
                let focus = if self.keyboard {
                    self.focus == row && self.column == col
                } else {
                    inside(input, x, at, w, height)
                };
                if focus {
                    self.focus = row;
                    self.column = col;
                    message = choice.map_or("Use the global setting for this hero.", hint);
                    if input.click || input.accept {
                        action = Some((row, choice));
                    }
                }
                if l.wide {
                    let cy = at + (height / 2.).round();
                    if mode.is_some() {
                        ui.rect(x, at, 1., height, r::DARK);
                    }
                    if mode.is_none() {
                        let label = if choice.is_none() { "RESET" } else { text };
                        style::cap(ui, [x + 1., at, w - 4., height], label, color, focus, 7.);
                    } else if choice.is_none() {
                        if profile.is_some_and(|h| self.casting.custom(h, slot).is_none()) {
                            r::body(
                                ui,
                                mid,
                                cy,
                                8.,
                                if focus { r::BLUE } else { r::GREY },
                                "Global",
                                0,
                            );
                        } else {
                            let caption = if focus { "RESET" } else { "CUSTOM" };
                            style::cap(
                                ui,
                                [x + 5., at + 5., w - 10., 18.],
                                caption,
                                r::BLUE,
                                focus,
                                7.,
                            );
                        }
                    } else {
                        if mode == choice {
                            style::highlight(ui, x + 1., at, w - 1., height, color, 60);
                            r::diamond(ui, mid, cy, 10., r::DARK);
                            r::diamond(ui, mid, cy, 9., color);
                            ui.icon(mid - 4., cy - 3., r::DARK, &CHECK);
                        } else {
                            r::diamond(ui, mid, cy, 4., if focus { color } else { style::EDGE });
                            r::diamond(ui, mid, cy, 3., style::ODD);
                        }
                        if focus {
                            r::frame(ui, x + 1., at, w - 2., height, color);
                        }
                    }
                } else if mode.is_none() || choice.is_none() {
                    let inherited = row != all
                        && profile.is_some_and(|h| self.casting.custom(h, slot).is_none());
                    let caption = if inherited {
                        "Global"
                    } else if row != all && !focus {
                        "Custom"
                    } else if choice.is_none() {
                        "RESET"
                    } else {
                        text
                    };
                    ui.rect(x, at, w, height, if focus { color } else { INK });
                    if !inherited {
                        ui.frame(x, at, w, height, if focus { BONE } else { color });
                    }
                    label(ui, mid, y, 1., if focus { INK } else { color }, caption);
                } else if mode == choice {
                    ui.rect(x, at, w, height, color);
                    ui.icon((mid - 4.).floor(), y, INK, &CHECK);
                } else {
                    ui.rect(x, at, w, height, ROW);
                    ui.frame(
                        (mid - 3.).floor(),
                        y,
                        7.,
                        7.,
                        if focus { color } else { EDGE },
                    );
                }
                if focus && !l.wide {
                    ui.frame(x, at, w, height, BONE);
                }
                x += cell_width;
            }
        }
        if let Some((row, choice)) = action {
            for slot in C..=SHIFT {
                if row == all || row == slot - C + 1 {
                    self.set_cast_mode(profile, slot, choice);
                }
            }
        }
        let hint_y = if l.small { 144. } else { 273. };
        if l.wide {
            ui.rect(l.margin, 312., l.w - 2. * l.margin, 1., style::RULE);
            if let Some(h) = hover {
                r::body(
                    ui,
                    l.w / 2.,
                    325.,
                    9.,
                    r::SEA,
                    &format!("Edit {} controls", h.name()),
                    0,
                );
            } else {
                r::body(ui, l.w / 2., 325., 9., r::PAPER, message, 0);
            }
        } else if let Some(h) = hover {
            label(
                ui,
                l.w / 2.,
                hint_y,
                1.,
                CYAN,
                &format!("Edit {} controls", h.name()),
            );
        } else {
            label(ui, l.w / 2., hint_y, 1., COOL, message);
        }
        let bw = if l.wide {
            104.
        } else if l.small {
            92.
        } else {
            114.
        };
        let reset = if hero { "USE GLOBAL" } else { "DEFAULTS" };
        if style::button(
            l,
            ui,
            input,
            l.margin + bw / 2.,
            l.footer,
            [bw, bh],
            COOL,
            reset,
        ) {
            for slot in C..=SHIFT {
                self.set_cast_mode(profile, slot, None);
            }
        }
        let prompt = if l.small {
            "ENTER  SET"
        } else {
            "ARROWS / ENTER"
        };
        if l.wide {
            r::key(ui, l.w / 2. - 46., l.footer + 14., 41., "ENTER", r::PAPER);
            r::body(ui, l.w / 2. + 7., l.footer + 14., 8., r::BLUE, "SELECT", -1);
        } else {
            label(ui, l.w / 2., l.footer + (bh - 7.) / 2., 1., COOL, prompt);
        }
        let done = if context.picker || context.online {
            "DONE"
        } else {
            "RESUME"
        };
        if style::button(
            l,
            ui,
            input,
            l.w - l.margin - bw / 2.,
            l.footer,
            [bw, bh],
            GOLDEN,
            done,
        ) {
            self.close();
        }
    }
}
