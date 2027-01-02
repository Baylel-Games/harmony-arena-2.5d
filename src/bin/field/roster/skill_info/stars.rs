use super::*;

fn sequence<const N: usize>(level: LevelBonus, amounts: [f32; N]) -> String {
    amounts.map(|n| number(level.apply(n))).join("/")
}

pub(super) fn advice(hero: Hero, slot: usize, compact: bool) -> String {
    match (hero, slot) {
        (StarBoy, L) => "Hold to fire alternating pulses from both hands.".into(),
        (StarBoy, B) => {
            let launch = number(star_boy::LAUNCH_CHARGE);
            let cd = number(star_boy::CANNON_CD);
            if compact {
                format!("Splash damage. Charge {launch}s to launch. {cd}s CD.")
            } else {
                format!("Tap to push. Charge {launch}s to launch. Splash hits nearby foes. {cd}s CD.")
            }
        }
        (StarBoy, C) => "The beam holds the target until your kick lands.".into(),
        (StarBoy, Q) => "Aim at the ground to rebound. Hold RMB to hover.".into(),
        (StarBoy, E) if compact => "Flicker preserves your remaining shots.".into(),
        (StarBoy, E) => format!(
            "Send {} photons. Flicker preserves the remaining shots.",
            star_boy::BARRAGE_COUNT
        ),
        (StarBoy, R) => format!(
            "Land the beam to hold your foe for {} hits.",
            star_boy::DIVINE_DAMAGE.len()
        ),
        (StarBoy, SHIFT) => {
            let count = star_boy::FLICKER_CHARGES;
            let refill = number(star_boy::FLICKER_REFILL);
            if compact {
                format!("Blink. {count} charges, {refill}s each. Keep cannon charge.")
            } else {
                format!("Blink with WASD. {count} charges, {refill}s each. Keep your cannon charge.")
            }
        }
        (StarBoy, JUMP) => "Jump again to blink up with a Flicker charge.".into(),

        (Saya, L) => "Hold to alternate kicks. Click in air to dive.".into(),
        (Saya, B) if compact => "Fan out feathers. Recoil in the air.".into(),
        (Saya, B) => format!(
            "Fire {} feathers in a fan. Extra hits deal less damage. Recoil in the air.",
            saya::FAN_SPREAD.len()
        ),
        (Saya, C) => "Sweep grounded enemies to slow them.".into(),
        (Saya, Q) if compact => "Rise with a knee strike, then click to dive.".into(),
        (Saya, Q) => "Rise toward your aim. Strike with your knee, then click to dive.".into(),
        (Saya, E) if compact => "Parry to leap at the attacker. Miss and stall.".into(),
        (Saya, E) => format!(
            "Parry a hero strike in {}s to leap at them. Miss and stall.",
            number(saya::AIM_TIME)
        ),
        (Saya, R) if compact => "Kick into a wall or hero for extra damage.".into(),
        (Saya, R) => format!(
            "Aim for {}s. Kick into a wall for extra damage or hit another hero to hurt both.",
            number(saya::AIM_TIME)
        ),
        (Saya, SHIFT) => "Dash with WASD or aim, even in the air.".into(),
        (Saya, JUMP) if compact => "Hover in air, then glide or click to dive.".into(),
        (Saya, JUMP) => format!(
            "Press again in air. Hover for {}s, then glide or click to dive.",
            number(saya::HOVER_TIME)
        ),

        (Varek, L) => "Hold to chain lashes. The final strike sweeps.".into(),
        (Varek, B) => format!(
            "Spin for {}s at full speed. Tap RMB to stop.",
            number(varek::WHIPNADO_FRAMES / varek::CLIP_HZ)
        ),
        (Varek, C) if compact => format!(
            "Invulnerable leap. Stun for {}s on hit.",
            number(varek::STAKE_STUN)
        ),
        (Varek, C) => format!(
            "Leap while invulnerable. Stun for {}s. Gain a shield if you deal damage.",
            number(varek::STAKE_STUN)
        ),
        (Varek, Q) if compact => format!("Strike within {} of your aim.", number(varek::SEAL_RADIUS)),
        (Varek, Q) => format!(
            "Strike within {} of your aim. Enemies within {} of the center take more damage.",
            number(varek::SEAL_RADIUS),
            number(varek::SEAL_CORE)
        ),
        (Varek, E) if compact => format!(
            "{}% slow or click in midair to shatter.",
            number(varek::water::POOL_SLOW * 100.)
        ),
        (Varek, E) => format!(
            "Pools slow by {}% for up to {}s. Click in midair to shatter the flasks instead.",
            number(varek::water::POOL_SLOW * 100.),
            number(varek::water::POOL_DURATION)
        ),
        (Varek, R) => format!(
            "Mark foes. Seals strike {}s after locking.",
            number((varek::BELL_STRIKE - varek::BELL_LOCK) / varek::CLIP_HZ)
        ),
        (Varek, SHIFT) if compact => "Dash with WASD or aim, even in the air.".into(),
        (Varek, SHIFT) => format!(
            "Dash with WASD or aim, even in the air. Your {} charges refill one at a time.",
            varek::PURSUIT_CHARGES
        ),
        (Varek, JUMP) if compact => format!(
            "Jump again. Vault resets {}s after landing.",
            number(varek::VAULT_CD)
        ),
        (Varek, JUMP) => format!(
            "Press Space again to rise. Vault resets {}s after landing. Normal jumps stay available.",
            number(varek::VAULT_CD)
        ),
        _ => unreachable!(),
    }
}

