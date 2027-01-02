use super::*;

pub(super) fn kit(hero: Hero) -> [SkillInfo; 8] {
    match hero {
        Colossus => ice(),
        Bekonto => hunt(),
        Elder => grove(),
        _ => unreachable!(),
    }
}

pub(super) fn advice(hero: Hero, slot: usize, compact: bool) -> String {
    use bekonto as h;
    use elder as g;
    match (hero, slot) {
        (Colossus, L) => "Hold for a combo. Punch ice blocks to fire them.".into(),
        (Colossus, B) => "Charge through enemies and smash masonry.".into(),
        (Colossus, C) => "Mark the ground to pull enemies toward you.".into(),
        (Colossus, Q) => format!(
            "Raise {} ice blocks. Aim and punch to launch one.",
            colossus::WALL_PIECES.len()
        ),
        (Colossus, E) if compact => "Punch to stack Frost. Press E to shatter.".into(),
        (Colossus, E) => {
            "Gain a shield and slow foes. Stuns and nets still land. Punch for Frost. E to shatter."
                .into()
        }
        (Colossus, R) => "Only hard control can stop the ice wave windup.".into(),
        (Colossus, SHIFT) if compact => "Steer with WASD. Press Shift again to stop.".into(),
        (Colossus, SHIFT) => {
            "Steer with WASD. Hits cannot stop the roll. Stuns or Shift can.".into()
        }
        (Colossus, JUMP) if compact => "Hold to charge. Click in the air for Skyfall.".into(),
        (Colossus, JUMP) => "Hold to charge through hits. Click in the air for Skyfall.".into(),
        (Bekonto, L) if compact => "Hold to fire. 1 Venom, 2 Frost, 3 Blast.".into(),
        (Bekonto, L) => format!(
            "Hold for {} bolts. 1 Venom (refreshes {}s), 2 Frost, 3 Blast.",
            h::QUIVER_CAPACITY,
            number(h::VENOM_DURATION)
        ),
        (Bekonto, B) => "Hold to draw. Slam foes into walls for a bonus.".into(),
        (Bekonto, C) if compact => format!(
            "{} hounds bite every {}s. Retarget on death.",
            h::HOUND_COUNT,
            number(h::HOUND_INTERVAL)
        ),
        (Bekonto, C) => format!(
            "{} hounds bite every {}s. Lock heroes within {} and retarget on death.",
            h::HOUND_COUNT,
            number(h::HOUND_INTERVAL),
            number(h::HOUND_ALERT_RANGE)
        ),
        (Bekonto, Q) => "Net the first hero. Ignore other units.".into(),
        (Bekonto, E) => format!("Set up to {} traps. Plates and wires stun.", h::TRAP_COUNT),
        (Bekonto, R) if compact => format!(
            "Click for volleys. R after {}s to land.",
            number(h::SKY_CANCEL_AFTER)
        ),
        (Bekonto, R) => format!(
            "Click for up to {} volleys. After {}s, press R again to land.",
            h::SKY_COUNT,
            number(h::SKY_CANCEL_AFTER)
        ),
        (Bekonto, SHIFT) => {
            let roll = if compact {
                "Roll".into()
            } else {
                format!(
                    "Roll {} units in {}s",
                    number(h::ROLL_RANGE),
                    number(h::ROLL_DURATION)
                )
            };
            format!(
                "{roll}. {} charges, {}s each. +{}% speed for {}s.",
                h::ROLL_CHARGES,
                number(h::ROLL_REFILL),
                number((h::ROLL_HASTE - 1.) * 100.),
                number(h::ROLL_HASTE_TIME)
            )
        }
        (Bekonto, JUMP) => "Press Space again in the air to double jump.".into(),
        (Elder, L) if compact => "Last shot plants a parasite. Dashes root.".into(),
        (Elder, L) => "The final shot plants a parasite. A dash triggers a root.".into(),
        (Elder, B) => "Tap to grow a wall. Hold RMB to throw branches.".into(),
        (Elder, C) if compact => {
            format!("Plant {} blooms. Both recharge together.", g::BLOOM_CHARGES)
        }
        (Elder, C) => format!(
            "Plant {} blooms. They bite within {} and recharge together.",
            g::BLOOM_CHARGES,
            number(g::BITE_RANGE)
        ),
        (Elder, Q) if compact => format!(
            "{} Treants follow your aim within {} or push.",
            g::SAPLINGS,
            number(g::COMMAND_RANGE)
        ),
        (Elder, Q) => format!(
            "{} Treants last {}s. They follow your aim within {} or push.",
            g::SAPLINGS,
            number(g::SAPLING_LIFETIME),
            number(g::COMMAND_RANGE)
        ),
        (Elder, E) => format!(
            "Catch a hero. E again within {}s to burrow.",
            number(f32::from(g::VINE_RECAST) * STEP)
        ),
        (Elder, R) if compact => format!(
            "Root for {}s. Cooldown starts at forest end.",
            number(g::FOREST_ROOT)
        ),
        (Elder, R) => format!(
            "Summon {} blooms and a Treant. Root for {}s. Cooldown starts when the forest ends.",
            g::FOREST_BLOOMS,
            number(g::FOREST_ROOT)
        ),
        (Elder, SHIFT) => "Steer with WASD. Click to dive and slow foes.".into(),
        (Elder, JUMP) => "Jump again to rise. Add WASD to rush forward.".into(),
        _ => unreachable!(),
    }
}

