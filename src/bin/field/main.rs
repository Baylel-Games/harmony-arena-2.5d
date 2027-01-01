#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
mod boran;
#[cfg(not(target_arch = "wasm32"))]
mod ze;
#[cfg(target_arch = "wasm32")]
mod browser;
#[cfg(target_arch = "wasm32")]
#[path = "../../web_atlas.rs"]
mod web_atlas;
mod combat;
mod fire;
#[cfg(all(feature = "ghoul", not(target_arch = "wasm32")))]
mod ghoul;
#[path = "ghoul/kit.rs"]
mod ghoul_kit;
#[path = "ghoul/visuals.rs"]
mod ghoul_visuals;
mod kumbaba;
mod meadow;
mod net;
mod roster;
mod strike;
use strike::{Contact, Group, Strike};
mod tempo;
mod timing;
use roster::{Hero, Roster};
use tempo::{RUN, WALK};
#[cfg(test)]
mod tests;

use meadow::{HOME, V};
use std::f32::consts::{PI, TAU};
use std::sync::Arc;
#[cfg(not(target_arch = "wasm32"))]
use susuki::files;
use susuki::{
    app::{self, Args, Frame, Keys, Play, Setup},
    assets::Assets,
    collide::World,
    scene::{facing, screen_to_world, Motion, Object, Pusher, Rng, Scene},
};

#[cfg(all(not(test), not(target_arch = "wasm32")))]
const PACK: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/field.pack"));

#[cfg(test)]
fn test_pack() -> &'static [u8] {
    static PACK: std::sync::OnceLock<Vec<u8>> = std::sync::OnceLock::new();
    PACK.get_or_init(|| std::fs::read(concat!(env!("OUT_DIR"), "/field.pack")).unwrap())
}

