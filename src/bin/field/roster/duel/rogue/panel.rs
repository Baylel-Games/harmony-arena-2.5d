//! Run screens. AFOR still owns its combat HUD and skill art. Layout is
//! anchored to 960x540, then fitted to the actual Susuki picture.
use super::paint::showcase;
use super::*;
use susuki::ui::{width, UiInput};
const NIGHT: Colour = [9, 14, 24, 255];
const PANEL: Colour = [17, 25, 37, 255];
const HAIR: Colour = [70, 80, 89, 255];
const BRASS: Colour = [255, 199, 112, 255];
const BONE: Colour = [251, 235, 203, 255];
const DIM: Colour = [168, 185, 194, 255];
const MINT: Colour = [105, 235, 199, 255];
const HOT: Colour = [255, 119, 90, 255];
const SNOW: Colour = [255, 255, 255, 255];
const HOTKEYS: [&str; 8] = ["LMB", "RMB", "C", "Q", "E", "R", "SHIFT", "SPACE"];
type Rect = [f32; 4];
fn rgba3([r, g, b]: Tint, alpha: u8) -> Colour {
    [r, g, b, alpha]
}
fn inside([x, y, w, h]: Rect, p: Option<V>) -> bool {
    p.is_some_and(|[a, b]| a >= x && a < x + w && b >= y && b < y + h)
}
fn label(ui: &mut Ui, x: f32, y: f32, s: f32, c: Colour, t: &str) {
    ui.label((x - width(t, s) * 0.5).round(), y, s, c, t);
}
fn plain(ui: &mut Ui, x: f32, y: f32, s: f32, c: Colour, t: &str) {
    ui.text((x - width(t, s) * 0.5).round(), y, s, c, t);
}
fn right(ui: &mut Ui, x: f32, y: f32, c: Colour, t: &str) {
    ui.text(x - width(t, 1.), y, 1., c, t);
}
pub(super) fn lines(text: &str, span: f32) -> Vec<String> {
    let mut out = vec![String::new()];
    for word in text.split_ascii_whitespace() {
        let line = out.last_mut().unwrap();
        if !line.is_empty() && width(&format!("{line} {word}"), 1.) > span {
            out.push(word.to_owned());
        } else {
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(word);
        }
    }
    out
}
fn upper(t: &str) -> String {
    t.to_ascii_uppercase()
}
fn timer(seconds: f32) -> String {
    let t = seconds as u32;
    format!("{:02}:{:02}", t / 60, t % 60)
}
fn gem(ui: &mut Ui, x: f32, y: f32, r: i32, c: Colour) {
    for i in -r..=r {
        let d = (r - i.abs()) as f32;
        ui.rect(x - d, y + i as f32, 2. * d + 1., 1., c);
    }
}
fn edge(ui: &mut Ui, [x, y, w, h]: Rect, c: Colour, len: f32) {
    for a in [0., 1.] {
        for b in [0., 1.] {
            let xx = x + a * (w - 1.);
            let yy = y + b * (h - 1.);
            ui.rect(xx - a * (len - 1.), yy, len, 1., c);
            ui.rect(xx, yy - b * (len - 1.), 1., len, c);
        }
    }
}
fn sigil(ui: &mut Ui, x: f32, y: f32, c: Colour) {
    ui.ring(x, y, 11., 1., c);
    ui.ring(x, y, 8., 1., c);
    gem(ui, x, y, 5, c);
    gem(ui, x, y, 2, NIGHT);
    for k in [-1., 1.] {
        ui.rect(x - 1., y + k * 12. - 1., 3., 3., c);
        ui.rect(x + k * 12. - 1., y - 1., 3., 3., c);
    }
}
fn ribbon(ui: &mut Ui, x: f32, y: f32, r: f32) {
    for s in [-1., 1.] {
        ui.rect(
            if s < 0. { x - r } else { x + 13. },
            y,
            r - 13.,
            1.,
            [129, 96, 60, 255],
        );
        gem(ui, x + s * (r + 3.), y, 2, BRASS);
    }
    gem(ui, x, y, 5, BRASS);
    gem(ui, x, y, 2, NIGHT);
}
// The art pass uses a 960-wide grid. Under 960x540 keep small captions
// at one physical pixel per font dot, both in the native HUD and in captures.
fn caption_scale(ui: &Ui) -> f32 {
    let pixels = (ui.size[0] / 960.).min(ui.size[1] / 540.) * ui.px;
    if pixels > 0. {
        (1. / pixels).clamp(1., 1.5)
    } else {
        1.
    }
}
fn button(ui: &mut Ui, b: Rect, t: &str, sel: bool, hot: bool) {
    let [x, y, w, h] = b;
    let light = if hot { BONE } else { BRASS };
    ui.rect(x, y + 3., w, h, [3, 7, 10, 205]);
    ui.rect(x, y, w, h, if sel { light } else { PANEL });
    ui.frame(
        x + 2.,
        y + 2.,
        w - 4.,
        h - 4.,
        if sel { [155, 105, 58, 255] } else { HAIR },
    );
    edge(ui, b, light, 8.);
    let small = caption_scale(ui);
    let s = if width(t, 2.) < w - 22. && h >= 32. {
        2.
    } else if width(t, small) < w - 8. {
        small
    } else {
        1.
    };
    let ink = if sel { NIGHT } else { BONE };
    plain(ui, x + w * 0.5, y + (h - 7. * s) * 0.5, s, ink, t);
    if width(t, s) < w - 44. && sel {
        gem(ui, x + 13., y + h * 0.5, 2, ink);
        gem(ui, x + w - 14., y + h * 0.5, 2, ink);
    }
}
fn title(ui: &mut Ui, x: f32, y: f32) {
    const WORD: [[u8; 9]; 4] = [
        [0x1c, 0x3e, 0x77, 0x63, 0x7f, 0x7f, 0x63, 0x63, 0x63],
        [0x7f, 0x7f, 0x60, 0x60, 0x7c, 0x7c, 0x60, 0x60, 0x60],
        [0x3e, 0x7f, 0x63, 0x63, 0x63, 0x63, 0x63, 0x7f, 0x3e],
        [0x7e, 0x7f, 0x63, 0x63, 0x7e, 0x7c, 0x66, 0x63, 0x63],
    ];
    for (n, rows) in WORD.iter().enumerate() {
        for j in 0..9 {
            let color = if j < 2 {
                BONE
            } else if j < 6 {
                BRASS
            } else {
                [230, 149, 76, 255]
            };
            for i in 0..7 {
                if rows[j] & (64 >> i) == 0 {
                    continue;
                }
                let at = x + (n * 8 + i) as f32 * 6. + (8 - j) as f32;
                ui.rect(at, y + j as f32 * 5., 6., 8., [113, 61, 46, 255]);
                ui.rect(at, y + j as f32 * 5., 6., 5., color);
            }
        }
    }
    ui.text(x + 214., y + 8., 3., BONE, "ROGUELIKE");
    ui.text(x + 216., y + 38., 1., MINT, "E C H O   L E G I O N");
}
fn portrait_box(i: usize) -> Rect {
    [
        46. + 94. * (i % 5) as f32,
        151. + 140. * (i / 5) as f32,
        86.,
        126.,
    ]
}
const BOOK: Rect = [141., 476., 125., 27.];
const START: Rect = [612., 449., 230., 43.];
const QUIT: Rect = [43., 476., 86., 27.];
fn draw_portrait(ui: &mut Ui, i: usize, picked: bool, hot: bool) {
    let h = ROSTER[i];
    let [x, y, w, height] = portrait_box(i);
    let y = y - if picked { 4. } else { 0. };
    let accent = rgba3(h.color(), 255);
    let frame = if picked {
        BRASS
    } else if hot {
        BONE
    } else {
        HAIR
    };
    ui.rect(
        x,
        y,
        w,
        height,
        if picked { BRASS } else { [22, 33, 45, 255] },
    );
    ui.frame(x, y, w, height, frame);
    ui.image(
        [x + 2., y + 2., w - 4., 97.],
        [h as u8 as f32 * 144., 0., 144., 168.],
        if hot || picked {
            SNOW
        } else {
            [222, 225, 230, 255]
        },
    );
    ui.rect(
        x + 2.,
        y + 98.,
        w - 4.,
        2.,
        if picked { BONE } else { accent },
    );
    ui.rect(x + 3., y + 3., 16., 16., NIGHT);
    plain(
        ui,
        x + 11.,
        y + 7.,
        1.,
        if picked { BRASS } else { BONE },
        KEYS[i],
    );
    plain(
        ui,
        x + w * 0.5,
        y + 109.,
        1.,
        if picked { NIGHT } else { BONE },
        h.name(),
    );
    if picked {
        ui.frame(x - 2., y - 2., w + 4., height + 4., BRASS);
        edge(ui, [x - 4., y - 4., w + 8., height + 8.], BONE, 12.);
        gem(ui, x + w * 0.5, y - 3., 5, BRASS);
        gem(ui, x + w * 0.5, y - 3., 2, NIGHT);
    }
}
impl Run {
    fn select_panel(&mut self, ui: &mut Ui, k: &UiInput) {
        let old = self.roster_idx;
        if k.left {
            self.roster_idx = (old + 9) % 10;
        }
        if k.right {
            self.roster_idx = (old + 1) % 10;
        }
        if k.up || k.down {
            self.roster_idx = (old + 5) % 10;
        }
        if k.click {
            for i in 0..10 {
                if inside(portrait_box(i), k.pointer) {
                    self.roster_idx = i;
                }
            }
        }
        if old != self.roster_idx {
            self.sound_at(Cue::Nock, HOME, 0.21, 1.4);
        }
        let hero = self.hero();
        let accent = rgba3(hero.color(), 255);
        ui.rect(0., 0., 475., 540., [11, 16, 26, 249]);
        ui.fade([475., 0., 140., 540.], [11, 16, 26, 249], 1., 0., false);
        ui.fade([520., 0., 440., 126.], NIGHT, 0.9, 0., true);
        ui.fade([490., 320., 470., 220.], NIGHT, 0., 1., true);
        ui.rect(0., 0., 960., 4., [144, 98, 57, 255]);
        ui.rect(0., 536., 960., 4., [144, 98, 57, 255]);
        title(ui, 44., 36.);
        ui.text(46., 111., 2., BONE, "CHOOSE YOUR HERO");
        ui.rect(250., 118., 255., 1., HAIR);
        gem(ui, 506., 118., 3, BRASS);
        for i in 0..10 {
            draw_portrait(
                ui,
                i,
                i == self.roster_idx,
                inside(portrait_box(i), k.pointer),
            );
        }
        ui.text(46., 438., 1., DIM, "USE THE MOUSE OR ARROW KEYS");
        right(ui, 505., 438., BRASS, "1 - 9   /   B");
        ui.rect(46., 459., 459., 1., HAIR);
        button(
            ui,
            QUIT,
            "QUIT",
            inside(QUIT, k.pointer),
            inside(QUIT, k.pointer),
        );
        button(
            ui,
            BOOK,
            "BESTIARY",
            inside(BOOK, k.pointer),
            inside(BOOK, k.pointer),
        );
        if let Some(i) = self.start_room {
            let switch = [284., 476., 179., 27.];
            let hot = inside(switch, k.pointer);
            button(ui, switch, "ROOM SELECT", hot, hot);
            if k.click && hot {
                self.intent = Some(Action::Visit(i));
            }
        } else {
            right(ui, 505., 485., DIM, "05  BELL DANCER    /    10  KNELL");
        }
        if k.click && inside(BOOK, k.pointer) {
            self.transition(Screen::Gallery);
        }
        let (role, first, second) = BIOS[self.roster_idx];
        let x = 727.;
        plain(
            ui,
            x,
            30.,
            1.,
            BRASS,
            &format!("I    /    {}", self.environment.name()),
        );
        label(ui, x, 54., 3., BONE, hero.name());
        label(
            ui,
            x,
            89.,
            1.,
            accent,
            &format!("{}   /   {} HP", upper(role), hero.hp() as u32),
        );
        label(ui, x, 368., 1., BONE, first);
        label(ui, x, 382., 1., BONE, second);
        let slots = hero.slots();
        for (i, &id) in slots.iter().enumerate() {
            let a = x + (i as f32 - (slots.len() - 1) as f32 * 0.5) * 37.;
            let b = [a - 16., 400., 32., 32.];
            let hovered = inside(b, k.pointer);
            ui.rect(a - 16., 400., 32., 32., NIGHT);
            ui.frame(a - 16., 400., 32., 32., if hovered { BRASS } else { HAIR });
            hero.mark(ui, id, a - 14., 402., 28., accent);
            if hovered {
                let note = format!(
                    "{}   {}    /    {}",
                    HOTKEYS[id],
                    hero.moves()[id],
                    SKILL_HELP[self.roster_idx][id]
                );
                let at = (width(&note, 1.) + 22.).max(306.);
                let center = x.min(949. - at * 0.5);
                ui.rect(center - at * 0.5, 362., at, 32., NIGHT);
                plain(ui, center, 374., 1., BONE, &note);
            }
        }
        let hot = inside(START, k.pointer);
        let start_label = self.start_room.map_or_else(
            || "START RUN".to_owned(),
            |i| format!("PLAY ROOM {:02}", i + 1),
        );
        button(ui, START, &start_label, true, hot);
        plain(ui, x, 507., 1., DIM, "ENTER");
        if k.accept || k.click && hot {
            self.intent = Some(Action::Begin);
        }
        if k.click && inside(QUIT, k.pointer) {
            self.quit = true;
        }
    }
    fn offers_panel(&mut self, ui: &mut Ui, k: &UiInput) {
        ui.rect(0., 0., 960., 540., [6, 10, 19, 225]);
        ribbon(ui, 480., 43., 155.);
        plain(
            ui,
            480.,
            66.,
            1.,
            MINT,
            &format!(
                "ROOM {:02} CLEARED   /   {}",
                self.stage + 1,
                upper(self.room().title)
            ),
        );
        let special = self.offers.iter().any(|r| matches!(r, Reward::Special(_)));
        plain(
            ui,
            480.,
            91.,
            3.,
            if special { BRASS } else { BONE },
            self.offer_title(),
        );
        plain(
            ui,
            480.,
            128.,
            1.,
            DIM,
            &format!(
                "{}     {} / {} HP     /     {} KILLS",
                self.hero().name(),
                self.f.roster.a.hp.ceil(),
                self.max_hp().ceil(),
                self.kills
            ),
        );
        if k.left {
            self.choice = (self.choice + 2) % 3;
        }
        if k.right {
            self.choice = (self.choice + 1) % 3;
        }
        let hero = self.hero();
        let planning = self.stage < road::DANCER;
        let over = (0..3).find(|&i| inside([101. + 257. * i as f32, 157., 244., 249.], k.pointer));
        if let Some(i) = over.filter(|_| k.moved || k.click) {
            self.choice = i;
        }
        for (i, &reward) in self.offers.iter().enumerate() {
            let x = 101. + 257. * i as f32;
            let mid = x + 122.;
            let hot = over == Some(i);
            let picked = self.choice == i;
            let y = if picked { 157. } else { 166. };
            let (title, badge, c) = match reward {
                Reward::Echo(g) => (
                    g.info().0,
                    if g == Gift::Feast {
                        "INSTANT".to_owned()
                    } else {
                        format!("ECHO  /  LV {}", self.build.echoes[g as usize] + 1)
                    },
                    g.info().3,
                ),
                Reward::Rank(s) => (
                    hero.moves()[s],
                    format!(
                        "{}  /  RANK {}",
                        HOTKEYS[s],
                        if self.build.skills.rank[s] == 0 {
                            "I"
                        } else {
                            "II"
                        }
                    ),
                    [102, 234, 201],
                ),
                Reward::Special(s) => (
                    hero.upgrade(s).name,
                    format!("{}  /  SPECIAL", HOTKEYS[s]),
                    [255, 198, 103],
                ),
            };
            let ink = rgba3(c, 255);
            ui.rect(x + 3., y + 5., 244., 240., NIGHT);
            ui.rect(x, y, 244., 240., PANEL);
            ui.fade(
                [x + 1., y + 1., 242., 156.],
                rgba3(c, if picked { 51 } else { 25 }),
                1.,
                0.,
                true,
            );
            ui.frame(x, y, 244., 240., if picked { ink } else { HAIR });
            edge(
                ui,
                [x - 2., y - 2., 248., 244.],
                if picked { BONE } else { HAIR },
                14.,
            );
            ui.rect(x + 11., y + 11., 20., 20., if picked { ink } else { NIGHT });
            plain(
                ui,
                x + 21.,
                y + 17.,
                1.,
                if picked { NIGHT } else { BONE },
                KEYS[i],
            );
            right(ui, x + 230., y + 17., ink, &badge);
            let cy = y + 67.;
            ui.ring(mid, cy, 34., 1., rgba3(c, 148));
            ui.disc(mid, cy, 30., NIGHT);
            ui.ring(mid, cy, 30., 1., ink);
            for j in 0..4 {
                let [a, b] = offset([mid, cy], polar(self.clock * 0.54 + tau_step(j, 4)), 34.);
                gem(ui, a, b, 2, ink);
            }
            if let Reward::Echo(g) = reward {
                gift_icon(ui, mid, cy, g, ink, 3.);
            } else if let Reward::Rank(s) | Reward::Special(s) = reward {
                hero.mark(ui, s, mid - 20., cy - 20., 40., ink);
            }
            let title = upper(title);
            let scale = if width(&title, 2.) > 226. { 1. } else { 2. };
            plain(ui, mid, y + 119. + (2. - scale) * 3., scale, ink, &title);
            match reward {
                Reward::Echo(g) => {
                    let (_, a, b, _) = g.info();
                    plain(ui, mid, y + 160., 1., BONE, a);
                    plain(ui, mid, y + 175., 1., BONE, b);
                }
                Reward::Rank(s) => {
                    let up = hero.upgrade(s);
                    let n = self.build.skills.rank[s];
                    plain(ui, mid, y + 151., 1., BONE, up.stat);
                    plain(ui, mid, y + 172., 2., SNOW, &up.delta(n));
                    if planning {
                        plain(
                            ui,
                            mid,
                            y + 202.,
                            1.,
                            if picked { BRASS } else { DIM },
                            &format!("ROOM 5  /  {}", upper(up.name)),
                        );
                    } else if self.build.skills.has(s) {
                        plain(
                            ui,
                            mid,
                            y + 202.,
                            1.,
                            BRASS,
                            &format!("ACTIVE  /  {}", upper(up.name)),
                        );
                    }
                }
                Reward::Special(s) => {
                    let up = hero.upgrade(s);
                    plain(ui, mid, y + 146., 1., MINT, hero.moves()[s]);
                    for (n, line) in lines(up.effect, 220.).iter().enumerate() {
                        plain(ui, mid, y + 165. + n as f32 * 12., 1., BONE, line);
                    }
                }
            }
            if picked {
                gem(ui, mid, y + 225., 4, BRASS);
            }
            if hot && k.click && self.time > 0.16 {
                self.intent = Some(Action::Take(i));
            }
        }
        if k.accept && self.time > 0.16 {
            self.intent = Some(Action::Take(self.choice));
        }
        plain(
            ui,
            480.,
            420.,
            1.,
            DIM,
            if special {
                "1, 2, 3  OR  CLICK    /    HOLD TAB FOR BUILD    /    ONLY CHANCE TO TAKE A SPECIAL"
            } else {
                "1, 2, 3  OR  CLICK    /    HOLD TAB TO SEE YOUR BUILD"
            },
        );
        if planning {
            if let Reward::Rank(slot) = self.offers[self.choice] {
                let up = hero.upgrade(slot);
                plain(
                    ui,
                    480.,
                    442.,
                    1.,
                    BRASS,
                    &format!(
                        "POSSIBLE SPECIAL   /   {}   /   {}",
                        upper(up.name),
                        up.effect
                    ),
                );
            } else {
                plain(
                    ui,
                    480.,
                    442.,
                    1.,
                    DIM,
                    "Only upgraded skills can receive a special after Room 5.",
                );
            }
        }
        let offset = if planning { 20. } else { 0. };
        let next = &ROOMS[self.stage + 1];
        plain(
            ui,
            480.,
            451. + offset,
            2.,
            BRASS,
            &format!("NEXT    {:02}   {}", self.stage + 2, upper(next.title)),
        );
        plain(ui, 480., 482. + offset, 1., BONE, next.hint);
    }
    fn result_panel(&mut self, ui: &mut Ui, k: &UiInput) {
        let win = self.state == Screen::Victory;
        let ink = if win { MINT } else { HOT };
        ui.rect(0., 0., 960., 540., [5, 9, 16, 219]);
        ribbon(ui, 480., 61., 178.);
        plain(ui, 480., 89., 1., BRASS, "E C H O   L E G I O N");
        plain(
            ui,
            480.,
            125.,
            4.,
            ink,
            if win {
                "THE BELL FALLS SILENT"
            } else {
                "RUN OVER"
            },
        );
        let line = if win {
            match self.start_room.unwrap_or(0) {
                0 if self.environment == Environment::Grove => {
                    "The grove is quiet. You cleared all ten rooms.".to_owned()
                }
                0 => "The Old Road is open. You cleared all ten rooms.".to_owned(),
                road::KNELL if self.environment == Environment::Grove => {
                    "You defeated Knell in the High Belfry.".to_owned()
                }
                road::KNELL => "You defeated Knell in the Cathedral of Chains.".to_owned(),
                first => format!(
                    "You cleared rooms {:02} to 10 and defeated Knell.",
                    first + 1
                ),
            }
        } else {
            format!("Room {:02}   /   {}", self.stage + 1, self.room().title)
        };
        plain(ui, 480., 175., 1., BONE, &line);
        let stats = [
            ("HERO", self.hero().name().into()),
            ("ROOM", format!("{:02} / 10", self.stage + 1)),
            ("TIME", timer(self.elapsed)),
            ("KILLS", self.kills.to_string()),
            ("GLOBES", self.collected.to_string()),
        ];
        for (i, (k, v)) in stats.iter().enumerate() {
            let x = 183. + i as f32 * 149.;
            plain(ui, x, 233., 1., DIM, k);
            plain(ui, x, 258., 2., BONE, v);
        }
        self.relics(ui, 480., 314.);
        if k.left || k.right || k.up || k.down {
            self.choice = 1 - self.choice;
        }
        for i in 0..2 {
            let area = [247. + 239. * i as f32, 378., 225., 42.];
            let hot = inside(area, k.pointer);
            if hot && (k.moved || k.click) {
                self.choice = i;
            }
            button(
                ui,
                area,
                if i == 0 { "PLAY AGAIN" } else { "CHOOSE HERO" },
                self.choice == i,
                hot,
            );
            if self.time > 0.29 && (k.accept && self.choice == i || hot && k.click) {
                self.intent = Some(if i == 0 { Action::Begin } else { Action::Menu });
            }
        }
        plain(
            ui,
            480.,
            459.,
            1.,
            DIM,
            "ENTER   SELECT     /     HOLD TAB   BUILD     /     ESC   HEROES",
        );
    }
    fn pause_panel(&mut self, ui: &mut Ui, k: &UiInput) {
        ui.rect(0., 0., 960., 540., [6, 10, 18, 221]);
        ribbon(ui, 480., 58., 182.);
        plain(
            ui,
            480.,
            89.,
            3.,
            BONE,
            if self.state == Screen::Select {
                "AFOR ROGUELIKE"
            } else {
                "PAUSED"
            },
        );
        if self.state != Screen::Select {
            self.relics(ui, 480., 145.);
            plain(
                ui,
                480.,
                177.,
                1.,
                BRASS,
                &format!(
                    "{}    /    {:02}    /    {}    /    {}",
                    self.hero().name(),
                    self.stage + 1,
                    self.room().title,
                    timer(self.elapsed)
                ),
            );
        }
        let items: &[&str] = if self.state == Screen::Select {
            &["BACK", "QUIT GAME"]
        } else if self.start_room.is_some() {
            &[
                "RESUME",
                "RESTART RUN",
                "CHOOSE HERO",
                "ROOM SELECT",
                "QUIT GAME",
            ]
        } else {
            &["RESUME", "RESTART RUN", "CHOOSE HERO", "QUIT GAME"]
        };
        if k.up {
            self.pause_idx = (self.pause_idx + items.len() - 1) % items.len();
        }
        if k.down {
            self.pause_idx = (self.pause_idx + 1) % items.len();
        }
        let item = |i: usize| {
            [
                345.,
                208. + i as f32 * if items.len() > 4 { 44. } else { 48. },
                270.,
                38.,
            ]
        };
        for (i, &name) in items.iter().enumerate() {
            let b = item(i);
            let hot = inside(b, k.pointer);
            if hot && (k.moved || k.click) {
                self.pause_idx = i;
            }
            button(ui, b, name, i == self.pause_idx, hot);
        }
        plain(
            ui,
            480.,
            439.,
            1.,
            DIM,
            "WASD   MOVE      MOUSE   AIM      LMB / RMB   ATTACK",
        );
        plain(
            ui,
            480.,
            459.,
            1.,
            DIM,
            "C  Q  E  R   SKILLS      SHIFT   DASH      SPACE   JUMP      G   DRINK",
        );
        plain(
            ui,
            480.,
            479.,
            1.,
            MINT,
            "HOLD TAB   RUN DETAILS      M   TOGGLE SOUND      ESC   BACK",
        );
        let i = self.pause_idx;
        if k.accept || k.click && inside(item(i), k.pointer) {
            self.blocked = true;
            if i == 0 {
                self.pause = false;
            } else if i + 1 == items.len() {
                self.quit = true;
            } else {
                self.intent = Some(match i {
                    1 => Action::Begin,
                    3 => Action::Visit(self.start_room.unwrap_or(0)),
                    _ => Action::Menu,
                });
            }
        }
    }
    fn relics(&self, ui: &mut Ui, x: f32, y: f32) {
        let total = self
            .build
            .echoes
            .iter()
            .chain(&self.build.skills.rank)
            .filter(|v| **v > 0)
            .count();
        let mut start = x - (total as f32 - 1.) * 22.;
        for (slot, &rank) in self.build.skills.rank.iter().enumerate() {
            if rank == 0 {
                continue;
            }
            let ink = if self.build.skills.has(slot) {
                BRASS
            } else {
                MINT
            };
            ui.disc(start, y, 15., PANEL);
            ui.ring(start, y, 15., 1., ink);
            self.hero().mark(ui, slot, start - 10., y - 10., 20., ink);
            label(ui, start + 12., y + 8., 1., BONE, &rank.to_string());
            start += 44.;
        }
        for (i, &g) in GIFTS.iter().enumerate() {
            let n = self.build.echoes[i];
            if n == 0 {
                continue;
            }
            let col = rgba3(g.info().3, 255);
            ui.disc(start, y, 15., PANEL);
            ui.ring(start, y, 15., 1., col);
            gift_icon(ui, start, y, g, col, 1.);
            if n > 1 {
                label(ui, start + 12., y + 8., 1., BONE, &n.to_string());
            }
            start += 44.;
        }
    }
    fn details(&self, ui: &mut Ui) {
        ui.rect(0., 0., 960., 540., [5, 10, 17, 178]);
        ui.rect(105., 82., 750., 377., [15, 21, 32, 247]);
        ui.frame(105., 82., 750., 377., HAIR);
        edge(ui, [102., 79., 756., 383.], BRASS, 16.);
        plain(
            ui,
            480.,
            107.,
            2.,
            BONE,
            &format!("{:02}   /   {}", self.stage + 1, upper(self.room().title)),
        );
        let hint = match self.state {
            Screen::Offer => "Release Tab to return to the cards.",
            Screen::Victory | Screen::Defeat => "Release Tab to return to your results.",
            _ => self.room().hint,
        };
        plain(ui, 480., 140., 1., MINT, hint);
        let hero = self.hero();
        let build = self.build.skills;
        for (i, &id) in hero.slots().iter().enumerate() {
            let y = 171. + i as f32 * 32.;
            let n = build.rank[id];
            let ink = if build.has(id) {
                BRASS
            } else if n > 0 {
                MINT
            } else {
                rgba3(hero.color(), 255)
            };
            hero.mark(ui, id, 121., y - 3., 22., ink);
            ui.text(151., y, 1., BRASS, HOTKEYS[id]);
            ui.text(195., y, 1., ink, hero.moves()[id]);
            if n > 0 {
                right(ui, 323., y, MINT, if n == 2 { "II" } else { "I" });
                let up = hero.upgrade(id);
                ui.text(334., y, 1., BONE, up.stat);
                right(ui, 631., y, ink, &up.format(n));
                ui.text(195., y + 12., 1., DIM, SKILL_HELP[self.roster_idx][id]);
            } else {
                ui.text(334., y, 1., BONE, SKILL_HELP[self.roster_idx][id]);
            }
        }
        ui.rect(650., 166., 1., 250., HAIR);
        let mut y = 174.;
        if let Some(slot) = build.special {
            let up = hero.upgrade(slot);
            ui.text(667., y, 1., BRASS, &upper(up.name));
            y += 16.;
            for line in lines(up.effect, 176.) {
                ui.text(667., y, 1., BONE, &line);
                y += 12.;
            }
            y += 9.;
        } else if self.stage <= road::DANCER
            && !matches!(self.state, Screen::Victory | Screen::Defeat)
        {
            ui.text(667., y, 1., BRASS, "ROOM 5 SPECIALS");
            y += 18.;
            if build.rank.iter().all(|&n| n == 0) {
                ui.text(667., y, 1., DIM, "Upgrade a skill to make");
                ui.text(667., y + 12., 1., DIM, "its special available.");
                y += 24.;
            }
            for (slot, &rank) in build.rank.iter().enumerate() {
                if rank > 0 {
                    ui.text(667., y, 1., MINT, HOTKEYS[slot]);
                    ui.text(710., y, 1., BONE, hero.upgrade(slot).name);
                    y += 15.;
                }
            }
            y += 10.;
        }
        ui.text(667., y, 1., BRASS, "ECHOES");
        y += 20.;
        let first = y;
        for (i, &g) in GIFTS.iter().enumerate() {
            if self.build.echoes[i] == 0 {
                continue;
            }
            let (name, _, _, tint) = g.info();
            let c = rgba3(tint, 255);
            gift_icon(ui, 680., y, g, c, 1.);
            ui.text(699., y - 3., 1., c, name);
            right(
                ui,
                826.,
                y - 3.,
                BONE,
                &format!("x{}", self.build.echoes[i]),
            );
            y += 18.;
        }
        if y == first {
            ui.text(667., y, 1., DIM, "No echoes yet.");
        }
        plain(
            ui,
            480.,
            433.,
            1.,
            DIM,
            "EVERY 10 KILLS   +10% HP GLOBE     /     AFTER THE BELL DANCER   FULL HEAL AT THE FOUNTAIN",
        );
    }
    fn overhead(&self, ui: &mut Ui) {
        let s = susuki::scene::SLICE_THICK;
        let [w, h] = ui.size;
        if self.state == Screen::Gallery {
            // Keep both rows above the guide panel on small capture surfaces.
            let unit = (w / 960.).min(h / 540.);
            let name_scale = if unit < 0.8 { 1. } else { 2. };
            for (i, k) in BESTIARY.into_iter().enumerate() {
                let [x, y] = ui.over(showcase(i), 0.);
                label(
                    ui,
                    x,
                    y + 34. * unit,
                    name_scale,
                    rgba3(k.tint(), 255),
                    k.name(),
                );
                let note = match k {
                    Dancer => "MINIBOSS".to_owned(),
                    Bell => "FINAL BOSS".to_owned(),
                    _ => upper(GUIDEBOOK[i].move_name),
                };
                label(ui, x, y + 55. * unit, 1., BONE, &note);
            }
            return;
        }
        let crossing = road::get(self.stage).is_some();
        if crossing && matches!(self.state, Screen::Fight | Screen::Clear) {
            let [x, y] = ui.over(self.f.position, (self.f.roster.height() + 104.) / s);
            for (shift, col) in [(1., NIGHT), (0., MINT)] {
                ui.line([x - 5., y + shift], [x, y + 3. + shift], 2., col);
                ui.line([x, y + 3. + shift], [x + 5., y + shift], 2., col);
            }
        }
        for (i, m) in self.monsters.iter().enumerate() {
            if !m.targetable() {
                continue;
            }
            let col = rgba3(m.kind.tint(), 255);
            let z = self.f.roster.a.foes[i].z + m.lift();
            let [xx, yy] = ui.over(m.body(), 0.);
            let [x, mut y] = ui.over(m.body(), (m.kind.height() + 11. + z) / s);
            if crossing {
                // Keep overheads legible when a monster walks behind the
                // portrait, the wave counter or the room panel.
                let under_panel = x < w * 0.215 || x > w * 0.75 || (x - w * 0.5).abs() < w * 0.10;
                let top = if under_panel { h * 0.112 } else { 0. };
                if y < top + 16. {
                    y = if yy > top + 12. { yy + 17. } else { top + 18. };
                }
            }
            if xx < 12. || xx > w - 12. || yy < 18. || yy > h - 44. {
                let [a, b] = [xx.clamp(18., w - 18.), yy.clamp(78., h - 62.)];
                gem(ui, a, b, 7, NIGHT);
                gem(ui, a, b, 5, col);
                gem(ui, a, b, 2, NIGHT);
                continue;
            }
            let chosen = self.hover == Some(i);
            let active = m.cast.is_some();
            let mut top = y;
            if !m.kind.boss() {
                let ww = if m.elite { 52. } else { 40. };
                if chosen {
                    ui.frame(x - ww * 0.5 - 2., y - 2., ww + 4., 9., BONE);
                }
                ui.bar(
                    x - ww * 0.5,
                    y,
                    ww,
                    5.,
                    m.hp / m.cap,
                    if m.hit > 0.10 {
                        SNOW
                    } else if m.elite {
                        BRASS
                    } else {
                        HOT
                    },
                    NIGHT,
                );
                if m.elite {
                    ui.rect(x - 4., y - 6., 9., 3., BRASS);
                    for i in [-4., 0., 4.] {
                        ui.rect(x + i - 1., y - 9., 2., 4., BRASS);
                    }
                    top -= 8.;
                }
                if chosen || self.round_time < 2.1 {
                    label(ui, x, top - 12., 1., BONE, m.kind.name());
                    top -= 10.;
                }
            }
            if self.f.roster.a.foes[i].freeze > 0. {
                label(ui, x, top - 12., 1., MINT, "FROZEN");
            } else if m.stagger > 0.3 && !m.kind.boss() {
                label(ui, x, top - 12., 1., BRASS, "STUNNED");
            }
            if m.kind == Bell && !m.broken && m.cast.is_some_and(|c| c.act == Seal) {
                let [a, b] = ui.over(m.link, 0.);
                label(ui, a, b + 22., 1., BRASS, "GOLD LINK");
                gem(ui, a, b, 5, NIGHT);
                gem(ui, a, b, 3, BRASS);
            }
            if active && m.kind == Keeper && m.cast.is_some_and(|c| c.act == Kindle) {
                label(ui, x, top - 13., 1., BRASS, "REVIVING");
            }
            if let Some(c) = m.cast.filter(|c| c.act == Seal) {
                let [a, b] = ui.over(c.from, 0.);
                label(ui, a, b - 5., 2., BRASS, "A");
                if c.age >= 1.2 {
                    if dist(c.from, c.to) > 48. {
                        let [a, b] = ui.over(c.to, 0.);
                        label(ui, a, b - 5., 2., BRASS, "B");
                    } else {
                        label(ui, a, b + 13., 1., BONE, "A + B");
                    }
                }
            }
        }
        for pop in &self.pops {
            let [x, y] = ui.over(pop.p, (pop.z + (1. - pop.ttl / 0.8) * 38.) / s);
            let size = if pop.text.chars().count() > 5 { 1. } else { 2. };
            label(
                ui,
                x,
                y - 23.,
                size,
                rgba3(pop.col, (255. * sat(pop.ttl * 4.)) as u8),
                &pop.text,
            );
        }
        if self.state == Screen::Spring {
            let close = dist(WELL, self.f.position) < 108.;
            let [x, y] = ui.over(WELL, 98. / s);
            label(ui, x, y, 1., MINT, "HEALING FOUNTAIN");
            if close {
                label(ui, x, y - 21., 2., BONE, "G   DRINK");
            }
        }
    }
    fn landing_panel(&mut self, ui: &mut Ui, k: &UiInput) {
        let small = caption_scale(ui);
        let panel = [16., 16., 278., 61.];
        ui.rect(panel[0], panel[1], panel[2], panel[3], [7, 14, 25, 231]);
        edge(ui, panel, BRASS, 11.);
        sigil(ui, 43., 46., BRASS);
        let map = road::get(self.stage).unwrap();
        ui.text(
            68.,
            29.,
            small,
            MINT,
            &format!(
                "{}   /   {:02}",
                self.environment.chapter(self.stage),
                self.stage + 1
            ),
        );
        ui.text(68., 48., 2., BONE, &upper(self.room().title));
        ui.rect(715., 16., 229., 94., [7, 14, 25, 231]);
        edge(ui, [715., 16., 229., 94.], BRASS, 11.);
        plain(ui, 829., 24., small, MINT, "ROOMS  1-9  /  0 FOR 10");
        for i in 0..road::COUNT {
            let b = [
                725. + (i % 5) as f32 * 43.,
                39. + (i / 5) as f32 * 33.,
                37.,
                28.,
            ];
            let hot = inside(b, k.pointer);
            button(ui, b, &format!("{:02}", i + 1), self.stage == i, hot);
            if k.click && hot {
                self.intent = Some(Action::Visit(i));
            }
        }
        ui.fade([0., 362., 960., 76.], NIGHT, 0., 0.79, true);
        ui.fade([0., 438., 960., 102.], NIGHT, 0.79, 0.96, true);
        label(
            ui,
            480.,
            408.,
            2.,
            BRASS,
            &upper(self.environment.place(map)),
        );
        label(ui, 480., 435., small, BONE, self.room().hint);
        let play = [289., 461., 211., 43.];
        let picker = [511., 461., 160., 43.];
        button(
            ui,
            play,
            &format!("PLAY AS {}", self.hero().name()),
            true,
            inside(play, k.pointer),
        );
        button(ui, picker, "CHOOSE HERO", false, inside(picker, k.pointer));
        label(
            ui,
            play[0] + play[2] * 0.5,
            516.,
            small,
            BONE,
            "ENTER   OR   WASD",
        );
        label(ui, picker[0] + picker[2] * 0.5, 516., small, DIM, "ESC");
        if k.accept || k.click && inside(play, k.pointer) {
            self.intent = Some(Action::Begin);
        } else if k.click && inside(picker, k.pointer) {
            self.intent = Some(Action::Menu);
        }
    }
    fn road_map(&self, ui: &mut Ui, map: &road::Layout) {
        if self.overview {
            right(ui, 943., 495., MINT, "F   FOLLOW");
            return;
        }
        // A north-up plan with a clipped camera frame. The room surface
        // is static, only the markers move.
        use std::sync::OnceLock;
        static STRIPS: [OnceLock<Vec<Rect>>; road::COUNT] =
            [const { OnceLock::new() }; road::COUNT];
        let rows = STRIPS[map.stage].get_or_init(|| {
            let mut rows = Vec::new();
            for y in 0..76 {
                let mut start = None;
                for x in 0..=132 {
                    let p = road::at(5. + (x as f32) * 1440. / 132., 5. + (y as f32) * 828. / 76.);
                    if map.land(p) {
                        start.get_or_insert(x);
                    } else if let Some(first) = start.take() {
                        rows.push([first as f32, y as f32, (x - first) as f32, 1.])
                    }
                }
            }
            rows
        });
        let (x, y) = (809., 412.);
        let frame = [x - 6., y - 6., 144., 106.];
        ui.rect(frame[0], frame[1], frame[2], frame[3], [7, 14, 25, 222]);
        edge(ui, frame, [176, 145, 86, 255], 9.);
        ui.rect(x, y, 132., 76., [17, 49, 60, 237]);
        for &[dx, dy, w, h] in rows {
            ui.rect(x + dx, y + dy, w, h, [67, 92, 102, 255])
        }
        let dot_at = |pos: V| {
            let [u, v] = road::plan(pos);
            [x + (u * 132. / 1440.).round(), y + (v * 76. / 828.).round()]
        };
        let unit = (self.size[0] / 960.).min(self.size[1] / 540.) / self.zoom;
        let corner = |s: f32| {
            let [u, v] = dot_at(add(
                self.center,
                [s * 480. * unit, s * 270. * unit / TILT.to_radians().sin()],
            ));
            [u.clamp(x, x + 131.), v.clamp(y, y + 75.)]
        };
        let [a, b] = corner(-1.);
        let [u, v] = corner(1.);
        ui.rect(a, b, u - a, v - b, [255, 224, 153, 19]);
        edge(ui, [a, b, u - a, v - b], [236, 199, 118, 218], 7.);
        for &(p, _, _) in map.posts {
            let [a, b] = dot_at(p);
            gem(ui, a, b, 3, PANEL)
        }
        if matches!(self.state, Screen::Fight | Screen::Clear) {
            self.devices.each(
                map.stage,
                self.state == Screen::Fight,
                |p, [kind, _, u, state]| {
                    let [a, b] = dot_at(p);
                    let col = match kind as u8 {
                        7 if u >= 1. => MINT,
                        8 if u >= 1. && self.stage == road::LOOM => MINT,
                        11 if u >= 1. => [99, 202, 255, 255],
                        8 if u >= 1. => [204, 150, 255, 255],
                        9 if state == 1. || state == 2. => HOT,
                        9 if state == 0. => BRASS,
                        10 => BRASS,
                        _ => HAIR,
                    };
                    if kind == 9. {
                        ui.frame(a - 6., b - 3., 13., 7., col);
                    } else {
                        gem(ui, a, b, 3, col);
                        gem(ui, a, b, 1, NIGHT);
                    }
                },
            );
        }
        for d in &self.danger {
            if let Hazard::Thread { a, b, .. } = d.what {
                ui.line(dot_at(a), dot_at(b), 2., [255, 97, 135, 255]);
            }
        }
        for m in self.monsters.iter().filter(|m| m.alive()) {
            let [a, b] = dot_at(m.body());
            gem(ui, a, b, 4, NIGHT);
            gem(ui, a, b, 2, HOT)
        }
        for orb in &self.orbs {
            let [a, b] = dot_at(orb.p);
            gem(ui, a, b, 2, MINT);
        }
        if road::has_gate(self.stage) || self.fountain() {
            let [gate_x, gate_y] = dot_at(if self.fountain() { WELL } else { road::GATE });
            let open = self.state == Screen::Clear || self.fountain();
            gem(
                ui,
                gate_x,
                gate_y,
                if open { 5 } else { 3 },
                if open { MINT } else { BRASS },
            );
        }
        let [px, py] = dot_at(self.f.position);
        gem(ui, px, py, 5, NIGHT);
        gem(ui, px, py, 3, MINT);
        gem(ui, px, py, 1, SNOW);
        ui.text(x + 1., y + 83., 1., BRASS, "F   MAP");
        right(ui, x + 130., y + 83., BONE, &timer(self.elapsed));
    }
    fn road_status(&self, ui: &mut Ui) {
        let (ink, text) = match self.stage {
            road::WHISTLE | road::MARSH if self.devices.tailwind > 0. => {
                (MINT, format!("TAILWIND   {:.1} S", self.devices.tailwind))
            }
            road::CLOISTER => (
                [128, 216, 255, 255],
                format!(
                    "FROST SEALS   {} / 3",
                    self.devices.seal_wait.iter().filter(|&&w| w == 0.).count()
                ),
            ),
            road::HOLLOW | road::LOOM if self.devices.rift_wait > 0. => (
                if self.stage == road::LOOM {
                    MINT
                } else {
                    [205, 167, 251, 255]
                },
                format!("RIFT   {:.1} S", self.devices.rift_wait),
            ),
            road::DANCER => (
                BRASS,
                format!(
                    "BELLS   {} / 4",
                    self.devices.rung.iter().filter(|on| !**on).count()
                ),
            ),
            _ => return,
        };
        let small = caption_scale(ui);
        let w = width(&text, small) + 16.;
        let y = if self.wards > 0 { 84. } else { 64. };
        ui.rect(12., y, w, 18., [9, 15, 27, 222]);
        ui.text(20., y + 5., small, ink, &text);
    }
    fn fight_hud(&mut self, ui: &mut Ui, k: &UiInput) {
        let room = self.room();
        let cleared = self.state == Screen::Clear;
        let round = format!("{:02} / 10", self.stage + 1);
        let x = 948.;
        ui.rect(x - 184., 12., 184., 46., [10, 15, 24, 237]);
        ui.text(x - 174., 19., 1., BRASS, &round);
        right(ui, x - 10., 19., BONE, &upper(room.title));
        let bars = room.waves.len();
        for j in 0..10 {
            ui.rect(
                x - 174. + 16.6 * j as f32,
                32.,
                14.,
                3.,
                if self.stage > j {
                    MINT
                } else if self.stage == j {
                    BRASS
                } else {
                    HAIR
                },
            );
        }
        ui.text(x - 174., 42., 1., DIM, &format!("KILLS  {}", self.kills));
        right(
            ui,
            x - 10.,
            42.,
            MINT,
            &format!("GLOBE  {} / 10", self.kills % 10),
        );
        if self.wards > 0 {
            label(ui, 82., 70., 1., MINT, &format!("WARD  x{}", self.wards));
        }
        if let Some(b) = self.monsters.iter().find(|m| m.kind.boss() && m.alive()) {
            let x = 480.;
            let col = rgba3(b.kind.tint(), 255);
            ui.rect(x - 180., 11., 360., 45., [8, 13, 22, 233]);
            ui.rect(x - 180., 11., 360., 1., col);
            let name = if b.kind == Bell {
                "KNELL    /    THE THIRD BELL"
            } else {
                "BELL DANCER    /    BELL CLASH"
            };
            ui.text(x - 167., 19., 1., BONE, name);
            right(
                ui,
                x + 167.,
                19.,
                col,
                &format!("{}  /  {}", b.hp.ceil(), b.cap),
            );
            ui.bar(
                x - 167.,
                32.,
                334.,
                8.,
                b.hp / b.cap,
                col,
                [47, 30, 39, 255],
            );
            ui.rect(x - 1., 30., 2., 12., PANEL);
            if let Some(c) = b.cast {
                let name = match c.act {
                    Palm => "STONE PALM",
                    Clap if c.second => "OFFBEAT",
                    Clap => "BELL CLASH",
                    Seal if c.age < 1.2 => "FIRST SEAL",
                    Seal if !b.broken && actors::cuts_gold(c, b.link) => {
                        "LINK ALIGNED   /   DODGE OUT"
                    }
                    Seal if !b.broken => "DODGE THE LINE AND RING",
                    Seal => "THE THIRD BELL",
                    _ => "",
                };
                ui.rect(x - 167., 45., (334. * c.progress()).ceil(), 3., BRASS);
                let caption = width(name, 1.) + 18.;
                ui.rect(x - caption * 0.5, 59., caption, 17., [8, 13, 22, 227]);
                label(
                    ui,
                    x,
                    64.,
                    1.,
                    if c.act == Seal && !b.broken && c.age >= 1.2 && actors::cuts_gold(c, b.link) {
                        MINT
                    } else {
                        BONE
                    },
                    name,
                );
            } else if b.stagger > 0.1 {
                label(ui, x, 64., 1., MINT, "STAGGERED");
            }
            if b.guard > 0. {
                ui.rect(x - 167., 51., 334. * sat(b.guard), 2., MINT);
            }
        } else if self.state == Screen::Fight {
            ui.fade([324., 0., 312., 56.], NIGHT, 0.7, 0., true);
            plain(
                ui,
                480.,
                16.,
                1.,
                BONE,
                &format!("WAVE    {} / {}", self.wave, bars),
            );
            for i in 0..bars {
                let n = 480. + (i as f32 - (bars - 1) as f32 * 0.5) * 16.;
                gem(ui, n, 35., 4, NIGHT);
                gem(ui, n, 35., 2, if i < self.wave { BRASS } else { HAIR });
            }
        }
        if self.state == Screen::Fight && self.round_time < 4.2 {
            let a = ui.alpha;
            ui.alpha = sat((4.2 - self.round_time) * 1.6);
            let small = caption_scale(ui);
            let len = width(room.hint, small) + 34.;
            ui.rect(480. - len * 0.5, 417., len, 20., [10, 14, 24, 215]);
            plain(ui, 480., 423., small, BONE, room.hint);
            ui.alpha = a;
        }
        if self.state == Screen::Fight {
            ui.label(14., 510., 1., DIM, "TAB   DETAILS");
            ui.label(14., 523., 1., DIM, "ESC   MENU");
            if road::get(self.stage).is_none() || self.overview {
                right(ui, 942., 518., BONE, &timer(self.elapsed));
            }
        }
        let crossing = road::has_gate(self.stage);
        if let Some(map) = road::get(self.stage)
            .filter(|_| matches!(self.state, Screen::Fight | Screen::Clear | Screen::Spring))
        {
            self.road_map(ui, map);
            if self.state == Screen::Fight {
                self.road_status(ui);
            }
        }
        if cleared && crossing && self.time > 1.45 {
            ui.rect(349., 12., 262., 33., [8, 17, 28, 232]);
            label(ui, 480., 24., 1., MINT, "WALK THROUGH THE NORTH GATE");
        } else if cleared {
            ui.fade([214., 107., 532., 83.], NIGHT, 0., 0.85, true);
            ui.fade([214., 190., 532., 24.], NIGHT, 0.85, 0., true);
            label(ui, 480., 149., 3., BRASS, "ROOM CLEARED");
            label(
                ui,
                480.,
                184.,
                1.,
                MINT,
                if crossing {
                    "THE NORTH GATE IS OPEN"
                } else if self.stage == 4 {
                    "THE HEALING FOUNTAIN IS READY"
                } else if self.stage == 9 {
                    "KNELL DEFEATED"
                } else {
                    self.environment.name()
                },
            );
        }
        if self.state == Screen::Blessing {
            label(ui, 480., 385., 2., MINT, "FULL HEALTH");
            label(
                ui,
                480.,
                409.,
                1.,
                BONE,
                &format!("{} / {}", self.f.roster.a.hp.ceil(), self.max_hp().ceil()),
            );
        }
        if self.state == Screen::Spring {
            let near = dist(self.f.position, WELL) < 108.;
            let b = [309., 382., 342., 42.];
            let hot = inside(b, k.pointer);
            button(
                ui,
                b,
                if near {
                    "G   RESTORE FULL HP"
                } else {
                    "APPROACH THE FOUNTAIN"
                },
                near,
                near && hot,
            );
            if near && (k.accept || hot && k.click) {
                self.intent = Some(Action::Drink);
            }
        }
    }
    pub(super) fn panels(&mut self, ui: &mut Ui, input: &UiInput) {
        let scale = ui.zoom.max(0.01);
        self.size = [ui.picture[2] / scale, ui.picture[3] / scale];
        if !self.scripted {
            self.pointer = input
                .pointer
                .map(|v| {
                    [
                        (v[0] - ui.picture[0]) / scale,
                        (v[1] - ui.picture[1]) / scale,
                    ]
                })
                .filter(|v| inside([0., 0., self.size[0], self.size[1]], Some(*v)));
        }
        let [w, h] = ui.size;
        let unit = (w / 960.).min(h / 540.);
        if unit <= 0. {
            return;
        }
        let org = [(w - 960. * unit) * 0.5, (h - 540. * unit) * 0.5];
        let mut k = *input;
        k.pointer = k.pointer.map(|v| mul(sub(v, org), 1. / unit));
        if k.toggle_follow
            && road::get(self.stage).is_some()
            && !self.pause
            && !self.tab
            && matches!(self.state, Screen::Fight | Screen::Clear | Screen::Spring)
        {
            self.overview = !self.overview;
            self.center = self.road_focus();
        }
        if k.back {
            if matches!(
                self.state,
                Screen::Victory | Screen::Defeat | Screen::Gallery | Screen::Landing
            ) {
                self.intent = Some(Action::Menu);
            } else {
                self.pause = !self.pause;
                self.pause_idx = 0;
                self.blocked = true;
                k.click = false;
                k.accept = false;
            }
        }
        let live = matches!(
            self.state,
            Screen::Fight | Screen::Clear | Screen::Spring | Screen::Blessing | Screen::Down
        );
        if live || self.state == Screen::Gallery {
            let old = ui.zoom;
            ui.zoom *= self.zoom;
            self.overhead(ui);
            if live {
                self.f.roster.hover = input.pointer;
                self.f
                    .kit_ui_with_tips(ui, None, Some(&SKILL_HELP[self.roster_idx]));
                if self.hero() == Elder {
                    self.f.grove_bars(ui, true);
                }
            }
            ui.zoom = old;
        }
        let start = ui.quads.len();
        if self.pause {
            self.pause_panel(ui, &k);
        } else {
            match self.state {
                Screen::Select => self.select_panel(ui, &k),
                Screen::Landing => self.landing_panel(ui, &k),
                Screen::Offer | Screen::Victory | Screen::Defeat if self.tab => self.details(ui),
                Screen::Offer => self.offers_panel(ui, &k),
                Screen::Victory | Screen::Defeat => self.result_panel(ui, &k),
                Screen::Gallery => {
                    ui.fade([0., 0., 960., 90.], NIGHT, 0.97, 0., true);
                    sigil(ui, 319., 30., BRASS);
                    sigil(ui, 641., 30., BRASS);
                    label(ui, 480., 20., 2., BONE, "AFOR   /   ECHO LEGION");
                    label(
                        ui,
                        480.,
                        50.,
                        1.,
                        MINT,
                        &format!("I    /    {}", self.environment.name()),
                    );
                    if !self.scripted || self.bench.starts_with("echo-guide") {
                        if k.left {
                            self.choice = (self.choice + 7) % 8;
                        }
                        if k.right {
                            self.choice = (self.choice + 1) % 8;
                        }
                        if k.up || k.down {
                            self.choice = (self.choice + 4) % 8;
                        }
                        if k.click || k.moved {
                            for i in 0..8 {
                                let x = 480. + (i % 4) as f32 * 224.5 - 336.8;
                                let y = if i < 4 { 76. } else { 263. };
                                if inside([x - 103., y, 206., 182.], k.pointer) {
                                    self.choice = i;
                                }
                            }
                        }
                        let i = self.choice;
                        let kind = BESTIARY[i];
                        let guide = &GUIDEBOOK[i];
                        let ink = rgba3(kind.tint(), 255);
                        let x = 480. + (i % 4) as f32 * 224.5 - 336.8;
                        let y = if i < 4 { 76. } else { 263. };
                        edge(ui, [x - 100., y, 200., 182.], BRASS, 16.);
                        ui.rect(0., 458., 960., 82., NIGHT);
                        ui.rect(0., 458., 960., 1., HAIR);
                        ui.text(
                            39.,
                            471.,
                            2.,
                            ink,
                            &format!("{}   /   {}", kind.name(), upper(guide.move_name)),
                        );
                        ui.text(39., 499., 1., BONE, guide.counter);
                        ui.text(39., 517., 1., DIM, guide.variant);
                        let back = [751., 481., 177., 36.];
                        button(ui, back, "BACK", true, inside(back, k.pointer));
                        if k.accept || k.click && inside(back, k.pointer) {
                            self.intent = Some(Action::Menu);
                        }
                        ui.text(33., 30., 1., BONE, "1 - 8   /   SELECT");
                        right(ui, 924., 30., DIM, "ESC   BACK");
                    }
                }
                _ => {
                    self.fight_hud(ui, &k);
                    if self.tab {
                        self.details(ui);
                    }
                }
            }
        }
        if unit != 1. || org != O {
            for q in &mut ui.quads[start..] {
                let [x, y, w, h] = q.rect;
                q.rect = [x * unit + org[0], y * unit + org[1], w * unit, h * unit];
            }
        }
    }
}
/// Eleven-pixel runes are also used as small stacked relic markers.
fn gift_icon(ui: &mut Ui, x: f32, y: f32, g: Gift, ink: Colour, u: f32) {
    let shape: [u16; 11] = match g {
        Gift::Blade => [7, 15, 30, 60, 120, 240, 1504, 448, 480, 816, 1024],
        Gift::Heart => [0, 396, 990, 2047, 2047, 1022, 508, 248, 112, 32, 0],
        Gift::Mail => [1735, 2047, 1022, 886, 886, 1022, 762, 508, 248, 112, 32],
        Gift::Storm => [28, 56, 112, 224, 504, 1022, 56, 112, 96, 192, 128],
        Gift::Ash => [16, 24, 56, 316, 830, 2047, 1983, 1903, 974, 396, 0],
        Gift::Ward => [32, 248, 910, 1567, 1539, 1635, 1907, 886, 444, 216, 32],
        Gift::Thorn => [32, 112, 112, 1121, 1911, 2047, 1022, 1022, 0, 1022, 0],
        Gift::Feast => [32, 112, 248, 508, 958, 1911, 1563, 1911, 990, 508, 248],
    };
    for (j, bits) in shape.into_iter().enumerate() {
        for n in 0..11 {
            if bits & (1 << (10 - n)) != 0 {
                ui.rect(
                    x + (n as f32 - 5.5) * u,
                    y + (j as f32 - 5.5) * u,
                    u,
                    u,
                    if j < 2 { BONE } else { ink },
                );
            }
        }
    }
}
