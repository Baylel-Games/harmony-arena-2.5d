//! Original portraits and input glyphs share the same atlas and GPU draw as text.
use super::*;
use susuki::ui::{width, Colour};
mod storm_marks;

#[cfg(all(test, not(target_arch = "wasm32")))]
pub(super) fn storm_timer_sample(roster: &Roster) -> [f32; 3] {
    let display = storm_marks::Timers::read(roster);
    [display.storm, display.seconds(C, 4.), display.seconds(E, 4.)]
}
const INK: Colour = [9, 14, 25, 244];
const MILK: Colour = [251, 240, 217, 255];
const SAND: Colour = [248, 195, 112, 255];
const PALE: Colour = [165, 179, 198, 255];
const EDGE: Colour = [65, 79, 99, 245];
const THROW: Colour = [255, 91, 75, 255];
const CRESCENT_HINT: &str = "RMB   AIR CRESCENT";
const KEYS: [&str; 8] = ["LMB", "RMB", "C", "Q", "E", "R", "SHIFT", "SPACE"];
const ICON: [usize; 8] = [0, 1, 2, 4, 5, 6, 7, 3];

impl Roster {
    pub(super) fn shield_fraction(&self) -> f32 {
        if self.hero() == Boran {
            use crate::boran::cry::{BASE, PER_HERO};
            let capacity = if self.a.campaign && self.a.relics.war_cry_capacity > 0. {
                self.a.relics.war_cry_capacity
            } else {
                BASE + PER_HERO * self.boran.cry.count() as f32
            };
            return sat(self.a.total_shield() / self.a.level_bonus.apply(capacity));
        }
        self.a.shield_fraction()
    }
}

// Input uses this exact layout, including the compact bar.
#[derive(Clone, Copy)]
pub(super) struct BarLayout {
    slots: &'static [usize],
    span: f32,
    x0: f32,
    h0: f32,
    row: f32,
}
impl BarLayout {
    pub fn new(hero: Hero, [w, h]: V) -> Self {
        let tight = h < 295. || w < 490.;
        let slots = hero.slots();
        let n = slots.len();
        let span = ((w - 16.) / n as f32)
            .min(if tight { 40. } else { 49. })
            .floor()
            .max(1.);
        let x0 = ((w * 0.5).round() - span * n as f32 * 0.5).floor();
        let h0 = if tight { 36. } else { 47. };
        let row = (h - h0 - if tight { 6. } else { 12. }).floor();
        Self {
            slots,
            span,
            x0,
            h0,
            row,
        }
    }
    pub fn slot(self, p: V) -> Option<usize> {
        if p[0] < self.x0 || !(self.row..self.row + self.h0).contains(&p[1]) {
            return None;
        }
        let slot = ((p[0] - self.x0) / self.span) as usize;
        self.slots.get(slot).copied()
    }
}

// Charge deadlines include time spent waiting for the previous charge.
// Draw the earliest refill on the left even when the first slot was reused.
fn pursuit_bars(refills: [f32; 2], duration: f32) -> [f32; 2] {
    let [a, b] = refills.map(|t| sat(1. - t / duration));
    [a.max(b), a.min(b)]
}

fn bell_status(frame: f32, count: usize) -> Option<String> {
    if count == 0 || !(varek::BELL_HIT..varek::BELL_STRIKE).contains(&frame) {
        return None;
    }
    // Show the locked 0.35s window in 0.05s steps, always rounding up.
    let left = |until: f32, step: f32| ((until - frame) / step).ceil() * step / 60.;
    Some(if frame < varek::BELL_LOCK {
        format!("MARKS {count}   {:.1}S", left(varek::BELL_LOCK, 6.))
    } else {
        format!("JUDGMENT   {:.2}S", left(varek::BELL_STRIKE, 3.))
    })
}

fn rgba(c: Tint, alpha: u8) -> Colour {
    [c[0], c[1], c[2], alpha]
}
fn mid(ui: &mut Ui, x: f32, y: f32, size: f32, c: Colour, name: &str) {
    ui.text(
        (x - width(name, size) * 0.5).round(),
        y.round(),
        size,
        c,
        name,
    );
}
fn throw_prompt(ui: &mut Ui, x: f32, row: f32, left: f32) {
    // Keep a visible tenth right up to release. The Q timer stays by the portrait.
    let tenths = (left * 10. - 0.0001).ceil().clamp(1., 10.) as u32;
    let text = format!("THROW   {}.{}S", tenths / 10, tenths % 10);
    let start = x - 75.;
    ui.rect(start, row - 25., 150., 21., [46, 10, 19, 255]);
    ui.frame(start, row - 25., 150., 21., THROW);
    ui.rect(start + 3., row - 22., 57., 12., THROW);
    mid(ui, start + 31., row - 20., 1., INK, "LMB OR E");
    mid(ui, x + 29., row - 20., 1., MILK, &text);
    ui.rect(start + 3., row - 8., (144. * sat(left)).ceil(), 2., THROW);
}
fn diamond(ui: &mut Ui, x: f32, y: f32, r: i32, c: Colour) {
    for j in -r..=r {
        let d = (r - j.abs()) as f32;
        ui.rect(x - d, y + j as f32, 1. + 2. * d, 1., c)
    }
}
fn caps(ui: &mut Ui, x: f32, y: f32, span: f32, label: &str) {
    let delta = width(label, 1.) * 0.5 + 14.;
    for sign in [-1., 1.] {
        let a = x + sign * delta;
        let b = x + sign * span;
        ui.rect(a.min(b), y + 3., (a - b).abs(), 1., [183, 145, 86, 160]);
        diamond(ui, a, y + 3., 2, SAND);
    }
    mid(ui, x, y, 1., SAND, label)
}
impl Hero {
    #[cfg(target_arch = "wasm32")]
    pub(super) fn web_profile(self) -> serde_json::Value {
        let moves = self.moves();
        let help: Vec<_> = self.slots().iter().map(|&slot| self.advice(slot)).collect();
        serde_json::json!({
            "name": if self == Ghoul { "MASTER GHOUL" } else { self.name() },
            "type": self.speciality(), "hp": self.hp() as u16,
            "moves": moves, "help": help,
        })
    }

    pub(in crate::roster) fn portrait(self, ui: &mut Ui, rect: [f32; 4]) {
        ui.image(rect, [self as u8 as f32 * 144., 232., 40., 40.], [255; 4]);
    }