pub(super) fn kit(hero: Hero) -> [SkillInfo; 8] {
    match hero {
        StarBoy => {
            use star_boy::*;
            let refill = fmt_stat!("{}s each", number(FLICKER_REFILL));
            [
                skill(
                    secs(TWIN),
                    fixed(TWIN_RANGE),
                    TWIN_DAMAGE,
                    "Move speed",
                    fmt_stat!("{}%", number(TWIN_SPEED * 100.)),
                ),
                skill(
                    secs(CANNON_CD),
                    fixed(CANNON_RANGE),
                    Stat::Formula(|level| sequence(level, CANNON_DAMAGE)),
                    "Full charge",
                    secs(FULL_CHARGE),
                ),
                skill(
                    secs(VOLLEY_CD),
                    fixed(LOCK_RANGE),
                    VOLLEY_DAMAGE,
                    "Windup",
                    secs(VOLLEY_RELEASE),
                ),
                skill(
                    secs(PATH_CD),
                    fixed(PATH_RANGE),
                    PATH_DAMAGE,
                    "Flinch",
                    secs(PATH_FLINCH),
                ),
                skill(
                    secs(BARRAGE_CD),
                    fixed(BARRAGE_RANGE),
                    Stat::Formula(|level| {
                        format!(
                            "{} x {}",
                            BARRAGE_COUNT,
                            number(level.apply(BARRAGE_DAMAGE))
                        )
                    }),
                    "Shot gap",
                    secs(BARRAGE_GAP),
                ),
                skill(
                    secs(DIVINE_CD),
                    fixed(LOCK_RANGE),
                    Stat::Formula(|level| sequence(level, DIVINE_DAMAGE)),
                    "Full combo",
                    DIVINE_DAMAGE.iter().sum::<f32>(),
                ),
                skill(
                    refill,
                    fixed(FLICKER),
                    "",
                    "Charges",
                    fixed(FLICKER_CHARGES as f32),
                ),
                skill(
                    refill,
                    fmt_stat!("{} up", number(FLICKER_RISE)),
                    "",
                    "Shared with",
                    "Shift",
                ),
            ]
        }
        Saya => {
            use saya::*;
            [
                skill(
                    fmt_stat!("{}/{}s", number(JAB_CD), number(CROSS_CD)),
                    fmt_stat!("{}/{}", number(JAB_REACH), number(CROSS_REACH)),
                    scaled!("{}/{}", JAB_DAMAGE, CROSS_DAMAGE),
                    fmt_stat!("Dive at {}", number(DIVE)),
                    scaled!("{}/{}", NORMAL_DIVE, REPEAT_DIVE),
                ),
                skill(
                    secs(FAN_CD),
                    fixed(FAN_REACH),
                    Stat::Formula(|level| {
                        format!(
                            "{} + {} x {}",
                            number(level.apply(FAN_FIRST)),
                            FAN_SPREAD.len() - 1,
                            number(level.apply(FAN_EXTRA)),
                        )
                    }),
                    "Feathers",
                    fixed(FAN_SPREAD.len() as f32),
                ),
                skill(
                    secs(SWEEP_CD),
                    fixed(SWEEP_REACH),
                    SWEEP_DAMAGE,
                    "Slow",
                    fmt_stat!("{}% for {}s", number(SWEEP_SLOW * 100.), number(SLOW_TIME)),
                ),
                skill(
                    secs(FLIP_CD),
                    fmt_stat!("{}-{}", number(FLIP_MIN), number(FLIP_REACH)),
                    KNEE_DAMAGE,
                    "Knee radius",
                    fixed(KNEE_RADIUS),
                ),
                skill(
                    secs(GUARD_CD),
                    fmt_stat!("{} counter", number(COUNTER_REACH)),
                    "",
                    "Parry",
                    secs(AIM_TIME),
                ),
                skill(
                    secs(KICK_CD),
                    fixed(GRAB_REACH),
                    KICK_DAMAGE,
                    "Collision",
                    scaled!("+{} / {}", KICK_COLLISION, KICK_SPLASH),
                ),
                skill(
                    fmt_stat!("{}s each", number(REFILL)),
                    fixed(DASH_REACH),
                    "",
                    "Charges",
                    fixed(DASH_CHARGES as f32),
                ),
                skill(
                    secs(WINGS_CD),
                    fmt_stat!("{} glide", number(GLIDE_REACH)),
                    "",
                    "Hover",
                    secs(HOVER_TIME),
                ),
            ]
        }
        Varek => {
            use varek::*;
            [
                skill(
                    fmt_stat!(
                        "{}/{}/{}s",
                        number(lash_cd(0)),
                        number(lash_cd(1)),
                        number(lash_cd(2))
                    ),
                    fixed(WHIP_REACH),
                    Stat::Formula(|level| sequence(level, LASH_DAMAGE)),
                    "Full combo",
                    LASH_DAMAGE.iter().sum::<f32>(),
                ),
                skill(
                    secs(WHIPNADO_CD),
                    fixed(WHIPNADO_RADIUS),
                    Stat::Formula(|level| {
                        format!(
                            "{} x {}",
                            whipnado_hits(),
                            number(level.apply(WHIPNADO_DAMAGE))
                        )
                    }),
                    "Reduction",
                    fmt_stat!("{}%", number(WHIPNADO_REDUCTION * 100.)),
                ),
                skill(
                    secs(STAKE_CD),
                    fixed(STAKE_REACH),
                    STAKE_DAMAGE,
                    "Shield",
                    STAKE_SHIELD,
                ),
                skill(
                    secs(JUDGMENT_CD),
                    fixed(JUDGMENT_REACH),
                    JUDGMENT_DAMAGE,
                    "Center hit",
                    JUDGMENT_CENTER,
                ),
                skill(
                    secs(water::TOSS_CD),
                    fixed(WATER_REACH),
                    Stat::Formula(|level| {
                        format!(
                            "{} over {}s",
                            number(level.apply(water::pool_damage())),
                            number(water::POOL_DURATION),
                        )
                    }),
                    "Shatter",
                    water::WAVE_DAMAGE,
                ),
                skill(
                    secs(BELL_CD),
                    fixed(BELL_REACH),
                    scaled!("{} + {}", BELL_DAMAGE, BELL_SEAL_DAMAGE),
                    "Seal radius",
                    fixed(BELL_RADIUS),
                ),
                skill(
                    fmt_stat!("{}s each", number(PURSUIT_REFILL)),
                    fixed(PURSUIT_REACH),
                    "",
                    "Charges",
                    fixed(PURSUIT_CHARGES as f32),
                ),
                skill(secs(VAULT_CD), "Self", "", "Starts on", "Landing"),
            ]
        }
        _ => unreachable!(),
    }
}