fn ice() -> [SkillInfo; 8] {
    use colossus::*;
    [
        skill(
            fmt_stat!(
                "{}/{}/{}s",
                number(LINK[0]),
                number(LINK[1]),
                number(LINK[2])
            ),
            fmt_stat!("{}/{}", number(punch_reach(0)), number(punch_reach(1))),
            scaled!(
                "{}/{}/{}",
                PUNCH_DAMAGE[0],
                PUNCH_DAMAGE[1],
                SLAM_DAMAGE.iter().sum()
            ),
            "Slam reach",
            fixed(punch_reach(2)),
        ),
        skill(
            secs(SHOULDER_CD),
            fixed(SHOULDER),
            SHOULDER_DAMAGE,
            "Windup",
            secs(SHOULDER_WINDUP),
        ),
        skill(
            secs(FIST_CD),
            fixed(FIST_RANGE),
            FIST_DAMAGE,
            "Radius",
            fixed(FIST_RADIUS),
        ),
        skill(
            secs(WALL_CD),
            fixed(WALL_RANGE),
            scaled!("{} per block", BLOCK_DAMAGE),
            "Throw range",
            fixed(BLOCK_TRAVEL),
        ),
        skill(
            secs(WINTER_CD),
            fixed(STORM_RADIUS),
            scaled!("{}-{}", shatter_damage(0), shatter_damage(MAX_FROST)),
            "Shield",
            Stat::Formula(|level| {
                format!(
                    "{} for {}s",
                    number(level.apply(WINTER_SHIELD)),
                    number(WINTER_DURATION)
                )
            }),
        ),
        skill(
            secs(FAULT_CD),
            fixed(tempo::fault::RANGE),
            scaled!("Up to {}", FAULT_DAMAGE),
            "Windup",
            secs(FAULT_WINDUP),
        ),
        skill(
            secs(ROLL_CD),
            fixed(ROLL_RANGE),
            ROLL_DAMAGE,
            "Duration",
            secs(ROLL_DURATION),
        ),
        skill(
            secs(LEAP_CD),
            fmt_stat!("{} dive", number(SKYFALL_RANGE)),
            scaled!("Up to {}", skyfall_damage(1., true)),
            "Full charge",
            secs(LEAP_DELAY + LEAP_CHARGE),
        ),
    ]
}

