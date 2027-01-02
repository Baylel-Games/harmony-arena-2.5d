use super::*;
use crate::{
    combat::{
        self,
        skills::{self, Spell},
        Fireball,
    },
    fire, kumbaba as sand,
};
use abaraku as void;

pub(super) fn kit(hero: Hero) -> [SkillInfo; 8] {
    match hero {
        Kumbaba => {
            use sand::Ward;
            let cd = |slot| secs(Ward::cooldown_for(slot));
            [
                skill(
                    fmt_stat!(
                        "{}/{}s",
                        number(sand::SLASH_INTERVAL),
                        number(Ward::cooldown_for(L))
                    ),
                    fmt_stat!(
                        "{}-{}",
                        number(Ward::slash_radius(0, 0.)),
                        number(Ward::slash_radius((sand::SLASH_DAMAGE.len() - 1) as u8, 0.))
                    ),
                    Stat::Formula(|level| {
                        sand::SLASH_DAMAGE.map(|d| number(level.apply(d))).join("/")
                    }),
                    fmt_stat!("Air at {}", number(sand::BLADES_RANGE)),
                    Stat::Formula(|level| {
                        format!(
                            "{} x {}",
                            sand::BLADE_COUNT,
                            number(level.apply(sand::BLADE_DAMAGE))
                        )
                    }),
                ),
                skill(
                    cd(B),
                    "Front",
                    Stat::Formula(|level| {
                        format!(
                            "{}% beyond {}",
                            number(level.apply(sand::PARRY_RETURN * 100.)),
                            number(sand::PARRY_DISTANCE)
                        )
                    }),
                    "Parry",
                    secs(sand::GUARD_DURATION),
                ),
                skill(
                    cd(C),
                    fixed(sand::WHIRL_RANGE),
                    sand::WHIRL_DAMAGE,
                    "Radius",
                    fixed(sand::WHIRL_RADIUS),
                ),
                skill(
                    cd(Q),
                    fixed(tempo::court(sand::RIDGE_END_CM)),
                    sand::RIDGE_DAMAGE,
                    "Radius",
                    fixed(sand::RIDGE_RADIUS),
                ),
                skill(
                    cd(E),
                    fixed(sand::MIRAGE_SPEED * sand::MIRAGE_LIFE),
                    sand::MIRAGE_DAMAGE,
                    "Stealth",
                    secs(sand::MIRAGE_SECONDS),
                ),
                skill(
                    cd(R),
                    fixed(sand::FLURRY_RANGE),
                    scaled!("{} total", sand::flurry_total()),
                    "Windup",
                    secs(sand::FLURRY_WINDUP),
                ),
                skill(
                    cd(SHIFT),
                    fixed(sand::RUSH_RANGE),
                    sand::RUSH_DAMAGE,
                    "Duration",
                    secs(sand::RUSH_TIME / MOBILITY),
                ),
                skill(
                    cd(JUMP),
                    fixed(sand::cyclone_travel(sand::CYCLONE_DURATION)),
                    sand::CYCLONE_DAMAGE,
                    "Radius",
                    fixed(sand::CYCLONE_RADIUS),
                ),
            ]
        }
        Scorch => {
            let burn = Stat::Formula(|level| {
                format!(
                    "{} in {}s",
                    number(level.apply(fire::BURN_PULSES as f32 * fire::BURN_DAMAGE)),
                    number(fire::BURN)
                )
            });
            [
                skill(
                    "None",
                    fixed(Fireball::Basic.range()),
                    scaled!("{} per shot", Fireball::Basic.damage()),
                    "Combo",
                    fmt_stat!("{} shots", combat::COMBO_SHOTS),
                ),
                skill(
                    secs(Spell::Volley.cooldown()),
                    fixed(Fireball::Volley.range()),
                    Stat::Formula(|level| {
                        format!(
                            "{} x {}",
                            combat::VOLLEY_FLANKS.len() + 1,
                            number(level.apply(Fireball::Volley.damage()))
                        )
                    }),
                    "Burn",
                    burn,
                ),
                skill(
                    secs(Spell::Giant.cooldown()),
                    fixed(Fireball::Giant.range()),
                    Fireball::Giant.damage(),
                    "Burn",
                    burn,
                ),
                skill(
                    secs(Spell::Shower.cooldown()),
                    fixed(tempo::SKILL_REACH),
                    Stat::Formula(|level| {
                        format!(
                            "{} x {}",
                            skills::METEOR_COUNT,
                            number(level.apply(skills::METEOR_DAMAGE))
                        )
                    }),
                    "Burn",
                    burn,
                ),
                skill(
                    secs(Spell::Lava.cooldown()),
                    fixed(tempo::lava::RANGE),
                    skills::LAVA_DAMAGE,
                    "Burn",
                    burn,
                ),
                skill(
                    secs(Spell::Inferno.cooldown()),
                    fixed(tempo::inferno::RANGE),
                    skills::INFERNO_DAMAGE,
                    "Burn",
                    burn,
                ),
                skill(
                    secs(Spell::Dash.cooldown()),
                    fixed(tempo::FLAME_DASH),
                    "",
                    "Direction",
                    "WASD or aim",
                ),
                skill(
                    secs(Spell::Jump.cooldown()),
                    "Self",
                    "",
                    "Fuel",
                    secs(skills::FUEL),
                ),
            ]
        }
        Abaraku => [
            skill(
                secs(void::BEAM_CD),
                fixed(void::BEAM_RANGE),
                void::BEAM_DAMAGE,
                "Stun",
                secs(void::BEAM_STUN),
            ),
            skill(
                fmt_stat!("{}s each", number(void::DETONATE_RECHARGE)),
                fmt_stat!(
                    "{}-{}",
                    number(void::blast_radius(1)),
                    number(void::blast_radius(void::VOID_LEVEL_BUDGET))
                ),
                scaled!(
                    "{}-{}",
                    void::blast_damage(1),
                    void::blast_damage(void::VOID_LEVEL_BUDGET)
                ),
                "Cast gap",
                secs(void::DETONATE_GAP),
            ),
            skill(
                secs(void::PULL_CD),
                fmt_stat!(
                    "{}-{}",
                    number(void::pull_radius(1)),
                    number(void::pull_radius(void::VOID_LEVEL_BUDGET))
                ),
                "",
                "Pull",
                secs(void::PULL_TIME),
            ),
            skill(
                secs(void::SHIELD_CD),
                "Self",
                "",
                "Shield",
                Stat::Formula(|level| {
                    format!(
                        "{} for {}s",
                        number(level.apply(void::VOID_SHIELD_HP)),
                        number(void::SHIELD_DURATION)
                    )
                }),
            ),
            skill(
                secs(void::SHADE_CD),
                fixed(tempo::SKILL_REACH),
                scaled!("{} per echo", void::ECHO_DAMAGE),
                "Duration",
                secs(void::SHADE_DURATION),
            ),
            skill(
                secs(void::ECLIPSE_CD),
                fixed(void::LASER_RANGE),
                Stat::Formula(|level| {
                    format!(
                        "{} per {}s",
                        number(level.apply(void::LASER_DAMAGE)),
                        number(void::LASER_INTERVAL)
                    )
                }),
                "Laser",
                secs(void::ECLIPSE_ACTIVE),
            ),
            skill(secs(void::STEP_CD), "Any void", "", "Travel", "Instant"),
            skill(
                secs(void::PHASE_COOLDOWN),
                "Self",
                "",
                "Immunity",
                secs(void::PHASE_DURATION),
            ),
        ],
        _ => unreachable!(),
    }
}