include!("../../field_dirs.rs");
const HELP: &str = "0 opens hero select in practice. Press 1-9, N, B or L on the selection screen. F1-F6 select Kumbaba, Scorch, Abar'aku, Colossus, Bekonto or Star Boy. 7 selects Elder, 8 selects Saya and 9 selects Varek. N selects Master Ghoul. B selects Silver Storm and L selects Liora in Arena, Twin Gates and practice. H cycles heroes.
In Arena selection Y cycles bot opponents. --scene colossus-bot opens Colossus vs Saya. --scene saya-bot opens Saya vs Colossus. --scene saya-gates opens Twin Gates. --scene ghoul-bot and --scene ghoul-gates play Master Ghoul. --scene ghoul opens Master Ghoul practice. --scene liora opens Liora practice. --scene varek-bot opens Varek vs Colossus, --scene varek-gates plays Twin Gates. Before a bot match, Tab changes map and 0 opens practice. On Twin Gates, choose a card and 2V2 BOTS for three bots or 3V3 BOTS for five bots. Enter starts 1v1, Y changes the bot, Esc pauses, F9 leaves.
Tab on the hero screen switches between Arena and Twin Gates. In Twin Gates click your hero, use Y to change the first opponent, then choose 1V1 BOT, 2V2 BOTS or 3V3 BOTS. Hold Tab for kills and deaths. U opens the tactical map in a match.
The camera follows your hero by default. F toggles free camera. Pan at the edges or drag with the middle button in free mode or while dead.
F7 creates a lobby. Press F7 again to copy its code. F8 opens the code field. Type or paste with Ctrl+V, then Enter. F9 leaves.
F1-F6 and 7-9/N/L choose a hero. Guests ready up with Enter. The host can switch maps with Tab and start with Enter.
Arena supports free-for-all with three or four players. Twin Gates supports 2v2 with four players and 3v3 with six. Click east players to team up. Both also support 1v1.
The host can return the group to the lobby with F8 during a match.
Esc opens audio settings, hero selection and exit. F1-F6 and 7-9/N/L also switch heroes during play. M toggles mute.
F10 plays the trailer. Space skips it. --scene trailer records a 40 second sequence with --bench --video FILE --wav FILE.
WASD runs. Ctrl walks. Aim with the mouse. LMB/J, RMB, C, Q, E, R, Shift and Space use the current hero's kit.
Scorch (220 HP) fires 16-damage shots with LMB at 65% ground speed. Hits with RMB, C, Q, E and R burn targets for 3 damage every 0.45s for 3 ticks. Q drops four meteors for 11 damage each, starting 0.30s after release and spaced 0.25s apart.
Varek (240 HP) uses LMB for three lashes (335.65 reach, 45% movement speed). The first two hit the first foe touched by any link for 14 and 16 damage. The third sweeps for 24.
RMB starts Whipnado. Spin for 3s at full speed and take 25% less damage. Six hits deal 11 each within 240 units. Tap RMB again or dash to stop.
C makes Varek invulnerable during the forward leap (396 reach, 75 units to either side, 6s cooldown). On hit he stuns for 0.8s, pushes the foe 50 units and flips back 160. He gains 45 shield if the stake takes HP from a hero or unit. Q casts Divine Judgment.
E throws three Holy Water flasks from the ground or air. Aim the middle flask at the cursor up to 486.72 units away. Pools deal 45 damage over 3s and slow by 40%. Click LMB again when LMB SHATTER appears to send a flame wave for 36 damage instead.
Shift dashes on the ground or in the air. Use movement keys or aim. Two charges refill one at a time every 4.5 seconds. Press Space to jump, then again to strike the ground below and vault straight up. Use any attack or skill in midair. Vault recharges for 4 seconds after landing. Normal jumps stay available.
R rings Doom Bell in a 480-unit semicircle for 20 damage. Marks follow enemies until the second toll, then strike the ground for 55 damage after 0.35 seconds. Overlapping marks hit once.
Bekonto uses 1/2/3 for venom, frost or blast. E places seven linked traps up to 277.875 units away, with 126.4 from the center to the outer plates. Colossus holds Space, releases, then clicks to dive. Star Boy uses Q then holds RMB to hover.
Edge scroll or middle mouse drag to pan. F centers the hero. Zoom is fixed. Z/X rotate, V tilts.
Y toggles incoming attacks. U toggles or repairs cover on the court. Backspace resets practice.
Twin Gates: press G by a friendly fountain for 40% healing over 10 seconds. Personal cooldown: 90 seconds.
--scene liora opens practice. --scene liora-bot and --scene liora-gates open bot matches. --scene siege-3v3-liora opens a team match. Hold LMB to chain four Kinetic Blasts at 90% movement speed. Each deals 13 damage, then 5.4 and 3.6 on ricochets.
Tap RMB for Air Crescent. The backhand locks direction on press and deals 28 damage.
Aim at a hero and press C to tether the nearest enemy hero or minion for 3s. Both drift together. A lone hero is tethered to a wind anchor. Bank LMB off it to hit twice. A snapped tether deals 24 per enemy.
In practice both dummies can be targeted. With Y on, the second dummy tries to break away halfway through the link.
Tap Q to surround yourself with a Wind Sphere that returns incoming shots for 1.2s. Y toggles firing dummies.
Tap E to send a broad pink Air Wave toward the cursor. Its leading edge deals 12 damage and lifts enemies for 0.8 seconds.
Press R for Breath of the Tempest. Steer the 3s torrent with the cursor and move at 40% speed. Space cancels into a hop.
Tap Q during R up to 0.35s before a launch to resist it once. You still take damage.
--scene wind-duel opens a practice duel with Star Boy. Move or cast to begin. Backspace restarts.
Tap Shift for Grand Jeté. Evade while rising, aim the landing with the cursor for half a second, then push nearby enemies outward on impact.
Tap Space to hop and spin toward the cursor. Chain spins freely. Evade for 0.15 seconds at takeoff once every 6 seconds. Tailwind grants +30% movement speed for 1.5 seconds on landing, once every 6 seconds.
Lighting, rain and mist change automatically during play.
--scene meadow opens the forest. --scene wide opens the court at 1:1 and 22 degrees.
--scene ze opens Ze's isolated practice. WASD moves, Ctrl walks, mouse aims, LMB or J chains claw strikes.
Hold E to grapple a dummy, tree or rock. WASD selects the swing direction, RMB reels in, release E to launch. --scene ze-grapple plays a traversal demo.
Shift dashes, Space jumps, C toggles Wild Rush, Z/X rotate, V zooms, Backspace resets. --scene ze-study and ze-demo play the model and practice reels.
--scene boran opens Silver Storm's practice court. Hold LMB for the three-hit combo, aim with the mouse and strafe with WASD.
--scene boran-bot starts a local Arena duel against Colossus. --scene boran-arena opens standard training with Silver Storm. --scene boran-gates starts Twin Gates.
--bench --scene boran-grab shows Primal Grab against Colossus in a 4.5s Arena preview.
--bench --scene boran-rampage shows Rampage, Primal Fists and the LMB throw in Arena.
--bench --scene boran-brace shows Space, Storm Vault and the timed Wrath of the Storm.
RMB casts Thunderclap. G toggles moving targets. --bench --scene boran-clap shows the shockwave in both forms.
C casts Primal Leap at the cursor. K toggles the wide view. --bench --scene boran-leap shows takeoff and landing in both forms.
Q casts War Cry. H tests the shield with a 20 damage hit. --bench --scene boran-cry shows zero, one and two nearby targets.
R toggles Wrath of the Storm, Ctrl walks, Z/X rotate, V zooms. --bench --scene boran-combo shows both forms attacking.
Y toggles practice targets. --bench --scene boran-blast shows the 35 damage, 360 radius awakening against two targets.
--scene boran-storm starts transformed. --bench --scene boran-storm shows the full 20 second transformation sequence. --scene boran-forms shows both forms.
--bench --scene boran-idle|boran-walk|boran-run isolates a gait. boran-compare shows Colossus, Silver Storm and Varek at the same scale.
Click a skill icon on the roster to audition it. --bench --scene soundcheck --frames N --wav FILE records the skill sounds in roster order. Use a high frame limit to include every hero.
--scene twin-gates selects the two-lane map. --bench --scene siege|siege-map|siege-plan|siege-wave|siege-rival|siege-HERO runs it with two bots.
--bench --scene siege-middle|siege-camp|siege-outer-camp|siege-base shows the crossings, river camp, outer camp or Core defenses.
--bench --scene siege-reinforcements --frames 581 previews the seven-unit wave after a breach.
--scene siege-3v3 or siege-3v3-ghoul starts Twin Gates with five bots. Add --bench for six bots.
--bench --scene audio|music|siege-menu|siege-switch|siege-mix includes music. Other benchmarks isolate the effects.
--bench --scene siege-push --frames 15000 previews an undefended lane up to the final scorecard.
--bench --scene varek-show records 18 seconds of Varek against a practice dummy, including both Holy Water attacks.
--bench --scene flow|fault|inferno|roster|kumbaba|skills|abaraku|colossus|colossus-bot|bekonto|starboy|elder|saya|saya-bot|saya-gates|varek|varek-bot|varek-gates|combat|impact|breach|strafe|scorch-strafe|snare|snare-HERO|tour|idle|walk|run --frames N --shot FILE --shot-scale N";
const MOBILITY: f32 = 1.30;
// Lava Wave and Mirage share a tempo, independent of movement and cooldowns.
const E_RATE: f32 = 1.30;

