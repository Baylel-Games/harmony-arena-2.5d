//! Campaign skill values. The unmodified kit is always column zero.
//! The table order follows LMB, RMB, C, Q, E, R, Shift and Space.
use super::*;

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub(crate) struct Boons {
    pub(crate) rank: [u8; 8],
    pub(crate) special: Option<usize>,
}
impl Boons {
    pub(crate) fn has(self, slot: usize) -> bool {
        self.special == Some(slot)
    }
    pub(crate) fn value(self, hero: Hero, slot: usize) -> f32 {
        hero.upgrade(slot).values[self.rank[slot] as usize]
    }
}
impl Arena {
    pub(super) fn value(&self, slot: usize) -> f32 {
        self.boons.value(self.hero, slot)
    }
    pub(super) fn special(&self, slot: usize) -> bool {
        self.boons.has(slot)
    }
    pub(super) fn upgrade_shield(&mut self, slot: usize, duration: f32) {
        if self.boons.rank[slot] > 0 {
            self.shield = self.value(slot);
            self.relics.shield_time = duration;
            self.fx.ring(self.p, 34., ICE, 0.3);
        }
    }
}

pub(super) struct Upgrade {
    pub stat: &'static str,
    pub values: [f32; 3],
    pub unit: &'static str,
    pub name: &'static str,
    pub effect: &'static str,
}
impl Upgrade {
    pub fn format(&self, rank: u8) -> String {
        format!("{}{}", self.values[rank as usize], self.unit)
    }
    pub fn delta(&self, rank: u8) -> String {
        format!("{}  >  {}", self.format(rank), self.format(rank + 1))
    }
}
const fn skill(
    stat: &'static str,
    values: [f32; 3],
    unit: &'static str,
    name: &'static str,
    effect: &'static str,
) -> Upgrade {
    Upgrade {
        stat,
        values,
        unit,
        name,
        effect,
    }
}
impl Hero {
    pub(super) fn upgrade(self, slot: usize) -> &'static Upgrade {
        let table = match self {
            Kumbaba => &KUMBABA,
            Scorch => &SCORCH,
            Abaraku => &ABARAKU,
            Colossus => &COLOSSUS,
            Bekonto => &BEKONTO,
            StarBoy => &STARBOY,
            Elder => &ELDER,
            Saya => &SAYA,
            Varek => &VAREK,
            Boran => &BORAN,
            Ghoul | WindDancer => unreachable!("not in the campaign roster"),
        };
        &table[slot]
    }
}

#[rustfmt::skip]
const KUMBABA: [Upgrade; 8] = [
    // KU1 Sand Blades
    skill("Airborne blades", [6., 8., 10.], "", "Sand Volley",
          "Blades pierce the first foe and hit a second for full damage."),
    // KU2 Sandstorm Guard
    skill("3s shield on first reflect", [0., 20., 40.], "", "Desert Guard",
          "Parry a melee hit in the first 0.3s to fill Momentum."),
    // KU3 Sandwhirl
    skill("Cooldown", [6., 5., 4.], "s", "Double Spin",
          "Hit a foe, then press C within 1s to spin back for 12 damage."),
    // KU4 Sand Eruption
    skill("Damage per target", [28., 40., 52.], "", "Aftershock",
          "Pillars erupt again after 1s for 60% damage."),
    // KU5 Mirage
    skill("Stealth duration", [2.4, 3., 3.6], "s", "Desert Mirage",
          "Your double marks for 3s. Your next blade hit consumes it for +24 damage."),
    // KU6 Sand Flurry
    skill("Cuts per flurry", [5., 6., 7.], "", "Sandstorm",
          "The last cut deals 24 extra damage around its target."),
    // KU7 Rush
    skill("Cooldown", [8., 6.5, 5.], "s", "Running Start",
          "Jump out of Rush to repeat your next airborne blade volley at half power."),
    // KU8 Cyclone
    skill("Air jump cooldown", [4., 3., 2.], "s", "Rising Sands",
          "Pull foes below you on takeoff. Deal 18 area damage when you land."),
];

