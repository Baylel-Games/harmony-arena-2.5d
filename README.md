# AFOR RogueLike · Echo Legion

A single-player action roguelike for Windows, built on Susuki. Lead one of ten AFOR heroes into **The Weeping Grove**. Cross the maple gardens, duel the Bell Dancer and break Knell's chains at the top of the temple.

[Controls](docs/PLAY.txt) · [20 build örneği (Türkçe)](docs/Builds-TR.md) · [Bestiary](docs/grove/Bestiary.png) · [Run details](docs/grove/Run-Details.png) · [Build the Windows package](#build-the-windows-package)

![Varek and the ten playable AFOR heroes on the selection screen](docs/grove/Heroes.png)

## Start a run

**Windows package.** Open `AFOR RogueLike.exe`. Keep the matching `AFOR RogueLike.susuki` folder beside it for faster startup. The executable also contains the source assets. You can play offline without installing Susuki.

**From source.** Install Git, Rust with the stable MSVC toolchain and the Visual Studio C++ Build Tools on Windows. Cargo downloads dependencies on the first build.

```powershell
git clone --branch RogueLike --single-branch https://github.com/Baylel-Games/harmony-arena-2.5d.git Afor_RogueLike
Set-Location Afor_RogueLike
cargo run --locked --release --bin field
```

Choose a portrait with the mouse, arrow keys or a shortcut, then press **Enter**. Try Scorch for ranged attacks or Varek for a close fight. Open the **Bestiary** to watch the enemies move and learn how to counter each attack. Press **1–8** to inspect an enemy.

| Key | Hero | Key | Hero |
| --- | --- | --- | --- |
| 1 | Kumbaba | 6 | Star Boy |
| 2 | Scorch | 7 | Elder |
| 3 | Abar'aku | 8 | Saya |
| 4 | Colossus | 9 | Varek |
| 5 | Bekonto | B | Silver Storm |

Master Ghoul and Liora sit out this campaign. Returning to hero selection ends your current run.

| Control | Action |
| --- | --- |
| WASD and mouse | Move and aim |
| Left and right mouse buttons | Primary and secondary attacks |
| C, Q, E, R | Hero skills |
| Shift and Space | Dash and jump |
| 1, 2, 3 | Choose a reward between rooms. In combat, switch Bekonto's bolts between Venom, Frost and Blast. |
| G | Drink at the fountain after Room 5 |
| F | Toggle the full map in any room. Combat continues while the map is open. |
| Hold Tab | Pause to inspect skill ranks, your special and collected Echoes |
| Esc | Pause, restart, return to hero selection or quit |
| M | Toggle sound |

## Zone I · The Weeping Grove

The path winds through ten parts of one mountain shrine. Gold leaves and moss give way to the red maples of Autumn Court. Beyond the fountain, paper lanterns drift across dark water. The last three rooms climb past bronze bells and chains to the High Belfry. Listen for a bell at the start of each fight. It grows louder as you climb.

Every room has two or three enemy types. The first four rooms ease you into combat with lower health and damage. From Room 6 onward, gold crowns mark elite enemies with follow-up attacks. In both boss fights, reinforcements arrive at half health.

| Room | Name | Enemies | Waves | Enemies before revivals |
| --- | --- | --- | ---: | ---: |
| 01 | The First Whistle | Mossback Ram, Splitbeak | 2 | 4 |
| 02 | Crimson Stitch | Threadweaver, Mossback Ram | 2 | 6 |
| 03 | Hollow Center | Mauler, Splitbeak, Threadweaver | 2 | 6 |
| 04 | Stone Watch | Mossback Ram, Mauler, Splitbeak | 3 | 8 |
| 05 | Bell Dancer | Bell Dancer, Splitbeak | 2 | 2 |
| 06 | Violet Shadow | Mourning Moth, Lamplighter, Mossback Ram | 3 | 8 |
| 07 | Broken Thread | Threadweaver, Splitbeak, Mourning Moth | 3 | 9 |
| 08 | Undying Flame | Mauler, Mourning Moth, Lamplighter | 3 | 10 |
| 09 | The Last Guard | Mossback Ram, Threadweaver, Mauler | 3 | 12 |
| 10 | The Third Bell | Knell, two Mourning Moths | 2 | 3 |

The run starts with 68 enemies across all rooms. A Lamplighter can revive a fallen enemy. Defeating it again adds another kill. Breaking needles does not count.

**Healing globes.** Every tenth kill drops a green globe worth 10% of your maximum HP. Walk near it to collect it. Clearing a room draws in any remaining globes. Your kill counter and current HP carry over between rooms. Your skills start each room ready to use.

### Try any room

The Windows shortcuts open a safe preview. **Play The Weeping Grove** starts on Room 1, **Play Crimson Stitch** on Room 2 and **Play The Final Ascent** on Room 6. The earlier **Play The Old Road** shortcut also opens Room 1 of the Grove. Click any room number or use **1–9** and **0** for Room 10. Press **Enter** or move with **WASD** to play as Varek. Press **Esc** at the landing to choose another hero. During a fight launched this way, press **Esc** and choose **Room Select** to try another room. Each fresh start gives you full health, zero kills and an empty build.

Open **Explore Original Themes** to play the [ten original environments](docs/Environment-Archive.md). Each one has its original materials, scenery and lighting.

In Rooms 1–4 and 6–9, clear every wave and walk into the glowing north gate. Choose a reward to continue. Press **F** to switch between the full map and follow view. The camera returns to follow view in the next room.

### Room 1 · The First Whistle

Two stone paths meet under gold and copper trees at **Maple Approach**. Walk over one of the three mint trails to gain **Tailwind**. You run 60% faster for 2.2 seconds. Sidestep the ram, then follow a diagonal path to close in on Splitbeak. Each trail recharges separately in four seconds.

![Maple Approach and its three wind trails](docs/grove/Maple-Approach.png)

### Room 2 · Crimson Stitch

The Threadweaver sets its first trap across the broad stone bridge in **Amber Crossing**. Step aside and let a Mossback Ram break the thread, or bait a charge into a mossy pillar. The west path and east timber bridge let you move around either pool.

![Crimson Stitch with the first thread and charge lined up across the main bridge](docs/grove/Amber-Crossing.png)

### Room 3 · Hollow Center

A pit separates the two sides of **The Wishing Well**. Step through a violet gate to cross it instantly. The pair recharges in three seconds. Leave the arrival ring before returning. The north and south paths stay open, and arrows can still cross the gap.

![A pair of violet gates across the pit in The Wishing Well](docs/grove/Wishing-Well.png)

### Room 4 · Stone Watch

Three pressure plates lie between the carved rams on **Wardens' Walk**. You and the monsters can trigger them. The red outline closes over 0.92 seconds. Jump or step clear before the spikes rise. A monster caught on the grate takes 32 damage and a short stun. Each plate retracts after 0.6 seconds and needs 3.1 seconds to reset.

![The three spike plates and the stone rams on Wardens' Walk](docs/grove/Wardens-Walk.png)

### Room 5 · Bell Dancer

Four gold bells surround the dance floor of **Autumn Court**. Bait Bell Clash across a bell and dodge out of the marked strip. Each bell can return 30 damage once. Lining up two bells returns 60 damage in one strike.

At half HP, the dancer adds a second strike at a right angle to the first. The dashed lines show where it will land. After the first strike, you have 0.9 seconds to step back into the space it leaves. Dodge the entire sequence and the dancer is vulnerable for 1.6 seconds.

After the fight, approach the [healing fountain](docs/grove/Fountain.png) in the center and press **G** to [restore your HP](docs/grove/Full-Health.png).

![The Bell Dancer winds up Bell Clash against Varek](docs/grove/Bell-Dancer.png)

### Room 6 · Violet Shadow

Floating lanterns mark the four inlets of **Lantern Pools**. Two bamboo bridges cross the winding central path. Run through the mint wind trails to outrun a diving Mourning Moth. If you can lure the moth onto a Lamplighter, the dive interrupts its revival.

![The wind trails and bamboo crossings of Lantern Pools](docs/grove/Lantern-Pools.png)

### Room 7 · Broken Thread

Two shafts split **The Bound Garden**. Red prayers hang from the bare trees above the mist. Step through a cyan gate to sever any red thread crossing the dotted line between the two gates. That includes threads the spider is still spinning. Leave the far gate before using the pair again. Both gates recharge in three seconds.

![The Threadweaver lays a strand across the route between the gates](docs/grove/Bound-Garden.png)

### Room 8 · Undying Flame

Three blue seals guard the red carpet in the **Hall of Offerings**. Step on one to deal 16 damage and stun enemies in the circle for 1.65 seconds. Catch an elite Lamplighter to break both revival tethers. Each seal recharges separately in nine seconds.

![Varek faces a Lamplighter, a Mauler and a Mourning Moth](docs/grove/Hall-of-Offerings.png)

### Room 9 · The Last Guard

**The Chain Stair** winds between two rows of suspended bells. A grate fires 0.92 seconds after a footstep. Lure a ram onto it and jump or sidestep the spikes. Watch the [gold crowns](docs/grove/Elites.png). An elite ram charges back if it misses. A ram can also break a spider thread.

![The three offset traps along the temple stair](docs/grove/Chain-Stair.png)

[Star Boy on the Chain Stair](docs/grove/Star-Boy.png)

### Room 10 · The Third Bell

Knell guards the brass dial of **The High Belfry**. Dodge its palm and jump the low shockwave. When the first seal appears, leave **A** on one side of the gold link. Run to the other side for **B** 1.2 seconds later, then step out of the strip. If the gold link is between the seals, the chain snaps, the ring goes quiet and Knell takes 35% more damage during a 2.2 second stagger. Otherwise, avoid both the strip and the glowing ring on the dial.

At half HP, [two moths descend](docs/grove/Knell-Phase-Two.png), the opposite chain opens and the outer ring lights up. Break that link to stun the moths and prevent an extra shockwave from B. Finish the fight by clearing any surviving moths.

![Varek has trapped the gold link between the two seals in the High Belfry](docs/grove/Knell.png)

[The broken chain and the opening to attack Knell](docs/grove/Knell-Stagger.png)

## Build your hero

After each of the first nine rooms, [pick one of three cards](docs/grove/Echoes.png) by clicking it, pressing **1–3** or using the arrow keys and **Enter**. After the first room you [choose between three different skills](docs/grove/First-Choice.png). Later choices also include passive Echoes and instant healing.

Hover over a skill card or use the arrow keys in Rooms 1–4 to preview the special it could unlock. Hold **Tab** to compare a card with your current build. You can also review your final build on the results screen.

Each of your hero's eight skills has two ranks. The card shows the current value and the new total. For example, Varek's Whipnado goes from six to eight to ten spins in three seconds. Each spin deals 11 damage.

After Room 5, press **G** at the fountain for a full heal. [The Bell Dancer's gift](docs/grove/Bell-Dancer-Gift.png) offers a special for skills you've already upgraded. Rank I is enough. This is your only chance to choose a special. If you have fewer than three eligible skills, Echoes fill the remaining slots. A skill with a special can still reach Rank II later.

Try **Vortex** on Whipnado to pull enemies in on the first spin and hit twice on the last. With Scorch, **Guided Rain** sends Bombardment meteors toward burning foes. Use Lava Wave to set them alight first.

The skill bar shows your ranks in teal and your special in gold. Hold **Tab** to [inspect the full build](docs/grove/Run-Details.png). Health carries between rooms and your skills recharge. Death, restarting, switching heroes or quitting resets the build. There are no mid-run saves or permanent upgrades.

### Echoes

Repeated passive Echoes stack. Life Essence takes effect immediately.

| Echo | Effect per pick |
| --- | --- |
| Keen Steel | Deal 12% more damage per hit. |
| Stone Heart | Add 10% of your base HP to both current and maximum HP. |
| Bronze Armor | Take 8% less damage from enemy attacks. |
| Forked Lightning | Every fifth direct hit deals 22 extra damage. |
| Emberstone | Each enemy you defeat deals 16 damage to nearby foes. |
| First Light | Block one extra hit per room. |
| Crown of Thorns | Deal 20 damage to any enemy that makes you lose HP. |
| Life Essence | Immediately restore 28% of your maximum HP. |

## Build the Windows package

The `RogueLike` branch starts from AFOR commit `79406d1`. Its vendored Susuki 0.3.0 engine is based on `1173718`. See the [integration notes](vendor/susuki/UPSTREAM.md) and [license](vendor/susuki/LICENSE).

Once the dependencies are cached, run the following command from the project root in PowerShell. It runs the campaign tests, builds the executable, prepares the matching asset files and launches a hidden window for a startup check. The package goes to `out/Afor RogueLike`.

```powershell
.\scripts\Build.ps1 -Test
```

The packaging script runs offline. Run `cargo fetch --locked` first if the cache is incomplete. The script uses Cargo on PATH. If a local Susuki toolchain is installed outside PATH, put the absolute path to the parent of its `cargo` and `rustup` folders on one line in the untracked file `.susuki-toolchain`.

### Project files

- [Grove scenery](art/echo-grove.mjs), [room dressing](src/bin/field/roster/duel/rogue/paint/grove.rs), [floor and water](src/bin/field/roster/duel/rogue/grove.wgsl) and [the original themes](docs/Environment-Archive.md)
- [Run flow and game state](src/bin/field/roster/duel/rogue/mod.rs)
- [Skill ranks and specials](src/bin/field/roster/boons.rs), [shared combat effects](src/bin/field/roster/enhancements.rs) and [upgrade tests](src/bin/field/roster/duel/rogue/tests/upgrades.rs)
- [Heroes, enemy names, room tuning, Echoes and English skill tips](src/bin/field/roster/duel/rogue/content.rs)
- [Enemy behavior](src/bin/field/roster/duel/rogue/actors.rs) and [AFOR combat integration](src/bin/field/roster/duel/rogue/contact.rs)
- [Room plans](src/bin/field/roster/duel/rogue/road/layouts.rs), [collision and routing](src/bin/field/roster/duel/rogue/road.rs), [interactions](src/bin/field/roster/duel/rogue/mechanics.rs) and [trigger tests](src/bin/field/roster/duel/rogue/tests/old_road.rs)
- [The Final Ascent room plans](src/bin/field/roster/duel/rogue/road/chapter.rs), [scenery](art/echo-chapter.mjs), [materials](src/bin/field/roster/duel/rogue/chapter.wgsl), [moving parts](src/bin/field/roster/duel/rogue/paint/chapter.rs) and [tests](src/bin/field/roster/duel/rogue/tests/night_road.rs)
- [The Old Road scenery](art/echo-road.mjs), [the causeway](art/echo-causeway.mjs), [floor materials](src/bin/field/roster/duel/rogue/road.wgsl) and [interactive surfaces](src/bin/field/roster/duel/rogue/devices.wgsl)
- [Pixel volume generator](art/echo.mjs), [effects](src/bin/field/roster/duel/rogue/paint.rs) and [attack markers](src/bin/field/roster/duel/rogue/floor.wgsl)
- [Interface](src/bin/field/roster/duel/rogue/panel.rs), [capture scenes](src/bin/field/roster/duel/rogue/demo.rs) and [tests](src/bin/field/roster/duel/rogue/tests.rs)

The generated art ships in `assets/echo`. The temple bell is a single mono 44.1 kHz effect in `assets/audio/grove-bell.pcm` with signed 16-bit little-endian samples. The effects mixer plays it once per fight. After changing a model, run `node art/echo.mjs` with Node.js 22 or later, then rebuild the package to refresh the prepared assets.

### Tests and capture scenes

The campaign suite includes a full-roster combat test, English UI checks and text-width limits for the bitmap font. The automatic pilot sends movement and skill inputs. A complete Scorch run reached the [victory screen](docs/grove/Victory.png).

```powershell
cargo test --release --offline --locked --bin field rogue:: -- --include-ignored --test-threads=2
cargo test --release --offline --locked --bin field -- --test-threads=4
```

To choose a room in a local build, run `.\target\release\field.exe --scene echo-first-whistle`. Other landing scenes are `echo-crimson-stitch`, `echo-hollow-center`, `echo-stone-watch`, `echo-bell-dancer`, `echo-violet-shadow`, `echo-broken-thread`, `echo-undying-flame`, `echo-last-guard` and `echo-third-bell`. Use `--scene echo-archive` to open the original room selector. For screenshots, use a release build with the benchmark flag. Use `echo-mapN-Varek` for the whole room or `echo-routeN-Varek` for a scripted opening with normal movement. Replace N with the room number from 1 to 10.

```powershell
.\target\release\field.exe --bench --scene echo-guide-8 --frames 84 --shot out/bestiary.png --shot-scale 1
.\target\release\field.exe --bench --scene echo-map2-Varek --frames 111 --shot out/crossing.png --shot-scale 2
.\target\release\field.exe --bench --scene echo-ranks-Scorch --frames 45 --shot out/rewards.png --shot-scale 1
.\target\release\field.exe --bench --scene echo-offer-Varek --frames 45 --shot out/specials.png --shot-scale 1
.\target\release\field.exe --bench --scene echo-details-SilverStorm --frames 45 --shot out/skills.png --shot-scale 1
.\target\release\field.exe --bench --scene echo-route10-Varek --frames 348 --shot out/knell.png --shot-scale 1
.\target\release\field.exe --bench --scene echo-route10-Varek --frames 384 --shot out/chain.png --shot-scale 1
.\target\release\field.exe --bench --scene echo-run-Scorch --frames 10900 --shot out/scorch.png --shot-scale 1
```
