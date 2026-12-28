//! Both maps use the same physical casts and ordinary free-point inputs.
use super::*;
use crate::boran::{blast, clap, primal, Form};

pub(super) fn throw_order<const N: usize>(duel: &Contest<N>, i: usize) -> Command {
    let f = &duel.players[i];
    let kit = &f.roster.boran;
    let p = f.position;
    let mut aim = offset(p, polar(f.yaw), 300.);
    let mut keys = Keys::default();
    // Wait for a confirmed catch and the lifting pose. Never feed an
    // automatic punch into the recast window.
    if let Some((held, _)) = kit.carried() {
        keys.primary = kit.grab.hold_left().is_some_and(|t| t <= 0.80)
            && (duel.frame + i as u32 * 17).is_multiple_of(SAMPLE);
        if let Some(m) = duel.siege.as_ref() {
            let team = i & 1;
            // Line up a collision with a second opponent. If there is no
            // such target, pull the catch out of tower cover toward home.
            aim = (1 - team..N)
                .step_by(2)
                .filter(|&j| !m.down(j) && m.safe[j] == 0 && enemy_slot(i, j, true) != Some(held))
                .filter_map(|j| m.sightings[j].observed)
                .filter(|&q| (67. ..=415.).contains(&dist(p, q)) && f.roster.a.clear(p, q))
                .min_by(|&x, &y| dist(p, x).total_cmp(&dist(p, y)))
                .unwrap_or_else(|| offset(p, towards(p, base(team)), 340.));
        }
    }
    Command::free_point(&keys, aim)
}

