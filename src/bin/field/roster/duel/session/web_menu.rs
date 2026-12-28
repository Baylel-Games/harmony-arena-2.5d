//! The browser owns selection. Only a confirmed choice enters the session.
use super::*;
use wasm_bindgen::prelude::*;

#[wasm_bindgen(inline_js = "
export function roster(data) { window.aforMenu.roster(data); }
export function present(show, hero, twin, bot) { window.aforMenu.present(show, hero, twin, bot); }
export function quick(event, detail) { window.aforMenu.quick(event, detail); }
export function scores(data) { window.aforMenu.scores(data); }
export function quickCancel() { return window.aforMenu.quickCancel(); }
export function takeMenu() { return window.aforMenu.take(); }
")]
extern "C" {
    fn roster(data: &str);
    fn present(show: bool, hero: u8, twin: bool, bot: u8);
    pub(super) fn quick(event: &str, detail: &str);
    pub(super) fn scores(data: &str);
    fn quickCancel() -> bool;
    fn takeMenu() -> Option<String>;
}

#[derive(serde::Deserialize)]
struct Choice {
    intent: String,
    hero: usize,
    twin: bool,
    bot: usize,
    lineup: Option<crate::net::lobby::Lineup>,
}

impl Game {
    pub(super) fn web_picker(&self) -> bool {
        self.room.is_none()
            && self.solo.hero == 0
            && self.solo.roster.picking
            && self.reel.is_none()
            && !self.settings.open
    }

    pub(super) fn present_menu(&mut self) -> bool {
        let show = self.web_picker();
        if self.menu_visible.is_none() {
            roster(&serde_json::to_string(&HEROES.map(Hero::web_profile)).unwrap());
        }
        if self.menu_visible != Some(show) {
            present(
                show,
                self.solo.roster.cursor as u8,
                self.twin,
                self.bot_hero as u8,
            );
            self.menu_visible = Some(show);
        }
        show
    }

    // Consume UI-only commands here. Use the same entry points as the native
    // picker for invitations, bot matches, practice and the cinematic.
    pub(super) fn menu_input(&mut self) -> bool {
        let Some(cmd) = takeMenu().and_then(|s| serde_json::from_str::<Choice>(&s).ok()) else {
            return true;
        };
        let (Some(&hero), Some(&bot)) = (HEROES.get(cmd.hero), HEROES.get(cmd.bot)) else {
            return true;
        };
        self.twin = cmd.twin;
        self.bot_hero = bot;
        self.arena_opponent = None;
        self.solo.roster.cursor = hero;
        self.solo.roster.queued = None;
        match cmd.intent.as_str() {
            "quick" => {
                let Some(line) = cmd.lineup.filter(|l| l.valid()) else {
                    quick("error", "Invalid lineup");
                    return true;
                };
                match crate::net::lobby::Lobby::matched(&line) {
                    Ok(network) => {
                        let mut r = Room::new(HEROES[line.heroes[line.seat] as usize], line.seat);
                        r.siege = line.heroes.len() > 2;
                        r.quick_humans = Some(line.human_mask);
                        r.party = Some(Party {
                            network: Some(network),
                            id: line.seat,
                            ..Default::default()
                        });
                        self.room = Some(r);
                        self.settings.block_mouse = true;
                    }
                    Err(reason) => quick("error", reason),
                }
                return true;
            }
            "trailer" => self.action = 4,
            "team2" if self.twin => self.action = BOTS_2V2,
            "team" if self.twin => self.action = BOTS_3V3,
            "play" => self.solo.roster.queued = Some(hero),
            "audio" => {
                self.settings.update(&UiInput::default(), true);
                return true;
            }
            "mute" => {
                self.settings.toggle_mute = true;
                return true;
            }
            _ => return true,
        }
        self.settings.block_mouse = true;
        false
    }
}

impl Game {
    pub(super) fn quick_input(&mut self, scene: &mut Scene) -> bool {
        let Some(r) = self.room.as_ref().filter(|r| r.quick_humans.is_some()) else {
            return false;
        };
        if quickCancel() {
            self.leave(scene);
            return true;
        }
        r.quick_done
    }

    pub(super) fn quick_progress(&mut self) {
        let Some(r) = self.room.as_mut().filter(|r| r.quick_humans.is_some()) else {
            return;
        };
        let phase = self
            .battle
            .as_ref()
            .map(|m| m.confirmed.phase)
            .or_else(|| self.four.as_ref().map(|m| m.confirmed.phase))
            .or_else(|| self.six.as_ref().map(|m| m.confirmed.phase));
        let Some(phase) = phase else { return };
        if !r.quick_started {
            r.quick_started = true;
            quick("playing", "");
        }
        // A predicted win or the end of one Arena round grants no XP.
        if let Phase::Won(winner) = phase {
            r.quick_done = true;
            quick("finished", &winner.to_string());
        }
    }
}
