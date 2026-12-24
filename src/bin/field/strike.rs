//! A contact travels with the hit, including delayed projectiles. Distances
//! here are the authored centimetres. The receiver applies the court scale
//! after immunity, guard, damage reduction and shield absorption are known.
use super::V;

/// Repeated contacts from one salvo share a point window.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Group {
    #[default]
    Single,
    ChargedShot,
    Firestorm,
    AirSwords,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Strike {
    pub along: V,
    pub points: u8,
    pub push: f32,
    pub launch: f32,
    pub group: Group,
    pub heavy: bool,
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
            points,
            push,
            launch,
            heavy: launch > 0.,
            group: Group::Single,
        }
    }

    pub fn once(mut self, group: Group) -> Self {
        self.group = group;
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
    strongest: f32,
}
impl Contact {
    pub fn add(&mut self, damage: f32, strike: Strike) {
        if damage <= 0. {
            return;
        }
        let rank = |s: Strike, d: f32| (s.points, s.launch, s.push, d);
        if rank(strike, damage) > rank(self.strike, self.strongest) {
            self.strike = strike;
            self.strongest = damage;
        }
        self.damage += damage;
    }
}
