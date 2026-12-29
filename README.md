# AFOR RogueLike · Echo Legion

A single-player action roguelike for Windows, built on Susuki. Take one of ten AFOR heroes down **The Old Road**. Clear ten rooms, turn enemy attacks against each other, and break the chains of the final boss.

[Controls](docs/PLAY.txt) · [Bestiary](docs/screenshots/Bestiary.png) · [Run details](docs/screenshots/Run-Details.png) · [Build the Windows package](#build-the-windows-package)

![Varek and the ten playable AFOR heroes on the selection screen](docs/screenshots/Heroes.png)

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
| 1, 2, 3 | Choose an Echo between rooms. In combat, switch Bekonto's bolts between Venom, Frost and Blast. |
| G | Drink at the fountain after Room 5 |
| Hold Tab | Pause time to inspect your eight skills and collected Echoes |
| Esc | Pause, restart, return to hero selection or quit |
| M | Toggle sound |

## The Old Road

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

### Room 5 · Bell Dancer

Move across the marked strip before the bells clash. At half HP, the dancer adds a second strike at a right angle to the first. The dashed lines show where it will land. After the first strike, you have 0.9 seconds to step back into the space it leaves. Dodge the entire sequence and the dancer is vulnerable for 1.6 seconds.

After the fight, approach the [healing fountain](docs/screenshots/Fountain.png) in the center and press **G** to [restore your HP](docs/screenshots/Full-Health.png).

![The Bell Dancer winds up Bell Clash against Varek](docs/screenshots/Bell-Dancer.png)

### Rooms 6–9 · Elites

Watch the [gold crowns](docs/screenshots/Elites.png). An elite ram charges back if it misses. Lure one into a thread or another enemy. A Mourning Moth can interrupt a Lamplighter's revival if you steer its dive onto the lantern.

[Star Boy in Room 9](docs/screenshots/Star-Boy.png)

### Room 10 · Knell

Dodge the palm strike and jump over the low shockwave. When the first seal appears, leave **A** on one side of the gold link. Cross to the other side for **B** 1.2 seconds later, then step out of the strip. If the strip cuts through the link, Knell falls for 2.2 seconds and takes 35% more damage. At half HP the other chain opens. Break that link to prevent an extra shockwave from seal B.

![Scorch faces Knell on The Old Road](docs/screenshots/Knell.png)

## Echoes

After each of the first nine rooms, [choose one of three Echoes](docs/screenshots/Echoes.png). Repeated choices stack. The bonuses last for the current run. Death, restarting, switching heroes or quitting resets your progress. There are no mid-run saves or permanent upgrades.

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

- [Run flow and game state](src/bin/field/roster/duel/rogue/mod.rs)
- [Heroes, enemy names, room tuning, Echoes and English skill tips](src/bin/field/roster/duel/rogue/content.rs)
- [Enemy behavior](src/bin/field/roster/duel/rogue/actors.rs) and [AFOR combat integration](src/bin/field/roster/duel/rogue/contact.rs)
- [Pixel volume generator](art/echo.mjs), [effects](src/bin/field/roster/duel/rogue/paint.rs) and [attack markers](src/bin/field/roster/duel/rogue/floor.wgsl)
- [Interface](src/bin/field/roster/duel/rogue/panel.rs), [capture scenes](src/bin/field/roster/duel/rogue/demo.rs) and [tests](src/bin/field/roster/duel/rogue/tests.rs)

The generated art ships in `assets/echo`. After changing a model, run `node art/echo.mjs` with Node.js 22 or later, then rebuild the package to refresh the prepared assets.

### Tests and capture scenes

The campaign suite includes a full-roster combat test, English UI checks and text-width limits for the bitmap font. The automatic pilot sends movement and skill inputs. A complete Scorch run reached the [victory screen](docs/screenshots/Victory.png).

```powershell
cargo test --release --offline --locked --bin field rogue:: -- --include-ignored --test-threads=2
cargo test --release --offline --locked --bin field -- --test-threads=4
```

To capture a screen, use a release build and the benchmark flag. The regular game always opens at hero selection.

```powershell
.\target\release\field.exe --bench --scene echo-guide-8 --frames 84 --shot out/bestiary.png --shot-scale 1
.\target\release\field.exe --bench --scene echo-details-SilverStorm --frames 45 --shot out/skills.png --shot-scale 1
.\target\release\field.exe --bench --scene echo-run-Scorch --frames 10020 --shot out/scorch.png --shot-scale 1
```
