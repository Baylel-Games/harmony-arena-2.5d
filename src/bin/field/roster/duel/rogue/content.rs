//! Run data is independent of the combat clock and the rendering code.
use super::*;

pub const ROSTER: [Hero; 10] = [
    Kumbaba, Scorch, Abaraku, Colossus, Bekonto, StarBoy, Elder, Saya, Varek, Boran,
];
pub const KEYS: [&str; 10] = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "B"];
pub const BIOS: [(&str, &str, &str); 10] = [
    (
        "Sand Warrior",
        "Build Momentum by moving.",
        "Hold RMB to reflect arrows.",
    ),
    (
        "Pyromancer",
        "Keep moving as you fire.",
        "Press Q to call down meteors.",
    ),
    (
        "Void Mage",
        "Open voids. Press C to pull foes in.",
        "Aim at a void and use RMB to detonate it.",
    ),
    (
        "Frost Giant",
        "Hold Space to charge a leap, then release.",
        "Press LMB in the air to slam down.",
    ),
    (
        "Hunter",
        "Switch bolts with 1, 2 or 3.",
        "Press C to unleash your hounds.",
    ),
    (
        "Star Knight",
        "Press Q to rise and line up a shot.",
        "Hold RMB to charge your cannon.",
    ),
    (
        "Forest Guardian",
        "Press Q to summon two Treants.",
        "Tap RMB to grow a wall.",
    ),
    (
        "Crimson Swallow",
        "Press Q to launch, then LMB to dive.",
        "Switch targets to keep bouncing.",
    ),
    (
        "Monster Hunter",
        "Use RMB to spin your whip.",
        "Press C to stake a foe and gain a shield.",
    ),
    (
        "Storm Giant",
        "Grab with E, then throw with LMB.",
        "Press R to unleash the storm.",
    ),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Ram,
    Ibis,
    Spider,
    Maul,
    Moth,
    Keeper,
    Dancer,
    Bell,
}

pub const BESTIARY: [Kind; 8] = [Ram, Ibis, Spider, Maul, Moth, Keeper, Dancer, Bell];
impl Kind {
    pub fn id(self) -> &'static str {
        [
            "ram", "ibis", "spider", "maul", "moth", "keeper", "dancer", "bell",
        ][self as usize]
    }
    pub fn name(self) -> &'static str {
        [
            "MOSSBACK RAM",
            "SPLITBEAK",
            "THREADWEAVER",
            "MAULER",
            "MOURNING MOTH",
            "LAMPLIGHTER",
            "BELL DANCER",
            "KNELL",
        ][self as usize]
    }
    pub fn boss(self) -> bool {
        matches!(self, Dancer | Bell)
    }
    pub fn hp(self) -> f32 {
        [84., 42., 42., 112., 54., 42., 360., 840.][self as usize]
    }
    pub fn speed(self) -> f32 {
        [105., 85., 100., 87., 139., 74., 135., 60.][self as usize]
    }
    pub fn reach(self) -> f32 {
        [390., 443., 375., 218., 420., 210., 409., 530.][self as usize]
    }
    pub fn size(self) -> f32 {
        [1.04, 1., 0.89, 1.08, 0.97, 0.99, 1.22, 1.42][self as usize]
    }
    pub fn height(self) -> f32 {
        [54., 74., 54., 85., 72., 68., 117., 151.][self as usize]
    }
    pub fn radius(self) -> f32 {
        [28., 16., 23., 26., 20., 17., 24., 47.][self as usize]
    }
    pub fn tint(self) -> Tint {
        match self {
            Ram => [255, 164, 92],
            Ibis => [255, 213, 110],
            Spider => [255, 81, 104],
            Maul => [255, 155, 64],
            Moth => [241, 126, 255],
            Keeper => [255, 190, 69],
            Dancer => [255, 105, 78],
            Bell => [255, 195, 74],
        }
    }
}