// Twin Gates has up to three enemy heroes, nine defensive structures, four
// fountains, 50 soldiers, 16 recruits and 16 neutral creatures.
// Reserve a stable summon block for each opposing seat. Swapping the
// Elder to another player must never rebind an attack already in flight.
const MATCH_TARGETS: usize = 98;
const MAX_TARGETS: usize = MATCH_TARGETS + net::lobby::MAX_PLAYERS / 2 * roster::ELDER_PETS;
type HitMask = u128;
const _: () = assert!(MAX_TARGETS <= HitMask::BITS as usize);
const RADIUS: f32 = 10.0;
const HEIGHT: V = [0., 77.];
const TILT: f32 = 33.0;
const STEP: f32 = 1.0 / 120.0;
const POOL: usize = 45;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Gait {
    Idle,
    Walk,
    Run,
}

#[derive(Clone, Copy, Default)]
struct Fleck {
    def: usize,
    paint: usize,
    pos: V,
    alt: f32,
    velocity: V,
    up: f32,
    life: f32,
    duration: f32,
}

// A full stride spans two footfalls. Match the planted fraction of the
// cycle to art/stride.mjs. Travel, not elapsed time, advances the gait.
fn stride(gait: Gait) -> f32 {
    if gait == Gait::Run {
        60.0 * 0.56 / 0.34
    } else {
        48.0
    }
}

#[derive(Clone)]
struct Field {
    world: World,
    roster: Roster,
    ward: kumbaba::Ward,
    combat: combat::Combat,
    hero: usize,
    clips: [usize; 3],
    screens: Vec<(usize, f32, f32)>,
    gait: Gait,
    pace: f32,
    phase: f32,
    position: V,
    yaw: f32,
    angle: f32,
    tilt: f32,
    accumulator: f32,
    frames: u32,
    display_keys: bool,
    picture_height: f32,
    picture_width: f32,
    framing_shift: V,
    court_zoom: f32,
    free_center: Option<V>,
    camera_motion: roster::MotionLevel,
    input: Keys,
    scripted: bool,
    demo: String,
    moving_demo: bool,
    distance: f32,
    seen: [bool; 3],
    flecks: [Fleck; POOL],
    cursor: usize,
    spark_time: f32,
    spark: usize,
    dust: usize,
    rng: Rng,
}

impl Field {
    fn particle(&mut self, scene: &mut Scene, pos: V, alt: f32, fire: bool) {
        let i = self.cursor;
        // The last actor-local slot holds the planted lower stack during a flinch.
        self.cursor = (i + 1) % (POOL - 1);
        let o = &mut scene.objects[self.hero + 1 + i];
        let life = if fire {
            0.32 + self.rng.f() * 0.32
        } else {
            0.18 + self.rng.f() * 0.20
        };
        o.pos = pos;
        o.alt = alt;
        o.paint = self.rng.below(3);
        o.opacity = 1.;
        o.def = if fire { self.spark } else { self.dust };
        let wind = if fire { 17. } else { 5. };
        self.flecks[i] = Fleck {
            def: o.def,
            paint: o.paint,
            pos,
            alt,
            velocity: [
                wind + (self.rng.f() - 0.5) * 24.,
                (self.rng.f() - 0.5) * 22.,
            ],
            up: if fire {
                20. + self.rng.f() * 24.
            } else {
                8. + self.rng.f() * 11.
            },
            life,
            duration: life,
        };
    }

    fn locomotion(&mut self, scene: &mut Scene, keys: &Keys) {
        let input = screen_to_world(keys.mv, self.angle);
        let len = input[0].hypot(input[1]);
        let hero = self.roster.hero();
        let wanted = if len < 0.08 {
            0.
        } else {
            hero.ground_speed(keys)
        };
        // Faster footwork should keep the same time to start and stop.
        let acceleration = hero.move_speed(if wanted < self.pace {
            tempo::BRAKE
        } else if keys.sprint {
            950.
        } else {
            tempo::GROUND_ACCEL
        });
        self.pace += (wanted - self.pace).clamp(-STEP * acceleration, STEP * acceleration);
        if len > 0.08 {
            let delta = (facing(input) - self.yaw + PI).rem_euclid(TAU) - PI;
            self.yaw = (self.yaw + delta.clamp(-STEP * 23., STEP * 23.)).rem_euclid(TAU);
        }
        let dir = if len > 0.08 {
            [input[0] / len, input[1] / len]
        } else {
            [-self.yaw.sin(), self.yaw.cos()]
        };
        let delta = dir.map(|x| x * self.pace * STEP);
        let next = self
            .world
            .move_circle(self.position, delta, RADIUS, HEIGHT)
            .pos;
        let ds = (next[0] - self.position[0]).hypot(next[1] - self.position[1]);
        self.position = next;
        self.distance += ds;
        let speed = ds / STEP;
        let run_threshold = if self.gait == Gait::Run { 84. } else { 99. };
        let gait = if speed < 1. {
            Gait::Idle
        } else if speed > run_threshold {
            Gait::Run
        } else {
            Gait::Walk
        };
        if gait == Gait::Idle {
            if self.gait != gait {
                self.phase = 0.;
            }
            self.phase = (self.phase + STEP * 0.5).fract();
        } else {
            if self.gait == Gait::Idle {
                self.phase = 0.25;
            }
            let last = self.phase;
            self.phase = (last + ds / stride(gait)).fract();
            if (self.phase >= 0.5 && last < 0.5) || last > self.phase {
                let s = if self.phase >= 0.5 { -1. } else { 1. };
                let foot = [
                    next[0] + dir[1] * s * 6. + dir[0] * 12.,
                    next[1] - dir[0] * s * 6. + dir[1] * 12.,
                ];
                for _ in 0..if gait == Gait::Run { 5 } else { 2 } {
                    self.particle(scene, foot, 1., false);
                }
            }
        }
        self.gait = gait;
        self.seen[gait as usize] = true;
    }

