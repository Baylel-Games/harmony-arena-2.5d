use super::*;
use crate::net::lobby::{Action, State};
const EDGE: Colour = [58, 82, 106, 255];
const PANEL: Colour = [13, 21, 35, 250];
const DARK: Colour = [5, 12, 23, 255];
const READY_FILL: Colour = [12, 51, 54, 255];
pub(super) const TINT: [Colour; 4] = [CYAN, ROSE, GOLDEN, [191, 165, 255, 255]];

fn hot(input: &UiInput, [x, y, w, h]: [f32; 4]) -> bool {
    input
        .pointer
        .is_some_and(|p| (x..x + w).contains(&p[0]) && (y..y + h).contains(&p[1]))
}
fn panel(ui: &mut Ui, w: f32, h: f32) -> V {
    let [sw, sh] = ui.size;
    let x = ((sw - w) * 0.5).floor();
    let y = ((sh - h) * 0.5).floor();
    ui.rect(0., 0., sw, sh, [5, 9, 20, 202]);
    ui.rect(x + 3., y + 5., w, h, [0, 0, 0, 125]);
    ui.rect(x, y, w, h, PANEL);
    ui.frame(x, y, w, h, EDGE);
    ui.rect(x + 1., y + 1., w - 2., 2., GOLDEN);
    for l in [x + 3., x + w - 6.] {
        ui.rect(l, y, 3., 4., BONE);
    }
    [x, y]
}
fn chip(ui: &mut Ui, x: f32, y: f32, color: Colour, text: &str) {
    let w = width(text, 1.) + 10.;
    ui.rect(x - w * 0.5, y, w, 13., DARK);
    label(ui, x, y + 3., 1., color, text);
}
fn slot(ui: &mut Ui, input: &UiInput, rect: [f32; 4], s: State, id: usize, me: usize) -> bool {
    let [x, y, w, h] = rect;
    let center = x + (w * 0.5).floor();
    let seat = s.seat(id);
    let col = if s.siege { TINT[seat & 1] } else { TINT[id] };
    let choose = s.four && s.siege && me == 0 && seat & 1 == 1 && s.players[id].is_some();
    let hover = choose && hot(input, rect);
    ui.rect(x, y, w, h, DARK);
    let Some(player) = s.players[id] else {
        ui.frame(x, y, w, h, EDGE);
        ui.rect(x + 1., y + 1., w - 2., 2., [col[0], col[1], col[2], 128]);
        let cy = y + (h * 0.5).floor();
        if h >= 72. {
            ui.rect(center - 7., cy - 7., 15., 3., EDGE);
            ui.rect(center - 1., cy - 13., 3., 15., EDGE);
        }
        let name = if s.siege {
            ["WEST", "EAST"][seat & 1].to_owned()
        } else {
            format!("P{}", id + 1)
        };
        label(ui, center, y + 7., 1., col, &name);
        label(
            ui,
            center,
            if h >= 72. { cy + 10. } else { cy + 1. },
            1.,
            COOL,
            "OPEN",
        );
        return false;
    };
    let hero = HEROES[player.hero as usize];
    let tall = h > 78.;
    let footer = if tall { 33. } else { 26. };
    let ph = h - footer;
    let row = y + ph;
    if ph > 21. {
        let scale = ((w - 2.) / 144.).max(ph / 168.);
        let sw = (w - 2.) / scale;
        let sh = ph / scale;
        ui.image(
            [x + 1., y + 1., w - 2., ph],
            [
                player.hero as f32 * 144. + (144. - sw) * 0.5,
                (168. - sh) * 0.29,
                sw,
                sh,
            ],
            [255; 4],
        );
        for i in 0..6 {
            ui.rect(
                x + 1.,
                row - 11. + i as f32 * 2.,
                w - 2.,
                2.,
                [6, 11, 22, i * i * 7],
            );
        }
    }
    let mine = id == me;
    let badge = if s.siege && w >= 85. {
        format!("P{} {}", id + 1, ["WEST", "EAST"][seat & 1])
    } else {
        format!("P{}", id + 1)
    };
    if mine && w > width(&badge, 1.) + 41. {
        chip(ui, x + 10. + width(&badge, 1.) * 0.5, y + 5., col, &badge);
        ui.rect(x + w - 30., y + 5., 25., 13., BONE);
        label(ui, x + w - 18., y + 8., 1., DARK, "YOU");
    } else {
        let text = if mine {
            format!("P{} YOU", id + 1)
        } else {
            badge
        };
        chip(ui, center, y + 4., col, &text);
    }
    let (state, accent) = if hover {
        ("TEAM UP", GOLDEN)
    } else if id == 0 {
        ("HOST", GOLDEN)
    } else if player.ready {
        ("READY", CYAN)
    } else {
        ("PICKING", COOL)
    };
    ui.rect(
        x + 1.,
        row,
        w - 2.,
        footer - 1.,
        if player.ready {
            READY_FILL
        } else {
            [24, 35, 52, 255]
        },
    );
    label(
        ui,
        center,
        row + if tall { 5. } else { 3. },
        1.,
        BONE,
        hero.name(),
    );
    label(
        ui,
        center,
        y + h - if tall { 14. } else { 12. },
        1.,
        accent,
        state,
    );
    ui.frame(x, y, w, h, if hover || mine { BONE } else { col });
    ui.rect(x + 1., y + 1., w - 2., 2., col);
    if mine {
        ui.rect(x + 1., y + h - 3., w - 2., 2., BONE);
    }
    hover && input.click
}
pub(super) fn choose_hero(ui: &mut Ui, input: &UiInput, rect: [f32; 4], hero: Hero) -> Option<u8> {
    let [x, y, w, h] = rect;
    let step = ((w + 4.) / HEROES.len() as f32).floor().min(95.);
    let start = x + (w - HEROES.len() as f32 * step + 4.) * 0.5;
    let mut pick = None;
    for (i, &option) in HEROES.iter().enumerate() {
        let left = (start + i as f32 * step).round();
        let bw = step - 4.;
        let selected = option == hero;
        let hover = hot(input, [left, y, bw, h]);
        let c = if selected {
            GOLDEN
        } else if hover {
            BONE
        } else {
            EDGE
        };
        let active = selected || hover;
        ui.rect(
            left,
            y,
            bw,
            h,
            if selected { [55, 41, 29, 255] } else { DARK },
        );
        let d = (h - 4.).min(bw - 21.).min(40.);
        ui.image(
            [left + 2., y + 2., d, d],
            [i as f32 * 144., 232., 40., 40.],
            if active {
                [255; 4]
            } else {
                [198, 209, 221, 255]
            },
        );
        let tx = left + d + 2. + (bw - d - 2.) * 0.5;
        label(
            ui,
            tx,
            y + ((h - 7.) * 0.5).floor(),
            1.,
            if active { c } else { COOL },
            option.shortcut(),
        );
        ui.frame(left, y, bw, h, c);
        if selected {
            ui.rect(left + 1., y + h - 3., bw - 2., 2., GOLDEN);
        }
        if hover && input.click {
            pick = Some(i as u8);
        }
    }
    pick
}

