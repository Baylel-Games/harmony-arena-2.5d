# AFOR on Playgama

This desktop WebGPU build uses the Playgama Bridge SDK and the multiplayer service associated with AFOR's public game token. Only that client identifier belongs in `playgama-bridge-config.json`. The usual browser and native builds keep their iroh rooms. Players need the same edition to meet.

## Build locally

Use the Rust, LLVM and wasm-bindgen versions from the main README, Node 22 or newer and Python 3. Run these steps from the repository root, one at a time. Keep the workstation's resource guard active for the build and browser test. The browser test requires Chrome, Playwright and internet access.

```powershell
$env:CARGO_BUILD_JOBS = "1"
$env:RAYON_NUM_THREADS = "1"
npm ci --prefix art/playgama --ignore-scripts
node art/web/build.mjs --playgama
python -B art/web/notices.py --playgama
python -B art/playgama/package.py
node art/web/serve.mjs --playgama 8788
```

Open [the local game](http://127.0.0.1:8788/) in Chrome or Edge. Stop the server with Ctrl+C. The ZIP is written next to `out/playgama` and contains the game, Bridge, configuration and notices. Packaging checks the ZIP root, file list, uncompressed size and all WebAssembly chunks. These commands do not upload the game.

## Play

Press **F7** to create a private room. Select **SET 1V1** for two people. Press **F7** again to copy the code, or read the eight characters on screen. The guest presses **F8**, types the code and presses **Enter** to join. After choosing heroes, the guest presses **Enter** to ready up, then the host presses **Enter** to start.

Press **P** or click **Menu** during play to open audio settings. In practice or a bot match, **Resume** continues play and **Heroes** returns to the picker. **Esc** stays available to the browser. During a match, the host can use **F8** to return the group to the lobby, then **Tab** to change maps. **F9** leaves the room. When Bridge rooms are unavailable, practice and bot play remain available.

## Test

```powershell
node --test --test-concurrency=1 art/playgama/rooms.test.mjs art/playgama/platform.test.mjs
node art/playgama/test.mjs --square
node art/playgama/test.mjs
```

The first command exercises adapter behavior with test doubles. The square test uses pointer clicks at 640×640 to start a bot match, spend a skill point, open the menu, resume and return to the picker. Inspect `out/pg-test/square-playing.png` to check that both core values clear the XP panel. The last command runs two isolated Chrome contexts against the compiled game and a temporary hidden room on Playgama's relay. It checks audio preference storage, menu controls, launch, ready, input ordering, map changes and room cleanup. It saves screenshots to `out/pg-test`. Playwright must be resolvable by Node, either via a local install or `NODE_PATH`.

For platform events and interstitials, use Playgama's [QA Tool](https://developer.playgama.com/qa-tool) against a local server. During solo play, the platform pause signal freezes scene time and mutes audio. Active network games keep exchanging neutral inputs so the other players can continue. A solo return to hero selection can show an interstitial. Multiplayer never requests one. If the original host leaves or the connection is lost, the match ends because the transport cannot replay missing frames.

The two-client test covers both 1v1 maps. Full three- and four-player browser matches and Playgama's upload-time checks require separate verification.