    fn tick(&mut self, scene: &mut Scene, keys: &Keys) {
        if self.roster.knocked_out() {
            self.stay_down();
            return;
        }
        let was_flying = self.roster.tumbling();
        let empty = Keys::default();
        let keys = if was_flying { &empty } else { keys };
        let cover = self.cover_mask();
        let (old, z) = (self.position, self.roster.height());
        let before = self.cast_trace();
        if self.roster.hero().new_kit() {
            self.extra_step(keys);
        } else if self.roster.hero() == Hero::Kumbaba {
            self.sand_step(scene, keys);
        } else if self.combat.tick(
            &mut self.position,
            &mut self.yaw,
            &self.world,
            self.roster.terrain(),
            {
                let v = screen_to_world(keys.mv, self.angle);
                let len = v[0].hypot(v[1]);
                if len > 0.08 {
                    v.map(|c| c * Hero::Scorch.ground_speed(keys) / len)
                } else {
                    [0.; 2]
                }
            },
        ) {
            if let Some((ds, phase, grounded)) = self.combat.ground_step() {
                self.distance += ds;
                self.pace = ds / STEP;
                self.phase = phase;
                self.gait = if grounded && self.pace > 1. {
                    Gait::Walk
                } else {
                    Gait::Idle
                };
            } else {
                self.gait = Gait::Idle;
                self.pace = 0.;
                self.phase = 0.;
            }
        } else {
            self.locomotion(scene, keys);
        }
        if !self.roster.hero().new_kit() {
            self.legacy_step(keys)
        }
        if self.cover_mask() != cover {
            self.sync_cover()
        }
        self.decorate_cast(before, old);
        self.finish_response(was_flying);
        self.roster.check_impact(old, z);
        self.roster.follow_motion();
        let next = self.position;
        let gait = self.gait;

        self.spark_time -= STEP;
        if self.roster.hero() == Hero::Scorch && self.spark_time <= 0. && !self.roster.tumbling() {
            self.spark_time += if gait == Gait::Run { 0.045 } else { 0.095 };
            let (s, c) = self.yaw.sin_cos();
            let x = (self.rng.f() - 0.22) * 16.;
            let y = if gait == Gait::Run { -6. } else { 0. };
            let height = (79. + self.rng.f() * 6.) * self.tilt.to_radians().cos();
            if let Some([a, b, z]) = self.combat.crown {
                self.particle(scene, [a, b], z * self.tilt.to_radians().cos(), true);
            } else {
                self.particle(
                    scene,
                    [next[0] + c * x - s * y, next[1] + s * x + c * y],
                    height,
                    true,
                );
            }
        }
        for (f, o) in self
            .flecks
            .iter_mut()
            .zip(&mut scene.objects[self.hero + 1..])
        {
            if f.life <= 0. {
                continue;
            }
            f.life -= STEP;
            f.pos[0] += f.velocity[0] * STEP;
            f.pos[1] += f.velocity[1] * STEP;
            f.alt += f.up * STEP;
            o.opacity = (f.life / f.duration).max(0.);
        }
    }

    fn begin_action(&mut self, scene: &mut Scene, assets: &Assets, keys: &Keys) -> bool {
        let mut current = *keys;
        if self.route(scene, assets, &mut current) {
            return false;
        }
        self.input = current;
        let keys = &current;
        let hero = self.roster.hero();
        if hero == Hero::Kumbaba {
            self.ward.input(keys, self.angle)
        } else if hero == Hero::Scorch {
            if keys.primary {
                self.combat.press();
            }
            self.combat.skills.input(keys, self.angle);
        }
        true
    }

    fn advance(&mut self, scene: &mut Scene, assets: &Assets, keys: &Keys, dt: f32) {
        if !self.begin_action(scene, assets, keys) {
            return;
        }
        let hero = self.roster.hero();
        let k = self.input;
        let keys = &k;
        self.accumulator += dt.min(0.10);
        while self.accumulator + 1e-7 >= STEP {
            self.tick(scene, keys);
            self.accumulator -= STEP;
        }
        if self.roster.return_due() {
            let spar = self.roster.was_sparring();
            self.select(scene, assets, hero, true);
            if spar {
                self.roster.spar_on();
                self.ward.spar = hero == Hero::Kumbaba;
            }
        }
        self.paint(scene, assets);
        self.frames += 1;
    }

