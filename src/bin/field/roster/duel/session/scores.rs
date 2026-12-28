//! Scores are derived from simulation checkpoints. Looking at the board never
//! generates an input packet. The browser supplies display names separately.
use super::*;

#[derive(Clone, Copy, PartialEq, Eq, serde::Serialize)]
struct Fighter {
    hero: u8,
    bot: bool,
    kills: u32,
    deaths: u32,
}

#[derive(Default, PartialEq, Eq, serde::Serialize)]
struct Board {
    local: usize,
    siege: bool,
    teams: [(u32, u32); 2],
    players: Vec<Fighter>,
}

impl Board {
    fn update<const N: usize>(&mut self, m: &sync::Simulation<N>, offline: bool) -> bool {
        let d = if offline { &m.view } else { &m.confirmed };
        let teams = [d.team_kd(0), d.team_kd(1)];
        let siege = d.siege.is_some();
        let players = std::array::from_fn::<_, N, _>(|seat| {
            let (kills, deaths) = d.player_kd(seat);
            Fighter {
                hero: d.players[seat].roster.hero() as u8,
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
            && self.teams == teams
            && self.players == players
        {
            return false;
        }
        self.local = m.local;
        self.teams = teams;
        self.siege = siege;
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

    fn button([_, h]: V) -> V {
        [6., (h * 0.60).round()]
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
            let [x, y] = button(self.size);
            if keys
                .hero
                .click_at
                .is_some_and(|[px, py]| (x..x + 37.).contains(&px) && (y..y + 17.).contains(&py))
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
            let [x, y] = button(ui.size);
            ui.rect(x, y, 37., 17., INK);
            ui.frame(x, y, 37., 17., if open { CYAN } else { GOLDEN });
            label(ui, x + 18., y + 5., 1., BONE, "TAB");
            if !open {
                return;
            }
            let mut board = Board::default();
            self.update_scores(&mut board);
            let [w, h] = ui.size;
            let multi = !board.siege && board.players.len() > 2;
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
        assert!(board.update(&m, true));
        assert!(board.players[0].bot && !board.players[2].bot);
    }
}