pub struct Room {
    pub title: &'static str,
    pub hint: &'static str,
    pub waves: &'static [&'static [Kind]],
    pub life: f32,
    pub attack: f32,
    pub elite: &'static [usize],
}
impl Room {
    pub fn count(&self) -> usize {
        self.waves.iter().map(|w| w.len()).sum()
    }
}
// Permanent indices are assigned in wave order. Boss reinforcements
// arrive on crossing half health, even if a large hit skips the cue.
pub const ROOMS: [Room; 10] = [
    Room {
        title: "The First Whistle",
        hint: "Cross a mint wind trail for a burst of speed. Sidestep the ram.",
        waves: &[&[Ram, Ibis], &[Ibis, Ram]],
        life: 0.72,
        attack: 0.67,
        elite: &[],
    },
    Room {
        title: "Crimson Stitch",
        hint: "Lure a ram into the thread or a stone pillar.",
        waves: &[&[Spider, Ram, Ram], &[Ram, Spider, Ram]],
        life: 0.8,
        attack: 0.75,
        elite: &[],
    },
    Room {
        title: "Hollow Center",
        hint: "Step into a violet gate to cross the pit. Jump over shockwaves.",
        waves: &[&[Maul, Ibis, Spider], &[Ibis, Maul, Ibis]],
        life: 0.88,
        attack: 0.8,
        elite: &[],
    },
    Room {
        title: "Stone Watch",
        hint: "Bait enemies onto spike plates. Move or jump when they flash red.",
        waves: &[&[Ram, Maul, Ibis], &[Ibis, Ram], &[Maul, Ram, Ibis]],
        life: 0.95,
        attack: 0.89,
        elite: &[],
    },
    Room {
        title: "Bell Dancer",
        hint: "Line up Bell Clash with a gold bell, then dodge to strike back.",
        waves: &[&[Dancer], &[Ibis]],
        life: 1.,
        attack: 1.,
        elite: &[],
    },
    Room {
        title: "Violet Shadow",
        hint: "Catch a mint tailwind to outrun a dive. Hit the Lamplighter to stop a revival.",
        waves: &[&[Moth, Keeper, Ram], &[Ram, Moth], &[Keeper, Ram, Moth]],
        life: 1.04,
        attack: 1.03,
        elite: &[3],
    },
    Room {
        title: "Broken Thread",
        hint: "Travel between the cyan gates to cut red threads across their path.",
        waves: &[
            &[Spider, Ibis, Moth],
            &[Moth, Spider, Ibis],
            &[Ibis, Moth, Spider],
        ],
        life: 1.09,
        attack: 1.08,
        elite: &[1, 4, 7],
    },
    Room {
        title: "Undying Flame",
        hint: "Step on a blue seal to stun nearby enemies and interrupt revivals.",
        waves: &[
            &[Maul, Moth, Keeper],
            &[Moth, Maul, Moth],
            &[Keeper, Maul, Moth, Maul],
        ],
        life: 1.14,
        attack: 1.12,
        elite: &[2, 4, 6],
    },
    Room {
        title: "The Last Guard",
        hint: "Bait rams onto the grates. Get clear before the spikes rise.",
        waves: &[
            &[Ram, Spider, Maul, Ram],
            &[Maul, Spider, Ram, Maul],
            &[Spider, Ram, Maul, Ram],
        ],
        life: 1.18,
        attack: 1.18,
        elite: &[0, 5, 10],
    },
    Room {
        title: "The Third Bell",
        hint: "Put the gold link between A and B to silence the ring. Dodge the line.",
        waves: &[&[Bell], &[Moth, Moth]],
        life: 1.2,
        attack: 1.16,
        elite: &[],
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gift {
    Blade,
    Heart,
    Mail,
    Storm,
    Ash,
    Ward,
    Thorn,
    Feast,
}
pub const GIFTS: [Gift; 8] = [
    Gift::Blade,
    Gift::Heart,
    Gift::Mail,
    Gift::Storm,
    Gift::Ash,
    Gift::Ward,
    Gift::Thorn,
    Gift::Feast,
];
impl Gift {
    pub fn info(self) -> (&'static str, &'static str, &'static str, Tint) {
        match self {
            Self::Blade => (
                "Keen Steel",
                "Deal 12% more damage",
                "with every hit.",
                [255, 128, 95],
            ),
            Self::Heart => (
                "Stone Heart",
                "Add 10% of your base HP to",
                "both current and maximum HP.",
                [118, 229, 178],
            ),
            Self::Mail => (
                "Bronze Armor",
                "Take 8% less damage",
                "from enemy attacks.",
                [254, 194, 108],
            ),
            Self::Storm => (
                "Forked Lightning",
                "Every fifth hit calls down",
                "lightning for 22 extra damage.",
                [179, 152, 255],
            ),
            Self::Ash => (
                "Emberstone",
                "Slain enemies explode, dealing",
                "16 damage to nearby foes.",
                [255, 158, 78],
            ),
            Self::Ward => (
                "First Light",
                "Block one extra hit",
                "at the start of each room.",
                [128, 224, 255],
            ),
            Self::Thorn => (
                "Crown of Thorns",
                "Deal 20 damage to any foe",
                "that makes you lose HP.",
                [190, 222, 123],
            ),
            Self::Feast => (
                "Life Essence",
                "Instantly restore 28%",
                "of your maximum HP.",
                [87, 246, 196],
            ),
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Reward {
    Echo(Gift),
    Rank(usize),
    Special(usize),
}

#[derive(Default, Copy, Clone)]
pub struct Build {
    pub echoes: [u8; 8],
    pub skills: Boons,
}
impl Build {
    pub fn take(&mut self, reward: Reward) {
        match reward {
            Reward::Echo(g) => self.echoes[g as usize] += 1,
            Reward::Rank(i) => {
                debug_assert!(self.skills.rank[i] < 2);
                self.skills.rank[i] += 1;
            }
            Reward::Special(i) => {
                debug_assert!(self.skills.rank[i] > 0 && self.skills.special.is_none());
                self.skills.special = Some(i);
            }
        }
    }
    // Draw without replacement. Offer a second investment every time
    // there's a rank I skill, alongside new skills and the existing Echoes.
    pub fn options(self, rng: &mut Rng, injured: bool, stage: usize) -> [Reward; 3] {
        let rank = self.skills.rank;
        let mut fresh: Vec<_> = (0..8).filter(|&i| rank[i] == 0).collect();
        let mut owned: Vec<_> = (0..8).filter(|&i| rank[i] > 0).collect();
        let mut pending: Vec<_> = (0..8).filter(|&i| rank[i] == 1).collect();
        let mut echoes = self.passives(injured);
        let mut draw = |pool: &mut Vec<usize>| pool.swap_remove(rng.below(pool.len()));
        // The fountain follows room 5. Room previews can arrive here
        // with no prior cards, in which case give three first ranks.
        if stage == 0 || owned.is_empty() {
            return std::array::from_fn(|_| Reward::Rank(draw(&mut fresh)));
        }
        let mut offers = Vec::with_capacity(3);
        if stage == road::DANCER && self.skills.special.is_none() {
            while !owned.is_empty() && offers.len() < 3 {
                offers.push(Reward::Special(draw(&mut owned)));
            }
        } else {
            if !pending.is_empty() {
                offers.push(Reward::Rank(draw(&mut pending)));
            }
            if !fresh.is_empty() {
                offers.push(Reward::Rank(draw(&mut fresh)));
            }
        }
        while offers.len() < 3 {
            offers.push(Reward::Echo(echoes.swap_remove(rng.below(echoes.len()))));
        }
        [offers[0], offers[1], offers[2]]
    }
    pub fn stacks(self, g: Gift) -> f32 {
        self.echoes[g as usize] as f32
    }
    pub fn damage(self) -> f32 {
        1. + self.stacks(Gift::Blade) * 0.12
    }
    pub fn taken(self) -> f32 {
        1. - self.stacks(Gift::Mail) * 0.08
    }
    fn passives(self, injured: bool) -> Vec<Gift> {
        GIFTS
            .into_iter()
            .filter(|&g| {
                self.stacks(g)
                    < match g {
                        Gift::Ward => 2.,
                        Gift::Mail => 4.,
                        Gift::Feast => {
                            if injured {
                                12.
                            } else {
                                0.
                            }
                        }
                        _ => 5.,
                    }
            })
            .collect()
    }
}

/// Short enough to read while the corresponding animation plays.
pub(super) struct Guide {
    pub move_name: &'static str,
    pub counter: &'static str,
    pub variant: &'static str,
}
pub(super) const GUIDEBOOK: [Guide; 8] = [
    Guide {
        move_name: "Horn Rush",
        counter: "When the horns dip, sidestep. Lure the ram into a thread or another enemy.",
        variant: "An elite ram charges back along the same path if it misses.",
    },
    Guide {
        move_name: "Twin Whistle",
        counter: "Walk between the arrows. As Kumbaba, hold RMB to reflect them.",
        variant: "An elite Splitbeak fires a third arrow down the middle.",
    },
    Guide {
        move_name: "Crimson Stitch",
        counter: "Jump the thread or break either needle. A thread can cut you only once.",
        variant: "If the first thread lasts, an elite Threadweaver lays another across it.",
    },
    Guide {
        move_name: "Hollow Center",
        counter: "Jump over the ring or hug the Mauler. The shockwave breaks needles in its path.",
        variant: "An elite Mauler's ring travels back in after reaching the edge.",
    },
    Guide {
        move_name: "Last Shadow",
        counter: "Step out of the purple shadow. Strike when the moth lands or lure it into a Lamplighter.",
        variant: "An elite moth marks a second landing spot after its first dive.",
    },
    Guide {
        move_name: "Soul Wick",
        counter: "Hit the Lamplighter before the third spark lands or a fallen enemy returns with 35% HP.",
        variant: "An elite Lamplighter can revive two enemies. One hit breaks both tethers.",
    },
    Guide {
        move_name: "Bell Clash",
        counter: "Cross the marked strip to dodge. Strike when the bells lock together.",
        variant: "At half HP, the dancer adds a second strike along the dashed lines.",
    },
    Guide {
        move_name: "The Third Bell",
        counter: "Place the gold link between seals A and B. Dodge clear so Knell breaks its own chain.",
        variant: "Break a link to silence the ring. At half HP the outer ring and other link wake.",
    },
];

/// Follow AFOR's input slots. These short tips fit the hero picker,
/// combat hotbar and run details without obscuring adjacent controls.
pub(super) const SKILL_HELP: [[&str; 8]; 10] = [
    [
        "Run to build Momentum. Fire blades in midair.",
        "Hold to reflect incoming shots.",
        "Spin forward. You take no damage while spinning.",
        "Raise sand pillars beneath your target.",
        "Vanish. Your double strikes the first foe.",
        "Chain slashes on the nearest foe.",
        "Steer with WASD. Attack or jump to stop.",
        "Press again in midair to rise higher.",
    ],
    [
        "Hold to fire three shots in a row.",
        "Aim at a foe to curve the outer shots inward.",
        "Launch a fireball that bursts on contact.",
        "Call down meteors and refresh the burn.",
        "Send out a lava wave that erupts into spikes.",
        "Aim as you wind up. The punch pierces foes.",
        "Dash where you move or aim.",
        "Jump, then hold Space again to fly.",
    ],
    [
        "Create voids. Repeated direct beam hits stun.",
        "Detonate the void under your cursor.",
        "Pull nearby enemies into your voids.",
        "Gain a shield for up to four seconds.",
        "Summon shades that copy your beam.",
        "Rise, then hold LMB to fire a wide beam.",
        "Teleport to the void under your cursor.",
        "Hold in midair to phase. Voids boost jumps.",
    ],
    [
        "Hold for a combo. Punch a block to launch it.",
        "Charge through enemies with your shoulder.",
        "Mark the ground to pull enemies toward you.",
        "Raise ice blocks. Punch one to launch it.",
        "Shield up. Punch to add Frost. Recast to shatter.",
        "Send a fissure of ice straight ahead.",
        "Steer with WASD. Press Shift again to stop.",
        "Hold to charge, release to leap. LMB to dive.",
    ],
    [
        "Hold to fire. 1 Venom, 2 Frost, 3 Blast.",
        "Hold to draw the bow. Release to shoot.",
        "Send your hounds after a marked foe.",
        "Trap the first enemy the net hits.",
        "Set seven traps. The wires also stun.",
        "Press LMB in midair for each volley.",
        "Roll with WASD. Charges refill over time.",
        "Press Space again in midair to jump twice.",
    ],
    [
        "Hold to fire from alternating hands.",
        "Hold to charge the cannon. Release to fire.",
        "Pin your target with a beam until the kick lands.",
        "Aim at the ground to rise. Hold RMB to hover.",
        "Flicker keeps the photon barrage going.",
        "Land the beam to pin a foe for follow-up strikes.",
        "Blink with WASD and keep your cannon charge.",
        "Press Space again to blink upward.",
    ],
    [
        "The third hit plants a seed. Dash to root foes.",
        "Tap to grow a wall. Hold to throw branches.",
        "Plant blooms that bite nearby enemies.",
        "Summon Treants. Aim to direct them.",
        "Snare a foe. Press E again to burrow to them.",
        "Root foes with a giant Treant and blooms.",
        "Steer with WASD. Press LMB to dive.",
        "Jump again to rise. Use WASD to rush forward.",
    ],
    [
        "Hold to chain kicks. Tap LMB in midair to dive.",
        "Fire a fan of feathers. Recoil in midair.",
        "Sweep and slow enemies on the ground.",
        "Rise toward your cursor. Press LMB to dive.",
        "Parry just before a hit to counterattack.",
        "Grab a foe and kick them into a wall or rival.",
        "Dash with WASD or aim. You have two charges.",
        "Jump again to glide. Press LMB to dive.",
    ],
    [
        "Two lashes lead into a wide sweep.",
        "Spin your whip. Press RMB again to stop.",
        "Leap in, stake an enemy and gain a shield.",
        "Call down a holy strike where you aim.",
        "Toss a vial. Press E again to break it in flight.",
        "Mark foes ahead. The bell strikes after a delay.",
        "Dash twice, even in midair.",
        "Press Space again in midair to vault.",
    ],
    [
        "Hold for a three-punch combo.",
        "Strike and slow enemies in front of you.",
        "Leap to a spot. Launch nearby foes on landing.",
        "Gain a stronger shield for each nearby enemy.",
        "Grab a foe. Press LMB or E to throw them.",
        "Enter the storm. C and E recharge twice as fast.",
        "Charge toward the cursor, knocking foes aside.",
        "Jump, aim and press Space again to vault.",
    ],
];