    fn paint(&mut self, scene: &mut Scene, assets: &Assets) {
        let hero = self.roster.hero();
        let o = &mut scene.objects[self.hero];
        o.pos = self.position;
        o.turn = self.yaw;
        o.alt = self.combat.skills.height * self.tilt.to_radians().cos();
        o.def = self.clips[self.gait as usize];
        o.speed = 0.;
        o.phase = self.phase * assets.defs[o.def].loop_secs;
        o.flash = 0.;
        o.opacity = 1.;
        o.scale = 1.;
        o.tint = [255; 3];
        o.pitch = 0.;
        o.roll = 0.0001;
        o.tilt_at = 0.;
        o.layer_range = [0, u16::MAX];
        let mut stride = None;
        if hero.new_kit() {
            self.roster.draw(o, self.tilt)
        } else if hero == Hero::Kumbaba {
            self.ward.hero(o, self.gait, self.phase, self.tilt)
        } else if let Some((clip, time)) = self.combat.pose() {
            o.def = clip;
            o.phase = time;
            if !self.roster.tumbling() && !self.roster.knocked_out() {
                stride = self.combat.draw_footwork(o, self.tilt);
            }
        }
        let legs = self.roster.draw_impact(o, self.tilt).or(stride);
        for (f, o) in self.flecks.iter().zip(&mut scene.objects[self.hero + 1..]) {
            if self.roster.knocked_out() || f.life <= 0. {
                o.opacity = 0.;
                continue;
            }
            if f.life > 0. {
                o.def = f.def;
                o.paint = f.paint;
                o.opacity = (f.life / f.duration).max(0.);
                o.pos = f.pos;
                o.alt = f.alt;
                o.scale = 1.;
            }
        }
        if let Some(legs) = legs {
            scene.objects[self.hero + POOL] = legs;
        }
        let slots = self.combat.draw(scene, self.tilt);
        if hero == Hero::Ghoul && !self.roster.knocked_out() {
            let start = scene.objects.len();
            self.roster.draw_ghoul_fx(scene, assets);
            // Reuse the free end of the combat pool, after projectiles and
            // gameplay models. A full pool can drop only cosmetic particles.
            let rise = self.tilt.to_radians().cos();
            for (dst, src) in slots.zip(start..scene.objects.len()) {
                scene.objects[src].alt *= rise;
                scene.objects.swap(dst, src);
            }
            scene.objects.truncate(start);
        }
        if self.roster.dueling() {
            for o in &mut scene.objects[self.hero + 1 + POOL..self.hero + 3 + POOL] {
                o.opacity = 0.;
            }
            return;
        }
        if hero == Hero::Elder {
            let [left, right] = self.roster.positions();
            self.reveal_grove(
                scene,
                assets,
                self.angle,
                &[
                    (self.position, self.roster.height() + 44.),
                    (left, 37.),
                    (right, 37.),
                ],
            );
        }
        self.draw_targets(scene);
        scene.lights.last_mut().unwrap().pos = self.position;
        self.frame_court(scene);
        scene.pushers.clear();
        scene.pushers.push(Pusher {
            pos: self.position,
            radius: 36.,
            strength: 1.55,
        });
        // Trees between the camera and the fighter dissolve locally, so the
        // staff and head remain readable while crossing the gate or a grove.
        let (sin, cos) = self.angle.sin_cos();
        let tangent = self.tilt.to_radians().tan();
        for &(i, w, h) in &self.screens {
            let prop = &mut scene.objects[i];
            let dx = prop.pos[0] - self.position[0];
            let dy = prop.pos[1] - self.position[1];
            let side = (dx * cos - dy * sin).abs();
            let depth = dx * sin + dy * cos;
            let mask = ((w + 18. - side) / 18.).clamp(0., 1.)
                * ((depth + 6.) / 18.).clamp(0., 1.)
                * ((h - depth * tangent + 8.) / 25.).clamp(0., 1.);
            prop.opacity = 1. - 0.83 * mask;
        }
    }

    fn demo_input(&self) -> Keys {
        // Recorded through the same simulation and key mapping as manual play.
        let (mv, run) = match self.demo.as_str() {
            "combat" => match self.frames {
                166..=200 => ([-1., 0.], true),
                346..=390 => ([1., 0.], false),
                _ => ([0., 0.], false),
            },
            "skills" | "idle" => ([0., 0.], false),
            "walk" => ([1., 0.], false),
            "run" => ([1., 0.], true),
            _ => match self.frames {
                0..=45 => ([0., 0.], false),
                46..=152 => ([1., 0.], false),
                153..=220 => ([1., 0.], true),
                // Return to the centreline between the shrine gateposts.
                221..=315 => ([-1., 0.], true),
                316..=500 => ([0., -1.], true),
                501..=597 => ([0., 1.], false),
                598..=816 => ([0., 1.], true),
                817..=878 => ([0., 1.], false),
                _ => ([0., 0.], false),
            },
        };
        Keys {
            mv,
            sprint: !run && mv != [0.; 2],
            ..Default::default()
        }
    }
}

