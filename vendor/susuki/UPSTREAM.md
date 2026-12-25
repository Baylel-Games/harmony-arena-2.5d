# Susuki in Harmony Arena

This snapshot uses [Baylel Games / Susuki v0.2.0](https://github.com/Baylel-Games/susuki/tree/4b40e352591ca3d91838be70042d02cac02f7b17), commit `4b40e352591ca3d91838be70042d02cac02f7b17` on 24 December 2026. The vendored manifest and game lockfile both record version 0.2.0. See the [MIT license](LICENSE).

The snapshot includes the engine sources, Cargo manifest, license and selected docs. The upstream implementation provides instanced scenery in `src/render/stacks.rs` and the [cinematic sequence API](docs/cinematics.md). The root project owns the application lockfile and the game assets.

## Local integration points

Susuki 0.2.0 includes the upstream model cache, moving stack batches (PR #8), projected GPU shadows (PR #7) and ordered runs of shared scenery (PR #5). The draw loop can resume sharing after a moving object. The game test `shared_runs_resume_after_a_split_fighter_without_sharing_his_legs` covers the interaction with partial body layers. GPU timing for the window title is asynchronous and the lighting shader skips the floor calculation for fully covered pixels. The opt-in moving batch and static shadow projection stay off in the duel. Its actors are continuously animated, often scaled or tilted, and the empty courtyard has no stationary stack to project. Partial stacks are excluded from both optimizations. The lab scenes and engine tests exercise both upstream features.

- `src/app.rs` maps hero controls and private lobby actions, releases held buttons on focus loss and handles the Windows game window. The opt-in Play::text_input hook lets a lobby code field consume text, editing commands and paste before regular shortcuts. The `HeroKeys.click_at` press position uses the same letterboxed picture coordinates as the skill bar. Hero mode is opt-in. The normal cutscene input policy still locks movement.
- `src/assets.rs`, `src/render.rs` and the slice and slab shaders support the compact indexed atlas used by the roster. Sparse indexed planes store a short span table to omit clear margins. The loader uses odd texel addresses for these planes and even ones for dense planes. Both formats keep the original palette, dimensions and alpha codes. The upright slice shader corrects the residual of the vertical division before choosing a texture row. This avoids an off-by-one sample at exact texel boundaries on the tested Radeon Vulkan driver.
- `src/scene.rs` retains per-object animated layer ranges and keeps partial objects out of static instancing. `src/scene.rs` and `src/collide.rs` make the deterministic state clonable for rollback.
- `src/sound.rs` exposes separate user gains for clips and looping music. Clip gain changes fade on the audio thread, including clips already in flight. The master still controls the entire mix, including the independent cinematic score.
- `src/ui.rs` and `src/shaders/ui.wgsl` retain the custom RGBA UI sheet, hero portraits and skill icons.

The game owns network connections, the duel simulation and all trailer direction. The code lives in `src/bin/field/net.rs` and `src/bin/field/roster/duel` at the project root. Updating the engine requires carrying the local integration points forward and checking both the upstream examples and the Harmony Arena tests.
