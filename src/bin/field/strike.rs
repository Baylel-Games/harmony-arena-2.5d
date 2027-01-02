//! A contact travels with the hit, including delayed projectiles. Distances
//! here are the authored centimetres. The receiver applies the court scale
//! after immunity, guard, damage reduction and shield absorption are known.
use super::V;

/// Each attacker addresses opponents by local target slot. Intercept at
/// projectile contact, before on-hit effects or damage are combined with
/// other hits (including damage over time) in the same simulation step.
#[derive(Clone, Default)]
pub(crate) struct Deflections {
    pub guarded: crate::HitMask,
    pub sand_guard: crate::HitMask,
    pub caught: Vec<(usize, f32, V)>,
}

impl Deflections {
    // These shots can be parried without adding them to Wind Sphere.
    pub fn intercept_sand(&mut self, slot: usize, damage: f32, at: V) -> bool {
        self.sand_guard & (1 << slot) != 0 && self.intercept(slot, damage, at)
    }

    pub fn intercept(&mut self, slot: usize, damage: f32, at: V) -> bool {
        if (self.guarded | self.sand_guard) & (1 << slot) == 0 {
            return false;
        }
        self.caught.push((slot, damage, at));
        true
    }
}

/// Repeated contacts from one salvo share a point window.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Group {
    #[default]
    Single,
    ChargedShot,
    Firestorm,
    AirSwords,
    Feathers,
    Bicycle,
    PrimalThrow,
}

/// Presentation only. A delayed hit must keep the material of the
/// projectile even after the attacker has switched weapons or spells.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum HitSound {
    #[default]
    Normal,
    Heavy,
    Sand,
    Glass,
    Lava,
    Meteor,
    BlastArrow,
    IceArrow,
    Freeze,
    PoisonArrow,
    PoisonTick,
    BurnTick,
    Hound,
    Net,
    Trap,
}
impl HitSound {
    pub fn periodic(self) -> bool {
        matches!(self, Self::BurnTick | Self::PoisonTick)
    }

    pub fn heavy(self) -> bool {
        matches!(
            self,
            Self::Heavy | Self::Lava | Self::Sand | Self::Glass | Self::Freeze
        )
    }

    pub fn with_damage(self, damage: f32) -> Self {
        if self == Self::Normal && damage >= 35. {
            Self::Heavy
        } else {
            self
        }
    }
}

/// Last projectile that burst against scenery without striking a target.
/// A counter survives both substeps of a frame without queuing stale tails.
#[derive(Clone, Copy, Default)]
pub struct Surface {
    pub count: u32,
    pub at: V,
    pub sound: HitSound,
}
impl Surface {
    pub fn burst(&mut self, at: V, sound: HitSound) {
        self.count += 1;
        self.at = at;
        self.sound = sound;
    }
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Strike {
    pub along: V,
    /// Origin of the incoming segment, independent of the caster's current
    /// position. A moving projectile, echo or ground blast can be far away.
    pub origin: Option<V>,
    pub points: u8,
    pub push: f32,
    pub pull: bool,
    pub launch: f32,
    /// A vertical lift wins over ordinary hit reactions on the same tick.
    pub knock_up: bool,
    pub group: Group,
    /// Identifies a catchable launch without grouping different casters' hits.
    pub primal_leap: bool,
    pub heavy: bool,
    pub sound: HitSound,
}
impl Strike {
    pub fn touch(along: V) -> Self {
        Self {
            along,
            ..Default::default()
        }
    }

    pub fn blow(along: V, points: u8, push: f32, launch: f32) -> Self {
        Self {
            along,
            origin: None,
            points,
            push,
            pull: false,
            launch,
            knock_up: false,
            heavy: launch > 0.,
            group: Group::Single,
            primal_leap: false,
            sound: if launch > 0. {
                HitSound::Heavy
            } else {
                HitSound::Normal
            },
        }
    }

    // A ground pull uses the defender's normal shield and armor checks.
    // Troops use the same distance, rather than a fixed heavy-hit shove.
    pub fn draw_in(along: V, distance: f32) -> Self {
        Self {
            pull: distance > 0.,
            sound: HitSound::Heavy,
            ..Self::blow(along, 2, distance / crate::tempo::court(1.), 0.)
        }
    }

    pub fn once(mut self, group: Group) -> Self {
        self.group = group;
        self
    }

    pub fn from(mut self, origin: V) -> Self {
        self.origin = Some(origin);
        self
    }

    pub fn sounding(mut self, sound: HitSound) -> Self {
        self.sound = sound;
        self
    }
}

/// A simultaneous contact always deals all damage. Only the strongest
/// displacement wins within a single 1/120 s tick, so simultaneous fragments
/// can't multiply a knockdown or change its direction by iteration order.
#[derive(Clone, Copy, Default, Debug)]
pub struct Contact {
    pub damage: f32,
    pub strike: Strike,
    pub ignites: bool,
    strongest: f32,
}
impl Contact {
    pub fn add(&mut self, damage: f32, strike: Strike) {
        self.add_ranked(damage, strike);
    }

    /// Returns true when this strike supplies the combined hit's displacement.
    pub fn add_ranked(&mut self, damage: f32, strike: Strike) -> bool {
        if damage <= 0. {
            return false;
        }
        let rank = |s: Strike, d: f32| (s.knock_up, s.points, s.launch, s.push, d);
        let wins = rank(strike, damage) > rank(self.strike, self.strongest);
        if wins {
            self.strike = strike;
            self.strongest = damage;
        }
        self.damage += damage;
        wins
    }
}
