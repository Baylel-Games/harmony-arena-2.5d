//! Local user preferences and menu state never enter the rollback snapshot.
use super::*;
use std::collections::BTreeMap;
#[cfg(not(target_arch = "wasm32"))]
use std::path::{Path, PathBuf};
use susuki::sound::Sound;

mod panel;

const MUSIC: &[u8] = include_bytes!("../../../../../assets/audio/crossing.flac");

#[derive(serde::Serialize, serde::Deserialize, PartialEq, Eq, Clone, Copy, Debug)]
#[serde(default)]
struct Levels {
    master: u8,
    music: u8,
    effects: u8,
}
impl Default for Levels {
    fn default() -> Self {
        Self {
            master: 100,
            music: 36,
            effects: 100,
        }
    }
}
impl Levels {
    #[cfg(not(target_arch = "wasm32"))]
    fn read(path: &Path) -> Option<Self> {
        let v: Self = serde_json::from_slice(&std::fs::read(path).ok()?).ok()?;
        (v.master <= 100 && v.music <= 100 && v.effects <= 100).then_some(v)
    }
    fn row(&mut self, i: usize) -> &mut u8 {
        match i {
            0 => &mut self.master,
            1 => &mut self.music,
            _ => &mut self.effects,
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn save(path: &Path, value: &impl serde::Serialize) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
    let bytes = serde_json::to_vec_pretty(value)?;
    std::fs::write(&tmp, bytes)?;
    if let Err(e) = std::fs::rename(&tmp, path) {
        let _ = std::fs::remove_file(&tmp);
        return Err(e);
    }
    Ok(())
}

// Keep native hold, repeat and jump mechanics on the two mouse buttons and Space.
const CAST_KEYS: usize = SHIFT - C + 1;
#[derive(Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
struct Casting {
    global: [CastMode; CAST_KEYS],
    // Omitted keys follow future global edits, even when today's modes match.
    heroes: BTreeMap<String, [Option<CastMode>; CAST_KEYS]>,
}

impl Casting {
    fn custom(&self, hero: Hero, slot: usize) -> Option<CastMode> {
        self.heroes.get(hero.name())?[slot - C]
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn read(path: &Path) -> Option<Self> {
        serde_json::from_slice(&std::fs::read(path.with_file_name("controls.json")).ok()?).ok()
    }
}

#[cfg(target_arch = "wasm32")]
const CONTROLS: &str = "afor-controls";
#[cfg(target_arch = "wasm32")]
const STORED: &str = "afor-audio";
#[cfg(target_arch = "wasm32")]
trait Stored {
    fn parse_levels(&self) -> Option<Levels>;
}
#[cfg(target_arch = "wasm32")]
impl Stored for String {
    fn parse_levels(&self) -> Option<Levels> {
        let v: Levels = serde_json::from_str(self).ok()?;
        (v.master <= 100 && v.music <= 100 && v.effects <= 100).then_some(v)
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn preference_path() -> Option<PathBuf> {
    let pick = |key| {
        std::env::var_os(key)
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
    };
    let base = pick("LOCALAPPDATA")
        .or_else(|| pick("XDG_CONFIG_HOME"))
        .or_else(|| pick("HOME").map(|p| p.join(".config")))?;
    Some(
        base.join("Baylel Games")
            .join("Harmony Arena 2.5D")
            .join("audio.json"),
    )
}

#[derive(Default)]
pub(super) struct Settings {
    pub(super) open: bool,
    pub(super) block_mouse: bool,
    pub(super) pending_hero: Option<Hero>,
    levels: Levels,
    casting: Casting,
    controls_tab: bool,
    profile: Option<Hero>,
    column: usize,
    keyboard: bool,
    #[cfg(not(target_arch = "wasm32"))]
    path: Option<PathBuf>,
    dirty: bool,
    failed: bool,
    controls_dirty: bool,
    controls_failed: bool,
    #[cfg(target_arch = "wasm32")]
    save_browser: bool,
    muted: bool,
    pub(super) toggle_mute: bool,
    test: bool,
    focus: usize,
    drag: Option<usize>,
    confirm_quit: bool,
    // Dip the score to hear previews on the character selection screen.
    listen: f32,
}

#[derive(Clone, Copy)]
pub(super) struct Context {
    pub hero: Option<Hero>,
    pub taken: [bool; HEROES.len()],
    pub room: bool,
    pub online: bool,
    pub hosting: bool,
    pub picker: bool,
}

#[derive(PartialEq, Eq, Debug)]
pub(super) enum Action {
    None,
    Lobby,
    Leave,
    Quit,
}

impl Settings {
    pub(super) fn new(args: &Args) -> Self {
        // Never read or change anyone's preferences during a test or capture.
        let live = !cfg!(test) && !args.bench && !args.script;
        #[cfg(not(target_arch = "wasm32"))]
        let path = live.then(preference_path).flatten();
        #[cfg(not(target_arch = "wasm32"))]
        let levels = path.as_deref().and_then(Levels::read);
        #[cfg(target_arch = "wasm32")]
        let levels = live
            .then(|| crate::browser::load(STORED)?.parse_levels())
            .flatten();
        #[cfg(not(target_arch = "wasm32"))]
        let casting = path.as_deref().and_then(Casting::read);
        #[cfg(target_arch = "wasm32")]
        let casting = live
            .then(|| serde_json::from_str(&crate::browser::load(CONTROLS)?).ok())
            .flatten();
        Self {
            #[cfg(not(target_arch = "wasm32"))]
            path,
            levels: levels.unwrap_or_default(),
            casting: casting.unwrap_or_default(),
            #[cfg(target_arch = "wasm32")]
            save_browser: live,
            muted: args.mute,
            ..Self::default()
        }
    }

    pub(super) fn cast_mode(&self, hero: Hero, slot: usize) -> CastMode {
        if !(C..=SHIFT).contains(&slot) {
            return CastMode::Quick;
        }
        self.casting
            .custom(hero, slot)
            .unwrap_or(self.casting.global[slot - C])
    }

    pub(super) fn set_cast_mode(
        &mut self,
        hero: Option<Hero>,
        slot: usize,
        mode: Option<CastMode>,
    ) {
        if !(C..=SHIFT).contains(&slot) {
            return;
        }
        if let Some(hero) = hero {
            if self.casting.custom(hero, slot) == mode {
                return;
            }
            let overrides = self.casting.heroes.entry(hero.name().into()).or_default();
            overrides[slot - C] = mode;
            if overrides.iter().all(Option::is_none) {
                self.casting.heroes.remove(hero.name());
            }
        } else {
            let global = &mut self.casting.global[slot - C];
            if *global == mode.unwrap_or_default() {
                return;
            }
            *global = mode.unwrap_or_default();
        }
        self.controls_dirty = true;
    }

    fn flush(&mut self) {
        if self.dirty && self.drag.is_none() {
            #[cfg(not(target_arch = "wasm32"))]
            if let Some(path) = &self.path {
                self.failed = save(path, &self.levels).is_err();
            }
            #[cfg(target_arch = "wasm32")]
            if self.save_browser {
                self.failed = !serde_json::to_string(&self.levels)
                    .is_ok_and(|text| crate::browser::store(STORED, &text));
            }
            self.dirty = false;
        }
        if self.controls_dirty {
            #[cfg(not(target_arch = "wasm32"))]
            if let Some(path) = &self.path {
                self.controls_failed =
                    save(&path.with_file_name("controls.json"), &self.casting).is_err();
            }
            #[cfg(target_arch = "wasm32")]
            if self.save_browser {
                self.controls_failed = !serde_json::to_string(&self.casting)
                    .is_ok_and(|text| crate::browser::store(CONTROLS, &text));
            }
            self.controls_dirty = false;
        }
    }

    pub(super) fn close(&mut self) {
        self.open = false;
        self.controls_tab = false;
        self.profile = None;
        self.keyboard = false;
        self.drag = None;
        self.confirm_quit = false;
        self.block_mouse = true;
        self.flush();
    }

    // True when the local player requested a sample of the active hero.
    pub(super) fn mix(
        &mut self,
        sound: &mut Sound,
        music: bool,
        reel: bool,
        audition: bool,
        playing: bool,
    ) -> bool {
        if std::mem::take(&mut self.toggle_mute) {
            sound.mute(!sound.muted());
        }
        self.muted = sound.muted();
        let gain = |v: u8| v as f32 * 0.01;
        sound.volume(gain(self.levels.master));
        sound.effects_volume(if reel { 0. } else { gain(self.levels.effects) });
        sound.music_volume(if music && !reel {
            gain(self.levels.music)
        } else {
            0.
        });
        if music && !reel {
            if audition {
                self.listen = 1.15;
            }
            let level = if self.listen > 0. {
                0.20
            } else if playing {
                0.84
            } else {
                1.
            };
            sound.music_embedded("crossing.flac", MUSIC, level);
        }
        std::mem::take(&mut self.test)
    }

    pub(super) fn update(&mut self, input: &UiInput, open_with_mouse: bool) -> bool {
        self.listen = (self.listen - input.dt).max(0.);
        if self.open {
            if input.back {
                self.close();
            }
            return true;
        }
        if input.back || open_with_mouse {
            self.open = true;
            self.focus = 0;
            self.drag = None;
            self.confirm_quit = false;
            self.listen = 0.;
            return true;
        }
        false
    }
}

#[cfg(test)]
mod tests;