pub(super) fn fight<const N: usize>(
    plan: Fight,
    duel: &Contest<N>,
    i: usize,
    mut keys: Keys,
) -> Command {
    let f = &duel.players[i];
    let a = &f.roster.a;
    let kit = &f.roster.boran;
    let p = f.position;
    let map = duel.siege.as_deref();
    let ready = |slot| a.ready(slot) && map.is_none_or(|m| m.progress[i].has(slot));
    let Fight {
        period,
        kind,
        q,
        point,
        in_reach,
        waiting,
        danger,
        screened,
        ..
    } = plan;
    let d = dist(p, q);
    let rival = kind == Focus::Rival;
    let checked = period.is_multiple_of(SAMPLE);
    let exposed = danger || waiting || screened;
    let healthy = a.hp > a.max_hp() * 0.27;
    let clear = a.clear(p, q);
    // Check the whole committed path. The shoulder charge always finishes
    // its full stride, so even a safe target can lead into a hostile tower.
    let safe = |end: V| {
        map.is_none_or(|m| {
            m.posts.iter().all(|t| {
                t.team == (i & 1) || !t.alive() || near_segment(p, end, t.p) > t.reach() + 24.
            })
        })
    };
    let chase = rival && healthy && !exposed && clear && safe(point);
    let vault = chase && ready(JUMP) && !a.basic_jump_only;
    if kit.jumping() {
        // Re-evaluate the delayed sighting in midair before committing.
        keys.hero.jump = checked && vault && kit.brace_ready() && a.z >= 34. && d > 85.;
    } else if !kit.storm.busy()
        && !kit.cry.busy()
        && !kit.clap.busy()
        && !kit.leap.busy()
        && !kit.charging()
        && !kit.grab.busy()
        && !a.tumbling()
        && kind != Focus::Road
    {
        let reach = clap::RANGE * a.scale;
        let end = offset(p, towards(p, point), BoranKit::RAMPAGE_DISTANCE * a.scale);
        if checked
            && rival
            && clear
            && !danger
            && ready(R)
            && kit.storm.form == Form::Base
            && d <= blast::RADIUS
        {
            keys.secondary = true;
        } else if checked && ready(Q) && (danger || (rival && d <= 199.)) {
            keys.skills[0] = true;
        } else if checked
            && rival
            && clear
            && !danger
            && ready(E)
            && d <= boran_kit::grab::MAX_REACH * a.scale * 0.90
        {
            keys.skills[1] = true;
        } else if checked
            && chase
            && ready(SHIFT)
            && (355. ..=565.).contains(&d)
            && safe(end)
            && a.clear(p, end)
        {
            keys.mv = towards(p, point);
            keys.hero.dash = true;
        } else if checked && chase && ready(C) && !in_reach && d <= primal::RANGE {
            keys.hero.giant = true;
        } else if checked && vault && !in_reach && d <= reach + 55. {
            keys.hero.jump = true;
        } else if checked && clear && !danger && ready(B) && d <= reach {
            keys.skills[2] = true;
        } else {
            keys.hero.attack_held = in_reach && clear && (!exposed || rival);
        }
    }
    if let Some(m) = map {
        m.progress[i].filter(&mut keys, a.z);
    }
    Command::free_point(&keys, point)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::roster::duel::kit_tests::{game, play};

    fn decide(d: &Duel, kind: Focus) -> Command {
        let q = d.players[1].position;
        Fight {
            period: 0,
            kind,
            q,
            point: q,
            in_reach: dist(d.players[0].position, q) <= attack_range(&d.players[0]),
            waiting: false,
            danger: false,
            screened: false,
            objective: None,
        }
        .command(d, 0, 1, Keys::default())
    }

    #[test]
    fn storm_bot_saves_ultimate_for_heroes_and_throws_once_after_confirmed_catch() {
        let (mut d, mut stages) = game([Boran, Scorch], false, [O, [121., 0.]]);
        assert!(decide(&d, Focus::Rival).keys().secondary);
        assert!(!decide(&d, Focus::Soldier).keys().secondary);
        let a = &mut d.players[0].roster.a;
        a.cd[R] = 15.;
        a.cd[Q] = 6.;
        let grab = decide(&d, Focus::Rival);
        assert!(grab.keys().skills[1]);
        play(&mut d, &mut stages, 0, grab, 1);
        let mut bot = ArenaBot::default();
        let mut releases = 0;
        for _ in 1..51 {
            let cmd = bot.command(&d, 0);
            if cmd.keys().primary {
                assert!(d.captured(1));
                releases += 1;
            }
            play(&mut d, &mut stages, 0, cmd, 1);
        }
        assert_eq!(releases, 1);
        assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 22.);
    }

    #[test]
    fn storm_bot_checks_the_end_of_a_charge_and_unlocks_vault_before_recasting() {
        let (arena, _) = game([Boran, Scorch], false, [O, [395., 0.]]);
        assert!(decide(&arena, Focus::Rival).keys().hero.dash);
        let (mut d, mut stages) = game([Boran, Scorch], true, [O, [395., 0.]]);
        // The target is safe to approach, but the complete charge ends
        // under the outer tower. Keep this true as the road gets longer.
        let tower = d.siege.as_ref().unwrap().posts[post_id(1, 0, 0)];
        let p = add(tower.p, [-765., 0.]);
        d.stage([p, add(p, [395., 0.])]);
        assert!(!decide(&d, Focus::Rival).keys().hero.dash);
        d.stage([p, add(p, [231., 0.])]);
        d.siege.as_mut().unwrap().progress[0].learned = 1 << JUMP;
        let jump = decide(&d, Focus::Rival);
        assert!(jump.keys().hero.jump);
        play(&mut d, &mut stages, 0, jump, 24);
        assert!(d.players[0].roster.a.z > 34.);
        d.siege.as_mut().unwrap().progress[0].learned = 0;
        assert!(!decide(&d, Focus::Rival).keys().hero.jump);
        d.siege.as_mut().unwrap().progress[0].learned = 1 << JUMP;
        let vault = decide(&d, Focus::Rival);
        assert!(vault.keys().hero.jump);
        play(&mut d, &mut stages, 0, vault, 1);
        assert!(d.players[0].roster.a.cd[JUMP] > 0.);
    }
}
