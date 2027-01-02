use super::super::interface::{button, label, BONE, COOL, CYAN, GOLDEN, INK, ROSE};
use super::*;
use crate::realm as r;
use susuki::ui::{width, Colour};

mod controls;
mod style;

const EDGE: Colour = [59, 83, 106, 255];
const PANEL: Colour = [10, 17, 30, 252];
const ROW: Colour = [17, 30, 46, 255];

fn glyph(ui: &mut Ui, x: f32, y: f32, icon: usize, color: Colour) {
    // Speaker, eighth notes and an impact spark on an 11 x 11 grid.
    let rows = match icon {
        0 => [
            0x004, 0x042, 0x0c9, 0x1c5, 0x7d5, 0x7d5, 0x7d5, 0x1c5, 0x0c9, 0x042, 0x004,
        ],
        1 => [
            0x007, 0x03f, 0x0fb, 0x0e3, 0x083, 0x083, 0x09f, 0x0bf, 0x79e, 0x780, 0x700,
        ],
        _ => [
            0x020, 0x021, 0x232, 0x0f8, 0x0fc, 0x7ff, 0x1f8, 0x0f0, 0x224, 0x020, 0x020,
        ],
    };
    for (r, bits) in rows.iter().enumerate() {
        for c in 0..11 {
            if bits & (1 << (10 - c)) != 0 {
                ui.rect(x + c as f32, y + r as f32, 1., 1., color);
            }
        }
    }
}

fn inside(input: &UiInput, x: f32, y: f32, w: f32, h: f32) -> bool {
    input
        .pointer
        .is_some_and(|[px, py]| (x..x + w).contains(&px) && (y..y + h).contains(&py))
}

#[derive(Clone, Copy)]
struct Layout {
    small: bool,
    wide: bool,
    w: f32,
    h: f32,
    origin: V,
    scale: f32,
    rows: f32,
    stride: f32,
    track: V,
    margin: f32,
    tools: f32,
    footer: f32,
}

impl Layout {
    fn new([sw, sh]: V, heroes: bool) -> Self {
        // Logical pixels are scaled as one unit, including pointer hit areas.
        if sw >= 560. && sh >= 410. {
            let (w, h) = (544., if heroes { 394. } else { 298. });
            let scale = (sw / 560.).min(sh / 410.).floor();
            return Self {
                small: false,
                wide: true,
                w,
                h,
                origin: [
                    ((sw - w * scale) * 0.5).round(),
                    ((sh - h * scale) * 0.5).round(),
                ],
                scale,
                rows: 58.,
                stride: 42.,
                track: [151., 452.],
                margin: 22.,
                tools: 194.,
                footer: h - 46.,
            };
        }
        let small = sw < 448. || sh < if heroes { 352. } else { 260. };
        let (w, h, rows, stride, margin, track, tools) = if small {
            (
                304.,
                if heroes { 174. } else { 124. },
                24.,
                19.,
                8.,
                [87., 249.],
                82.,
            )
        } else {
            (
                428.,
                if heroes { 336. } else { 244. },
                51.,
                35.,
                18.,
                [119., 353.],
                163.,
            )
        };
        let fit = (sw / w).min(sh / h);
        let scale = if fit >= 1. {
            (sw / 576.).min(sh / 372.).floor().max(1.)
        } else {
            fit.max(0.01)
        };
        let origin = [
            ((sw - w * scale) * 0.5).round(),
            ((sh - h * scale) * 0.5).round(),
        ];
        Self {
            small,
            wide: false,
            w,
            h,
            origin,
            scale,
            rows,
            stride,
            track,
            margin,
            tools,
            footer: h - if small { 21. } else { 40. },
        }
    }
    fn local(self, input: &UiInput) -> UiInput {
        let pointer = input
            .pointer
            .map(|v| sub(v, self.origin).map(|p| p / self.scale));
        UiInput { pointer, ..*input }
    }
    fn transform(self, ui: &mut Ui, start: usize) {
        for q in &mut ui.quads[start..] {
            let [x, y, w, h] = q.rect;
            let [l, t] = self.origin;
            q.rect = [
                l + x * self.scale,
                t + y * self.scale,
                w * self.scale,
                h * self.scale,
            ];
        }
    }
}