impl Game {
    pub(in crate::roster::duel) fn lobby_ui(&mut self, ui: &mut Ui, input: &UiInput) {
        let r = self.room.as_mut().unwrap();
        let p = r.party.as_mut().unwrap();
        let [sw, sh] = ui.size;
        let center = (sw * 0.5).floor();
        if let Some(editor) = &mut p.edit {
            let w = (sw - 14.).min(392.);
            let h = (sh - 10.).min(199.);
            let [x, y] = panel(ui, w, h);
            label(ui, center, y + 16., 2., BONE, "JOIN LOBBY");
            label(
                ui,
                center,
                y + 39.,
                1.,
                COOL,
                "TYPE A CODE OR PASTE WITH CTRL V",
            );
            let box_w = (w - 28.).min(308.);
            let top = y + 57.;
            let bx = center - box_w * 0.5;
            ui.rect(
                bx,
                top,
                box_w,
                37.,
                if editor.selected { READY_FILL } else { DARK },
            );
            ui.frame(bx, top, box_w, 37., CYAN);
            let mut shown = editor.display();
            if shown.is_empty() {
                shown = crate::net::lobby::CODE_BLANK.into();
            }
            let color = if editor.value.is_empty() { EDGE } else { CYAN };
            label(ui, center, top + 12., 2., color, &shown);
            if editor.value.len() < crate::net::lobby::CODE_LEN {
                let left = if editor.value.is_empty() {
                    center - width(&shown, 2.) * 0.5
                } else {
                    center + width(&shown, 2.) * 0.5 + 3.
                };
                ui.rect(left, top + 10., 2., 17., BONE);
            }
            let hint = editor
                .warning
                .unwrap_or(if crate::net::lobby::CODE_LEN == 8 {
                    "8 CHARACTER PLAYGAMA CODE"
                } else {
                    "12 CHARACTERS  /  DASHES OPTIONAL"
                });
            label(
                ui,
                center,
                top + 47.,
                1.,
                if editor.warning.is_some() { ROSE } else { COOL },
                hint,
            );
            let dx = ((w - 20.) / 3.).floor();
            let by = y + h - 37.;
            if button(ui, input, center - dx, by, [dx - 5., 23.], COOL, "F9 BACK") {
                self.action = 3;
            }
            if button(ui, input, center, by, [dx - 5., 23.], CYAN, "F8 PASTE") {
                editor.clipboard();
            }
            if button(
                ui,
                input,
                center + dx,
                by,
                [dx - 5., 23.],
                GOLDEN,
                "ENTER JOIN",
            ) || input.accept
            {
                self.action = 5;
            }
            if h > 188. {
                ui.rect(x + 10., by - 17., w - 20., 1., EDGE);
            }
            return;
        }
        let Some(s) = p.roster else {
            let w = (sw - 14.).min(360.);
            let [_, y] = panel(ui, w, 142.);
            label(ui, center, y + 19., 1., GOLDEN, "PRIVATE LOBBY");
            let caption = r.error.unwrap_or(r.note);
            label(
                ui,
                center,
                y + 44.,
                if width(caption, 2.) < w - 16. { 2. } else { 1. },
                if r.error.is_some() { ROSE } else { BONE },
                caption,
            );
            label(
                ui,
                center,
                y + 73.,
                1.,
                COOL,
                if r.error.is_some() {
                    "CHECK CONNECTION AND TRY AGAIN"
                } else if p.id == 0 {
                    "CONTACTING RELAY"
                } else {
                    "LOOKING FOR THE HOST"
                },
            );
            let offset = if r.error.is_some() { 59. } else { 0. };
            if button(
                ui,
                input,
                center - offset,
                y + 99.,
                [108., 25.],
                COOL,
                "F9 BACK",
            ) {
                self.action = 3;
            }
            if r.error.is_some()
                && button(
                    ui,
                    input,
                    center + offset,
                    y + 99.,
                    [108., 25.],
                    GOLDEN,
                    "F7 RETRY",
                )
            {
                self.action = 1;
            }
            return;
        };
        let me = p.id;
        let host = me == 0;
        let mine = s.players[me].unwrap();
        let tiny = sw < 380. || sh < 246.;
        let compact = sw < 500. || sh < 311.;
        let w = (sw - if tiny { 8. } else { 24. }).min(616.);
        let h = (sh - if tiny { 8. } else { 18. }).min(429.);
        let [x, y] = panel(ui, w, h);
        let pad = if tiny { 6. } else { 12. };
        let l = x + pad;
        let inner = w - 2. * pad;
        let right = l + inner;
        let (header, bar, footer) = if tiny {
            (27., 20., 69.)
        } else if compact {
            (40., 24., 88.)
        } else {
            (52., 29., 113.)
        };
        let mode = match (s.four, s.siege) {
            (true, true) => "TWIN GATES  2V2",
            (true, false) => "ARENA  FFA",
            (false, true) => "TWIN GATES  1V1",
            (false, false) => "ARENA  1V1",
        };
        if !tiny {
            ui.text(
                l,
                y + 10.,
                1.,
                GOLDEN,
                &format!("PRIVATE LOBBY    {}/{}", s.count(), s.capacity()),
            );
        }
        let title_size = if compact { 1. } else { 2. };
        ui.text(l, y + if tiny { 12. } else { 24. }, title_size, BONE, mode);
        let copy_w = if tiny { 55. } else { 72. };
        let copy_y = y + if tiny {
            6.
        } else if compact {
            11.
        } else {
            18.
        };
        let copy = button(
            ui,
            input,
            right - copy_w * 0.5,
            copy_y,
            [copy_w, if tiny { 17. } else { 21. }],
            CYAN,
            "F7 COPY",
        );
        let code = r.invite.as_deref().unwrap_or(crate::net::lobby::CODE_BLANK);
        let code_size = if compact { 1. } else { 2. };
        let code_width = width(code, code_size).max(width("LOBBY CODE", 1.));
        let cx = right - copy_w - 10. - code_width;
        if !tiny {
            ui.text(cx, y + 10., 1., COOL, "LOBBY CODE");
        }
        ui.text(cx, y + if tiny { 12. } else { 24. }, code_size, CYAN, code);
        let by = y + header;
        let bh = bar - if tiny { 4. } else { 7. };
        let mut action = None;
        let mut warning = None;
        if host {
            let bw = if tiny { 64. } else { 80. };
            if button(ui, input, l + bw * 0.5, by, [bw, bh], GOLDEN, "TAB MAP") {
                action = Some(Action::Rules {
                    siege: !s.siege,
                    four: s.four,
                });
            }
            let two_ok = s.count() <= 2;
            if button(
                ui,
                input,
                l + bw * 1.5 + 5.,
                by,
                [bw, bh],
                if two_ok { CYAN } else { COOL },
                if s.four {
                    "SET 1V1"
                } else if s.siege {
                    "4 PLAYERS"
                } else {
                    "3-4 FFA"
                },
            ) {
                if two_ok {
                    action = Some(Action::Rules {
                        siege: s.siege,
                        four: !s.four,
                    });
                } else {
                    warning = Some("1V1 NEEDS TWO PLAYERS");
                }
            }
        } else {
            ui.text(
                l,
                by + (bh - 7.) * 0.5,
                1.,
                BONE,
                &format!("YOU ARE P{}   /   {}/{}", me + 1, s.count(), s.capacity()),
            );
        }
        let note = p
            .message
            .filter(|(_, when)| when.elapsed().as_secs_f32() < 2.5);
        let info = if tiny {
            format!("{}/{} IN LOBBY", s.count(), s.capacity())
        } else if let Some(route) = r.route {
            network_label(route).0
        } else if s.count() == 1 {
            "SHARE THE CODE".into()
        } else {
            format!(
                "{} OF {} READY",
                s.players.iter().flatten().filter(|m| m.ready).count(),
                if s.lineup_ready() {
                    s.count()
                } else {
                    s.capacity()
                }
            )
        };
        ui.text(
            right - width(&info, 1.),
            by + (bh - 7.) * 0.5,
            1.,
            COOL,
            &info,
        );
        let top = by + bar;
        let bottom = y + h - footer;
        let gap = if tiny { 4. } else { 8. };
        let n = s.capacity() as f32;
        let extra = if s.four && s.siege { gap } else { 0. };
        let card_w = ((inner - (n - 1.) * gap - extra) / n).floor().min(179.);
        let total = n * card_w + (n - 1.) * gap + extra;
        for index in 0..s.capacity() {
            let i = if s.four && s.siege {
                [0, 2, 1, 3][index]
            } else {
                index
            };
            let id = s.order()[i];
            let left = (center - total * 0.5
                + index as f32 * (card_w + gap)
                + if index >= 2 { extra } else { 0. })
            .round();
            if slot(ui, input, [left, top, card_w, bottom - top], s, id, me) {
                action = Some(Action::Partner(id as u8));
            }
        }
        let hint = if let Some((text, _)) = note {
            text
        } else if host && s.four && s.siege {
            if tiny {
                "CLICK TO PICK A TEAMMATE"
            } else {
                "CLICK AN EAST PLAYER TO TEAM UP"
            }
        } else if s.siege {
            "PUSH A LANE  /  BREAK THE ENEMY CORE"
        } else if s.four {
            if s.count() == 3 && host {
                "START WITH 3 OR WAIT FOR A FOURTH"
            } else {
                "3-4 PLAYERS  /  WIN TWO ROUNDS"
            }
        } else {
            "WIN TWO ROUNDS"
        };
        label(
            ui,
            center,
            bottom + if tiny { 4. } else { 8. },
            1.,
            if note.is_some() { CYAN } else { COOL },
            hint,
        );
        let pick_y = bottom
            + if tiny {
                15.
            } else if compact {
                21.
            } else {
                24.
            };
        let pick_h = if tiny {
            24.
        } else if compact {
            29.
        } else {
            38.
        };
        if let Some(id) = choose_hero(ui, input, [l, pick_y, inner, pick_h], r.hero) {
            action = Some(Action::Hero(id));
        }
        let height = if tiny {
            18.
        } else if compact {
            22.
        } else {
            27.
        };
        let foot = y + h - height - pad;
        let back_width = if tiny { 72. } else { 95. };
        if button(
            ui,
            input,
            l + back_width * 0.5,
            foot,
            [back_width, height],
            COOL,
            "F9 LEAVE",
        ) {
            self.action = 3;
        }
        let bw = if tiny { 116. } else { 154. };
        let (text, color) = if host {
            if s.can_start() {
                ("ENTER START", GOLDEN)
            } else if s.lineup_ready() {
                ("WAITING FOR READY", COOL)
            } else {
                ("WAITING FOR MORE", COOL)
            }
        } else if mine.ready {
            ("ENTER UNREADY", CYAN)
        } else {
            ("ENTER READY", GOLDEN)
        };
        let accept =
            button(ui, input, right - bw * 0.5, foot, [bw, height], color, text) || input.accept;
        // The extra shortcut must fit between the two lobby buttons,
        // including on a narrow browser canvas with a long hero name.
        let available = inner - back_width - bw;
        let full = format!("F1-F6 / 7    {}", r.hero.name());
        let details = if width(&full, 1.) + 12. <= available {
            &full
        } else {
            r.hero.name()
        };
        label(
            ui,
            l + back_width + available * 0.5,
            foot + ((height - 7.) * 0.5).floor(),
            1.,
            BONE,
            details,
        );
        if copy {
            self.action = 1;
        }
        if let Some(a) = action {
            r.signal(a);
        } else if let Some(text) = warning {
            r.alert(text);
        } else if accept {
            r.accept();
        }
    }
}
