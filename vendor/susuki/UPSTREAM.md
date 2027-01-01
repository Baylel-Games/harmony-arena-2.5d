# Susuki in Harmony Arena

The engine is based on [Baylel Games / Susuki v0.3.0](https://github.com/Baylel-Games/susuki/tree/1173718a469456c565fa6a9fd8d44e0253427e7a), commit `1173718a469456c565fa6a9fd8d44e0253427e7a` from 29 December 2026. Both the vendored manifest and the game lockfile record 0.3.0. See the [MIT license](LICENSE).

The snapshot includes the engine sources, Cargo manifest, license and selected docs. The upstream implementation provides instanced scenery in `src/render/stacks.rs` and the [cinematic sequence API](docs/cinematics.md). The root project owns the application lockfile and the game assets.

## Local integration points

`HeroKeys.dash_at` records the pointer on the Shift key press. It uses the same picture coordinates as `click_at` so Silver Storm can aim a charge even if the pointer moves before the next redraw.

Susuki supplies action bindings, bitmap fonts and localization, configurable lighting, automatic atlas selection and prepared release assets. The game retains its own bindings, UI sheet, network state and streamed web pack. The duel uses shared scenery runs and keeps partial animated stacks out of instancing. The lab scenes and engine tests exercise moving batches and projected shadows.

- `src/app.rs` maps hero controls and private lobby actions, releases held buttons on focus loss and handles the Windows game window. Digit 7 selects Elder while F7 remains the lobby shortcut. Elder uses the shared right-button hold state for branch throws. The opt-in Play::text_input hook lets a lobby code field consume text, editing commands and paste before regular shortcuts. In hero mode the game and UI share the mouse or touch position at press time. The skill bar and `HeroKeys.click_at` use the same letterboxed picture coordinates. A move before redraw updates hover on the next frame. Hero mode is opt-in. The normal cutscene input policy still locks movement.
- The upstream atlas loader chooses compact indexed or RGBA storage. Use `Assets::slice_pixel` for CPU readback. The game tests compare decoded colours, glow and transparency with the source art. The slice shader keeps the upstream texel boundary correction for Radeon.
- `src/scene.rs` retains per-object animated layer ranges and keeps partial objects out of static instancing. `src/scene.rs` and `src/collide.rs` make the deterministic state clonable for rollback. Clones of `World` share the immutable collision grid through `std::sync::Arc` so rollback snapshots avoid copying the entire map index.
- `src/sound.rs` exposes separate user gains for clips and looping music. Clip gain changes fade on the audio thread, including clips already in flight. The master still controls the entire mix, including the independent cinematic score.
- `src/app.rs` exposes held E through `HeroKeys.e_held` for Ze's local grappling practice. The skill press remains a separate input.
- `src/ui.rs` appends the RGBA portraits and skill icons below the active font. The renderer uploads both in one texture. The image offset follows the font height, including extra glyphs.
- Native builds can use `AFOR.exe --bake AFOR.susuki`. Keep that directory beside its matching executable. Regenerate it when the source art or engine changes. Use `--source-assets` to bypass it.
- The browser uses `app::web_static` and `files::mount_static` for the embedded files. The game passes its streamed atlas to `app::web_assets`. The upstream `web_prepared` entry point remains available for Susuki's own loader.
- `Globals::shadow` carries the engine's shadow settings. The game keeps its effect parameters in `Globals::game_fx` and seven vectors per player in `Globals::player_fx`. Keep the Rust layout and the WGSL light pass in sync for player effects, team highlights and replays.

The game owns network connections, the duel simulation and all trailer direction. The code lives in `src/bin/field/net.rs` and `src/bin/field/roster/duel` at the project root. Updating the engine requires carrying the local integration points forward and checking both the upstream examples and the Harmony Arena tests.