pub(super) fn advice(hero: Hero, slot: usize, compact: bool) -> String {
    match (hero, slot) {
        (Kumbaba, L) => format!(
            "Momentum powers your slash. Cleave {}%. Attack in the air to rain blades.",
            number(sand::CLEAVE * 100.),
        ),
        (Kumbaba, B) => "Hold to parry projectiles from the front.".into(),
        (Kumbaba, C) => "Whirl through attacks unharmed. Stop at the first hero.".into(),
        (Kumbaba, Q) => "Raise sand pillars. Each target can be hit only once.".into(),
        (Kumbaba, E) => "Vanish. Your double ignores troops and strikes the first hero.".into(),
        (Kumbaba, R) => "Lock onto the nearest hero. The cuts hit heroes only.".into(),
        (Kumbaba, SHIFT) => "Keeps Mirage stealth. Steer with WASD. Attack or jump to exit.".into(),
        (Kumbaba, JUMP) => "Jump again to rise. Hold a direction to surge.".into(),
        (Scorch, L) => format!(
            "Hold to fire while moving at {}% ground speed.",
            number(combat::COMBO_SPEED * 100.)
        ),
        (Scorch, B) => "Aim at a target to bend outer shots inward.".into(),
        (Scorch, C) => "Launch a heavy fireball that bursts on contact.".into(),
        (Scorch, Q) => format!(
            "Meteors strike a {}-unit radius. Each hit refreshes the burn.",
            number(tempo::METEOR_RADIUS)
        ),
        (Scorch, E) => "Send a wave forward. Rock spikes erupt on impact.".into(),
        (Scorch, R) => "Turn during the windup. The fist pierces targets.".into(),
        (Scorch, SHIFT) => "Dash in the direction of movement or aim.".into(),
        (Scorch, JUMP) => "Jump, then hold Space again to burn fuel and fly.".into(),
        (Abaraku, L) => format!(
            "Voids share {} levels. Stun after {} beam hits.",
            void::VOID_LEVEL_BUDGET,
            void::STUN_HITS
        ),
        (Abaraku, B) => format!(
            "Aim at a void to detonate it. {} charges.",
            void::DETONATE_CHARGES
        ),
        (Abaraku, C) => "Draw nearby enemies into the voids you placed.".into(),
        (Abaraku, Q) => "Absorb damage until the shield breaks or expires.".into(),
        (Abaraku, E) => "Leave a shade that echoes your beam. Recast to replace it.".into(),
        (Abaraku, R) if compact => "Hold LMB to fire once you finish rising.".into(),
        (Abaraku, R) => format!(
            "Rise for {}s with {}% armor. Then {}% armor while airborne. Hold LMB to fire.",
            number(void::ECLIPSE_RISE),
            number((1. - void::RISE_INCOMING) * 100.),
            number((1. - void::LASER_INCOMING) * 100.),
        ),
        (Abaraku, SHIFT) => "Aim at one of your voids and teleport to it.".into(),
        (Abaraku, JUMP) => {
            "Hold to phase in air. Cooldown starts on landing. Voids boost jumps.".into()
        }
        _ => unreachable!(),
    }
}
