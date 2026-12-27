use super::super::interface::{button, label, BONE, COOL, CYAN, GOLDEN, INK, ROSE};
use super::*;
use susuki::ui::{width, Colour};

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
        ui.rect(x, y, bw, bh, INK);
        ui.frame(x, y, bw, bh, if hover { color } else { EDGE });
        glyph(ui, x + 5., y + (bh - 11.) / 2., 0, color);
        let caption = if self.muted {
            "MUTED"
        } else if bw < 60. {
            if cfg!(all(feature = "playgama", target_arch = "wasm32")) {
                "P"
            } else {
                "ESC"
            }
        } else if small {
            "AUDIO"
        } else {
            if cfg!(all(feature = "playgama", target_arch = "wasm32")) {
                "P  AUDIO"
            } else {
                "ESC  AUDIO"
            }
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

    fn sliders(&mut self, ui: &mut Ui, input: &UiInput, l: Layout) {
        if input.down || input.up {
            self.focus = (self.focus + if input.down { 1 } else { 2 }) % 3;
            self.drag = None;
        }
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

    fn roster(&mut self, ui: &mut Ui, input: &UiInput, l: Layout, current: Hero) {
        let span = ((l.w - l.margin * 2.) / HEROES.len() as f32).floor();
        let card = (span - 6.).min(if l.small { 32. } else { 51. });
        let row = l.tools + if l.small { 21. } else { 51. };
        let mut selected = current;
        for (i, &h) in HEROES.iter().enumerate() {
            let center = l.w / 2. + (i as f32 - (HEROES.len() - 1) as f32 * 0.5) * span;
            let x = (center - card * 0.5).round();
            let hot = inside(input, x - 3., row - 2., card + 6., card + 10.);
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
                [255; 4],
            );
            if !hot && h != current {
                ui.rect(x, row, card, card, [6, 13, 26, 70]);
            }
            ui.frame(x - 1., row - 1., card + 2., card + 2., color);
            ui.rect(center - 10., row + card - 5., 20., 11., INK);
            label(
                ui,
                center,
                row + card - 3.,
                1.,
                if hot || h == current { color } else { COOL },
                h.shortcut(),
            );
        }
        if !l.small {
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
        let l = Layout::new(ui.size, context.hero.is_some());
        let local = l.local(input);
        let input = &local;
        let [sw, sh] = ui.size;
        ui.rect(0., 0., sw, sh, [2, 6, 16, 169]);
        let start = ui.quads.len();
        let (w, h) = (l.w, l.h);
        let mut action = Action::None;
        ui.rect(0., 0., w, h, PANEL);
        ui.frame(0., 0., w, h, EDGE);
        ui.rect(0., 0., w, 2., GOLDEN);
        for x in [0., w - 6.] {
            ui.rect(x, h - 2., 6., 2., GOLDEN);
        }
        let title_y = if l.small { 10. } else { 17. };
        let title_size = if l.small { 1. } else { 2. };
        let muted = self.muted || self.levels.master == 0;
        let color = if muted { ROSE } else { GOLDEN };
        for (i, bar) in [5., 9., 15., 7., 11., 5.].into_iter().enumerate() {
            let length: f32 = if muted { 2. } else { bar };
            let y = title_y + if l.small { 3. } else { 7. };
            ui.rect(
                l.margin + 3. + i as f32 * 3.,
                y - (length / 2.).floor(),
                2.,
                length,
                color,
            );
        }
        ui.text(l.margin + 28., title_y, title_size, BONE, "AUDIO");
        let caption = if self.failed {
            "COULD NOT SAVE"
        } else if context.online {
            "ONLINE / GAME IS LIVE"
        } else if context.room {
            "MATCH PAUSED"
        } else if context.picker {
            "PLAYING  /  CROSSING"
        } else {
            "PRACTICE PAUSED"
        };
        let status_color = if self.failed || context.online {
            ROSE
        } else {
            COOL
        };
        let cap_y = title_y + if l.small { 0. } else { 4. };
        let cap_x = w - l.margin - if l.small { 45. } else { 60. };
        ui.text(cap_x - width(caption, 1.), cap_y, 1., status_color, caption);
        let bh = if l.small { 15. } else { 23. };
        let esc = if l.small { 35. } else { 46. };
        if button(
            ui,
            input,
            w - l.margin - esc / 2.,
            cap_y - (bh - 7.) * 0.5,
            [esc, bh],
            COOL,
            if cfg!(all(feature = "playgama", target_arch = "wasm32")) {
                "P"
            } else {
                "ESC"
            },
        ) {
            self.close();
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
            if button(ui, input, x, l.tools, [unit - gap, bh], color, txt) {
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
            self.roster(ui, input, l, hero);
        }
        let bw = if l.small { 92. } else { 114. };
        let heroes = cfg!(all(feature = "playgama", target_arch = "wasm32"))
            && !context.online
            && !context.picker;
        let exit = if heroes {
            "HEROES"
        } else if context.hosting {
            "F9  CLOSE"
        } else if context.room {
            "F9  LEAVE"
        } else if self.confirm_quit {
            "QUIT NOW?"
        } else {
            "QUIT GAME"
        };
        if (heroes || context.room || !cfg!(all(feature = "playgama", target_arch = "wasm32")))
            && button(
                ui,
                input,
                l.margin + bw / 2.,
                l.footer,
                [bw, bh],
                ROSE,
                exit,
            )
        {
            if heroes || context.room {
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
            if button(ui, input, w * 0.5, l.footer, [bw, bh], CYAN, "F8  LOBBY") {
                self.close();
                action = Action::Lobby;
            }
        } else {
            let hint = if self.muted {
                "MUTED"
            } else if l.small {
                "< >  SET"
            } else {
                "ARROWS TO ADJUST"
            };
            label(
                ui,
                w / 2.,
                l.footer + (bh - 7.) / 2.,
                1.,
                if self.muted { ROSE } else { COOL },
                hint,
            );
        }
        let back = if context.picker || context.online {
            "DONE"
        } else {
            "RESUME"
        };
        if button(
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