pub(super) fn followup(hero: Hero, slot: usize) -> Option<SkillInfo> {
    match (hero, slot) {
        (Varek, L) => {
            use varek::water::*;
            Some(skill(
                secs(WAVE_CD),
                fmt_stat!("{}-{}", number(WAVE_START), number(WAVE_END)),
                WAVE_DAMAGE,
                "Radius",
                fixed(WAVE_RADIUS),
            ))
        }
        (Saya, L) => {
            use saya::*;
            Some(skill(
                secs(DIVE_CD),
                fixed(DIVE),
                Stat::Formula(|level| {
                    let hit = format!("{}/", number(level.apply(NORMAL_DIVE)));
                    hit.repeat(FULL_DIVES as usize) + &number(level.apply(REPEAT_DIVE))
                }),
                "Repeat window",
                secs(DIVE_WINDOW as f32 * STEP),
            ))
        }
        _ => None,
    }
}

#[test]
fn followups_keep_their_parent_damage_at_each_level() {
    let mut progress = Progress::default();
    for &xp in &progression::THRESHOLDS {
        progress.xp = xp;
        let level = progress.bonus();
        let shatter = Varek.followup_info(L);
        assert_eq!(
            shatter.damage.at(level),
            Varek.skill_info()[E].value.at(level)
        );
        let dive = Saya.followup_info(L);
        let hits = dive.damage.at(level);
        let mut sequence = hits.split('/');
        for _ in 0..saya::FULL_DIVES {
            assert_eq!(
                sequence.next().unwrap(),
                number(level.apply(saya::NORMAL_DIVE))
            );
        }
        assert_eq!(
            sequence.next().unwrap(),
            number(level.apply(saya::REPEAT_DIVE))
        );
        assert!(sequence.next().is_none());
    }
}