impl Settings {
    pub(in crate::roster::duel) fn launcher(&self, ui: &mut Ui, input: &UiInput) -> bool {
        let [w, h] = ui.size;
        let small = w < 510. || h < 315.;
        let bw = if w < 347. {
            47.
        } else if small {
            66.
        } else {
            90.
        };
        let bh = if small { 15. } else { 21. };
        let x = w - bw - if small { 6. } else { 16. };
        let y = if small { 5. } else { 12. };
        let hover = inside(input, x, y, bw, bh);
        let color = if self.muted || self.levels.master == 0 {
            ROSE
        } else if hover {
            GOLDEN
        } else {
            COOL
        };
        if w >= 560. && h >= 410. {
            let tint = if self.muted || self.levels.master == 0 {
                r::CORAL
            } else if hover {
                r::GOLD
            } else {
                r::BLUE
            };
            r::plate(ui, x, y, bw, bh, r::INK);
            r::frame(ui, x, y, bw, bh, if hover { tint } else { style::EDGE });
            glyph(ui, x + 5., y + 5., 0, tint);
            r::body(ui, x + 20., y + 11., 7., tint, "ESC SETTINGS", -1);
            return hover && input.click;
        }
        ui.rect(x, y, bw, bh, INK);
        ui.frame(x, y, bw, bh, if hover { color } else { EDGE });
        glyph(ui, x + 5., y + (bh - 11.) / 2., 0, color);
        let caption = if bw < 60. {
            "ESC"
        } else if small {
            "SETTINGS"
        } else {
            "ESC SETTINGS"
        };
        label(
            ui,
            x + (bw + 14.) / 2.,
            y + (bh - 7.) / 2.,
            1.,
            color,
            caption,
        );
        hover && input.click
    }

    fn tabs(&mut self, ui: &mut Ui, input: &UiInput, l: Layout) {
        let last = if self.controls_tab { CAST_KEYS + 2 } else { 3 };
        if input.moved || input.click {
            self.keyboard = false;
        } else if input.up || input.down || input.left || input.right || input.accept {
            self.keyboard = true;
        }
        if input.up || input.down {
            self.focus = (self.focus + if input.down { 1 } else { last }) % (last + 1);
            self.drag = None;
        }
        let focused = self.focus == last && self.keyboard;
        let (y, h, first, second) = if l.wide {
            ui.rect(84., 19., 1., 15., style::EDGE);
            ui.rect(l.margin, 42., l.w - l.margin * 2., 1., style::RULE);
            (9., 34., 62., 112.)
        } else if l.small {
            (6., 15., 59., 77.)
        } else {
            (11., 27., 82., 104.)
        };
        let current = self.controls_tab;
        for (controls, x, w, title) in [
            (false, l.margin, first, "AUDIO"),
            (true, l.margin + first + 5., second, "CONTROLS"),
        ] {
            let hot = inside(input, x, y, w, h);
            let active = current == controls;
            let tint = if active {
                GOLDEN
            } else if hot {
                CYAN
            } else {
                COOL
            };
            if l.wide {
                style::tab(ui, x, w, title, active, hot || (active && focused));
            } else {
                ui.rect(x, y, w, h, if active { [49, 42, 37, 255] } else { ROW });
                if hot || (active && focused) {
                    ui.frame(x, y, w, h, tint);
                }
                if active {
                    ui.rect(x, y + h - 2., w, 2., tint);
                }
                let left = x + ((w - width(title, 1.) - 17.) / 2.).floor();
                let top = y + (h - 11.) / 2.;
                if controls {
                    ui.icon(
                        left,
                        top + 1.,
                        tint,
                        &[
                            "#############",
                            "#           #",
                            "# # # # # # #",
                            "#           #",
                            "# # # # # # #",
                            "#           #",
                            "#  #######  #",
                            "#           #",
                            "#############",
                        ],
                    );
                } else {
                    glyph(ui, left, top, 0, tint);
                }
                ui.text(left + 17., top + 2., 1., tint, title);
            }
            if !active && ((hot && input.click) || (focused && (input.left || input.right))) {
                self.controls_tab = controls;
                self.focus = if focused {
                    if controls {
                        CAST_KEYS + 2
                    } else {
                        3
                    }
                } else {
                    0
                };
                self.confirm_quit = false;
                self.drag = None;
            }
        }
    }