impl Play for Field {
    fn hero_digits(&self) -> bool {
        self.roster.picking || self.roster.hero() == Hero::Bekonto
    }
    fn hero_controls(&self) -> bool {
        true
    }
    fn update(&mut self, scene: &mut Scene, assets: &Assets, keys: &Keys, angle: f32, dt: f32) {
        self.angle = angle;
        self.advance(scene, assets, keys, dt);
    }
    fn auto(&mut self, scene: &mut Scene, assets: &Assets, angle: f32, dt: f32) {
        self.angle = angle;
        if self.roster.picking {
            self.frames += 1;
            return;
        }
        if self.demo == "flow" {
            self.flow_demo(scene, assets, dt);
            return;
        }
        if let Some(drill) = self.drill() {
            self.run_drill(scene, assets, drill, dt);
            return;
        }
        if self.demo == "scorch-strafe" {
            self.scorch_strafe_demo(scene, assets, dt);
            return;
        }
        if self.demo == "strafe" {
            self.strafe_demo(scene, assets, dt);
            return;
        }
        if self.demo == "breach" {
            self.breach_demo(scene, assets, dt);
            return;
        }
        if self.demo == "impact" {
            self.impact_demo(scene, assets, dt);
            return;
        }
        if self.roster.hero().new_kit() {
            self.roster_demo(scene, assets, dt);
            return;
        }
        let mut keys = self.demo_input();
        if self.demo == "kumbaba" {
            keys = self.ward_demo();
        }
        if self.demo == "skills" {
            let frame = self.frames;
            self.combat.target = Some(if matches!(frame,110..=224|360..=524) {
                0
            } else {
                1
            });
            keys.skills[2] = frame == 24;
            keys.hero.giant = frame == 121;
            keys.skills[0] = frame == 233;
            keys.skills[1] = frame == 364;
            keys.hero.dash = frame == 530;
            keys.hero.jump = matches!(frame, 592 | 612);
            keys.hero.space_held = matches!(frame,592..=598|612..=678);
            if (530..=550).contains(&frame) {
                keys.mv = [-1., 0.]
            }
            if (612..=642).contains(&frame) {
                keys.mv = [1., 0.]
            }
            if (643..=674).contains(&frame) {
                keys.mv = [-1., 0.]
            }
            if (679..=701).contains(&frame) {
                keys.mv = [-1., -0.28]
            }
            // Step back into range of the far dummy after the jet retreat.
            if (716..=727).contains(&frame) {
                keys.mv = [1., 0.]
            }
            keys.secondary = frame == 751;
        }
        if self.demo == "combat" {
            let frame = self.frames;
            self.combat.target = match frame {
                24..=139 | 396..=510 => Some(1),
                210..=325 => Some(0),
                _ => None,
            };
            if frame == 374 {
                self.toggle_view();
            }
            self.combat.held = matches!(frame, 30..=119 | 216..=302 | 402..=486);
            keys.primary = matches!(frame, 30 | 216 | 402);
        }
        self.advance(scene, assets, &keys, dt);
    }
    fn done(&self) -> bool {
        if self.demo == "flow" {
            return self.frames >= roster::FLOW_TAKE * roster::FLOW_HEROES.len() as u32;
        }
        if self.drill().is_some() {
            return self.frames >= 180;
        }
        if self.demo == "scorch-strafe" {
            return self.frames >= 350;
        }
        if self.demo == "strafe" {
            return self.frames >= 760;
        }
        if self.demo == "breach" {
            return self.frames >= 588;
        }
        if self.demo == "impact" {
            return self.frames >= 320 * roster::HEROES.len() as u32;
        }
        if self.roster.hero().new_kit() {
            return self.frames >= self.demo_limit();
        }
        self.frames
            >= match self.demo.as_str() {
                "kumbaba" => 1160,
                "combat" => 560,
                "skills" => 1068,
                _ => 916,
            }
    }
    fn report(&self, cut: bool) -> bool {
        if self.demo == "flow" {
            return cut || self.combat.hits.iter().sum::<u32>() > 0;
        }
        if let Some(drill) = self.drill() {
            return self.drill_report(drill) || cut;
        }
        if self.demo == "scorch-strafe" {
            return cut || (self.combat.counts == [3; 3] && self.distance > 500.);
        }
        if self.demo == "strafe" {
            return cut || (self.roster.hero() == Hero::StarBoy && self.combat.hits[1] >= 15);
        }
        if self.demo == "breach" {
            return cut
                || (self.roster.hero() == Hero::StarBoy
                    && self.position[0] < HOME[0] - 220.
                    && self.cover_mask().count_ones() == 5);
        }
        if self.demo == "impact" {
            return cut || !self.roster.knocked_out();
        }
        if self.roster.hero().new_kit() {
            return self.roster_report(cut);
        }
        let combo_ok = self.demo != "combat"
            || cut
            || (self.combat.counts == [3; 3] && self.combat.hits == [3, 6]);
        if self.demo == "combat" {
            println!(
                "Launched {:?}, target hits {:?}",
                self.combat.counts, self.combat.hits
            );
        }
        let s = &self.combat.skills;
        let skills_ok = self.demo != "skills"
            || cut
            || (s.casts == [1; 7]
                && s.ignitions == 1
                && s.fists == 1
                && s.landed == 4
                && self.combat.hits[0] >= 2
                && self.combat.hits[1] >= 8
                && s.height == 0.);
        if self.demo == "skills" {
            println!(
                "Casts {:?}, jet ignitions {}, fists {}, meteors {}, hits {:?}",
                s.casts, s.ignitions, s.fists, s.landed, self.combat.hits
            );
        }
        let ok = (self.demo != "kumbaba" || cut || self.ward.report(self.combat.hits))
            && combo_ok
            && skills_ok
            && self.world.depth(self.position, RADIUS, HEIGHT) < 0.01
            && (cut
                || self.demo != "tour"
                || (self.seen == [true; 3]
                    && self.distance > 1600.
                    && self.position[1] > HOME[1] + 260.
                    && self.gait == Gait::Idle));
        println!(
            "{}  movement {:?}  travel {:.1} px  position {:?}",
            if ok { "PASS" } else { "FAIL" },
            self.seen,
            self.distance,
            self.position
        );
        ok
    }
    fn focus(&self) -> V {
        if let Some(center) = self.free_center {
            return center;
        }
        if self.scripted && self.demo.starts_with("measure-") && self.drill().is_some() {
            if matches!(self.drill(), Some(timing::Drill::Reach { .. })) {
                let [x, y] = meadow::TARGETS[1];
                return [x + tempo::RANGED_REACH * 0.5, y - 64.];
            }
            return [HOME[0], HOME[1] - 86.];
        }
        let offset = screen_to_world(
            [
                0.,
                -(35.
                    + if self.roster.hero().new_kit() {
                        self.roster.camera_lift()
                    } else {
                        0.58 * self.roster.height()
                    })
                    / self.tilt.to_radians().tan(),
            ],
            self.angle,
        );
        let pan = self.roster.look_offset();
        [
            self.position[0] + offset[0] + pan[0] + self.framing_shift[0],
            self.position[1] + offset[1] + pan[1] + self.framing_shift[1],
        ]
    }
    fn camera(&self) -> Option<(V, f32)> {
        Some((self.focus(), self.angle))
    }
    fn tilt(&self) -> Option<f32> {
        Some(self.tilt)
    }
    fn toggle_view(&mut self) {
        self.tilt = if self.tilt > 28. { 22. } else { TILT };
    }
    fn frame(&mut self, frame: &mut Frame) {
        let g = &mut frame.globals;
        g.view[3] = self.court_zoom;
        g.ground2[0] = self.position[0];
        g.ground2[1] = self.position[1];
        g.ground2[2] = meadow::LIMIT;
        g.ground = self.combat.fire.glow;
        g.bg = self.combat.fire.flash;
        g.ground2[3] = 0.;
        let (glow, hue) = self.roster.glow();
        if glow[3] > 0. && self.roster.hero().new_kit() {
            g.bg = glow;
            g.ground2[3] = u32::from_be_bytes([0, hue[0], hue[1], hue[2]]) as f32;
        }
        g.light[0] = -0.54;
        g.light[1] = 0.60;
        if self.roster.hero() == Hero::Ghoul && !self.roster.knocked_out() {
            g.world[3] = 1.;
            g.player_fx[0] = self.roster.ghoul_lighting();
        }
        self.roster.draw_star_light(frame);
    }
    fn ui(&mut self, ui: &mut susuki::ui::Ui, input: &susuki::ui::UiInput) -> app::Ask {
        self.picture_height = ui.size[1];
        self.picture_width = ui.size[0];
        if self.roster.picking {
            self.picker(ui, input);
            return app::Ask::Nothing;
        }
        let saved = ui.zoom;
        ui.zoom *= self.court_zoom;
        let marks = self.roster.target_marks(ui.view.angle, self.tilt);
        if !self.scripted {
            self.roster.hover = input.pointer;
            self.combat
                .pointer_at(ui, input, self.position, marks, self.roster.tracking_shot());
            if self.roster.wait_click {
                self.combat.held = false;
            }
        }
        self.combat.highlight(ui, marks);
        if self.display_keys {
            self.roster_ui(ui);
        }
        ui.zoom = saved;
        app::Ask::Nothing
    }
    fn status(&self) -> String {
        self.controls()
    }
}

