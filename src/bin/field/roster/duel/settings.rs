//! Local user preferences and menu state never enter the rollback snapshot.
use super::*;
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
// The browser build keeps these levels in the page's storage instead.
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
impl Levels {
    fn read(path: &Path) -> Option<Self> {
        let v: Self = serde_json::from_slice(&std::fs::read(path).ok()?).ok()?;
        (v.master <= 100 && v.music <= 100 && v.effects <= 100).then_some(v)
    }
    fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
        let bytes = serde_json::to_vec_pretty(self)?;
        std::fs::write(&tmp, bytes)?;
        if let Err(e) = std::fs::rename(&tmp, path) {
            let _ = std::fs::remove_file(&tmp);
            return Err(e);
        }
        Ok(())
    }
    fn row(&mut self, i: usize) -> &mut u8 {
        match i {
            0 => &mut self.master,
            1 => &mut self.music,
            _ => &mut self.effects,
        }
    }
}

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
    path: Option<PathBuf>,
    dirty: bool,
    failed: bool,
    muted: bool,
    toggle_mute: bool,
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
        // Bench captures have a repeatable reference mix. Never read or
        // change anyone's volume preferences during a test or capture.
        let path = if cfg!(test) || args.bench || args.script {
            None
        } else {
            preference_path()
        };
        #[cfg(not(target_arch = "wasm32"))]
        let levels = path.as_deref().and_then(Levels::read);
        #[cfg(target_arch = "wasm32")]
        let levels = (!args.bench && !args.script)
            .then(|| crate::browser::load(STORED)?.parse_levels())
            .flatten();
        let levels = levels.unwrap_or_default();
        Self {
            path,
            levels,
            muted: args.mute,
            ..Self::default()
        }
    }

    fn flush(&mut self) {
        if self.dirty && self.drag.is_none() {
            if let Some(path) = &self.path {
                self.failed = self.levels.save(path).is_err();
            }
            #[cfg(target_arch = "wasm32")]
            if let Ok(text) = serde_json::to_string(&self.levels) {
                self.failed = !crate::browser::store(STORED, &text);
            }
            self.dirty = false;
        }
    }

    pub(super) fn close(&mut self) {
        self.open = false;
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
        let master = gain(self.levels.master);
        #[cfg(all(feature = "playgama", target_arch = "wasm32"))]
        let master = if crate::browser::muted() { 0.0 } else { master };
        sound.volume(master);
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