    fn sliders(&mut self, ui: &mut Ui, input: &UiInput, l: Layout) {
        let [x0, x1] = l.track;
        let y0 = l.rows;
        for (i, (name, tint)) in [
            ("MASTER", GOLDEN),
            ("MUSIC", CYAN),
            ("EFFECTS", [172, 171, 255, 255]),
        ]
        .into_iter()
        .enumerate()
        {
            let top = y0 + l.stride * i as f32;
            let height = l.stride - if l.small { 2. } else { 4. };
            let y = top + (height / 2.).floor();
            let hot = inside(input, l.margin, top, l.w - 2. * l.margin, height);
            let on_track = inside(input, x0 - 6., top, x1 - x0 + 12., height);
            if hot && (input.moved || input.click) && self.drag.is_none() {
                self.focus = i;
            }
            if input.click && on_track {
                self.focus = i;
                self.drag = Some(i);
            }
            let active = self.focus == i;
            let value = self.levels.row(i);
            let before = *value;
            if self.drag == Some(i) {
                if let Some([px, _]) = input.pointer {
                    *value = (100. * sat((px - x0) / (x1 - x0))).round() as u8;
                }
            } else if active && (input.left || input.right) {
                *value = if input.right {
                    value.saturating_add(5).min(100)
                } else {
                    value.saturating_sub(5)
                };
            }
            if *value != before {
                self.dirty = true;
                self.confirm_quit = false;
            }
            if l.wide {
                style::slider(ui, l, i, name, *value, active);
                continue;
            }
            let fill = [tint[0], tint[1], tint[2], if active { 255 } else { 204 }];
            ui.rect(l.margin, top, l.w - 2. * l.margin, height, ROW);
            if active {
                ui.rect(
                    l.margin,
                    top,
                    l.w - 2. * l.margin,
                    height,
                    [tint[0], tint[1], tint[2], 16],
                );
                ui.rect(l.margin, top, 2., height, tint);
            }
            let icon = l.margin + if l.small { 6. } else { 12. };
            glyph(ui, icon, y - 5., i, fill);
            ui.text(
                icon + if l.small { 16. } else { 21. },
                y - 3.,
                1.,
                if active { BONE } else { COOL },
                name,
            );
            let thumb = x0 + ((x1 - x0) * (*value as f32 / 100.)).round();
            let rail = if l.small { 2. } else { 3. };
            ui.rect(x0, y - rail, x1 - x0, 2. * rail + 1., [4, 10, 20, 255]);
            ui.rect(x0, y - rail, thumb - x0, 2. * rail + 1., fill);
            for j in 1..20 {
                let x = x0 + ((x1 - x0) * j as f32 / 20.).round();
                ui.rect(
                    x,
                    y - rail,
                    1.,
                    2. * rail + 1.,
                    if x < thumb { [4, 10, 20, 110] } else { ROW },
                );
            }
            ui.rect(thumb - 3., y - rail - 4., 7., rail * 2. + 9., PANEL);
            ui.rect(
                thumb - 2.,
                y - rail - 3.,
                5.,
                rail * 2. + 7.,
                if active { BONE } else { tint },
            );
            ui.rect(thumb, y - rail, 1., rail * 2. + 1., [19, 37, 56, 255]);
            let pct = format!("{}%", *value);
            ui.text(
                l.w - l.margin - width(&pct, 1.) - if l.small { 6. } else { 11. },
                y - 3.,
                1.,
                if *value == 0 { ROSE } else { tint },
                &pct,
            );
        }
        if !input.held {
            self.drag = None;
        }
    }

