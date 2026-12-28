//! What the page gives the browser build in place of the desktop's clipboard,
//! preference file and command line. Nothing here enters the simulation.
use std::cell::RefCell;
use wasm_bindgen::prelude::*;

#[wasm_bindgen(inline_js = "
export function ha_read() { return navigator.clipboard.readText(); }
export function ha_write(text) {
  const status = document.getElementById('status');
  const show = message => {
    status.textContent = message;
    setTimeout(() => { if (status.textContent === message) status.textContent = ''; }, 3500);
  };
  navigator.clipboard.writeText(text).then(
    () => show('Invite link copied'),
    () => show('Clipboard blocked. Share the lobby code on screen.')
  );
}
export function ha_load(key) { try { return localStorage.getItem(key); } catch (e) { return null; } }
export function ha_store(key, value) {
  try { localStorage.setItem(key, value); return true; } catch (e) { return false; }
}
// An invite link carries the lobby code after the #. It is read once and
// taken off the address so that a reload opens the menu.
export function ha_invite() {
  const fragment = location.hash.slice(1);
  if (fragment) history.replaceState(null, '', location.pathname + location.search);
  try { return decodeURIComponent(fragment); } catch { return ''; }
}
export function ha_link(code) { return location.origin + location.pathname + '#' + code; }
")]
extern "C" {
    #[wasm_bindgen(catch)]
    fn ha_read() -> Result<js_sys::Promise, JsValue>;
    #[wasm_bindgen(catch)]
    fn ha_write(text: &str) -> Result<(), JsValue>;
    fn ha_load(key: &str) -> Option<String>;
    fn ha_store(key: &str, value: &str) -> bool;
    fn ha_invite() -> String;
    fn ha_link(code: &str) -> String;
}

thread_local! {
    static PASTED: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// Ask the browser for the clipboard. The answer arrives on a later frame.
pub fn request_paste() {
    let Ok(promise) = ha_read() else { return };
    wasm_bindgen_futures::spawn_local(async move {
        if let Ok(value) = wasm_bindgen_futures::JsFuture::from(promise).await {
            PASTED.with(|slot| *slot.borrow_mut() = value.as_string());
        }
    });
}
pub fn take_paste() -> Option<String> {
    PASTED.with(|slot| slot.borrow_mut().take())
}
/// Copies an invite link that opens the page and joins the lobby.
pub fn copy_invite(code: &str) -> bool {
    ha_write(&ha_link(code)).is_ok()
}
/// The code of the invite link that opened the page, on the first call only.
pub fn invite() -> Option<String> {
    thread_local!(static ASKED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });
    if ASKED.replace(true) {
        return None;
    }
    Some(ha_invite()).filter(|code| !code.is_empty() && code.len() <= 80)
}
pub fn load(key: &str) -> Option<String> {
    ha_load(key)
}
pub fn store(key: &str, value: &str) -> bool {
    ha_store(key, value)
}

/// The browser inflates each piece directly into this one pre-sized atlas.
/// Starting consumes the loader and transfers its allocation to the renderer.
#[wasm_bindgen]
pub struct ArenaLoader {
    assets: susuki::assets::Assets,
    expected: usize,
}

#[wasm_bindgen]
impl ArenaLoader {
    #[wasm_bindgen(constructor)]
    pub fn new(index: &[u8]) -> Result<ArenaLoader, JsValue> {
        let (mut assets, expected) = crate::web_atlas::decode(index, crate::DIRS)?;
        assets
            .atlas
            .try_reserve_exact(expected)
            .map_err(|_| "Not enough memory for the AFOR textures")?;
        Ok(Self { assets, expected })
    }

    pub fn append(&mut self, chunk: &[u8]) -> Result<(), JsValue> {
        if chunk.len() > self.expected - self.assets.atlas.len() {
            return Err("The texture download exceeds the atlas size".into());
        }
        self.assets.atlas.extend_from_slice(chunk);
        Ok(())
    }

    pub fn start(self) -> Result<(), JsValue> {
        if self.assets.atlas.len() != self.expected {
            return Err("The texture download is incomplete".into());
        }
        let _ = crate::HELP;
        susuki::app::web_prepared(
            crate::DIRS,
            "AFOR — Ancient Fighters of The Realm",
            self.assets,
            &crate::make,
        );
        Ok(())
    }
}