#[rustfmt::skip]
const SCORCH: [Upgrade; 8] = [
    // SC1 Fireball
    skill("Damage per fireball", [16., 21., 26.], "", "Fire Flood",
          "Every third shot pierces a foe and bursts for 20 on its next impact or at max range."),
    // SC2 Triple Volley
    skill("Damage per shot", [13., 17., 21.], "", "Ring of Fire",
          "Land both outer shots on one foe to scorch the area for 10 damage per second for 2s."),
    // SC3 Giant Fireball
    skill("Blast damage", [32., 44., 56.], "", "Spark Shower",
          "Scatter 6 sparks for 8 each. Up to 2 can hit the same foe."),
    // SC4 Bombardment
    skill("Meteors per cast", [4., 6., 8.], "", "Guided Rain",
          "Each meteor seeks the nearest burning enemy in the target area."),
    // SC5 Lava Wave
    skill("Spike damage", [25., 33., 41.], "", "Ebb Tide",
          "The wave returns to you for 15 damage and refreshes burn."),
    // SC6 Inferno Fist
    skill("Piercing punch damage", [80., 100., 120.], "", "Fire Lane",
          "Leave a trail for 3s. It deals 12 per second and refreshes burn."),
    // SC7 Flame Dash
    skill("Fire trail at 8 damage per second", [0., 2., 4.], "s", "Ember Step",
          "Reenter your trail for a free dash within 3s. Free dashes give no extra charges."),
    // SC8 Rocket Flight
    skill("Flight time on full fuel", [3., 4., 5.], "s", "Air Support",
          "Every third airborne Fireball hit calls an 11 damage meteor. Up to 3 per flight."),
];

#[rustfmt::skip]
const ABARAKU: [Upgrade; 8] = [
    // AB1 Void Beam
    skill("Direct hits to stun", [7., 6., 5.], "", "Chain Beam",
          "On stun, arc 18 damage to a second foe or back to the same foe."),
    // AB2 Detonation
    skill("Detonation charges", [3., 4., 5.], "", "Double Blast",
          "Voids explode again after 0.6s for half damage."),
    // AB3 Gravity Pull
    skill("Cooldown", [8., 6.5, 5.], "s", "Black Hole",
          "Voids pulse for 20 at the end of the pull. Overlaps hit once."),
    // AB4 Void Shield
    skill("Shield strength", [30., 50., 70.], "", "Dark Armor",
          "Add absorbed damage to the next Detonation. Store up to one full shield."),
    // AB5 Mirror Shade
    skill("Shades at half power", [1., 2., 3.], "", "Dark Twin",
          "Each shade opens a small 4s void on its first hit. Detonate it with RMB."),
    // AB6 Eclipse
    skill("Beam time after rising", [12., 14., 16.], "s", "Total Eclipse",
          "Touch a void with the wide beam to zap its nearest foe for 20, once per void."),
    // AB7 Void Step
    skill("Cooldown", [6., 5., 4.], "s", "Return Portal",
          "Press Shift again within 2s to teleport back to your starting point."),
    // AB8 Phase
    skill("Time phased in the air", [0.85, 1.15, 1.45], "s", "Rift",
          "Open a 4s void beneath you when Phase ends, once per landing."),
];

#[rustfmt::skip]
const COLOSSUS: [Upgrade; 8] = [
    // CO1 Frost Fists
    skill("Final punch bonus damage", [0., 12., 24.], "", "Icebreaker",
          "Your last punch launches all blocks in front of you. Up to 2 blocks can hit one foe."),
    // CO2 Shoulder Charge
    skill("Cooldown", [6., 5., 4.], "s", "Ice Ram",
          "Charge into a block to launch it and deal 16 damage to nearby foes."),
    // CO3 Permafrost Fist
    skill("Cooldown", [8., 6.5, 5.], "s", "Frozen Grasp",
          "Raise a block at the target after the pull. Keep one extra block at a time."),
    // CO4 Ice Block
    skill("Ice blocks raised", [3., 4., 5.], "", "Ice Rain",
          "Launched blocks shatter into 5 backward shards for 6 each. Up to 2 per foe."),
    // CO5 Heart of Winter
    skill("Shield strength", [45., 70., 95.], "", "Winter Heart",
          "Shatter stored Frost automatically when the shield ends, unless you shatter it early."),
    // CO6 Fault Line
    skill("Fissure width bonus", [0., 25., 50.], "%", "Glacial Fracture",
          "Two side fissures deal 30 extra damage per enemy, even where they overlap."),
    // CO7 Boulder Roll
    skill("Cooldown", [9., 7.5, 6.], "s", "Avalanche",
          "Roll through up to 3 blocks. Deal 14 area damage per block when you stop."),
    // CO8 Charged Leap
    skill("Leap cooldown", [7., 5.5, 4.], "s", "Frozen Landing",
          "Dive with LMB to raise one block on either side. Punch them within 5s."),
];

