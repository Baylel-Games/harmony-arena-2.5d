use super::*;
use crate::boran::{blast, clap, cry, fists, primal, Form};
use crate::ghoul_kit as ghoul;
use wind::{air_wave, crescent, jete, pirouette, sphere, storm as tempest, tether};

fn fist_reach() -> Stat {
    fmt_stat!(
        "{}/{}",
        number(brawler::REACH[0]),
        number(brawler::REACH[1])
    )
}

pub(super) fn advice(hero: Hero, slot: usize, compact: bool) -> String {
    let bonus = |factor: f32| number((factor - 1.) * 100.);
    match (hero, slot) {
        (Ghoul, L) => format!(
            "Alternate claw strikes at {}% move speed.",
            number(master::RAKE_SPEED * 100.)
        ),
        (Ghoul, B) => {
            let hunt = format!(
                "Hunt +{}% for {}s. {}s CD.",
                bonus(master::HUNT_MULTIPLIER),
                number(master::HUNT_TIME),
                number(master::HUNT_CD)
            );
            if compact {
                format!("RMB self to assist. {hunt}")
            } else {
                format!(
                    "RMB self to assist, ground to guard, foe to mark. {}s per bolt. {hunt}",
                    number(master::BOLT_INTERVAL)
                )
            }
        }
        (Ghoul, C) => format!(
            "After {}s, strike the circle and root for {}s.",
            number(master::GRASP_DELAY),
            number(master::GRASP_HOLD)
        ),
        (Ghoul, Q) => "Leap at a marked foe to bring Frostbone along.".into(),
        (Ghoul, E) if !compact => format!(
            "Strike once, then drain over {}s. Each hero hit heals Frostbone.",
            number(crate::fire::BURN)
        ),
        (Ghoul, E) => format!(
            "Drain over {}s. Hero hits heal Frostbone.",
            number(crate::fire::BURN)
        ),
        (Ghoul, R) => {
            let windup = number(master::WAIL_START);
            let stun = number(master::WAIL_STUN);
            if compact {
                format!("{windup}s windup. Stun for {stun}s. Buff Frostbone.")
            } else {
                format!(
                    "{windup}s windup. Stun for {stun}s. Frostbone attacks {}% faster for {}s.",
                    bonus(master::FRENZY_RATE),
                    number(master::FRENZY_TIME)
                )
            }
        }
        (Ghoul, SHIFT) => format!(
            "Immune at +{}% speed. CD starts on rising.",
            bonus(master::SHADOW_SPEED)
        ),
        (Ghoul, JUMP) => "Press Space in midair to jump again.".into(),
        (Boran, L) => "Punch, backhand, slam. Foes flinch on each hit.".into(),
        (Boran, B) => format!(
            "Shock a cone. Slow foes by {}% for {}s.",
            number(clap::SLOW * 100.),
            number(clap::DURATION)
        ),
        (Boran, C) => {
            let reach = number(primal::RANGE);
            let launch = number(impact::LaunchArc::new(boran_kit::LEAP_KNOCKBACK_CM).time());
            if compact {
                format!("Leap {reach}. Launch {launch}s. E to catch.")
            } else {
                format!("Leap up to {reach} and launch foes for {launch}s. Press E to catch them midair.")
            }
        }
        (Boran, Q) if compact => format!(
            "{}s shield. Stronger near enemy heroes.",
            number(cry::DURATION)
        ),
        (Boran, Q) => format!(
            "Gain a {}s shield. Each enemy hero in Thunderclap range adds to it.",
            number(cry::DURATION)
        ),
        (Boran, E) => {
            let hold = number(boran_kit::grab::HOLD_TIME);
            if compact {
                format!("Carry for {hold}s. Aim and press LMB or E to throw.")
            } else {
                format!("Carry for {hold}s. Aim and press LMB or E to throw. Hit another foe to hurt both.")
            }
        }
        (Boran, R) => {
            let time = number(boran_kit::STORM_DURATION);
            let rate = boran_kit::STORM_RECHARGE;
            if compact {
                format!("{time}s of chain hits and {rate}x C/E recharge.")
            } else {
                format!("Hit nearby foes. Gain chain lightning and {rate}x C/E recharge for {time}s. CD starts after Storm.")
            }
        }
        (Boran, SHIFT) if compact => "Charge toward cursor. Knock foes aside.".into(),
        (Boran, SHIFT) => {
            "Charge toward the cursor. Knock foes aside. Travel farther during Storm.".into()
        }
        (Boran, JUMP) if compact => "Jump again toward cursor. Thunderclap range.".into(),
        (Boran, JUMP) => {
            "Jump, aim and press again to vault to the cursor. Same range as Thunderclap.".into()
        }
        (WindDancer, L) if compact => "Hold LMB. Bank shots off walls or a C anchor.".into(),
        (WindDancer, L) => format!(
            "Hold for {} shots. First bounce hits minions and camps harder.",
            wind::COMBO_LEN
        ),
        (WindDancer, B) if compact => "Hold to charge. Release to lock aim and fire.".into(),
        (WindDancer, B) => "Hold for range and damage. Release to lock aim and fire.".into(),
        (WindDancer, C) if !compact => format!(
            "Link foes or anchor a lone foe for {}s. Snap the tether to deal damage.",
            number(tether::DURATION as f32 * STEP)
        ),
        (WindDancer, C) => format!(
            "Link or anchor for {}s. Snap to deal damage.",
            number(tether::DURATION as f32 * STEP)
        ),
        (WindDancer, Q) if !compact => format!(
            "Reflect shots. Cast during R to resist the next launch for {}s.",
            number(tempest::BRACE as f32 * STEP)
        ),
        (WindDancer, Q) => format!(
            "Reflect shots. During R, brace for {}s.",
            number(tempest::BRACE as f32 * STEP)
        ),
        (WindDancer, E) => "Fire a wide gust to lift enemies in its path.".into(),
        (WindDancer, R) if compact => "Steer to aim. Q braces. Space cancels and hops.".into(),
        (WindDancer, R) => format!(
            "Steer for {}s at {}% speed. Q braces. Space cancels and hops.",
            number(tempest::CHANNEL as f32 * STEP),
            number(tempest::WALK_SPEED * 100.)
        ),
        (WindDancer, SHIFT) => format!(
            "Evade, aim for {}s, then push foes away.",
            number(jete::COMMIT as f32 * STEP)
        ),
        (WindDancer, JUMP) if compact => "Hop freely. Dash to cursor when ready.".into(),
        (WindDancer, JUMP) => format!(
            "Hop freely. When ready, dash to cursor and dodge for {}s.",
            number(pirouette::DODGE_TICKS as f32 * STEP)
        ),
        _ => unreachable!(),
    }
}

