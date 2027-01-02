//! Scores are derived from simulation checkpoints. Looking at the board never
//! generates an input packet. The browser supplies display names separately.
use super::*;

#[derive(Clone, Copy, PartialEq, Eq, serde::Serialize)]
struct Fighter {
    hero: u8,
    bot: bool,
    level: usize,
    kills: u32,
    deaths: u32,
}

#[derive(Default, PartialEq, Eq, serde::Serialize)]
struct Board {
    local: usize,
    siege: bool,
    seconds: u32,
    round: u16,
    teams: [(u32, u32); 2],
    players: Vec<Fighter>,
}

impl Board {
    fn update<const N: usize>(&mut self, m: &sync::Simulation<N>, offline: bool) -> bool {
        let d = if offline { &m.view } else { &m.confirmed };
        let teams = [d.team_kd(0), d.team_kd(1)];
        let siege = d.siege.is_some();
        let seconds = d.siege.as_ref().map_or(0, |map| map.time / 60);
        let players = std::array::from_fn::<_, N, _>(|seat| {
            let (kills, deaths) = d.player_kd(seat);
            Fighter {
                hero: d.players[seat].roster.hero() as u8,
                level: d.siege.as_ref().map_or(0, |map| map.progress[seat].level()),
                bot: if offline {
                    seat != m.local
                } else {
                    m.human_mask & (1 << seat) == 0
                },
                kills,
                deaths,
            }
        });
        if self.local == m.local
            && self.siege == siege
            && self.seconds == seconds
            && self.round == d.round
            && self.teams == teams
            && self.players == players
        {
            return false;
        }
        self.local = m.local;
        self.teams = teams;
        self.siege = siege;
        self.seconds = seconds;
        self.round = d.round;
        self.players.clear();
        self.players.extend(players);
        true
    }
}

#[derive(Default)]
pub(super) struct Scoreboard {
    #[cfg(target_arch = "wasm32")]
    last: Option<Board>,
    #[cfg(not(target_arch = "wasm32"))]
    held: bool,
    #[cfg(not(target_arch = "wasm32"))]
    pinned: bool,
}

impl Scoreboard {
    pub(super) fn clear(&mut self) {
        #[cfg(target_arch = "wasm32")]
        if self.last.take().is_some() {
            web_menu::scores("");
        }
        *self = Self::default();
    }
}

impl Game {
    fn has_scores(&self) -> bool {
        self.hud
            && self.in_match()
            && !self.preview
            && !self.tactical
            && !self.room.as_ref().is_some_and(|room| room.await_start)
    }

    fn update_scores(&self, next: &mut Board) -> bool {
        let offline = self.room.as_ref().is_some_and(|r| r.offline);
        if let Some(m) = &self.battle {
            next.update(m, offline)
        } else if let Some(m) = &self.four {
            next.update(m, offline)
        } else if let Some(m) = &self.six {
            next.update(m, offline)
        } else if let Some(m) = &self.three {
            next.update(m, offline)
        } else {
            false
        }
    }