    fn roster(
        &mut self,
        ui: &mut Ui,
        input: &UiInput,
        l: Layout,
        current: Hero,
        heroes: &[Hero],
        taken: &[bool; HEROES.len()],
    ) {
        let span = ((l.w - l.margin * 2.) / heroes.len() as f32).floor();
        let card = (span - 6.).min(if l.small { 32. } else { 51. });
        let row = l.tools
            + if l.wide {
                65.
            } else if l.small {
                21.
            } else {
                51.
            };
        let mut selected = current;
        for (i, &h) in heroes.iter().enumerate() {
            let unavailable = taken.get(i).copied().unwrap_or(false);
            let center = l.w / 2. + (i as f32 - (heroes.len() - 1) as f32 * 0.5) * span;
            let x = (center - card * 0.5).round();
            let hot = !unavailable && inside(input, x - 3., row - 2., card + 6., card + 10.);
            if hot {
                selected = h;
                if input.click {
                    self.pending_hero = Some(h);
                    self.close();
                }
            }
            let color = if hot {
                CYAN
            } else if h == current {
                GOLDEN
            } else {
                EDGE
            };
            ui.image(
                [x, row, card, card],
                [i as f32 * 144., 232., 40., 40.],
                if unavailable {
                    [97, 113, 127, 255]
                } else {
                    [255; 4]
                },
            );
            if !hot && h != current {
                ui.rect(x, row, card, card, [6, 13, 26, 70]);
            }
            ui.frame(x - 1., row - 1., card + 2., card + 2., color);
            let tag = if unavailable { "ALLY" } else { h.shortcut() };
            if l.wide {
                let tint = if hot {
                    r::SEA
                } else if h == current {
                    r::GOLD
                } else {
                    r::BLUE
                };
                let tab = if unavailable { 33. } else { 24. };
                r::key(
                    ui,
                    (center - tab / 2.).round(),
                    row + card + 3.,
                    tab,
                    tag,
                    tint,
                );
                continue;
            }
            let tag_w = (width(tag, 1.) + 2.).max(20.);
            ui.rect(center - tag_w * 0.5, row + card - 5., tag_w, 11., INK);
            label(
                ui,
                center,
                row + card - 3.,
                1.,
                if hot || h == current { color } else { COOL },
                tag,
            );
        }
        if l.wide {
            let name = selected.name();
            let [r, g, b] = selected.color();
            r::title(ui, l.margin, row - 17., 9., r::PAPER, "SWITCH HERO", -1);
            r::body(ui, l.w - l.margin, row - 17., 9., [r, g, b, 255], name, 1);
            let left = l.margin + r::measure("SWITCH HERO", 9., true) + 10.;
            let right = l.w - l.margin - r::measure(name, 9., false) - 10.;
            ui.rect(left, row - 17., right - left, 1., style::RULE);
            r::diamond(ui, l.w / 2., row - 17., 2., r::GOLD);
            ui.rect(
                l.margin,
                l.footer - 14.,
                l.w - 2. * l.margin,
                1.,
                style::RULE,
            );
        } else if !l.small {
            ui.text(l.margin + 5., row - 16., 1., BONE, "SWITCH HERO");
            let name = selected.name();
            let [r, g, b] = selected.color();
            ui.text(
                l.w - l.margin - 5. - width(name, 1.),
                row - 16.,
                1.,
                [r, g, b, 255],
                name,
            );
            ui.rect(
                l.margin + 82.,
                row - 13.,
                l.w - l.margin * 2. - 96. - width(name, 1.),
                1.,
                EDGE,
            );
        }
    }