pub(super) fn kit(hero: Hero) -> [SkillInfo; 8] {
    match hero {
        Ghoul => [
            skill(
                secs(master::COOLDOWN[L]),
                fist_reach(),
                ghoul::RAKE_DAMAGE,
                "Windup",
                secs(master::RAKE_HIT),
            ),
            skill(
                fmt_stat!("{}s on death", number(master::RESUMMON_CD)),
                fmt_stat!("{} bolt", number(master::BOLT_RANGE)),
                scaled!("{} per bolt", master::BOLT_DAMAGE),
                "Pet HP",
                ghoul::GUARD_HP,
            ),
            skill(
                secs(master::COOLDOWN[C]),
                fixed(master::GRASP_RANGE),
                master::GRASP_DAMAGE,
                "Radius",
                fixed(master::GRASP_RADIUS),
            ),
            skill(
                secs(master::COOLDOWN[Q]),
                fixed(ghoul::POUNCE_RANGE),
                master::POUNCE_DAMAGE,
                "Slow",
                fmt_stat!(
                    "{}% for {}s",
                    number(master::POUNCE_SLOW * 100.),
                    number(master::POUNCE_SLOW_TIME)
                ),
            ),
            skill(
                secs(master::COOLDOWN[E]),
                fixed(ghoul::SWARM_RANGE),
                Stat::Formula(|level| {
                    format!(
                        "{} + {} x {}",
                        number(level.apply(master::SWARM_DAMAGE)),
                        crate::fire::BURN_PULSES,
                        number(level.apply(master::SWARM_DECAY)),
                    )
                }),
                "Pet heal",
                scaled!("{} per hero", master::SWARM_HEAL),
            ),
            skill(
                secs(master::COOLDOWN[R]),
                fixed(ghoul::WAIL_RADIUS),
                Stat::Formula(|level| {
                    format!(
                        "{} x {}",
                        master::WAIL_PULSES,
                        number(level.apply(master::WAIL_DAMAGE))
                    )
                }),
                "Stun",
                secs(master::WAIL_STUN),
            ),
            skill(
                secs(master::COOLDOWN[SHIFT]),
                "Self",
                "",
                "Immunity",
                secs(master::SHADOW_DURATION),
            ),
            skill(
                secs(master::COOLDOWN[JUMP]),
                "Self",
                "",
                "Air jump",
                fmt_stat!("After {}s", number(master::AIR_JUMP_DELAY)),
            ),
        ],
        Boran => [
            skill(
                secs(boran_kit::FIST_COOLDOWN),
                fist_reach(),
                scaled!(
                    "{}/{}/{}",
                    fists::DAMAGE[0],
                    fists::DAMAGE[1],
                    fists::DAMAGE[2]
                ),
                "Slam reach",
                fixed(brawler::OFFSET + brawler::RADIUS),
            ),
            skill(
                secs(clap::COOLDOWN),
                fixed(clap::RANGE),
                clap::DAMAGE,
                "Storm range",
                fixed(clap::RANGE * Form::Charged.scale()),
            ),
            skill(
                secs(primal::COOLDOWN),
                fixed(primal::RANGE),
                primal::DAMAGE,
                "Radius",
                fixed(primal::RADIUS),
            ),
            skill(
                secs(cry::COOLDOWN),
                fixed(cry::radius(Form::Base)),
                "",
                "Shield",
                scaled!("{} + {}/foe", cry::BASE, cry::PER_HERO),
            ),
            skill(
                secs(boran_kit::grab::COOLDOWN),
                fixed(boran_kit::grab::MAX_REACH),
                boran_kit::grab::DAMAGE,
                "Collision",
                scaled!("+{} each", boran_kit::grab::COLLISION),
            ),
            skill(
                secs(boran_kit::STORM_COOLDOWN),
                fixed(blast::RADIUS),
                blast::DAMAGE,
                "Storm chain",
                boran_kit::lightning::DAMAGE,
            ),
            skill(
                secs(BoranKit::RAMPAGE_COOLDOWN),
                fixed(BoranKit::RAMPAGE_DISTANCE),
                BoranKit::RAMPAGE_DAMAGE,
                "Storm range",
                fixed(BoranKit::RAMPAGE_DISTANCE * Form::Charged.scale()),
            ),
            skill(
                secs(boran_kit::brace::COOLDOWN),
                fixed(clap::RANGE),
                "",
                "Storm range",
                fixed(clap::RANGE * Form::Charged.scale()),
            ),
        ],
        WindDancer => [
            skill(
                fmt_stat!(
                    "{}/{}s",
                    number(wind::combo_cooldown(0)),
                    number(wind::combo_cooldown(2))
                ),
                fixed(tempo::RANGED_REACH),
                scaled!(
                    "{}/{}/{}",
                    wind::DAMAGE[0],
                    wind::DAMAGE[1],
                    wind::DAMAGE[2]
                ),
                "1st vs mobs",
                wind::TROOP_RICOCHET,
            ),
            skill(
                secs(crescent::COOLDOWN),
                fmt_stat!("{}-{}", number(tempo::RANGED_REACH), number(tempo::SKILL_REACH)),
                scaled!("{}-{}", crescent::DAMAGE, crescent::FULL_DAMAGE),
                "Charge",
                secs(crescent::FULL_CHARGE),
            ),
            skill(
                secs(tether::COOLDOWN),
                fixed(tether::REACH),
                scaled!("{} on snap", tether::SNAP),
                "Link range",
                fixed(tether::LINK),
            ),
            skill(
                secs(sphere::COOLDOWN),
                "Self",
                scaled!("{}% of base", sphere::RETURN_RATIO * 100.),
                "Duration",
                secs(sphere::DURATION as f32 * STEP),
            ),
            skill(
                secs(air_wave::COOLDOWN),
                fixed(air_wave::REACH),
                air_wave::DAMAGE,
                "Lift",
                secs(impact::Lift::TIME),
            ),
            skill(
                secs(tempest::COOLDOWN),
                fixed(tempest::RANGE),
                Stat::Formula(|level| {
                    format!(
                        "{} x {} + {}",
                        tempest::PULSES,
                        number(level.apply(tempest::PULSE_DAMAGE)),
                        number(level.apply(tempest::FINISH_DAMAGE)),
                    )
                }),
                "Full channel",
                tempest::PULSES as f32 * tempest::PULSE_DAMAGE + tempest::FINISH_DAMAGE,
            ),
            skill(
                secs(jete::COOLDOWN),
                fixed(jete::REACH),
                "",
                "Push radius",
                fixed(jete::BLAST),
            ),
            skill(
                fmt_stat!("{}s dash", number(pirouette::RECHARGE as f32 * STEP)),
                fixed(pirouette::REACH),
                "",
                "Speed",
                fmt_stat!(
                    "+{}% for {}s",
                    number((pirouette::SPEED - 1.) * 100.),
                    number(pirouette::TAILWIND as f32 * STEP)
                ),
            ),
        ],
        _ => unreachable!(),
    }
}