    fn speciality(self) -> &'static str {
        match self {
            Kumbaba => "SAND",
            Scorch => "FLAME",
            Abaraku => "VOID",
            Colossus => "FROST",
            Bekonto => "HUNT",
            StarBoy => "LIGHT",
            Elder => "GROVE",
            Saya => "TALON",
            Varek => "HUNTER",
            Ghoul => "WRAITH",
            Boran => "STORM",
            WindDancer => "WIND",
        }
    }
    fn tip(self) -> &'static str {
        match self {
            Kumbaba => "Move to build momentum. Hold RMB to reflect a shot.",
            Scorch => "Jump, then hold Space again to fly. Aim R during the windup.",
            Abaraku => "Fire at the ground to open a void. Aim at it and press Shift or RMB.",
            Colossus => "Hold Space to charge. Release to leap, then aim and click to dive.",
            Bekonto => "1 Venom   2 Frost   3 Blast      R then click for each volley.",
            Elder => "Steer E with the mouse. Press E again to burrow to the tip.",
            StarBoy => "Aim Q at the floor. Hold RMB to stay aloft, release to fire.",
            Saya => "Hold LMB for kicks. Q, click to dive, land and sweep. Aim R at a wall.",
            Ghoul => "Pounce with Q, then aim E through the pack. RMB calls Frostbone.",
            Boran => "Leap into a group, then roar for a stronger shield.",
            Varek => "RMB spins the whip. Tap again to stop.",
            WindDancer => "Hold LMB for four casts. Bank shots off walls or a C anchor.",
        }
    }
    pub(super) fn moves(self) -> [&'static str; 8] {
        match self {
            WindDancer => [
                "Kinetic Blast",
                "Air Crescent",
                "Wind Tether",
                "Wind Sphere",
                "Air Wave",
                "Breath of the Tempest",
                "Grand Jete",
                "Pirouette",
            ],
            Kumbaba => [
                "Sand Blades",
                "Sandstorm Guard",
                "Sandwhirl",
                "Sand Eruption",
                "Mirage",
                "Sand Flurry",
                "Rush",
                "Cyclone",
            ],
            Scorch => [
                "Fireball",
                "Triple Volley",
                "Giant Fireball",
                "Bombardment",
                "Lava Wave",
                "Inferno Fist",
                "Flame Dash",
                "Rocket Flight",
            ],
            Abaraku => [
                "Void Beam",
                "Detonation",
                "Gravity Pull",
                "Void Shield",
                "Mirror Shade",
                "Eclipse",
                "Void Step",
                "Phase",
            ],
            Colossus => [
                "Frost Fists",
                "Shoulder Charge",
                "Permafrost Fist",
                "Ice Block",
                "Heart of Winter",
                "Fault Line",
                "Boulder Roll",
                "Charged Leap",
            ],
            Bekonto => [
                "Repeater",
                "Impaler",
                "Sun Hounds",
                "Hunter Net",
                "Steel Traps",
                "Sky Volley",
                "Dodge Roll",
                "Double Jump",
            ],
            Elder => [
                "Briar Volley",
                "Branch Wall",
                "Carnivorous Bloom",
                "Little Treants",
                "Burrowing Vine",
                "Ancient Forest",
                "Thornbound",
                "Root Rush",
            ],
            StarBoy => [
                "Twin Pulse",
                "Star Cannon",
                "Light Volley",
                "Lightpath",
                "Photon Barrage",
                "Divine Punishment",
                "Flicker",
                "Vertical Flicker",
            ],
            Saya => [
                "Talon",
                "Feather Fan",
                "Low Sweep",
                "Backflip",
                "Last Second",
                "Bicycle Kick",
                "Scissors",
                "Spread Wings",
            ],
            Boran => [
                "Primal Fists", "Thunderclap", "Primal Leap", "War Cry",
                "Primal Grab", "Wrath of the Storm", "Rampage", "Storm Vault",
            ],
            Ghoul => [
                "Rake", "Call / Recall", "Hunt", "Pounce",
                "Grave Swarm", "Death Wail", "Shadow", "Double Jump",
            ],
            Varek => [
                "Chain Lash",
                "Whipnado",
                "Silver Stake",
                "Divine Judgment",
                "Holy Water",
                "Doom Bell",
                "Hunter's Pursuit",
                "Vault",
            ],
        }
    }
    // Tooltips use the same eight positions as the input map. Prefer
    // actionable follow-ups to descriptions that repeat the skill name.
    fn advice(self, slot: usize) -> &'static str {
        (match self {
            Boran => [
                "Punch, backhand, slam. Each hit makes foes flinch.",
                "Shock a cone for 20. Slow by 40% for 2s.",
                "Jump up to 702. Deal 22 and launch for 0.55s. 3.5s cooldown.",
                "Instant 7s shield. 30 +15 per enemy hero in Thunderclap range.",
                "Carry for 1s. Aim and press LMB or E to throw. Hit a foe to hurt both. 10s cooldown.",
                "35 burst in War Cry range. Chain 6 and recharge C/E twice as fast for 12s. 30s cooldown after Storm.",
                "Charge 600 toward the cursor, 708 in Storm. Knock each foe aside for 18. 8s cooldown.",
                "Jump, aim and press again to vault to the cursor. Same range as Thunderclap. 6s cooldown.",
            ],
            Ghoul => [
                "Hold to alternate claws. Deal 17 damage in a 150 degree arc.",
                "Summon or recall a fast, ranged Frostbone (200 HP). Revives in 12s.",
                "Mark a hero for 4s. Frostbone pursues them. Your first claw deals +5.",
                "Leap to a target within 360. Deal 17 damage and slow by 70% for 2s.",
                "Send a wave toward the cursor. Deal 20 damage plus 6 over 1.35s.",
                "Stun foes within 320 for 1.65s. Four waves deal 4 damage each.",
                "Sink for one second of immunity and move 25% faster.",
                "Press Space again in the air for a second jump.",
            ],
            WindDancer => [
                self.tip(),
                "Tap for a wide backhand wave. Deals 28 damage.",
                "Link foes or anchor one for 3s. Snap deals 24.",
                "Reflect for 1.2s. During R, resist one launch for 0.35s.",
                "Fire a wide gust. Lift enemies in its path for 0.8s.",
                "Steer for 3s at 40% speed. Q braces. Space cancels and hops.",
                "Evade on ascent. Aim for 0.5s. Land and push foes away.",
                "Hop freely. Every 6s dodge for 0.15s and gain +30% speed.",
            ],
            Kumbaba => [
                "Full Momentum doubles one slash. Cleave 40%. Air throws six blades.",
                "Hold to reflect shots back to their source.",
                "Invulnerable. Deal 24 across the whirl. Stop at the first hero.",
                "Sand pillars deal 28 once per target. 8s cooldown.",
                "Vanish. Your double ignores troops and hits the first hero for 20.",
                "Lock onto the nearest hero. Five cuts deal 62.1 damage to heroes only.",
                "Keeps Mirage stealth. Steer with WASD. Attack or jump to exit.",
                "Jump again to rise. Hold a direction to surge.",
            ],
            Scorch => [
                "Hold for 3 shots. 16 each at 65% ground speed.",
                "Aim at a target to bend both outer shots inward.",
                "Launch a heavy fireball that bursts on contact.",
                "Four meteors deal 11 each and refresh burn.",
                "Send a wave forward. Rock spikes erupt on impact.",
                "Turn during the windup. The fist pierces targets.",
                "Dash in the direction of movement or aim.",
                "Jump, then hold Space again to burn fuel and fly.",
            ],
            Abaraku => [
                "Voids share 4 levels. Seven direct beam hits stun.",
                "Aim at a void to detonate it. Three charges.",
                "Draw nearby enemies into the voids you placed.",
                "Gain a 30-point shield for up to four seconds.",
                "Leave one shade that echoes your beam. Recast to replace it.",
                "50% armor while rising, then 30%. Hold LMB for an AoE beam.",
                "Aim at one of your voids and teleport to it.",
                "Hold to phase in air. 5s after landing. Voids boost jumps.",
            ],
            Colossus => [
                "Hold for a combo. Punch an ice block to launch it.",
                "Charge through enemies and break through masonry.",
                "Mark the ground. An ice fist pulls enemies toward you.",
                "Raise 3 ice blocks. Aim and punch to launch one.",
                "Shield and slow. Punch for Frost. Recast E to shatter.",
                "Send a line of ice. Only hard control stops the wind-up.",
                "WASD steers. Hits cannot stop the roll. Stuns or Shift can.",
                "Hold to charge through hits. LMB in the air for Skyfall.",
            ],
            Bekonto => [
                "Hold to fire. Change bolts with 1 Venom, 2 Frost, 3 Blast.",
                "Hold to draw. Fire into a wall for extra impact damage.",
                "Send three hounds to hunt for 6.2 seconds.",
                "Trap the first enemy caught in the net.",
                "Place 7 traps up to 278 away. Plates and wires stun for 0.91s. 12s cooldown.",
                "Click five times in the air. Each volley seeks all targets.",
                "Roll with WASD. Three charges and a short speed boost.",
                "Press Space again in the air for a second jump.",
            ],
            Elder => [
                "Third hit plants a parasite. A dash triggers a root.",
                "Tap to grow a wall. Hold RMB to throw its branches.",
                "Plant two biting blooms. Both recharge together.",
                "Two Treants, 65 HP each. Follow your aim within 550 or push.",
                "Catch a hero. Press E again within 1.5s to burrow.",
                "Summon a giant Treant and five blooms. Root heroes inside for 1.33s.",
                "Steer with WASD. Click to dive for 25 and slow 30% for 1.5s.",
                "Jump again to spring up. Add WASD to rush forward.",
            ],
            StarBoy => [
                "Hold to fire alternating pulses from both hands.",
                "Push for 25/35. Charge 1.2s to launch for 47/53/60.",
                "The beam holds the target until your kick lands.",
                "Aim at the ground to rebound, then hold RMB to hover.",
                "Send ten photons. Flicker preserves the remaining shots.",
                "Land the beam to hold your target through four hits.",
                "Blink with WASD. Keeps your current cannon charge.",
                "Jump again to blink upward using a Flicker charge.",
            ],
            Saya => [
                "Hold for 14 / 18 kicks at 128 / 138 range. Click in air to dive.",
                "Three feathers travel 660. Hit for 14, then 5 each. Recoil in air.",
                "Hit grounded enemies within 165 for 18. Slow 30% for 1s.",
                "Rise 130-240 toward your aim. Knee hits for 19. Click to dive.",
                "Parry a hero strike in 0.35s to leap at them. Miss and stall.",
                "Grab a hero within 160. Aim for 0.35s. Kick into a wall or rival.",
                "Dash 170 with WASD or aim. Two charges, even in air.",
                "Press again in air. Hover for 0.4s, then glide or click to dive.",
            ],
            Varek => [
                "Reach 335.65. Hit the first foe for 14 then 16. Sweep for 24.",
                "Spin 3s at full speed. Six hits of 11 within 240. Take 25% less damage.",
                "Invulnerable leap. Hit for 34, stun for 0.8s and gain 45 shield.",
                "Call down a holy cross. Hits enemies within 105 of your aim.",
                "Range 486.72. 45 damage and 40% slow over 3s or click midair for 36.",
                "Mark foes up to 480 ahead for 20. Seals lock and hit for 55 after 0.35s.",
                "Dash 262.5 with WASD or aim, even in air. Two charges, 4.5s each.",
                "Press Space again to rise. Vault resets 4s after landing. Normal jumps stay available.",
            ],
        })[slot]
    }
    fn advice_for_width(self, slot: usize, w: f32) -> &'static str {
        let full = self.advice(slot);
        if self == Boran && slot == C && width(full, 1.) + 22. >= w {
            return "Leap 702. Launch for 0.55s. 3.5s cooldown.";
        }
        if self == Boran && slot == R && width(full, 1.) + 22. >= w {
            return "35 burst. 12s of chain hits and 2x C/E recharge.";
        }
        if self == Boran && slot == JUMP && width(full, 1.) + 22. >= w {
            return "Jump again toward cursor. Thunderclap range.";
        }
        if self == Boran && slot == Q && width(full, 1.) + 22. >= w {
            return "7s shield now. 30 +15/enemy hero in RMB range.";
        }
        if self == Boran && slot == E && width(full, 1.) + 22. >= w {
            return "Carry for 1s. Aim and press LMB or E to throw.";
        }
        if self == Boran && slot == SHIFT && width(full, 1.) + 22. >= w {
            return "Charge 600/708 toward cursor. Hit for 18.";
        }
        if self != Varek || width(full, 1.) + 22. < w {
            return full;
        }
        // Both the picker and the match HUD can fit 49 characters at 320px.
        [
            "Hit one foe for 14 then 16. Sweep for 24.",
            "Spin 3s for 6 x 11. Take 25% less damage.",
            "Invulnerable leap. Stun 0.8s, gain 45 shield.",
            "Strike within 105 of your aim.",
            "45 over 3s, 40% slow or shatter for 36.",
            "Mark foes within 480 for 20. Seals hit for 55.",
            "Dash 262.5 with WASD or aim. Two charges.",
            "Jump again in air. Vault ready 4s after landing.",
        ][slot]
    }
    pub(super) fn mark(self, ui: &mut Ui, i: usize, x: f32, y: f32, d: f32, c: Colour) {
        if self == Boran {
            storm_marks::skill(ui, i, x, y, d, c);
            return;
        }
        if self == Varek && i == B {
            pixel_mark(ui, x, y, d, c, &WHIPNADO_MARK);
            return;
        }
        if self == Elder && i == Q {
            pixel_mark(ui, x, y, d, c, &TREANT_MARK);
            return;
        }
        if self == Colossus && i == C {
            pixel_mark(ui, x, y, d, c, &FIST_MARK);
            return;
        }
        let n = ICON[i];
        ui.image(
            [x, y, d, d],
            [
                self as u8 as f32 * 144. + (n % 4) as f32 * 32.,
                168. + (n / 4) as f32 * 32.,
                32.,
                32.,
            ],
            c,
        )
    }
}
// Replace old atlas cells for abilities with new silhouettes.
// Apply the same learned and cooldown tints as the other skill icons.
type SkillMark = [&'static [u8; 18]; 18];
const WHIPNADO_MARK: SkillMark = [
    b"..................",
    b".....########.....",
    b"...############...",
    b"..###........###..",
    b".##....####....##.",
    b".##..########..##.",
    b"..###........###..",
    b"....##########....",
    b"......######..###.",
    b"...##........###..",
    b"....##########....",
    b"......######......",
    b"............##....",
    b"......#######.....",
    b"........###.......",
    b"......##..........",
    b".....##...........",
    b"..................",
];
const FIST_MARK: SkillMark = [
    b"..................",
    b"........##........",
    b".....##.##.##.....",
    b"..##.##.##.##.....",
    b"..##.##.##.##.##..",
    b"..##.##.##.##.##..",
    b"..##.##.##.##.##..",
    b"..##.......#.###..",
    b"..########..####..",
    b"..#######..#####..",
    b"...####..######...",
    b"#...##########...#",
    b".##..########..##.",
    b".....########.....",
    b"###..#.####.#..###",
    b"..##...####...##..",
    b".################.",
    b"..................",
];
const TREANT_MARK: SkillMark = [
    b"..................",
    b"..........###.....",
    b"....###..####.....",
    b"....####.###......",
    b"..#..###.#...#..#.",
    b"..##....##...#.##.",
    b"..###.######.###..",
    b"...############...",
    b"....##########....",
    b"....#...##...#....",
    b"....##..##..##....",
    b"....##########....",
    b"...###.####.###...",
    b"...##..####..##...",
    b"..##..##..##..##..",
    b".....###..###.....",
    b"....##......##....",
    b"..................",
];
fn pixel_mark(ui: &mut Ui, x: f32, y: f32, d: f32, c: Colour, mask: &SkillMark) {
    let pixel = |origin: f32, n: usize| (origin + d * n as f32 / mask.len() as f32).round();
    for (row, line) in mask.iter().enumerate() {
        let top = pixel(y, row);
        let mut i = 0;
        while i < line.len() {
            let start = i;
            while i < line.len() && line[i] == b'#' {
                i += 1;
            }
            if i > start {
                let left = pixel(x, start);
                ui.rect(left, top, pixel(x, i) - left, pixel(y, row + 1) - top, c);
            }
            i += 1;
        }
    }
}

/// Menu-only feedback. Keep auditions out of gameplay and its rollback state.
#[derive(Default)]
pub(crate) struct Audition {
    pub(super) pending: Option<(Hero, usize)>,
    active: Option<(Hero, usize)>,
    remaining: f32,
}
impl Audition {
    const SPAN: f32 = 1.50;
    // Each column leaves room for the longest release in that slot.
    // In particular Eclipse needs more space than a dodge or basic hit.
    const LENGTHS: [u32; 8] = [72, 90, 90, 102, 114, 168, 75, 84];
    fn span(hero: Hero, slot: usize) -> u32 {
        match (hero, slot) {
            (Boran, C | Q) => 120,
            _ => Self::LENGTHS[slot],
        }
    }
    pub(super) fn check_frames() -> u32 {
        HEROES
            .iter()
            .flat_map(|&hero| hero.slots().iter().map(move |&i| Self::span(hero, i)))
            .sum()
    }

    fn start(&mut self, h: Hero, slot: usize) {
        if self.remaining > Self::SPAN - 0.18 {
            return;
        }
        self.active = Some((h, slot));
        self.pending = self.active;
        self.remaining = Self::SPAN;
    }
    fn tick(&mut self, dt: f32) {
        self.remaining = (self.remaining - dt).max(0.);
        if self.remaining <= 0. {
            self.active = None;
        }
    }
    /// Audition every hero's eight inputs through the same playback path,
    /// even during an audio-only bench run.
    pub(super) fn check(&mut self, frame: u32) -> Hero {
        let mut t = frame.saturating_sub(1) % Self::check_frames();
        for hero in HEROES {
            for &slot in hero.slots() {
                let span = Self::span(hero, slot);
                if t < span {
                    self.active = Some((hero, slot));
                    self.remaining = Self::SPAN * (1. - t as f32 / span as f32);
                    if t == 5 {
                        self.pending = self.active;
                    }
                    return hero;
                }
                t -= span;
            }
        }
        unreachable!("the check covers exactly one pass through the roster")
    }
}

#[derive(Default)]
pub(crate) enum TwinPick {
    #[default]
    Fresh,
    Hover(Option<Hero>, f32),
    Pinned,
}

impl TwinPick {
    fn update(&mut self, input: &UiInput, hovered: Option<Hero>, cursor: &mut Hero) {
        if let Some(hero) = hovered.filter(|_| input.click) {
            *cursor = hero;
            *self = Self::Pinned;
        } else if input.left || input.right || input.down || input.up {
            *self = Self::Pinned;
        } else if let Self::Hover(last, time) = self {
            // Moving to the bot buttons can cross another card, especially
            // in the two-row layout. A brief crossing mustn't change the pick.
            if *last != hovered {
                *last = hovered;
                *time = 0.;
            }
            *time += input.dt;
            if let Some(hero) = hovered.filter(|_| *time >= 0.15) {
                *cursor = hero;
            }
        } else if let Some(hero) = hovered.filter(|_| input.moved && matches!(self, Self::Fresh)) {
            *cursor = hero;
            *self = Self::Hover(hovered, 0.);
        }
    }
}

pub(crate) struct MapPicker<'a> {
    pub twin: &'a mut bool,
    pub rival: Option<Hero>,
    pub audio: &'a mut Audition,
    pub focus: &'a mut TwinPick,
}

