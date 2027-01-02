//! Shared by the picker, in-game cards and browser guide.
//! A range can be a distance, a pair of distances or a non-spatial target.
//! Only damage and other explicitly marked amounts get a level multiplier.
use super::*;
use progression::LevelBonus;
use std::borrow::Cow;

// Keep counts, durations and percentages out of the scaling calculation.
// The compiler checks the number of placeholders and numeric arguments.
macro_rules! scaled {
    ($fmt:literal, $($amount:expr),+ $(,)?) => {
        Stat::Formula(|level| format!($fmt, $(number(level.apply($amount))),+))
    };
}

// Keep display units and wording here. Read balance from the gameplay
// modules, including expressions such as a travel distance or hit count.
macro_rules! fmt_stat {
    ($($arg:tt)*) => { Stat::Formula(|_| format!($($arg)*)) };
}

mod arena;
mod forest;
mod stars;
mod storm;

#[derive(Clone, Copy, Debug)]
pub(super) enum Stat {
    Fixed(&'static str),
    Units(f32, &'static str),
    Amount(f32),
    Formula(fn(LevelBonus) -> String),
}

impl From<&'static str> for Stat {
    fn from(value: &'static str) -> Self {
        Self::Fixed(value)
    }
}
impl From<f32> for Stat {
    fn from(value: f32) -> Self {
        Self::Amount(value)
    }
}

fn fixed(value: f32) -> Stat {
    Stat::Units(value, "")
}

fn secs(value: f32) -> Stat {
    if value == 0. {
        Stat::Fixed("None")
    } else {
        Stat::Units(value, "s")
    }
}

pub(super) fn number(value: f32) -> String {
    let rounded = (value * 100.).round() / 100.;
    rounded.to_string()
}

impl Stat {
    pub(super) fn at(self, bonus: LevelBonus) -> Cow<'static, str> {
        match self {
            Self::Fixed(s) => s.into(),
            Self::Units(n, suffix) => {
                let mut s = number(n);
                s.push_str(suffix);
                s.into()
            }
            Self::Amount(n) => number(bonus.apply(n)).into(),
            Self::Formula(render) => render(bonus).into(),
        }
    }
}

// The browser's roster guide is outside a match and shows level-one values.
#[cfg(target_arch = "wasm32")]
impl serde::Serialize for Stat {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.at(LevelBonus::default()))
    }
}

#[derive(Clone, Copy, Debug)]
#[cfg_attr(target_arch = "wasm32", derive(serde::Serialize))]
pub(super) struct SkillInfo {
    pub cooldown: Stat,
    pub range: Stat,
    pub damage: Stat,
    pub effect: Stat,
    pub value: Stat,
}

fn skill(
    cooldown: impl Into<Stat>,
    range: impl Into<Stat>,
    damage: impl Into<Stat>,
    effect: impl Into<Stat>,
    value: impl Into<Stat>,
) -> SkillInfo {
    SkillInfo {
        cooldown: cooldown.into(),
        range: range.into(),
        damage: damage.into(),
        effect: effect.into(),
        value: value.into(),
    }
}

impl Hero {
    // Help text only depends on the compiled kit. Format it once per viewed
    // slot and width. Level-dependent amounts are rendered separately.
    pub(super) fn skill_help(self, slot: usize, compact: bool) -> &'static str {
        use std::sync::{LazyLock, OnceLock};
        type Tips = [[OnceLock<String>; 2]; 8];
        static HELP: LazyLock<[Tips; HEROES.len()]> = LazyLock::new(Default::default);
        HELP[self as usize][slot][compact as usize].get_or_init(|| match self {
            Kumbaba | Scorch | Abaraku => arena::advice(self, slot, compact),
            Colossus | Bekonto | Elder => forest::advice(self, slot, compact),
            StarBoy | Saya | Varek => stars::advice(self, slot, compact),
            Ghoul | Boran | WindDancer => storm::advice(self, slot, compact),
        })
    }

    pub(super) fn followup_info(self, slot: usize) -> SkillInfo {
        stars::followup(self, slot).unwrap_or_else(|| self.skill_info()[slot])
    }

    pub(super) fn skill_info(self) -> [SkillInfo; 8] {
        match self {
            Kumbaba | Scorch | Abaraku => arena::kit(self),
            Colossus | Bekonto | Elder => forest::kit(self),
            StarBoy | Saya | Varek => stars::kit(self),
            Ghoul | Boran | WindDancer => storm::kit(self),
        }
    }
}