fn hunt() -> [SkillInfo; 8] {
    use bekonto::{
        Shot::{Impaler, Repeater, Sky},
        Tip::{Blast, Poison},
        *,
    };
    // Display direct impact from the weakest to strongest tip, before venom.
    [
        skill(
            secs(INTERVAL),
            fixed(Repeater.range()),
            scaled!("{}-{}", Repeater.impact(Poison).0, Repeater.impact(Blast).0),
            "Reload",
            secs(RELOAD),
        ),
        skill(
            secs(IMPALER_CD),
            fixed(Impaler(1.).range()),
            scaled!(
                "{}-{}",
                Impaler(Shot::minimum_draw()).impact(Poison).0,
                Impaler(1.).impact(Blast).0,
            ),
            "Wall hit",
            scaled!("+{}", IMPALER_WALL),
        ),
        skill(
            secs(HOUND_CD),
            fixed(HOUND_RANGE),
            scaled!("{} per bite", HOUND_DAMAGE),
            "Duration",
            secs(HOUND_LIFETIME),
        ),
        skill(
            secs(NET_CD),
            fixed(NET_RANGE),
            NET_DAMAGE,
            "Snare",
            secs(NET_HOLD),
        ),
        skill(
            secs(TRAP_CD),
            fixed(TRAP_RANGE),
            scaled!("{} per trap", TRAP_DAMAGE),
            "Stun",
            secs(TRAP_STUN),
        ),
        skill(
            secs(SKY_CD),
            fixed(Sky.range()),
            scaled!("{}-{}", Sky.impact(Poison).0, Sky.impact(Blast).0),
            "Volleys",
            fixed(SKY_COUNT as f32),
        ),
        skill(
            fmt_stat!("{}s each", number(ROLL_REFILL)),
            fixed(ROLL_RANGE),
            "",
            "Cast gap",
            secs(ROLL_GAP),
        ),
        skill(
            "None",
            "Self",
            "",
            "Jump speed",
            fmt_stat!("{}/s", number(JUMP_SPEED)),
        ),
    ]
}

fn grove() -> [SkillInfo; 8] {
    use elder::*;
    [
        skill(
            fmt_stat!(
                "{}/{}/{}s",
                number(throw_cooldown(0)),
                number(throw_cooldown(1)),
                number(throw_cooldown(2)),
            ),
            fixed(shot_range(false)),
            scaled!("{}/{}/{}", SHOT_DAMAGE[0], SHOT_DAMAGE[1], SHOT_DAMAGE[2]),
            "Parasite",
            scaled!("+{}", PARASITE_DAMAGE),
        ),
        skill(
            secs(BRANCH_CD),
            fmt_stat!("{} throw", number(shot_range(true))),
            scaled!("{} per branch", SHOT_DAMAGE[3]),
            "Wall",
            secs(BRANCH_LIFETIME),
        ),
        skill(
            secs(BLOOM_REFILL),
            fixed(BLOOM_RANGE),
            scaled!("{} per bite", BITE_DAMAGE),
            "Bloom HP",
            VITALITY[0],
        ),
        skill(
            secs(SAPLING_CD),
            fixed(SAPLING_RANGE),
            scaled!("{} per hit", SAPLING_DAMAGE),
            "Treant HP",
            VITALITY[SAPLING],
        ),
        skill(
            secs(VINE_CD),
            fixed(VINE_RANGE),
            scaled!("{} on emerge", EMERGE_DAMAGE),
            "Poison",
            Stat::Formula(|level| {
                format!(
                    "{} per {}s",
                    number(level.apply(POISON_DAMAGE)),
                    number(POISON_INTERVAL)
                )
            }),
        ),
        skill(
            secs(FOREST_CD),
            fixed(FOREST_RANGE),
            scaled!("{} / {}", BITE_DAMAGE, TREANT_DAMAGE),
            "Radius",
            fixed(FOREST_RADIUS),
        ),
        skill(
            secs(THORNBOUND_CD),
            fmt_stat!("{} dive", number(DIVE_RANGE)),
            DIVE_DAMAGE,
            "Slow",
            fmt_stat!(
                "{}% for {}s",
                number(DIVE_SLOW * 100.),
                number(DIVE_SLOW_TIME)
            ),
        ),
        skill(
            secs(RUSH_CD),
            fixed(RUSH_RANGE),
            "",
            "Duration",
            secs(RUSH_DURATION),
        ),
    ]
}