impl Field {
    pub(crate) fn picker(&mut self, ui: &mut Ui, input: &UiInput) {
        self.pick_map(ui, input, None)
    }
    pub(crate) fn pick_map(
        &mut self,
        ui: &mut Ui,
        input: &UiInput,
        mut mode: Option<MapPicker<'_>>,
    ) {
        let [w, h] = ui.size;
        let cx = (w * 0.5).floor();
        let cy = (h * 0.5).floor();
        let short = h < 315.;
        // Use the full width in low windows. On a tall screen, put
        // the audition strip between the two rows. A pointer can reach
        // it from either row without passing over a different portrait.
        let heroes = if mode.as_ref().is_some_and(|m| *m.twin) {
            &HEROES[..]
        } else {
            arena_heroes()
        };
        let columns = if h >= 410. {
            heroes.len().div_ceil(2)
        } else {
            heroes.len()
        };
        let rows = heroes.len().div_ceil(columns);
        let gap = if w < 350. && columns > 10 {
            3.
        } else if w < 610. {
            4.
        } else {
            7.
        };
        let pad = if short { 12. } else { 24. };
        let row_gap = if rows == 2 { 60. } else { gap };
        let budget = if short {
            114.
        } else if rows == 2 {
            224.
        } else {
            168.
        };
        let ww = (((w - pad * 2. + gap) / columns as f32 - gap)
            .min(((h - budget) / rows as f32 - 36.) * 0.86))
        .floor()
        .clamp(20., 160.);
        let portrait = (ww * 7. / 6.).floor();
        let hh = portrait + if short { 27. } else { 40. };
        let block = (hh + row_gap) * rows as f32 - row_gap;
        let top = (cy - block * 0.5 - if short { 0. } else { 9. }).round();
        let start = (cx - ((ww + gap) * columns as f32 - gap) * 0.5).round();
        let rect = |i: usize| {
            let count = (heroes.len() - (i / columns) * columns).min(columns);
            let inset = ((columns - count) as f32 * (ww + gap) * 0.5).round();
            [
                start + inset + (ww + gap) * (i % columns) as f32,
                top + (hh + row_gap) * (i / columns) as f32,
            ]
        };
        let r = &mut self.roster;
        let i = heroes.iter().position(|&hero| hero == r.cursor).unwrap_or(0);
        let next = if input.right {
            (i + 1) % heroes.len()
        } else if input.left {
            (i + heroes.len() - 1) % heroes.len()
        } else if rows == 2 && (input.down || input.up) {
            // Keep the column when moving between rows.
            if i < columns {
                (i + columns).min(heroes.len() - 1)
            } else {
                i - columns
            }
        } else {
            i
        };
        r.cursor = heroes[next];
        let hovered = input.pointer.and_then(|[px, py]| {
            heroes.iter().enumerate().find_map(|(i, &hero)| {
                let [x, y] = rect(i);
                ((x..x + ww).contains(&px) && (y - 5.0..y + hh).contains(&py))
                    .then_some(hero)
            })
        });
        if let Some(picker) = mode.as_mut().filter(|m| *m.twin) {
            picker.focus.update(input, hovered, &mut r.cursor);
        } else if let Some(hero) = hovered.filter(|_| input.moved || input.click) {
            r.cursor = hero;
            if input.click {
                r.queued = Some(hero);
            }
        }
        if input.accept {
            r.queued = Some(r.cursor)
        }
        ui.rect(0., 0., w, h, [5, 10, 20, 222]);
        ui.rect(0., 0., w, h * 0.20, [7, 13, 24, 71]);
        ui.rect(0., h * 0.8, w, h * 0.2, [7, 13, 24, 88]);
        let ts = if short || w < 475. {
            2.
        } else if w > 949. && h > 490. {
            4.
        } else {
            3.
        };
        let mut opponent = None;
        let mut audition = None;
        let checking = self.scripted && self.demo == "soundcheck";
        if let Some(MapPicker { twin, rival, audio, focus }) = mode {
            if !*twin {
                *focus = TwinPick::Fresh;
            }
            if !checking {
                audio.tick(input.dt);
            }
            audition = Some(audio);
            let tall = top >= 98. && w >= 476.;
            let tiny = top < 58. || w < 420.;
            let subline = if tall { 16. } else { 0. };
            let bar_h = if tiny {
                15.
            } else if tall {
                28.
            } else {
                21.
            };
            let key_w = if tiny { 28. } else { 40. };
            let tab_w = ((w - key_w - 24.) * 0.5).clamp(83., 169.).floor();
            let title_size = if tiny { 2. } else { ts };
            let space = top - subline - bar_h - title_size * 7. - 9.;
            let title_y = (space * 0.38).floor().max(3.);
            let y = (top - 10. - bar_h - subline - (space * 0.10).max(0.))
                .round()
                .max(title_y + title_size * 7. + 4.);
            mid(ui, cx, title_y, title_size, MILK, "AFOR");
            if y - title_y - title_size * 7. >= 11. {
                mid(
                    ui,
                    cx,
                    title_y + title_size * 7. + 2.,
                    1.,
                    SAND,
                    "ANCIENT FIGHTERS OF THE REALM",
                );
            }
            let center_y = y + (bar_h * 0.5).floor();
            let label_y = center_y - 3.;
            let tab_centers = [cx - (tab_w + key_w) * 0.5, cx + (tab_w + key_w) * 0.5];
            let hot = tab_centers.map(|x| {
                input.pointer.is_some_and(|p| {
                    (p[0] - x).abs() < tab_w * 0.5 && p[1] >= y && p[1] < y + bar_h
                })
            });
            if input.click {
                if hot[0] {
                    *twin = false
                }
                if hot[1] {
                    *twin = true
                }
                if input.pointer.is_some_and(|p| {
                    (p[0] - cx).abs() < key_w * 0.5 && (p[1] - center_y).abs() <= 9.
                }) {
                    *twin = !*twin
                }
            }
            ui.rect(cx - 12., center_y - 7., 25., 14., [18, 28, 43, 251]);
            ui.frame(cx - 12., center_y - 7., 25., 14., [64, 86, 106, 210]);
            mid(ui, cx, label_y, 1., [183, 204, 217, 255], "TAB");
            for (i, x) in tab_centers.into_iter().enumerate() {
                let sel = (*twin as usize) == i;
                let active = if i == 0 {
                    [249, 195, 112, 255]
                } else {
                    [107, 238, 206, 255]
                };
                let color = if sel {
                    active
                } else if hot[i] {
                    MILK
                } else {
                    [157, 183, 203, 255]
                };
                let fill = if sel {
                    if i == 0 {
                        [51, 39, 29, 245]
                    } else {
                        [12, 50, 53, 245]
                    }
                } else {
                    [13, 21, 35, 248]
                };
                let l = (x - tab_w * 0.5).round();
                ui.rect(l, y, tab_w, bar_h, fill);
                ui.frame(
                    l,
                    y,
                    tab_w,
                    bar_h,
                    if sel || hot[i] {
                        color
                    } else {
                        [51, 73, 102, 245]
                    },
                );
                if sel {
                    ui.rect(l + 1., y + bar_h - 2., tab_w - 2., 2., color);
                    diamond(ui, x, y + bar_h - 1., 3, color);
                }
                let sym = l + 14.;
                if tab_w >= 135. {
                    if i == 0 {
                        diamond(ui, sym, center_y, 6, color);
                        diamond(ui, sym, center_y, 4, fill);
                        diamond(ui, sym, center_y, 1, color);
                    } else {
                        for dy in [-4., 4.] {
                            ui.rect(sym - 7., center_y + dy, 15., 1., color);
                            for dx in [-6., 6.] {
                                diamond(ui, sym + dx, center_y + dy, 1, color);
                            }
                        }
                        ui.rect(sym, center_y - 3., 1., 7., color);
                    }
                }
                let names = if tab_w >= 135. {
                    ["ARENA  /  FFA", "TWIN GATES 2V2 3V3"]
                } else {
                    ["ARENA", "TWIN GATES"]
                };
                mid(
                    ui,
                    x + if tab_w >= 135. { 8. } else { 0. },
                    label_y,
                    1.,
                    color,
                    names[i],
                );
            }
            if *twin && !HEROES.contains(&r.cursor) {
                r.cursor = HEROES[0];
                r.queued = None;
            }
            opponent = rival;
            if tall {
                let info = if *twin {
                    "CLICK A HERO   /   1V1   2V2   3V3 BOTS"
                } else {
                    "Y CHANGE BOT   /   ONLINE 1V1 OR FFA"
                };
                mid(ui, cx, y + bar_h + 9., 1., [156, 183, 208, 255], info);
            }
        } else {
            let title_y = (top * 0.48 - ts * 3.5 - 5.).max(4.).floor();
            mid(ui, cx, title_y, ts, MILK, "AFOR");
            let caption = title_y + ts * 7. + if short { 5. } else { 11. };
            if top - caption > 10. {
                caps(ui, cx, caption, 146_f32.min(cx * 0.8), "CHOOSE YOUR HERO")
            }
        }
        for (i, &hero) in heroes.iter().enumerate() {
            let sel = hero == r.cursor;
            let [x, mut y] = rect(i);
            let hue = hero.color();
            if sel {
                y -= if short { 3. } else { 5. }
            }
            let edge = if sel { SAND } else { EDGE };
            ui.rect(x + 2., y + 4., ww, hh, [0, 0, 0, 135]);
            ui.rect(x, y, ww, hh, INK);
            ui.image(
                [x + 1., y + 1., ww - 2., portrait],
                [i as f32 * 144., 0., 144., 168.],
                if sel { [255; 4] } else { [215, 218, 230, 255] },
            );
            let base = y + portrait;
            for k in 0..10 {
                ui.rect(
                    x + 1.,
                    base - 19. + 2. * k as f32,
                    ww - 2.,
                    2.,
                    [11, 16, 30, k * k * 2],
                )
            }
            ui.rect(
                x + 1.,
                base + 1.,
                ww - 2.,
                hh - 2. - portrait,
                rgba(hue, if sel { 42 } else { 14 }),
            );
            ui.frame(x, y, ww, hh, edge);
            if sel {
                ui.frame(x - 2., y - 2., ww + 4., hh + 4., [244, 195, 108, 167]);
                diamond(ui, x + ww * 0.5, y, 4, SAND);
                diamond(ui, x + ww * 0.5, y, 2, INK);
            }
            // Zero stays reserved for practice.
            let key = if i < 9 {
                (i + 1).to_string()
            } else {
                hero.shortcut().to_owned()
            };
            let badge = (width(&key, 1.) + 6.).max(15.);
            let inset = ((ww - badge) * 0.5).floor().min(5.);
            ui.rect(x + inset, y + 5., badge, 14., if sel { SAND } else { INK });
            mid(
                ui,
                x + inset + (badge * 0.5).floor(),
                y + 8.,
                1.,
                if sel { INK } else { MILK },
                &key,
            );
            if opponent == Some(hero) && ww > badge + 36. {
                let rose = [255, 143, 111, 255];
                ui.rect(x + ww - 30., y + 5., 25., 14., [25, 11, 17, 238]);
                ui.frame(x + ww - 30., y + 5., 25., 14., [205, 87, 68, 217]);
                mid(ui, x + ww - 17., y + 8., 1., rose, "BOT");
            }
            // Leave room for all cards even in a 320px-wide window.
            let name = if ww < width(hero.name(), 1.) + 4. {
                [
                    "KUMB", "SCOR", "ABAR", "COLO", "BEKO", "STAR", "ELDR", "SAYA", "VARK", "GHOL", "STORM", "LIOR",
                ][i]
            } else {
                hero.name()
            };
            let name_size = if ww >= 110. && width(name, 2.) + 4. <= ww && !short { 2. } else { 1. };
            mid(
                ui,
                x + ww * 0.5,
                base + if short { 4. } else { 6. },
                name_size,
                MILK,
                name,
            );
            if ww >= 51. {
                mid(
                    ui,
                    x + ww * 0.5,
                    y + hh - 12.,
                    1.,
                    rgba(hue, 255),
                    hero.speciality(),
                )
            }
            ui.rect(x + 1., y + hh - 2., ww - 2., 2., rgba(hue, 255));
        }
        let selected = r.cursor;
        let y = if rows == 2 {
            top + hh + 15.
        } else {
            top + block
                + if short {
                    9.
                } else if h - top - block < 100. {
                    12.
                } else {
                    18.
                }
        };
        let button_top = h - if short { 20. } else { 30. };
        let icon = if w > 700. && !short { 22_f32 } else { 16. };
        let d = icon.min(button_top - y - 18.).floor();
        let mut detail = None;
        if d >= 8. && w >= 300. {
            let space = (w / 10.).min(60.).floor();
            let count = selected.slots().len();
            // The narrower cards move this strip up. Keep a little touch
            // padding below each key, clear of the buttons at the bottom.
            let hit_bottom = (y + d + 22.).min(button_top);
            for (column, &i) in selected.slots().iter().enumerate() {
                let key = KEYS[i];
                let x = cx + space * (column as f32 - (count - 1) as f32 * 0.5);
                let hot = input.pointer.is_some_and(|p| {
                    (p[0] - x).abs() < space * 0.43 && (y - 3.0..hit_bottom).contains(&p[1])
                });
                if let Some(a) = audition.as_mut() {
                    if hot && input.click && !checking {
                        a.start(selected, i);
                    }
                    if a.active == Some((selected, i)) {
                        let amount = a.remaining / Audition::SPAN;
                        ui.rect(
                            x - space * 0.4,
                            y - 4.,
                            space * 0.8,
                            d + 19.,
                            rgba(selected.color(), (40. + amount * 48.) as u8),
                        );
                        let len = (space * 0.8 * amount).ceil();
                        ui.rect(x - space * 0.4, y + d + 14., len, 2., MILK);
                        if detail.is_none() {
                            detail = Some(i);
                        }
                    }
                }
                if hot {
                    ui.frame(
                        x - space * 0.4,
                        y - 4.,
                        space * 0.8,
                        d + 19.,
                        rgba(selected.color(), 190),
                    );
                    detail = Some(i);
                }
                selected.mark(
                    ui,
                    i,
                    x - d * 0.5,
                    y,
                    d,
                    if hot || (selected == Boran && i == E) {
                        MILK
                    } else {
                        rgba(selected.color(), 255)
                    },
                );
                mid(ui, x, y + d + 4., 1., if hot { SAND } else { PALE }, key);
            }
        }
        let bottom = if rows == 2 {
            top + block + 4.
        } else {
            y + d + 16.
        };
        let tip_y = button_top - 13.;
        let show_label = tip_y - 16. >= bottom + 5.;
        let can_show_tip = tip_y >= bottom + 5.;
        if show_label || (can_show_tip && audition.is_some()) {
            let line = if show_label { tip_y - 16. } else { tip_y };
            if let Some(i) = detail {
                let name = selected.moves()[i];
                let message = if checking {
                    format!("{}   /   {}", KEYS[i], name)
                } else if audition.is_some() {
                    format!("{name}   /   CLICK TO LISTEN")
                } else {
                    name.to_string()
                };
                mid(ui, cx, line, 1., rgba(selected.color(), 255), &message);
            } else if audition.is_some() {
                let hint = if checking {
                    "SKILL SOUNDS"
                } else {
                    "CLICK A SKILL TO LISTEN"
                };
                mid(ui, cx, line, 1., PALE, hint);
            }
        }
        let tip = match detail {
            Some(i) => selected.advice_for_width(i, w),
            None => selected.tip(),
        };
        if show_label || (can_show_tip && audition.is_none()) {
            let hint = if width(tip, 1.) < w - 16. {
                tip
            } else {
                selected.name()
            };
            mid(ui, cx, tip_y, 1., MILK, hint)
        }
    }
    pub(super) fn grove_bars(&self, ui: &mut Ui, ally: bool) {
        let g = &self.roster.grove;
        if !g.pets_alive() {
            return;
        }
        let color = if ally {
            [129, 224, 129, 255]
        } else {
            [251, 98, 106, 255]
        };
        let slots = if self.roster.a.campaign {
            elder::CAPACITY
        } else {
            elder::PETS
        };
        for index in 0..slots {
            if let Some((p, health, scale)) = g.pet(index) {
                let w = if scale > 1. { 36. } else { 22. };
                let [x, y] = ui
                    .over(p, (scale * 94.) / susuki::scene::SLICE_THICK)
                    .map(f32::round);
                if x < -w || x > ui.size[0] + w || y < 0. || y > ui.size[1] {
                    continue;
                }
                let left = x - w * 0.5;
                ui.rect(left - 1., y - 1., w + 2., 5., INK);
                ui.rect(left, y, w, 3., EDGE);
                ui.rect(left, y, (w * health).round(), 3., color);
            }
        }
    }
    pub(crate) fn roster_ui(&self, ui: &mut Ui) {
        self.kit_ui(ui, None);
    }
    pub(super) fn kit_ui(&self, ui: &mut Ui, level: Option<(Progress, u32)>) {
        self.kit_ui_with_tips(ui, level, None);
    }