    pub(in crate::roster::duel) fn panel(
        &mut self,
        ui: &mut Ui,
        input: &UiInput,
        context: Context,
    ) -> Action {
        let l = Layout::new(ui.size, context.hero.is_some() || self.controls_tab);
        let local = l.local(input);
        let input = &local;
        let [sw, sh] = ui.size;
        ui.rect(
            0.,
            0.,
            sw,
            sh,
            if l.wide {
                [3, 5, 23, 188]
            } else {
                [2, 6, 16, 169]
            },
        );
        let start = ui.quads.len();
        let (w, h) = (l.w, l.h);
        let mut action = Action::None;
        if l.wide {
            style::panel(ui, w, h);
        } else {
            ui.rect(0., 0., w, h, PANEL);
            ui.frame(0., 0., w, h, EDGE);
            ui.rect(0., 0., w, 2., GOLDEN);
            for x in [0., w - 6.] {
                ui.rect(x, h - 2., 6., 2., GOLDEN);
            }
        }
        let controls = self.controls_tab;
        self.tabs(ui, input, l);
        let muted = self.muted || self.levels.master == 0;
        let failed = if controls {
            self.controls_failed
        } else {
            self.failed
        };
        let caption = if failed {
            "COULD NOT SAVE"
        } else if l.small && context.online {
            "ONLINE / LIVE"
        } else if context.online {
            "ONLINE / GAME IS LIVE"
        } else if context.room {
            "MATCH PAUSED"
        } else if context.picker && (l.small || controls) {
            "SETTINGS"
        } else if context.picker {
            "PLAYING  /  CROSSING"
        } else {
            "PRACTICE PAUSED"
        };
        let status_color = if failed || context.online { ROSE } else { COOL };
        let cap_y = if l.small { 10. } else { 21. };
        let cap_x = w - l.margin - if l.small { 45. } else { 60. };
        let bh = if l.wide {
            27.
        } else if l.small {
            15.
        } else {
            23.
        };
        let esc = if l.small { 35. } else { 46. };
        let dismissed = if l.wide {
            let x = w - l.margin - 31.;
            let hot = inside(input, x - 3., 15., 37., 22.);
            let tint = if failed || context.online {
                r::CORAL
            } else {
                r::BLUE
            };
            r::body(ui, x - 18., 26., 8., tint, caption, 1);
            r::key(ui, x, 26., 31., "ESC", if hot { r::GOLD } else { r::PAPER });
            hot && input.click
        } else {
            ui.text(cap_x - width(caption, 1.), cap_y, 1., status_color, caption);
            button(
                ui,
                input,
                w - l.margin - esc / 2.,
                cap_y - (bh - 7.) * 0.5,
                [esc, bh],
                COOL,
                "ESC",
            )
        };
        if dismissed {
            self.close();
        }
        if controls {
            self.controls(ui, input, l, context);
            l.transform(ui, start);
            self.flush();
            return Action::None;
        }
        self.sliders(ui, input, l);
        let gap = if l.small { 4. } else { 7. };
        let unit = ((w - l.margin * 2. + gap) / 3.).floor();
        for (i, (txt, color)) in [
            (
                if self.muted { "M  UNMUTE" } else { "M  MUTE" },
                if muted { ROSE } else { COOL },
            ),
            ("TEST SFX", CYAN),
            ("DEFAULTS", COOL),
        ]
        .into_iter()
        .enumerate()
        {
            let x = w * 0.5 + (i as f32 - 1.) * unit;
            if style::button(l, ui, input, x, l.tools, [unit - gap, bh], color, txt) {
                self.confirm_quit = false;
                match i {
                    0 => self.toggle_mute = true,
                    1 => self.test = true,
                    _ => {
                        self.levels = Levels::default();
                        self.dirty = true;
                        self.toggle_mute = self.muted;
                    }
                }
            }
        }
        if input.accept && !input.click {
            self.test = true;
        }
        if let Some(hero) = context.hero {
            self.roster(ui, input, l, hero, &HEROES, &context.taken);
        }
        let bw = if l.small { 92. } else { 114. };
        let exit = if context.hosting {
            "F9  CLOSE"
        } else if context.online {
            "F9  LEAVE"
        } else if !context.picker {
            "F9 MAIN MENU"
        } else if self.confirm_quit {
            "QUIT NOW?"
        } else {
            "QUIT GAME"
        };
        if style::button(
            l,
            ui,
            input,
            l.margin + bw / 2.,
            l.footer,
            [bw, bh],
            ROSE,
            exit,
        ) {
            if !context.picker {
                self.close();
                action = Action::Leave;
            } else if self.confirm_quit {
                self.close();
                action = Action::Quit;
            } else {
                self.confirm_quit = true;
            }
        }
        if context.hosting {
            if style::button(l, ui, input, w * 0.5, l.footer, [bw, bh], CYAN, "F8  LOBBY") {
                self.close();
                action = Action::Lobby;
            }
        } else {
            let hint = if self.focus == 3 && self.keyboard {
                "< >  TABS"
            } else if self.muted {
                "MUTED"
            } else if l.small {
                "< >  SET"
            } else {
                "ARROWS TO ADJUST"
            };
            if l.wide {
                let color = if self.muted { r::CORAL } else { r::BLUE };
                r::body(ui, w / 2., l.footer + 14., 8., color, hint, 0);
            } else {
                label(
                    ui,
                    w / 2.,
                    l.footer + (bh - 7.) / 2.,
                    1.,
                    if self.muted { ROSE } else { COOL },
                    hint,
                );
            }
        }
        let back = if context.picker || context.online {
            "DONE"
        } else {
            "RESUME"
        };
        if style::button(
            l,
            ui,
            input,
            w - l.margin - bw / 2.,
            l.footer,
            [bw, bh],
            GOLDEN,
            back,
        ) {
            self.close();
        }
        l.transform(ui, start);
        self.flush();
        action
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wide_settings_use_the_same_hit_areas_at_each_integer_scale() {
        let context = Context {
            hero: Some(Varek),
            taken: [false; HEROES.len()],
            online: false,
            hosting: false,
            room: false,
            picker: false,
        };
        for scale in [1., 2., 3.] {
            let mut s = Settings {
                open: true,
                ..Default::default()
            };
            let press = |s: &mut Settings, x: f32, y: f32| {
                let mut ui = Ui::default();
                ui.clear([800. * scale, 450. * scale]);
                let click = UiInput {
                    pointer: Some([x * scale, y * scale]),
                    click: true,
                    ..Default::default()
                };
                assert_eq!(s.panel(&mut ui, &click, context), Action::None);
            };
            press(&mut s, 430., 147.);
            assert_eq!(s.levels.music, 50);
            press(&mut s, 274., 54.);
            assert!(s.controls_tab);
            press(&mut s, 529., 97.);
            assert_eq!(s.profile, Some(Varek));
            press(&mut s, 396., 191.);
            press(&mut s, 467., 222.);
            assert_eq!(s.cast_mode(Varek, Q), CastMode::Click);
            assert_eq!(s.cast_mode(Varek, E), CastMode::Release);
            assert_eq!(s.cast_mode(Scorch, E), CastMode::Quick);
            press(&mut s, 616., 222.);
            assert_eq!(s.cast_mode(Varek, E), CastMode::Quick);
            press(&mut s, 596., 390.);
            assert!(!s.open && s.pending_hero.is_none());
        }
    }
}
