# Susuki in Harmony Arena

The source snapshot follows [Baylel Games / Susuki](https://github.com/Baylel-Games/susuki/tree/d4fc4709faea391adaafdc6d001e0996651cd435) on `main` at `d4fc4709faea391adaafdc6d001e0996651cd435`, dated 24 December 2026. This is seven commits after the v0.1.0 tag. The Cargo package version remains 0.1.0. See the [MIT license](LICENSE).

The snapshot includes the engine sources, Cargo manifest, license and selected docs. The upstream implementation provides instanced scenery in `src/render/stacks.rs` and the [cinematic sequence API](docs/cinematics.md). The root project owns the application lockfile and the game assets.

## Local integration points

The 24 December update includes the upstream model cache, moving stack batches (PR #8) and the projected GPU shadow mask (PR #7). Shared scenery automatically reuses the resident layer data. The opt-in moving batch and static shadow projection stay off in the duel. Its actors are continuously animated, often scaled or tilted, and the empty courtyard has no stationary stack to project. Partial stacks are excluded from both optimizations. The lab scenes and engine tests exercise both upstream features.

- `src/app.rs` maps hero controls and private duel actions, releases held buttons on focus loss and handles the Windows game window. Hero mode is opt-in. The normal cutscene input policy still locks movement.
- `src/assets.rs`, `src/render.rs` and the slice and slab shaders support the compact indexed atlas used by the roster. Sparse indexed planes store a short span table to omit clear margins. The loader uses odd texel addresses for these planes and even ones for dense planes. Both formats keep the original palette, dimensions and alpha codes. The upright slice shader corrects the residual of the vertical division before choosing a texture row. This avoids an off-by-one sample at exact texel boundaries on the tested Radeon Vulkan driver.
- `src/scene.rs` retains per-object animated layer ranges and keeps partial objects out of static instancing. `src/scene.rs` and `src/collide.rs` make the deterministic state clonable for rollback.
- `src/ui.rs` and `src/shaders/ui.wgsl` retain the custom RGBA UI sheet, hero portraits and skill icons.

The game owns network connections, the duel simulation and all trailer direction. The code lives in `src/bin/field/net.rs` and `src/bin/field/roster/duel` at the project root. Updating the engine requires carrying the local integration points forward and checking both the upstream examples and the Harmony Arena tests.