fn forest(args: &Args) -> bool {
    matches!(args.scene.as_deref(), Some("meadow" | "tour"))
}

fn setup(assets: &Assets, args: &Args) -> Result<(Scene, Field), String> {
    let meadow::Meadow {
        mut scene,
        world,
        screens,
    } = if forest(args) {
        meadow::build(assets)?
    } else {
        meadow::arena()
    };
    let get = |name: &str| assets.def(name).ok_or_else(|| format!("Missing {name}"));
    let clips = [get("scorch-idle")?, get("scorch-walk")?, get("scorch-run")?];
    scene.share_scenery = std::env::var_os("SCORCH_LEGACY").is_none();
    let hero = scene.objects.len();
    let spark = get("spark")?;
    scene.objects.push(Object {
        def: clips[0],
        pos: HOME,
        turn: 0.24,
        roll: 0.0001,
        motion: Motion::Free,
        ..Default::default()
    });
    for _ in 0..POOL {
        scene.objects.push(Object {
            def: spark,
            motion: Motion::Free,
            opacity: 0.,
            ..Default::default()
        });
    }
    let combat = combat::Combat::new(&mut scene, assets)?;
    let moving_demo = args.scene.as_deref() == Some("kumbaba-moving");
    let field = Field {
        clips,
        roster: Roster::new(
            assets,
            &world,
            Hero::from_scene(args.scene.as_deref().unwrap_or("")),
        )?,
        moving_demo,
        ward: kumbaba::Ward::new(assets, &world)?,
        combat,
        world,
        screens,
        hero,
        position: HOME,
        angle: args.turn.to_radians(),
        tilt: args
            .tilt
            .unwrap_or(if args.scene.as_deref() == Some("wide") {
                22.
            } else {
                TILT
            }),
        yaw: 0.24,
        phase: 0.,
        gait: Gait::Idle,
        pace: 0.,
        accumulator: 0.,
        frames: 0,
        distance: 0.,
        seen: [false; 3],
        display_keys: args.ui.as_deref() == Some("keys") || (!args.bench && args.ui.is_none()),
        picture_height: 450.,
        picture_width: 800.,
        framing_shift: [0.; 2],
        court_zoom: 1.,
        free_center: None,
        camera_motion: Default::default(),
        input: Keys::default(),
        scripted: args.bench,
        demo: if moving_demo {
            "kumbaba".into()
        } else {
            args.scene.clone().unwrap_or_else(|| "tour".into())
        },
        flecks: [Fleck::default(); POOL],
        cursor: 0,
        spark_time: 0.,
        spark,
        dust: get("dust")?,
        rng: Rng(20261221),
    };
    Ok((scene, field))
}