    pub(super) fn kit_ui_with_tips(
        &self,
        ui: &mut Ui,
        level: Option<(Progress, u32)>,
        tips: Option<&[&'static str; 8]>,
    ) {
        let [w, h] = ui.size;
        let r = &self.roster;
        let a = &r.a;
        let hero = a.hero;
        if !a.dueling {
            self.grove_bars(ui, true);
        }
        let tight = h < 295. || w < 490.;
        // Project after the final camera fit. Each spark stays at least one
        // physical pixel wide at a steep angle or during a wide rebound.
        if let Some((origin, end, level)) = r.light.aim_path.filter(|_| a.knock.is_none()) {
            let screen = |p: Point| ui.over(xy(p), p[2] / susuki::scene::SLICE_THICK);
            let start = screen(origin);
            let end = screen(end);
            let length = dist(start, end);
            let count = (length / 13.).ceil().max(1.);
            for j in 0..count as usize {
                let t = (j as f32 + (a.time * 2.7).fract()) / count;
                if t * length < 17. || (1. - t) * length < 14. {
                    continue;
                }
                let [px, py] = mix(start, end, t).map(f32::round);
                let bright = j % 4 == 0 && level == 4;
                let alpha = (115. + 110. * (PI * t).sin()) as u8;
                if bright {
                    diamond(ui, px, py, 2, rgba(GOLD, 104));
                    diamond(ui, px, py, 1, rgba(SUN, 242));
                } else {
                    ui.rect(px - 1., py - 1., 3., 3., rgba([67, 37, 8], 124));
                    ui.rect(px - 1., py - 1., 2., 2., rgba(SUN, alpha));
                }
            }
        }
        let color = hero.color();
        let ink = rgba(color, 255);
        let x = (w * 0.5).round();
        let snow = r.ice.whiteout();
        let darkness = r.voids.dark();
        if snow > 0. || darkness > 0. || a.hurt > 0. {
            let (c, strength) = if a.hurt > 0.1 {
                (PINK, a.hurt * 2.)
            } else if snow > 0. {
                (SNOW, snow)
            } else {
                (NIGHT, darkness)
            };
            for j in 0..28 {
                let b = j as f32;
                ui.frame(
                    b,
                    b,
                    w - b * 2.,
                    h - b * 2.,
                    rgba(c, (88. * (1. - b / 28.).powi(2) * strength) as u8),
                );
            }
        }
        let mut status = if a.notice > 0. { a.last } else { "" };
        let mut meter = a.meter;
        let boran = storm_marks::Timers::read(r);
        if boran.can_vault {
            meter = Meter::default();
            status = "SPACE   VAULT";
        }
        let airborne_hunter = hero == Varek && a.z > 0. && r.varek.air_ready() && !a.tumbling();
        let vault = airborne_hunter
            && !r.varek.mobility_blocked
            && !a.basic_jump_only
            && !a.jump_used
            && a.ready(JUMP)
            && level.is_none_or(|(p, _)| p.has(JUMP));
        let airborne_water = airborne_hunter && a.ready(E) && level.is_none_or(|(p, _)| p.has(E));
        let subline = match hero {
            WindDancer => {
                let footwork = &r.wind.footwork;
                if r.wind.jete.aiming() {
                    "AIM LANDING".into()
                } else if footwork.turning() && a.immune {
                    "WIND DODGE".into()
                } else if r.wind.guard.active() {
                    "DEFLECTING".into()
                } else if footwork.turning() {
                    "PIROUETTE".into()
                } else if r.wind.jete.active() {
                    "LANDING LOCKED".into()
                } else if footwork.haste() > 0. {
                    "TAILWIND   +30%".into()
                } else if footwork.ready_in() > 0. {
                    format!("TAILWIND IN {:.1}S", footwork.ready_in().max(0.1))
                } else if a.spar && a.ready(Q) {
                    "Q   DEFLECT".into()
                } else if a.ready(B) {
                    CRESCENT_HINT.into()
                } else {
                    "KINETIC BLAST".into()
                }
            }
            Kumbaba => {
                let (title, v) = self.ward.status();
                status = title;
                format!("MOMENTUM   {:>3}%", (v * 100.).round() as i32)
            }
            Scorch => {
                let (title, v, fuel) = self.combat.status();
                status = title;
                if !status.is_empty() {
                    meter = Meter { title, value: v }
                }
                format!("FUEL       {:>3}%", (fuel * 100.).round() as i32)
            }
            Bekonto => r.hunter.info(),
            Elder => r.grove.info(a),
            Saya => r.swallow.info(a),
            Varek if vault => "SPACE   VAULT".into(),
            Varek if airborne_water => "E   HOLY WATER".into(),
            Varek if !r.varek.followup(a, L) => r
                .varek
                .bell
                .as_ref()
                .and_then(|b| bell_status(b.f, b.marks.len()))
                .unwrap_or_else(|| r.varek.info(a)),
            Varek => r.varek.info(a),
            Ghoul => r.master.info(),
            Boran if a.shield > 0. => format!("SHIELD    {:.1}S", r.boran.cry.remaining()),
            Boran if boran.storm > 0. => "C/E  2X RECHARGE".into(),
            Boran => "Q   WAR CRY".into(),
            Abaraku if r.voids.can_return(a) => "SHIFT   RETURN".into(),
            Abaraku => r.voids.info(),
            Colossus if r.ice.winter_live() && !r.ice.can_skyfall(a) => {
                format!("E  SHATTER  {:.1}S", r.ice.winter_remaining())
            }
            Colossus => if level.is_some_and(|(p, _)| !p.has(JUMP)) {
                "SPACE   JUMP"
            } else if r.ice.can_skyfall(a) {
                "LMB   SKYFALL"
            } else if a.z > 0. && !a.jump_used {
                "SPACE  DOUBLE JUMP"
            } else if a.z > 0. {
                ""
            } else {
                "HOLD SPACE   LEAP"
            }
            .into(),
            StarBoy => if !a.ready(B) || level.is_some_and(|(p, _)| !p.has(B)) {
                "LMB   PULSES"
            } else if a.z > 0. {
                "HOLD RMB   HOVER"
            } else {
                "Q  +  HOLD RMB"
            }
            .into(),
        };
        let y = if tight { 6. } else { 12. };
        let height = if tight { 36. } else { 46. };
        // Reserve the longest hint throughout a parry so the health bar
        // stays still and the HP number clears the name.
        let line = if hero == WindDancer {
            CRESCENT_HINT
        } else {
            &subline
        };
        let w0 = (width(line, 1.).max(width(hero.name(), 1.) + 54.) + height + 14.).max(156.);
        ui.rect(y, y, w0, height, INK);
        hero.portrait(ui, [y + 2., y + 2., height - 4., height - 4.]);
        ui.rect(y, y + height - 1., w0, 1., ink);
        let left = y + height + 5.;
        ui.text(left, y + 5., 1., ink, hero.name());
        let shield = a.total_shield();
        let hp = if shield > 0. {
            format!("{}+{}", a.hp.ceil() as u32, shield.ceil() as u32)
        } else {
            format!("{} HP", a.hp.ceil() as u32)
        };
        ui.text(y + w0 - width(&hp, 1.) - 6., y + 5., 1., MILK, &hp);
        ui.bar(
            left - 1.,
            y + if tight { 14. } else { 17. },
            w0 - height - 10.,
            if tight { 7. } else { 9. },
            a.hp / a.max_hp(),
            if a.hurt > 0.05 {
                [254, 92, 76, 255]
            } else {
                ink
            },
            EDGE,
        );
        if shield > 0. {
            ui.rect(
                left,
                y + 15.,
                (w0 - height - 12.) * r.shield_fraction(),
                2.,
                [232, 204, 255, 255],
            );
        }
        ui.text(left, y + height - 13., 1., PALE, &subline);
        if let Some((p, now)) = level {
            let lvl = p.level();
            let (earned, cost) = p.xp_bar();
            let fill = earned as f32 / cost as f32;
            let line = y + height;
            let bonus = p.bonus().0;
            let badge = if bonus > 0 {
                format!("LV {lvl} +{bonus}%")
            } else {
                format!("LV {lvl}")
            };
            let badge_width = (width(&badge, 1.) + 8.).max(39.);
            let info = format!("{earned}/{cost} XP");
            let fresh = p.leveled.is_some_and(|t| now.saturating_sub(t) < 96);
            ui.rect(y, line, w0, 21., INK);
            ui.rect(
                y + 1.,
                line + 2.,
                badge_width,
                12.,
                if fresh { SAND } else { [58, 50, 45, 245] },
            );
            mid(
                ui,
                y + 1. + badge_width * 0.5,
                line + 4.,
                1.,
                if fresh { INK } else { SAND },
                &badge,
            );
            ui.text(y + w0 - 6. - width(&info, 1.), line + 4., 1., MILK, &info);
            ui.rect(y + 3., line + 16., w0 - 6., 3., EDGE);
            ui.rect(y + 3., line + 16., ((w0 - 6.) * fill).round(), 3., SAND);
            if let Some((_, amount)) = p.recent.filter(|(t, _)| now.saturating_sub(*t) < 76) {
                let note = if fresh {
                    format!("+{amount} XP   LEVEL UP")
                } else {
                    format!("+{amount} XP")
                };
                ui.rect(y, line + 22., width(&note, 1.) + 12., 14., INK);
                ui.text(y + 6., line + 25., 1., SAND, &note);
            }
        }
        if !a.dueling && w > w0 + 164. {
            let rx = w - y - 127.;
            ui.rect(
                rx,
                y,
                127.,
                if tight {
                    27.
                } else if self.hero == 0 {
                    50.
                } else {
                    39.
                },
                INK,
            );
            ui.text(rx + 6., y + 5., 1., MILK, "0  HEROES    H  NEXT");
            ui.text(
                rx + 6.,
                y + 16.,
                1.,
                if a.spar { [255, 133, 103, 255] } else { PALE },
                if a.spar {
                    "Y  SPARRING      ON"
                } else {
                    "Y  SPARRING     OFF"
                },
            );
            if !tight {
                ui.text(rx + 6., y + 27., 1., PALE, "BACKSPACE     RESET");
                if self.hero == 0 {
                    let hint = match a.masonry {
                        0 => "U  COVER        OFF",
                        cover::FULL => "U  COVER         ON",
                        _ => "U  COVER     REPAIR",
                    };
                    ui.text(
                        rx + 6.,
                        y + 38.,
                        1.,
                        if a.masonry == 0 { PALE } else { SAND },
                        hint,
                    );
                }
            }
        }
        let BarLayout {
            slots,
            span,
            x0,
            h0,
            row,
        } = BarLayout::new(hero, ui.size);
        // Compact labels clear the projected head and shoulders even when
        // melee, free camera rotation or a giant Eclipse stack hides a target.
        let thick = susuki::scene::SLICE_THICK;
        let [hx, top] = ui.over(
            a.p,
            (a.z + a.scale * if hero == Colossus { 110. } else { 99. }) / thick,
        );
        let bottom = ui.over(a.p, a.z / thick)[1];
        let extent = (if matches!(hero, Colossus | Boran) { 42. } else { 32. }) * a.scale * ui.zoom;
        let mut previous: Option<V> = None;
        for f in &a.foes {
            if a.dueling || f.combo <= 0. && f.tag_left <= 0. {
                continue;
            }
            let [tx, ty] = ui.over(f.p, (f.z + 94.) / thick);
            if tx < 0. || tx > w || ty < 0. || ty > row {
                continue;
            }
            let mut tx = tx.clamp(34., (w - 34.).max(34.));
            let mut ty = if f.lift.is_some() { ty - 14. } else { ty };
            let gap = if f.tag_left > 0. { 25. } else { 12. };
            if (tx - hx).abs() < extent + 34. && ty + gap > top && ty < bottom + 28. {
                if top - gap >= 24. {
                    ty = top - gap;
                } else {
                    let step = extent + 35.;
                    tx = (hx + if tx < hx { -step } else { step }).clamp(34., (w - 34.).max(34.));
                }
            }
            if let Some([px, py]) = previous {
                if (px - tx).abs() < 70. && (py - ty).abs() < 32. {
                    tx = (px + if px < w - 106. { 72. } else { -72. })
                        .clamp(34., (w - 34.).max(34.));
                }
            }
            let under_panel = tx < y + w0 + 35. || (w > w0 + 164. && tx > w - y - 162.);
            let low = if under_panel { y + height + 13. } else { 20. };
            let ty = ty.clamp(low, (row - 18.).max(low));
            previous = Some([tx, ty]);
            if f.combo > 0. {
                let name = format!("{:0.1} DMG", f.damage);
                let len = width(&name, 1.) + 10.;
                ui.rect(tx - len * 0.5, ty - 6., len, 13., INK);
                mid(ui, tx, ty - 3., 1., MILK, &name);
                if f.pop > 0. {
                    let val = if f.latest.fract() < 0.01 {
                        format!("{:0.0}", f.latest)
                    } else {
                        format!("{:0.1}", f.latest)
                    };
                    let size = if f.latest >= 20. && !tight { 2. } else { 1. };
                    let lift = 12. + 7. * size + 24. * (0.56 - f.pop);
                    let beside = ty - lift < low - 10.;
                    let xx = if beside {
                        tx + if tx < w * 0.5 {
                            39.
                        } else {
                            -39. - width(&val, size)
                        }
                    } else {
                        tx - width(&val, size) * 0.5
                    };
                    ui.label(
                        xx,
                        if beside {
                            ty - 4. - 10. * (0.56 - f.pop)
                        } else {
                            ty - lift
                        },
                        size,
                        rgba(color, (sat(f.pop * 6.) * 255.) as u8),
                        &val,
                    );
                }
            }
            if f.tag_left > 0. {
                let len = width(f.tag, 1.) + 10.;
                ui.rect(tx - len * 0.5, ty + 8., len, 12., ink);
                mid(ui, tx, ty + 10., 1., INK, f.tag);
            }
        }
        let grab_left = if hero == Boran {
            r.boran.grab.hold_left()
        } else {
            None
        };
        let mut hovered = None;
        let mut advice = None;
        let mut upgraded = None;
        for (column, &i) in slots.iter().enumerate() {
            let key = KEYS[i];
            let xx = x0 + column as f32 * span;
            let cx = xx + span * 0.5;
            let shatter = hero == Colossus && i == E && r.ice.winter_live();
            let throwing = matches!(i, L | E) && grab_left.is_some();
            let vine = hero == Elder && i == E && r.grove.recast(E);
            let wave = hero == Varek
                && (r.varek.followup(a, i) || (a.campaign && i == E && r.varek.followup(a, L)));
            let recast = match (hero, i) {
                (Kumbaba, C) if self.ward.can_rewind() => {
                    Some(("Double Spin", "Press C to spin back through enemies."))
                }
                (Abaraku, SHIFT) if r.voids.can_return(a) => Some((
                    "Return Portal",
                    "Press Shift to return to your starting point.",
                )),
                (Saya, Q) if r.swallow.can_flip(a) => {
                    Some(("Double Flip", "Press Q again before landing."))
                }
                _ => None,
            };
            let pop = (hero == Saya && r.swallow.followup(a, i)) || shatter || wave || throwing;
            let (remaining, duration) =
                if (hero == Elder && r.grove.recast(i)) || pop || recast.is_some() {
                    (0., 0.)
                } else {
                    self.recharge(i)
                };
            let hot = self.roster.hover.is_some_and(|p| {
                (xx..xx + span).contains(&p[0]) && (row..row + h0).contains(&p[1])
            });
            if hot {
                if a.boons.rank[i] > 0 {
                    upgraded = Some(i);
                }
                hovered = Some(if let Some((name, hint)) = recast {
                    advice = Some(hint);
                    name
                } else if vine {
                    advice = Some("Press E again to travel along the vine.");
                    "Burrow"
                } else if shatter {
                    advice = Some("Burst for 10-25 damage. Freeze at three Frost stacks.");
                    "Winter Shatter"
                } else if wave {
                    advice = Some(if a.campaign {
                        "Press E or LMB now to shatter the flask."
                    } else {
                        "Click now for a flame wave that deals 36 damage."
                    });
                    "Holy Wave"
                } else if pop && hero == Saya {
                    advice = Some(if tips.is_some() {
                        "Gold means a bounce. Teal means a landing."
                    } else {
                        "Dive 360. Gold bounces, teal lands. Same hero takes 16, 16, then 11."
                    });
                    "Talon Dive"
                } else {
                    advice = Some(tips.map_or_else(|| hero.advice_for_width(i, w), |tips| tips[i]));
                    hero.moves()[i]
                })
            }
            if let Some((progress, _)) = level.filter(|(progress, _)| !progress.has(i)) {
                let can = progress.available_for(hero, i);
                let tint = if can { SAND } else { PALE };
                let edge = if can && hot {
                    MILK
                } else if can {
                    SAND
                } else {
                    EDGE
                };
                let icon_tint = if can && hot {
                    MILK
                } else if can {
                    [200, 173, 124, 255]
                } else {
                    [91, 109, 129, 244]
                };
                ui.rect(xx + 1., row, span - 2., h0, INK);
                if can {
                    ui.rect(
                        xx + 2.,
                        row + 1.,
                        span - 4.,
                        h0 - 16.,
                        if hot {
                            [116, 78, 40, 229]
                        } else {
                            [54, 43, 33, 210]
                        },
                    );
                }
                let d = (h0 - 18.).min(span - 5.);
                hero.mark(ui, i, cx - d * 0.5, row + 2., d, icon_tint);
                ui.frame(xx + 1., row, span - 2., h0, edge);
                let badge = if i == R && progress.level() < progression::ULT_LEVEL {
                    "L4"
                } else if can {
                    "+"
                } else {
                    ""
                };
                if !badge.is_empty() {
                    let ww = if badge.len() > 1 { 17. } else { 12. };
                    let at = xx + span - ww - 1.;
                    ui.rect(at, row, ww, 12., if can { SAND } else { EDGE });
                    mid(
                        ui,
                        at + ww / 2.,
                        row + 2.,
                        1.,
                        if can { INK } else { MILK },
                        badge,
                    );
                } else {
                    // Padlock on the special cast. The base jump remains usable.
                    let l = xx + span - 12.;
                    ui.frame(l + 2., row + 3., 5., 6., PALE);
                    ui.rect(l + 1., row + 6., 7., 6., PALE);
                }
                let short = if span < 34. && i == JUMP {
                    "SPC"
                } else if span < 34. && i == SHIFT {
                    "SHF"
                } else {
                    key
                };
                mid(
                    ui,
                    cx,
                    row + h0 - 10.,
                    1.,
                    if i == JUMP { MILK } else { tint },
                    short,
                );
                continue;
            }
            let transformed = i == R && boran.storm > 0.;
            let instant = duration <= 0.46 && remaining > 0.;
            let active = match (hero, i) {
                (WindDancer, R) => self.roster.wind.storm.fraction(),
                (WindDancer, C) => self.roster.wind.tether.fraction(),
                (WindDancer, Q) => self.roster.wind.guard.fraction(),
                (WindDancer, SHIFT) => self.roster.wind.jete.fraction(),
                (WindDancer, JUMP) => self.roster.wind.footwork.haste(),
                _ => 0.,
            };
            let cold = !transformed && active <= 0. && remaining > 0. && duration > 0.46;
            let accelerated = cold && boran.storm > 0. && matches!(i, C | E);
            let on = active > 0.
                || hot
                || transformed
                || ((vault || boran.can_vault) && i == JUMP)
                || (airborne_water && i == E)
                || vine
                || recast.is_some()
                || pop
                || instant
                || i == L && self.combat.held
                || i == B && hero != WindDancer && self.input.hero.guard_held
                || i == JUMP
                    && (self.input.hero.space_held
                        || hero == WindDancer
                            && r.wind.footwork.turning());
            let edge = if throwing {
                THROW
            } else if transformed || accelerated {
                ink
            } else if on {
                SAND
            } else if cold {
                EDGE
            } else {
                rgba(color, 205)
            };
            ui.rect(xx + 1., row, span - 2., h0, INK);
            let d = (h0 - 18.).min(span - 5.);
            ui.rect(
                xx + 2.,
                row + 1.,
                span - 4.,
                h0 - 16.,
                if throwing {
                    [140, 27, 38, 255]
                } else {
                    rgba(color, if on { 91 } else { 32 })
                },
            );
            hero.mark(
                ui,
                i,
                cx - d * 0.5,
                row + 2.,
                d,
                if cold || transformed {
                    [88, 91, 105, 182]
                } else {
                    MILK
                },
            );
            if cold || transformed {
                let remaining = boran.seconds(i, remaining);
                let text = if transformed {
                    format!("{:.1}S", (boran.storm * 10.).ceil() / 10.)
                } else if remaining >= 1. {
                    format!("{:0.0}", remaining.ceil())
                } else if accelerated {
                    format!("{:.1}", (remaining * 10.).ceil() / 10.)
                } else {
                    format!("{:0.1}", remaining)
                };
                let tint = if accelerated { ink } else { MILK };
                mid(ui, cx, row + (h0 - 15.) * 0.5 - 3., 1., tint, &text);
            }
            let pursuit = hero == Varek && i == SHIFT;
            let charges = if pursuit {
                // The picker can switch a hero before the first simulation tick.
                Some(
                    a.charges[SHIFT]
                        .unwrap_or_else(|| r.varek.refills.iter().filter(|&&t| t <= 0.).count()),
                )
            } else {
                a.charges.get(i).copied().flatten()
            };
            if hero == WindDancer && i == JUMP && !a.basic_jump_only {
                let wait = r.wind.footwork.dodge_in();
                let label = if wait > 0. {
                    format!("{:.0}", wait.ceil())
                } else {
                    "EVADE".to_string()
                };
                let tint = if wait > 0. { PALE } else { SAND };
                let w = width(&label, 1.) + 4.;
                ui.rect(cx - w / 2., row + 1., w, 11., INK);
                mid(ui, cx, row + 3., 1., tint, &label);
            } else if let Some(q) = charges {
                ui.rect(xx + span - 12., row + 1., 10., 11., edge);
                mid(ui, xx + span - 7., row + 3., 1., INK, &q.to_string());
            }
            ui.frame(xx + 1., row, span - 2., h0, if on { edge } else { EDGE });
            let rank = a.boons.rank[i];
            if rank > 0 {
                let badge = if a.special(i) {
                    SAND
                } else {
                    [102, 234, 201, 255]
                };
                ui.rect(xx + 2., row + 1., 12., 10., INK);
                for k in 0..rank {
                    ui.rect(xx + 5. + 4. * k as f32, row + 3., 2., 6., badge);
                }
                if a.special(i) {
                    ui.rect(xx + 2., row + 1., span - 4., 1., SAND);
                }
            }
            let baseline = row + h0 - 15.;
            if pursuit {
                let pip = ((span - 6.) * 0.5).floor();
                for (j, fill) in pursuit_bars(r.varek.refills, a.value(SHIFT))
                    .into_iter()
                    .enumerate()
                {
                    let left = xx + 2. + j as f32 * (span - 4. - pip);
                    ui.rect(left, baseline, pip, 2., EDGE);
                    if fill > 0. {
                        ui.rect(left, baseline, (pip * fill).round(), 2., SAND);
                    }
                }
            } else {
                let fill = if transformed {
                    boran.storm_fill
                } else if active > 0. {
                    active
                } else if cold {
                    sat(1. - remaining / duration)
                } else {
                    1.
                };
                ui.rect(xx + 2., baseline, (span - 4.) * fill, 2., edge);
            }
            mid(
                ui,
                cx,
                row + h0 - 10.,
                1.,
                if cold && !(matches!(hero, Varek | Boran) && i == JUMP) {
                    PALE
                } else {
                    MILK
                },
                if span < 34. && i == JUMP {
                    "SPC"
                } else if span < 34. && i == SHIFT {
                    "SHF"
                } else {
                    key
                },
            );
        }
        let mut row = row;
        if let Some((progress, _)) = level {
            let points = if hero
                .slots()
                .iter()
                .any(|&i| progress.available_for(hero, i))
            {
                progress.points()
            } else {
                0
            };
            let here = self
                .roster
                .hover
                .and_then(|p| BarLayout::new(hero, ui.size).slot(p));
            let note = match here {
                Some(R) if progress.level() < progression::ULT_LEVEL => {
                    "R REQUIRES LEVEL 4".to_owned()
                }
                Some(JUMP) if !progress.has(JUMP) => if points > 0 {
                    "JUMP READY   /   CLICK TO LEARN SPECIAL"
                } else {
                    "JUMP READY   /   SPECIAL LOCKED"
                }
                .to_owned(),
                Some(i) if progress.available_for(hero, i) => {
                    format!("CLICK OR CTRL + {} TO LEARN", KEYS[i])
                }
                Some(i) if !progress.has(i) => "NEEDS 1 SKILL POINT".to_owned(),
                _ if points > 0 => {
                    let suffix = if points > 1 { "S" } else { "" };
                    if tight {
                        format!("{points} PT   CLICK + OR CTRL + KEY")
                    } else {
                        format!("{points} SKILL POINT{suffix}    /    CLICK + OR CTRL + KEY")
                    }
                }
                _ => String::new(),
            };
            if !note.is_empty() {
                let ww = width(&note, 1.) + 20.;
                ui.rect(x - ww * 0.5, row - 19., ww, 17., INK);
                ui.frame(x - ww * 0.5, row - 19., ww, 17., [158, 119, 63, 255]);
                mid(ui, x, row - 14., 1., SAND, &note);
                row -= 19.;
            }
        }
        if let Some(age) = a.down_age() {
            if a.dueling {
                return;
            }
            ui.rect(x - 63., row - 28., 126., 22., INK);
            mid(
                ui,
                x,
                row - 22.,
                1.,
                SAND,
                &format!("RETURN IN    {:0.1}", (3. - age).max(0.)),
            );
            ui.rect(x - 60., row - 10., 120. * sat(age / 3.), 2., ink);
            return;
        }
        if a.lens.notice > 0. {
            let name = format!("K   CAMERA   {}", self.camera_motion.name());
            let ww = width(&name, 1.) + 16.;
            ui.rect(x - ww * 0.5, y, ww, 17., INK);
            mid(ui, x, y + 5., 1., SAND, &name);
        }
        if let Some(left) = grab_left {
            throw_prompt(ui, x, row, left);
            return;
        }
        if !meter.title.is_empty() {
            status = meter.title
        }
        if a.notice > 0. && a.last == HERO_TAKEN {
            status = HERO_TAKEN;
            meter = Meter::default();
        } else if let Some(name) = hovered {
            status = name;
            meter = Meter::default();
        }
        let extra = upgraded.map(|i| {
            let up = hero.upgrade(i);
            let name = if a.special(i) { up.name } else { "" };
            format!("{}  {}     {}", up.stat, up.format(a.boons.rank[i]), name)
        });
        if let Some(text) = advice.filter(|s| width(s, 1.) + 22. < w && h > 210.) {
            let extra = extra
                .as_deref()
                .map(str::trim_end)
                .filter(|s| width(s, 1.) + 22. < w);
            let space = (width(text, 1.)
                .max(width(status, 1.))
                .max(width(extra.unwrap_or(""), 1.))
                + 22.)
                .ceil();
            let start = (x - space * 0.5).floor();
            let bonus = if extra.is_some() { 13. } else { 0. };
            ui.rect(start, row - 37. - bonus, space, 33. + bonus, INK);
            ui.frame(start, row - 37. - bonus, space, 33. + bonus, EDGE);
            ui.rect(start, row - 37. - bonus, 2., 33. + bonus, ink);
            mid(ui, x, row - 31. - bonus, 1., ink, status);
            mid(ui, x, row - 18. - bonus, 1., MILK, text);
            if let Some(detail) = extra {
                mid(ui, x, row - 18., 1., SAND, detail);
            }
        } else if !status.is_empty() {
            let ww = (width(status, 1.) + 20.).max(114.);
            ui.rect(x - ww * 0.5, row - 21., ww, 17., INK);
            mid(ui, x, row - 17., 1., MILK, status);
            if !meter.title.is_empty() {
                ui.rect(x - ww * 0.5, row - 6., ww * sat(meter.value), 2., ink);
                if meter.title == "STAR CANNON" {
                    for i in 1..=4 {
                        let ready = meter.value >= i as f32 * 0.25 - 0.00001;
                        let at = x - ww * 0.5 + (ww - 4.) * 0.25 * i as f32;
                        diamond(ui, at.round(), row - 5., 2, if ready { MILK } else { EDGE });
                    }
                }
            }
        }
    }
    pub(crate) fn controls(&self) -> String {
        let extra = "/B/L";
        if self.roster.picking {
            return format!("Select a hero    1-9 / N{extra}");
        }
        format!(
            "{}   WASD move   CTRL walk   F1-F6/7-9/N{extra} heroes   ESC menu   V view   F toggle follow   MMB pan   Z/X rotate",
            self.roster.hero().name()
        )
    }
}

#[test]
fn all_heroes_have_eight_bound_skills_and_kumbaba_keeps_sand_flurry() {
    for hero in HEROES {
        assert_eq!(hero.slots(), &[L, B, C, Q, E, R, SHIFT, JUMP]);
        assert_eq!(hero.slots().len(), KEYS.len());
        assert_eq!(hero.moves().len(), KEYS.len());
        assert!(!hero.supports_slot(KEYS.len()));
    }
    assert_eq!(Kumbaba.moves()[R], "Sand Flurry");
    assert_eq!(KEYS[R], "R");
}

#[test]
fn varek_bell_hud_tracks_marks_and_ground_judgment() {
    assert_eq!(bell_status(29.5, 1), None);
    assert_eq!(bell_status(30., 0), None);
    assert_eq!(bell_status(30., 2).as_deref(), Some("MARKS 2   0.6S"));
    assert_eq!(bell_status(66., 2).as_deref(), Some("JUDGMENT   0.35S"));
    assert_eq!(bell_status(86.5, 2).as_deref(), Some("JUDGMENT   0.05S"));
    assert_eq!(bell_status(87., 2), None);
}

#[test]
fn varek_hud_has_eight_inputs_and_shows_sequential_pursuit_refills() {
    assert_eq!(Varek.slots(), &[L, B, C, Q, E, R, SHIFT, JUMP]);
    assert_eq!(Varek.moves()[B], "Whipnado");
    assert_eq!(Varek.moves()[R], "Doom Bell");
    assert_eq!(Varek.moves()[JUMP], "Vault");
    for size in [[320., 180.], [480., 270.], [800., 450.]] {
        let bar = BarLayout::new(Varek, size);
        for (index, &slot) in Varek.slots().iter().enumerate() {
            let at = [
                bar.x0 + (index as f32 + 0.5) * bar.span,
                bar.row + bar.h0 * 0.5,
            ];
            assert_eq!(bar.slot(at), Some(slot));
            let hint = Varek.advice_for_width(slot, size[0]);
            assert!(!Varek.moves()[slot].is_empty() && !hint.is_empty());
            assert!(width(hint, 1.) + 22. < size[0], "{slot} {hint}");
        }
    }
    assert_eq!(pursuit_bars([0., 0.], 4.5), [1., 1.]);
    assert_eq!(pursuit_bars([0., 2.25], 4.5), [1., 0.5]);
    assert_eq!(pursuit_bars([6.75, 2.25], 4.5), [0.5, 0.]);
    assert_eq!(pursuit_bars([4.5, 9.], 4.5), [0., 0.]);
}

#[test]
fn primal_grab_has_a_selectable_icon_and_a_separate_throw_countdown() {
    let mut ui = Ui::default();
    assert_eq!(Boran.moves()[E], "Primal Grab");
    for size in [[320., 180.], [800., 450.]] {
        let bar = BarLayout::new(Boran, size);
        let x = bar.x0 + bar.span * 4.5;
        assert_eq!(bar.slot([x, bar.row + 4.]), Some(E));
        let hint = Boran.advice_for_width(E, size[0]);
        assert!(hint.contains("LMB or E") && width(hint, 1.) + 22. < size[0]);
        ui.clear(size);
        Boran.mark(&mut ui, E, x - 9., bar.row + 2., 18., MILK);
        assert!(!ui.quads.is_empty());
        assert!(ui.quads.iter().all(|q| q.colour == MILK));
        for (left, fill) in [(1., 144.), (0.5, 72.), (STEP, 2.)] {
            ui.clear(size);
            throw_prompt(&mut ui, size[0] * 0.5, bar.row, left);
            let timer = ui.quads.last().unwrap();
            assert_eq!(timer.colour, THROW);
            assert_eq!(timer.rect[2], fill);
            assert!(ui.quads.iter().all(|q| q.rect[1] + q.rect[3] < bar.row));
        }
    }
}

#[test]
fn boran_rampage_has_a_selectable_mark_and_compact_help() {
    let mut ui = Ui::default();
    assert_eq!(Boran.slots(), &[L, B, C, Q, E, R, SHIFT, JUMP]);
    assert_eq!(Boran.moves()[SHIFT], "Rampage");
    for size in [[320., 180.], [800., 450.]] {
        let bar = BarLayout::new(Boran, size);
        let x = bar.x0 + bar.span * 6.5;
        assert_eq!(bar.slot([x, bar.row + 4.]), Some(SHIFT));
        ui.clear(size);
        Boran.mark(&mut ui, SHIFT, x - 9., bar.row + 2., 18., MILK);
        assert!(!ui.quads.is_empty());
        assert!(ui.quads.iter().all(|q| q.colour == MILK));
        let hint = Boran.advice_for_width(SHIFT, size[0]);
        assert!(hint.contains("cursor") && hint.contains("18"));
        assert!(width(hint, 1.) + 22. < size[0]);
        let shield = Boran.advice_for_width(Q, size[0]);
        assert!(shield.contains("30 +15") && width(shield, 1.) + 22. < size[0]);
    }
}

#[test]
fn boran_vault_and_timed_storm_fit_the_compact_kit() {
    let mut ui = Ui::default();
    assert_eq!(Boran.moves()[JUMP], "Storm Vault");
    for size in [[320., 180.], [480., 270.], [800., 450.]] {
        let bar = BarLayout::new(Boran, size);
        for i in [R, JUMP] {
            let x = bar.x0 + bar.span * (i as f32 + 0.5);
            assert_eq!(bar.slot([x, bar.row + 4.]), Some(i));
            let hint = Boran.advice_for_width(i, size[0]);
            assert!(width(hint, 1.) + 22. < size[0], "{hint}");
            assert!(hint.contains(if i == R { "12s" } else { "Thunderclap" }));
            ui.clear(size);
            Boran.mark(&mut ui, i, x - 9., bar.row + 2., 18., MILK);
            assert!(!ui.quads.is_empty());
            assert!(ui.quads.iter().all(|q| q.colour == MILK));
        }
    }
}

#[test]
fn arena_portraits_fit_and_select_their_own_hero_in_both_picker_layouts() {
    let (_, mut f) = crate::tests::start();
    let mut ui = Ui::default();
    let heroes = arena_heroes();
    assert_eq!(HEROES.len(), heroes.len());
    {
        assert_eq!(heroes.len(), 12);
        assert_eq!(heroes[11], WindDancer);
        assert_eq!(WindDancer.shortcut(), "L");
        assert_eq!(heroes[10], Boran);
        assert_eq!(Boran.shortcut(), "B");
    }
    assert_eq!(Ghoul.shortcut(), "N");
    assert_eq!(Varek.shortcut(), "9");
    assert_eq!(Saya.shortcut(), "8");
    for size in [[320., 180.], [368., 206.], [414., 736.], [800., 450.], [1920., 1080.]] {
        ui.clear(size);
        f.picker(&mut ui, &UiInput::default());
        let portraits: Vec<_> = ui
            .quads
            .iter()
            .filter(|q| q.uv[2..] == [144., 168.])
            .map(|q| (q.rect, q.uv[0]))
            .collect();
        assert_eq!(portraits.len(), heroes.len());
        if size[1] >= 410. {
            let cols = heroes.len().div_ceil(2);
            // The highlighted portrait sits five pixels above its row.
            let highlighted = f.roster.cursor;
            let row_y =
                |i: usize| portraits[i].0[1] + if heroes[i] == highlighted { 5. } else { 0. };
            assert!(row_y(0) < row_y(cols));
            for &hero in &heroes[..cols] {
                f.roster.cursor = hero;
                ui.clear(size);
                f.picker(
                    &mut ui,
                    &UiInput {
                        down: true,
                        ..Default::default()
                    },
                );
                assert!(heroes[cols..].contains(&f.roster.cursor));
            }
            for i in 0..heroes.len() {
                assert_eq!(row_y(i), row_y(if i < cols { 0 } else { cols }));
            }
            if heroes.len() % 2 == 1 {
                let x = |i: usize| portraits[i].0[0];
                assert!((x(cols) - (x(0) + x(1)) * 0.5).abs() <= 0.5);
            }
        }
        for (&hero, ([x, y, w, h], offset)) in heroes.iter().zip(portraits) {
            assert_eq!(offset, hero as usize as f32 * 144.);
            assert!(x > 0. && y > 0. && x + w < size[0] && y + h < size[1]);
            ui.clear(size);
            f.picker(
                &mut ui,
                &UiInput {
                    pointer: Some([x + w * 0.5, y + h * 0.5]),
                    click: true,
                    ..Default::default()
                },
            );
            assert_eq!(f.roster.queued.take(), Some(hero));
        }
    }
}

#[test]
fn silver_storm_wraps_in_arena_and_carries_over_to_twin_gates() {
    let (_, mut f) = crate::tests::start();
    let mut ui = Ui::default();
    let mut focus = TwinPick::default();
    let mut audio = Audition::default();
    let mut show = |f: &mut Field, mut twin: bool, input: UiInput| {
        ui.clear([800., 450.]);
        f.pick_map(
            &mut ui,
            &input,
            Some(MapPicker {
                twin: &mut twin,
                rival: Some(Scorch),
                audio: &mut audio,
                focus: &mut focus,
            }),
        );
        ui.quads.iter().filter(|q| q.uv[2..] == [144., 168.]).count()
    };
    f.roster.cursor = Kumbaba;
    let left = UiInput { left: true, ..Default::default() };
    assert_eq!(show(&mut f, false, left), HEROES.len());
    assert_eq!(f.roster.cursor, WindDancer);
    show(&mut f, false, left);
    assert_eq!(f.roster.cursor, Boran);
    let accept = UiInput { accept: true, ..Default::default() };
    show(&mut f, false, accept);
    assert_eq!(f.roster.queued.take(), Some(Boran));
    assert_eq!(show(&mut f, true, accept), HEROES.len());
    assert_eq!(f.roster.queued.take(), Some(Boran));
}
