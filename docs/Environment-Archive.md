# Original environments

Use **Explore Original Themes** in the Windows folder to play the ten environments as they looked before The Weeping Grove. Use **1–9** or **0** for Room 10. Press **Enter** to fight, **F** to change the camera and **Esc** at the landing to choose a hero. The selection lasts through room changes, retries and hero selection. Open the main executable to return to The Weeping Grove.

The two versions share the room plans, combat, traps, rewards and enemies. Room 5 is the original Autumn Court in both versions.

| Room | Original scene | The Weeping Grove | Original scenery | Scene suffix |
| --- | --- | --- | --- | --- |
| 01 | [Windmill Terrace](screenshots/Windmill-Terrace.png) | [Maple Approach](grove/Maple-Approach.png) | Windmills, grain fields and split rail fences | `first-whistle` |
| 02 | [Flooded Causeway](screenshots/Crimson-Stitch.png) | [Amber Crossing](grove/Amber-Crossing.png) | Blue-green pools, pine groves and a ruined crossing | `crimson-stitch` |
| 03 | [The Sunken Vault](screenshots/Sunken-Vault.png) | [The Wishing Well](grove/Wishing-Well.png) | Carved chambers, a sunken shaft and violet portals | `hollow-center` |
| 04 | [Cinder Rampart](screenshots/Cinder-Rampart.png) | [Wardens' Walk](grove/Wardens-Walk.png) | Fortifications, embers and pressure plates | `stone-watch` |
| 05 | [Autumn Court](screenshots/Bell-Dancer.png) | [Autumn Court](grove/Bell-Dancer.png) | Red maples, the bellflower inlay and counterchimes | `bell-dancer` |
| 06 | [Moonwake Marsh](screenshots/Moonwake-Marsh.png) | [Lantern Pools](grove/Lantern-Pools.png) | Reeds, bamboo bridges and moonlit water | `violet-shadow` |
| 07 | [The Loomworks](screenshots/Loomworks.png) | [The Bound Garden](grove/Bound-Garden.png) | Weaving frames, hanging thread and two deep shafts | `broken-thread` |
| 08 | [Ashen Cloister](screenshots/Ashen-Cloister.png) | [Hall of Offerings](grove/Hall-of-Offerings.png) | Tombs, an abbey crossing and frost seals | `undying-flame` |
| 09 | [Siege Foundry](screenshots/Siege-Foundry.png) | [The Chain Stair](grove/Chain-Stair.png) | Cranes, crucibles and two slag channels | `last-guard` |
| 10 | [Cathedral of Chains](screenshots/Knell.png) | [The High Belfry](grove/Knell.png) | Suspended spires, an astronomical dial and celestial light | `third-bell` |

## Open a particular room

The following commands open the same room in each environment. Run them from the Windows package folder. Use a suffix from the table for another room.

```powershell
& '.\AFOR RogueLike.exe' --scene echo-archive-violet-shadow
& '.\AFOR RogueLike.exe' --scene echo-violet-shadow
```

For a reproducible view, use the same hero, room and frame in both captures. The following commands capture Room 8.

```powershell
& '.\AFOR RogueLike.exe' --bench --scene echo-archive-map8-Varek --frames 104 --shot cloister.png --shot-scale 1
& '.\AFOR RogueLike.exe' --bench --scene echo-map8-Varek --frames 104 --shot hall.png --shot-scale 1
```

## Reuse a theme in a later biome

- [Environment selection](../src/bin/field/roster/duel/rogue/road/environment.rs) selects the art set once on launch. Location names for the original environments stay in [Rooms 1–5](../src/bin/field/roster/duel/rogue/road/layouts.rs) and [Rooms 6–10](../src/bin/field/roster/duel/rogue/road/chapter.rs).
- The original scenery generators are [the lower road](../art/echo-road.mjs), [the causeway](../art/echo-causeway.mjs) and [the ascent](../art/echo-chapter.mjs). [The Grove generator](../art/echo-grove.mjs) adds its own volumes under `echo-grove-`. The [manifest](../assets/echo/objects.json) includes both sets.
- The [room renderer](../src/bin/field/roster/duel/rogue/paint/lands.rs) still draws the original [crossing](../src/bin/field/roster/duel/rogue/paint/crossing.rs) and [ascent](../src/bin/field/roster/duel/rogue/paint/chapter.rs). The Grove uses a [separate scenery pass](../src/bin/field/roster/duel/rogue/paint/grove.rs).
- The original [road](../src/bin/field/roster/duel/rogue/road.wgsl), [causeway](../src/bin/field/roster/duel/rogue/causeway.wgsl) and [ascent](../src/bin/field/roster/duel/rogue/chapter.wgsl) materials remain available alongside the [Grove materials](../src/bin/field/roster/duel/rogue/grove.wgsl). The engine derives shorelines, holes and obstacle positions from the [room geometry](../src/bin/field/roster/duel/rogue/road.rs).
- [Regression tests](../src/bin/field/roster/duel/rogue/tests/grove.rs) exercise both sets, check their distinct scenery and compare opening combat with the same seed.

Keep the reference captures in [screenshots](screenshots). The current biome has [its own gallery](grove).