fn make(args: &Args, assets: &Assets) -> Result<Setup, String> {
    let (mut scene, mut field) = setup(assets, args)?;
    if !args.bench {
        if !field.roster.hero().new_kit() && args.scene.as_deref() != Some("scorch") {
            field.select(&mut scene, assets, Hero::Kumbaba, false);
        }
        if matches!(field.demo.as_str(), "kumbaba" | "skills" | "combat") {
            field.demo.clear()
        }
    }
    if args.scene.as_deref() == Some("roster") && field.roster.hero() != Hero::Kumbaba {
        field.select(&mut scene, assets, Hero::Kumbaba, false);
    }
    if !args.bench && field.demo == "breach" {
        field.toggle_cover()
    }
    if field.roster.hero() != Hero::Scorch {
        field.advance(&mut scene, assets, &Keys::default(), STEP);
        field.frames = 0;
    }
    field.roster.picking =
        (!args.bench && args.scene.is_none()) || args.scene.as_deref() == Some("roster");
    let lighting = [
        if forest(args) {
            include_str!("valley.wgsl")
        } else {
            concat!(include_str!("siege.wgsl"), include_str!("arena.wgsl"))
        },
        include_str!("field_light.wgsl"),
        "const gh_courtyard = false;\n",
        include_str!("ghoul/light.wgsl"),
    ]
    .concat();
    let lighting = if assets.def("boran-idle").is_some() {
        boran::Trial::shader(lighting)
    } else {
        lighting
    };
    Ok(Setup {
        tilt: field.tilt,
        scale: if field.demo == "wide" {
            1.
        } else if forest(args) {
            3.
        } else {
            2.
        },
        play: Some(Box::new(roster::duel::Game::new(
            field, assets, args, &mut scene,
        )?)),
        lighting: Some(lighting),
        ..Setup::new(scene)
    })
}

fn main() {
    susuki::ui::install_sheet(
        roster::arena_heroes().len() as u32 * 144,
        272,
        include_bytes!(concat!(env!("OUT_DIR"), "/arena.rgba")),
    );
    #[cfg(not(target_arch = "wasm32"))]
    {
        let launch = app::parse_with(DIRS, std::env::args().skip(1), HELP);
        if launch.as_ref().is_ok_and(|args| {
            matches!(args.scene.as_deref(), Some("ze" | "ze-study" | "ze-demo" | "ze-grapple"))
                || (args.scene.is_none()
                    && std::env::current_exe().ok().is_some_and(|path| {
                        path.file_stem().is_some_and(|s| s.eq_ignore_ascii_case("Ze-Practice"))
                    }))
        }) {
            files::mount_static(include_bytes!(concat!(env!("OUT_DIR"), "/ze.pack"))).unwrap();
            return app::main_with(ze::DIRS, "AFOR   /   Ze Practice", HELP, &|_| false, &ze::make);
        }
        // The extra aerial takes are generated locally for offline film capture.
        if launch
            .as_ref()
            .is_ok_and(|args| args.bench && args.scene.as_deref() == Some("boran-teaser"))
        {
            return boran::teaser::capture(HELP);
        }
        #[cfg(test)]
        let pack = test_pack();
        #[cfg(not(test))]
        let pack = PACK;
        files::mount_static(pack).unwrap();
        // Resolve standalone scenes before Susuki builds the texture atlas.
        if let Ok(args) = launch {
            let scene = args.scene.as_deref();
            if matches!(scene, Some("boran-bot" | "boran-gates" | "boran-arena" | "boran-grab" | "boran-rampage" | "boran-brace"))
                || (scene.is_none()
                    && !args.bench
                    && !args.script
                    && boran::arena_launcher(std::env::args_os().next().as_deref()))
            {
                return app::main_with(DIRS, "AFOR   /   Silver Storm Arena", HELP, &|_| false, &make);
            }
            if let Some(dirs) = boran::dirs(scene, std::env::args_os().next().as_deref()) {
                return app::main_with(dirs, "AFOR   /   Silver Storm", HELP, &|_| false, &boran::make);
            }
            #[cfg(feature = "ghoul")]
            if matches!(
                scene,
                Some("ghoul-film" | "ghoul-motion" | "ghoul-creatures")
            ) {
                return app::main_with(
                    ghoul::DIRS,
                    "AFOR   /   Master Ghoul",
                    HELP,
                    &|_| false,
                    &ghoul::make,
                );
            }
        }
        app::main_with(DIRS, "AFOR   /   Susuki", HELP, &|_| false, &make);
    }
}