#[test]
fn every_skill_has_a_complete_card() {
    for hero in HEROES {
        for (i, stats) in hero.skill_info().iter().enumerate() {
            let cooldown = stats.cooldown.at(LevelBonus::default());
            let range = stats.range.at(LevelBonus::default());
            let effect = stats.effect.at(LevelBonus::default());
            assert!(!cooldown.is_empty() && !range.is_empty(), "{hero:?} {i}");
            let damage = stats.damage.at(LevelBonus::default());
            let value = stats.value.at(LevelBonus::default());
            assert_eq!(effect.is_empty(), value.is_empty(), "{hero:?} {i}");
            assert!(!damage.is_empty() || !value.is_empty(), "{hero:?} {i}");
            for label in [&cooldown, &range, &damage, &effect, &value] {
                assert!(
                    label.is_ascii() && label.len() <= 15,
                    "{hero:?} {i}: {label}"
                );
            }
        }
    }
}

#[test]
fn amounts_follow_the_attackers_level_and_leave_counts_and_times_alone() {
    use crate::{boran::cry, combat::skills, fire};
    let mut progress = Progress::default();
    for xp in [0, progression::THRESHOLDS[6], 330] {
        progress.gain(1, xp);
        let level = progress.bonus();
        let amount = |base| number(level.apply(base));
        let meteor = Scorch.skill_info()[Q];
        assert_eq!(
            meteor.damage.at(level),
            format!(
                "{} x {}",
                skills::METEOR_COUNT,
                amount(skills::METEOR_DAMAGE)
            )
        );
        assert_eq!(
            meteor.value.at(level),
            format!(
                "{} in {}s",
                amount(fire::BURN_PULSES as f32 * fire::BURN_DAMAGE),
                number(fire::BURN)
            )
        );
        let wail = Ghoul.skill_info()[R];
        assert_eq!(
            wail.damage.at(level),
            format!("{} x {}", master::WAIL_PULSES, amount(master::WAIL_DAMAGE))
        );
        assert_eq!(
            wail.value.at(level),
            format!("{}s", number(master::WAIL_STUN))
        );
        assert_eq!(
            Boran.skill_info()[Q].value.at(level),
            format!("{} + {}/foe", amount(cry::BASE), amount(cry::PER_HERO))
        );
        assert_eq!(
            Elder.skill_info()[Q].value.at(level),
            amount(elder::VITALITY[elder::SAPLING])
        );
        for (hero, slot, shield, duration) in [
            (
                Abaraku,
                Q,
                abaraku::VOID_SHIELD_HP,
                abaraku::SHIELD_DURATION,
            ),
            (
                Colossus,
                E,
                colossus::WINTER_SHIELD,
                colossus::WINTER_DURATION,
            ),
        ] {
            assert_eq!(
                hero.skill_info()[slot].value.at(level),
                format!("{} for {}s", amount(shield), number(duration))
            );
        }
        for hero in HEROES {
            for (slot, card) in hero.skill_info().iter().enumerate() {
                for stat in [card.cooldown, card.range, card.effect] {
                    assert_eq!(
                        stat.at(level),
                        stat.at(LevelBonus::default()),
                        "{hero:?} {slot}"
                    );
                }
                for compact in [false, true] {
                    let tip = hero.skill_help(slot, compact);
                    assert!(!tip.is_empty() && tip.is_ascii(), "{hero:?} {slot}: {tip}");
                }
            }
        }
    }
}