#[rustfmt::skip]
const BEKONTO: [Upgrade; 8] = [
    // BE1 Repeater
    skill("Extra bolts every 4th shot", [0., 1., 2.], "", "Trinity Hunt",
          "After switching bolt types, your next hit also applies the old effect. Once per 3s."),
    // BE2 Impaler
    skill("Full draw bonus damage", [0., 14., 28.], "", "Piercing Arrow",
          "A fully drawn arrow pierces all targets and bursts for 24 at a wall or max range."),
    // BE3 Sun Hounds
    skill("Hounds summoned", [3., 4., 5.], "", "Pack Leader",
          "Hounds hunt a new foe when their prey dies. First bite on new prey deals +10."),
    // BE4 Hunter Net
    skill("Cooldown", [9., 7.5, 6.], "s", "Hunt Order",
          "Hounds focus the netted target. Bolts deal +6 to that target for 2s."),
    // BE5 Steel Traps
    skill("Trap and wire stun", [0.91, 1.15, 1.4], "s", "Steel Jaws",
          "Each trap fires one bolt of the selected type when first triggered."),
    // BE6 Sky Volley
    skill("Airborne volleys", [5., 6., 7.], "", "Follow Up",
          "After 0.5s, drop an 18 damage arrow on each foe hit by the final volley."),
    // BE7 Dodge Roll
    skill("Roll charges", [3., 4., 5.], "", "Mobile Hunter",
          "Your first Repeater shot after rolling fires 3 bolts of the selected type."),
    // BE8 Double Jump
    skill("First bolt bonus after air jump", [0., 10., 20.], "", "High Aim",
          "Your first airborne Impaler after a double jump counts as fully drawn."),
];

#[rustfmt::skip]
const STARBOY: [Upgrade; 8] = [
    // SB1 Twin Pulse
    skill("Attack speed bonus", [0., 18., 36.], "%", "Both Hands",
          "Hit one foe 4 times in a row to fire two extra shots for 12 each."),
    // SB2 Star Cannon
    skill("Full charge time", [2.4, 1.8, 1.2], "s", "Prism",
          "A fully charged hit splits into two rays that return to the target for 30% damage each."),
    // SB3 Light Volley
    skill("Cooldown", [10., 8.5, 7.], "s", "Light Trap",
          "The kick marks for 3s. The next 4 photons home in on the mark and deal +4 each."),
    // SB4 Lightpath
    skill("Cooldown", [8., 6.5, 5.], "s", "Orbit",
          "While hovering with RMB, strike below for 8 every half second, up to 4 times."),
    // SB5 Photon Barrage
    skill("Photons per volley", [10., 13., 16.], "", "Twin Shot",
          "Every third photon fires a second full power shot at the same target."),
    // SB6 Divine Punishment
    skill("Strikes after beam hits", [4., 5., 6.], "", "Starburst",
          "The last hit explodes for 28. If the target dies early, the blast lands there."),
    // SB7 Flicker
    skill("2s shield after horizontal blink", [0., 16., 32.], "", "Star Trail",
          "Your latest afterimage repeats the next Star Cannon shot within 3s for half damage."),
    // SB8 Vertical Flicker
    skill("Shared charge time refunded", [0., 0.75, 1.5], "s", "Meteor",
          "Your first airborne Star Cannon after blinking up adds a 20 damage blast after 0.5s."),
];

#[rustfmt::skip]
const ELDER: [Upgrade; 8] = [
    // EL1 Briar Volley
    skill("Third shot bonus damage", [0., 10., 20.], "", "Sprout",
          "Hit a seeded foe with LMB again to grow a flower for 4s. Keep up to 2 at a time."),
    // EL2 Branch Wall
    skill("3s shield when raising wall", [0., 20., 40.], "", "Thorn Wall",
          "Each blocked shot adds a 6 damage thorn to your next branch, up to 5."),
    // EL3 Carnivorous Bloom
    skill("Plant charges and bloom limit", [2., 3., 4.], "", "Root Network",
          "Two blooms biting one foe within 1s root it for 1s and deal 16. Once per foe per 3s."),
    // EL4 Little Treants
    skill("Treants summoned", [2., 3., 4.], "", "Walking Forest",
          "Each Treant carries a flower that bites a nearby foe for 6 each second."),
    // EL5 Burrowing Vine
    skill("Time to press E again", [1.5, 2.25, 3.], "s", "Thorn Path",
          "Burrowing leaves thorns for 3s. Each foe crossing them takes 20 damage once."),
    // EL6 Ancient Forest
    skill("Blooms around giant Treant", [5., 7., 9.], "", "Forest Heart",
          "Every 3s the giant deals 10 area damage and roots nearby foes for half a second."),
    // EL7 Thornbound
    skill("Dive damage", [25., 35., 45.], "", "Thorn Rain",
          "Land a dive to fling 6 thorns for 9 each. Up to 2 can hit one foe."),
    // EL8 Root Rush
    skill("Air jump cooldown", [5.5, 4.5, 3.5], "s", "Graft",
          "Leap over a flower to double its next 3 bites. Boost one flower per leap."),
];

