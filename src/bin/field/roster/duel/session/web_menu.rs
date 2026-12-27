//! The browser owns selection. Only a confirmed choice enters the session.
use super::*;
use wasm_bindgen::prelude::*;

#[wasm_bindgen(inline_js = "
export function roster(data) { window.aforMenu.roster(data); }
export function present(show, hero, twin, bot) { window.aforMenu.present(show, hero, twin, bot); }
export function takeMenu() { return window.aforMenu.take(); }
")]
extern "C" {
    fn roster(data: &str);
    fn present(show: bool, hero: u8, twin: bool, bot: u8);
    fn takeMenu() -> Option<String>;
}

#[derive(serde::Deserialize)]
struct Choice {
    intent: String,
    hero: usize,
    twin: bool,
    bot: usize,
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
            present(show, self.solo.roster.cursor as u8, self.twin, self.bot_hero as u8);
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
            "host" => self.action = 1,
            "join" => self.action = 2,
            "trailer" => self.action = 4,
            "team" if self.twin => self.action = TEAM_BOTS,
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