    #[cfg(target_arch = "wasm32")]
    pub(super) fn score_ui(&mut self, _: &mut Ui, hidden: bool) {
        if hidden || !self.has_scores() {
            self.scores.clear();
            return;
        }
        // Avoid allocating or serializing anything on unchanged frames.
        let mut next = self.scores.last.take().unwrap_or_default();
        if self.update_scores(&mut next) {
            web_menu::scores(&serde_json::to_string(&next).unwrap());
        }
        self.scores.last = Some(next);
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod native {
    use super::super::super::interface::{label, BONE, COOL, CYAN, GOLDEN, INK, ROSE};
    use super::*;

    use crate::realm as r;

    fn team_badge(ui: &mut Ui, x: f32, y: f32, rival: bool, color: susuki::ui::Colour) {
        let mask: [&[u8; 15]; 14] = if rival {
            [
                b"x.............x",
                b"xxx....x....xxx",
                b"xxxxx.xxx.xxxxx",
                b".xx.xxxxxxx.xx.",
                b".xx..xxxxx..xx.",
                b"..xxxx.x.xxxx..",
                b"..x.x.xxx.x.x..",
                b"..xx...x...xx..",
                b"...xxx.x.xxx...",
                b"....x.xxx.x....",
                b".....xxxxx.....",
                b".....x...x.....",
                b"......xxx......",
                b".......x.......",
            ]
        } else {
            [
                b".......x.......",
                b"xx....xxx....xx",
                b"xxxx...x...xxxx",
                b".xxxx.xxx.xxxx.",
                b"...xx.xxx.xx...",
                b".xx.xxxxxxx.xx.",
                b"..xxx.xxx.xxx..",
                b"....x.xxx.x....",
                b"...xx.xxx.xx...",
                b"....x.xxx.x....",
                b"......xxx......",
                b".....xxxxx.....",
                b".......x.......",
                b".......x.......",
            ]
        };
        for (dy, row) in mask.iter().enumerate() {
            for (dx, pixel) in row.iter().enumerate() {
                if *pixel == b'x' {
                    ui.rect(x + dx as f32 - 7., y + dy as f32 - 7., 1., 1., color);
                }
            }
        }
    }

    fn team_sheet(ui: &mut Ui, board: &Board, ids: &[usize]) {
        let [w, h] = ui.size;
        let x = (w / 2.).round();
        let size = board.players.len() / 2;
        let half = ((w - 70.) / 2.).floor().min(310.);
        let width = half - 22.;
        let row = 47_f32.min(((h - 148.) / size as f32).floor());
        let height = 130. + row * size as f32;
        let y = ((h - height) * 0.5).round();
        let left = x - half;
        ui.dim(0.65);
        r::plate(ui, left - 3., y - 3., 2. * half + 6., height + 6., r::DARK);
        r::plate(ui, left, y, 2. * half, height, r::PANEL);
        r::frame(ui, left, y, 2. * half, height, r::SLATE);
        ui.rect(left + 3., y, 2. * half - 6., 1., r::GOLD);
        for sign in [-1., 1.] {
            let at = x + sign * (half - 1.);
            ui.rect(at, y + 3., 1., 18., r::GOLD);
            ui.rect(at, y + height - 21., 1., 18., r::GOLD);
            ui.rect(
                x + sign * (half - 15.) - 11.,
                y + height - 1.,
                22.,
                1.,
                r::GOLD,
            );
        }
        r::diamond(ui, x, y, 15., r::DARK);
        r::diamond(ui, x, y, 13., r::GOLD);
        r::diamond(ui, x, y, 12., r::PANEL);
        super::super::super::interface::results::swords(ui, x, y);
        let mode = if board.siege { "TWIN GATES" } else { "ARENA" };
        let clock = if board.siege {
            format!("{:02}:{:02}", board.seconds / 60, board.seconds % 60)
        } else {
            format!("ROUND {}", board.round)
        };
        r::body(
            ui,
            left + 23.,
            y + 29.,
            9.,
            r::GOLD,
            &format!("{size}V{size}"),
            -1,
        );
        r::body(ui, x + half - 23., y + 29., 9., r::GOLD, &clock, 1);
        r::title(ui, x, y + 29., 15., r::PAPER, mode, 0);
        let off = r::measure(mode, 15., true) / 2. + 13.;
        for sign in [-1., 1.] {
            let at = x + sign * off;
            r::gem(ui, at, y + 29., 3., r::GOLD);
            ui.rect(
                at.min(at + sign * 50.),
                y + 29.,
                50.,
                1.,
                [183, 133, 77, 160],
            );
        }
        let top = y + 55.;
        for side in 0..2 {
            let team = side ^ (board.local & 1);
            let accent = if side == 0 { r::SEA } else { r::CORAL };
            let l = if side == 0 { left + 13. } else { x + 9. };
            let (kills, deaths) = board.teams[team];
            let cols = [l + width - 75., l + width - 26.];
            r::fade(
                ui,
                l,
                top,
                width,
                39.,
                if side == 0 {
                    [18, 60, 72, 255]
                } else {
                    [81, 37, 54, 255]
                },
                r::PANEL,
            );
            ui.rect(l, top, width, 1., accent);
            team_badge(ui, l + 16., top + 20., side == 1, accent);
            let title = if side == 0 { "YOUR TEAM" } else { "RIVALS" };
            let fs = 10_f32.min(10. * (width - 138.) / r::measure(title, 10., true));
            r::title(ui, l + 33., top + 20., fs, accent, title, -1);
            for (col, value, stat) in [(cols[0], kills, "KILLS"), (cols[1], deaths, "DEATHS")] {
                r::title(ui, col, top + 14., 11., accent, &value.to_string(), 0);
                r::body(ui, col, top + 29., 7., r::BLUE, stat, 0);
            }
            for (j, (i, p)) in board
                .players
                .iter()
                .enumerate()
                .skip(team)
                .step_by(2)
                .enumerate()
            {
                let t = top + 39. + j as f32 * row;
                let me = i == board.local;
                let mid = t + row / 2.;
                let fg = if me { r::GOLD } else { r::PAPER };
                if me {
                    r::fade(ui, l, t, width, row, [54, 40, 58, 255], [33, 29, 50, 255]);
                    ui.rect(l, t, 2., row, r::GOLD);
                } else {
                    ui.rect(
                        l,
                        t,
                        width,
                        row,
                        if j % 2 == 0 {
                            [16, 21, 44, 255]
                        } else {
                            [12, 17, 38, 255]
                        },
                    );
                }
                let d = (row - 12.).min(33.);
                r::portrait(ui, p.hero as usize, l + 10., mid - d / 2., d);
                r::frame(
                    ui,
                    l + 9.,
                    mid - d / 2. - 1.,
                    d + 2.,
                    d + 2.,
                    if me { r::GOLD } else { r::SLATE },
                );
                let tag = if me {
                    "YOU".to_string()
                } else if p.bot {
                    "BOT".into()
                } else {
                    format!("P{}", ids[i] + 1)
                };
                let name = HEROES[p.hero as usize].name();
                let nx = l + d + 20.;
                let fs = 9_f32.min(9. * (cols[0] - nx - 17.) / r::measure(name, 9., true));
                r::title(ui, nx, mid - 6., fs, fg, name, -1);
                r::body(
                    ui,
                    nx,
                    mid + 8.,
                    7.,
                    if me { r::GOLD } else { r::GREY },
                    &tag,
                    -1,
                );
                if p.level > 0 {
                    r::diamond(ui, nx + 27., mid + 8., 2., r::SLATE);
                    r::body(
                        ui,
                        nx + 35.,
                        mid + 8.,
                        7.,
                        r::BLUE,
                        &format!("LV {}", p.level),
                        -1,
                    );
                }
                for (col, num) in cols.into_iter().zip([p.kills, p.deaths]) {
                    r::body(ui, col, mid, 11., fg, &num.to_string(), 0);
                }
                ui.rect(l, t + row - 1., width, 1., [40, 51, 79, 255]);
            }
        }
        ui.rect(x, top, 1., height - 92., [137, 98, 72, 148]);
        r::gem(ui, x, y + height * 0.53, 4., r::GOLD);
        r::key(ui, x - 54., y + height - 18., 26., "TAB", r::PAPER);
        r::body(ui, x - 18., y + height - 18., 8., r::BLUE, "SCOREBOARD", -1);
    }

    fn button(size: V) -> [f32; 4] {
        if r::wide(size) {
            // The belt already paints the key and its caption on this layout.
            [79., size[1] - 29., 70., 17.]
        } else {
            [6., (size[1] * 0.60).round(), 37., 17.]
        }
    }

    impl Game {
        pub(in crate::roster::duel::session) fn score_input(&mut self, keys: &mut Keys) {
            if !self.has_scores() || self.settings.open {
                self.scores.clear();
                return;
            }
            self.scores.held = keys.hero.tab_held;
            if keys.hero.tab {
                self.scores.pinned = false;
            }
            let [x, y, w, h] = button(self.size);
            if keys
                .hero
                .click_at
                .is_some_and(|[px, py]| (x..x + w).contains(&px) && (y..y + h).contains(&py))
            {
                self.scores.pinned = !self.scores.pinned;
                keys.hero.click_at = None;
                keys.primary = false;
                self.settings.block_mouse = true;
            }
        }

        pub(in crate::roster::duel::session) fn score_ui(&mut self, ui: &mut Ui, hidden: bool) {
            if hidden || !self.has_scores() {
                self.scores.clear();
                return;
            }
            let open = self.scores.held || self.scores.pinned;
            if !r::wide(ui.size) {
                let [x, y, w, h] = button(ui.size);
                ui.rect(x, y, w, h, INK);
                ui.frame(x, y, w, h, if open { CYAN } else { GOLDEN });
                label(ui, x + 18., y + 5., 1., BONE, "TAB");
            }
            if !open {
                return;
            }
            let mut board = Board::default();
            self.update_scores(&mut board);
            let [w, h] = ui.size;
            let multi = !board.siege && board.players.len() > 2;
            if !multi && w >= 530. && h >= 280. {
                team_sheet(ui, &board, &self.camera.ids);
                return;
            }
            let bw = (w - 12.).min(344.);
            let row = ((h - 52.) / (board.players.len() + if multi { 0 } else { 2 }) as f32)
                .floor()
                .min(28.);
            let height = 37. + row * (board.players.len() + if multi { 0 } else { 2 }) as f32;
            let l = ((w - bw) * 0.5).floor();
            let top = ((h - height) * 0.5).floor();
            let kx = l + bw - 83.;
            let dx = l + bw - 32.;
            ui.dim(0.35);
            ui.rect(l, top, bw, height, INK);
            ui.frame(l, top, bw, height, GOLDEN);
            ui.text(
                l + 10.,
                top + 8.,
                1.,
                GOLDEN,
                if board.siege { "TWIN GATES" } else { "ARENA" },
            );
            label(ui, kx, top + 8., 1., BONE, "KILLS");
            label(ui, dx, top + 8., 1., BONE, "DEATHS");
            let mut y = top + 21.;
            let dy = ((row - 7.) * 0.5).floor();
            let values = |ui: &mut Ui, y: f32, c, k: u32, d: u32| {
                label(ui, kx, y + dy, 1., c, &k.to_string());
                label(ui, dx, y + dy, 1., c, &d.to_string());
            };
            for side in 0..if multi { 1 } else { 2 } {
                let team = side ^ (board.local & 1);
                let tint = if side == 0 { CYAN } else { ROSE };
                if !multi {
                    let (k, d) = board.teams[team];
                    ui.rect(l + 2., y, bw - 4., row, [tint[0], tint[1], tint[2], 38]);
                    ui.text(
                        l + 10.,
                        y + dy,
                        1.,
                        tint,
                        if side == 0 { "YOUR SIDE" } else { "RIVALS" },
                    );
                    values(ui, y, tint, k, d);
                    y += row;
                }
                for (i, p) in board.players.iter().enumerate() {
                    if !multi && i & 1 != team {
                        continue;
                    }
                    let hero = HEROES[p.hero as usize];
                    let size = (row - 2.).min(24.);
                    hero.portrait(ui, [l + 8., y + 1., size, size]);
                    let who = if i == board.local {
                        "YOU".into()
                    } else if p.bot {
                        "BOT".into()
                    } else {
                        format!("P{}", self.camera.ids[i] + 1)
                    };
                    let color = if i == board.local { GOLDEN } else { BONE };
                    ui.text(
                        l + 38.,
                        y + dy,
                        1.,
                        color,
                        &format!("{who}  {}", hero.name()),
                    );
                    values(ui, y, color, p.kills, p.deaths);
                    y += row;
                }
            }
            label(ui, w * 0.5, y + 4., 1., COOL, "TAB   /   SCOREBOARD");
        }
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use crate::tests::{art, start};

    #[test]
    fn tab_releases_and_a_score_button_click_never_reaches_combat() {
        let args = app::parse_with(DIRS, std::iter::empty(), HELP).unwrap();
        let (mut scene, f) = start();
        let mut game = Game::new(f, art(), &args, &mut scene).unwrap();
        game.size = [480., 270.];
        assert!(!game.has_scores());
        game.enter_offline(&mut scene, art(), Kumbaba, Scorch)
            .unwrap();
        let mut keys = Keys::default();
        keys.hero.tab = true;
        keys.hero.tab_held = true;
        game.score_input(&mut keys);
        assert!(game.scores.held);
        game.score_input(&mut Keys::default());
        assert!(!game.scores.held && !game.scores.pinned);
        let mut click = Keys {
            primary: true,
            ..Default::default()
        };
        click.hero.click_at = Some([15., 165.]);
        game.score_input(&mut click);
        assert!(game.scores.pinned && game.settings.block_mouse);
        assert!(!click.primary && click.hero.click_at.is_none());
        game.score_input(&mut Keys::default());
        assert!(game.scores.pinned);
        game.score_input(&mut keys);
        assert!(!game.scores.pinned);
        game.size = [800., 450.];
        for at in [[93., 429.], [132., 429.]] {
            click.primary = true;
            click.hero.click_at = Some(at);
            game.score_input(&mut click);
            assert!(game.scores.pinned && !click.primary && click.hero.click_at.is_none());
            game.score_input(&mut keys);
            assert!(!game.scores.pinned);
        }
        game.clear_battle(&mut scene);
        assert!(!game.has_scores() && !game.scores.held);
    }

    #[test]
    fn match_board_tracks_confirmed_seats_and_changes_only_when_needed() {
        let mut m =
            sync::Simulation::on_map(art(), [Kumbaba, Scorch, StarBoy, Colossus], 2, true).unwrap();
        m.human_mask = 0b0101;
        let mut board = Board::default();
        assert!(board.update(&m, false));
        assert_eq!(board.local, 2);
        assert!(board.siege);
        assert_eq!(
            board.players.iter().map(|p| p.bot).collect::<Vec<_>>(),
            [false, true, false, true]
        );
        m.view.siege.as_mut().unwrap().takedowns[2] += 1;
        assert!(!board.update(&m, false));
        let map = m.confirmed.siege.as_mut().unwrap();
        map.takedowns[2] += 1;
        map.deaths[3] += 1;
        assert!(board.update(&m, false));
        assert_eq!(board.teams, [(1, 0), (0, 1)]);
        assert_eq!((board.players[2].kills, board.players[3].deaths), (1, 1));
        assert!(!board.update(&m, false));
        let map = m.confirmed.siege.as_mut().unwrap();
        map.time = 60 * 282;
        map.progress[2].xp = 1520;
        assert!(board.update(&m, false));
        assert_eq!(board.seconds, 282);
        assert_eq!(board.players[2].level, 8);
        m.confirmed.siege.as_mut().unwrap().time += 1;
        assert!(!board.update(&m, false));
        assert!(board.update(&m, true));
        assert!(board.players[0].bot && !board.players[2].bot);
    }
}