#[rustfmt::skip]
const SAYA: [Upgrade; 8] = [
    // SA1 Talon
    skill("First dive damage", [16., 24., 32.], "", "Final Kick",
          "Each bounce adds a 10 damage kick to the last dive. Up to 2 extra kicks per chain."),
    // SA2 Feather Fan
    skill("Feathers per fan", [3., 5., 7.], "", "Return Flight",
          "Feathers fly back to you and hit each foe on the return for 5 damage."),
    // SA3 Low Sweep
    skill("Ground sweep damage", [18., 26., 34.], "", "Rising Kick",
          "Mark swept foes for 2s. Your first dive into a mark deals +16 and bounces you up."),
    // SA4 Backflip
    skill("Rising knee damage", [19., 27., 35.], "", "Double Flip",
          "Land the knee to use Q again once before landing."),
    // SA5 Last Second
    skill("3s shield on parry", [0., 25., 50.], "", "Perfect Counter",
          "A successful parry refills both dashes and doubles your next dive within 4s."),
    // SA6 Bicycle Kick
    skill("Kick damage before collision", [50., 65., 80.], "", "Wall Bounce",
          "Collision with a wall or foe deals 24 area damage. Bosses take the blast in place."),
    // SA7 Scissors
    skill("Time to refill a dash", [5., 4., 3.], "s", "Cross Cut",
          "Cross the trail of your first dash with another within 2s to deal 30 at the crossing."),
    // SA8 Spread Wings
    skill("Hover time before glide", [0.4, 0.7, 1.], "s", "Wingbeat",
          "Your first fan while gliding refreshes hover and grants one extra bounce until landing."),
];

#[rustfmt::skip]
const VAREK: [Upgrade; 8] = [
    // VA1 Chain Lash
    skill("Third lash damage", [24., 36., 48.], "", "Double Sweep",
          "The third lash swings back in the opposite direction for full damage."),
    // VA2 Whipnado
    skill("Spins in 3s at 11 damage each", [6., 8., 10.], "", "Vortex",
          "Pull foes in on the first spin. Hit twice on the final spin."),
    // VA3 Silver Stake
    skill("Shield on stake impact", [45., 65., 85.], "", "Silver Burst",
          "Breaking or replacing the shield deals its original strength as area damage."),
    // VA4 Divine Judgment
    skill("Center damage", [40., 54., 68.], "", "Second Verdict",
          "Center hits place seals that burst for 18 after 1s. Overlapping seals hit once."),
    // VA5 Holy Water
    skill("Slow field duration", [3., 4.5, 6.], "s", "Holy Rain",
          "Breaking the vial in midair also creates a full duration pool underneath."),
    // VA6 Doom Bell
    skill("Delayed bell damage", [55., 75., 95.], "", "Resonance",
          "The bell marks foes for 4s. The first whip hit on each mark deals 25 area damage."),
    // VA7 Hunter's Pursuit
    skill("Time to refill a dash", [4.5, 3.5, 2.5], "s", "Hunter's Knot",
          "Use Chain Lash within 2s of dashing to start with the wide third lash."),
    // VA8 Vault
    skill("Air jump cooldown", [4., 3., 2.], "s", "Sky Judgment",
          "Strike your landing point for 22 area damage after 0.4s."),
];

#[rustfmt::skip]
const BORAN: [Upgrade; 8] = [
    // SS1 Primal Fists
    skill("Extra lightning hits at 8 each", [0., 1., 2.], "", "Storm Fist",
          "Lightning from your last punch jumps to up to 2 nearby foes for 8 each."),
    // SS2 Thunderclap
    skill("Damage in front", [20., 28., 36.], "", "Thunder Roll",
          "Slowed foes release a 12 damage wave after 1s. At most 2 waves hit each foe."),
    // SS3 Primal Leap
    skill("Landing damage", [22., 34., 46.], "", "Second Impact",
          "Lightning strikes the landing site after 0.6s for 70% damage."),
    // SS4 War Cry
    skill("Base shield before +15 per foe", [30., 50., 70.], "", "Sky Armor",
          "While War Cry shields you, punches hit a second nearby foe for half damage."),
    // SS5 Primal Grab
    skill("Cooldown", [10., 8., 6.], "s", "Thunderbolt",
          "Thrown foes explode on impact for 28 area damage. Bosses take the blast in place."),
    // SS6 Wrath of the Storm
    skill("Faster recharge duration", [12., 15., 18.], "s", "Eye of the Storm",
          "Refresh C and E on cast. Their first 3 hits in the storm deal +14 lightning damage."),
    // SS7 Rampage
    skill("Charge damage per target", [18., 26., 34.], "", "Building Charge",
          "Each different foe hit adds 12 to your next War Cry within 4s, up to 3 stacks."),
    // SS8 Storm Vault
    skill("Air jump cooldown", [6., 4.5, 3.], "s", "Lightning Bridge",
          "Connect takeoff to landing with lightning for 2s. Each foe takes 20 on first crossing."),
];
