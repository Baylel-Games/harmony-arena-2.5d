use super::*;
use crate::tests::art;

const RANGED: [Hero; 5] = [Scorch, Abaraku, Bekonto, StarBoy, Elder];

#[test]
fn ranged_bots_approach_before_shooting_and_respect_the_reach_limit() {
    for hero in RANGED {
        let (mut d, _) = Duel::new(art(), [hero, Colossus]).unwrap();
        d.phase = Phase::Live(LIMIT);
        let reach = 450.;
        assert_eq!(attack_range(&d.players[0]), reach);
        // Keep the delayed sighting fixed across every button cadence.
        d.stage([HOME, add(HOME, [676., 0.])]);
        let mut bot = ArenaBot::default();
        for frame in 0..=64 {
            d.frame = frame;
            let cmd = bot.command(&d, 0);
            let k = cmd.keys();
            if frame >= SAMPLE {
                assert!(cmd.mv[0] > 0, "{hero:?} did not approach");
            }
            assert!(
                !k.primary && !k.hero.attack_held && !k.hero.guard_held,
                "{hero:?}"
            );
            match hero {
                StarBoy | Scorch => assert!(!k.skills[1] && !k.skills[2] && !k.hero.giant),
                Bekonto => assert!(!k.skills[2] && !k.secondary),
                _ => {}
            }
        }
        // Skills can fire on approach without starting a basic attack.
        d.stage([HOME, add(HOME, [675., 0.])]);
        let mut cast = false;
        for frame in 65..=130 {
            d.frame = frame;
            let k = bot.command(&d, 0).keys();
            assert!(!k.primary && !k.hero.attack_held, "{hero:?}");
            cast |= match hero {
                Scorch | StarBoy => k.skills[1],
                Bekonto => k.skills[0],
                Abaraku | Elder => k.secondary,
                _ => unreachable!(),
            };
        }
        assert!(cast, "{hero:?} never used a skill at range");
        // Isolate normal attacks from a ready net or wall.
        d.players[0].roster.a.cd[B..].fill(5.);
        for gap in [reach + 1., reach] {
            d.stage([HOME, add(HOME, [gap, 0.])]);
            d.frame += SAMPLE;
            bot.command(&d, 0);
            d.frame += SAMPLE;
            let cmd = bot.command(&d, 0);
            assert_eq!(cmd.keys().hero.attack_held, gap <= reach, "{hero:?}");
        }
    }
}

#[test]
fn ranged_bots_walk_in_from_five_hundred_and_hit_the_tower() {
    for hero in RANGED {
        let (mut d, mut stages) = Duel::new(art(), [hero, Colossus]).unwrap();
        d.set_siege();
        d.phase = Phase::Live(LIMIT);
        let fort = post_id(1, 0, 0);
        let tower = d.siege.as_ref().unwrap().posts[fort].p;
        d.stage([add(tower, [-500., 0.]), base(1)]);
        let map = d.siege.as_mut().unwrap();
        // Spend the opening point so the first command is movement.
        assert!(map.progress[0].learn(SHIFT));
        map.time = 90;
        map.escort[fort] = ESCORT_GRACE;
        map.pushing[fort] = true;
        let reach = attack_range(&d.players[0]);
        for _ in 0..116 {
            let map = d.siege.as_ref().unwrap();
            if map.posts[fort].hp < map.posts[fort].max {
                break;
            }
            let cmd = map.bot(&d, 0);
            if dist(d.players[0].position, tower) > reach {
                assert!(
                    !cmd.keys().hero.attack_held && !cmd.keys().primary,
                    "{hero:?}"
                );
                assert!(cmd.mv[0] > 0, "{hero:?} stalled outside tower range");
            }
            d.step(&mut stages, art(), [cmd, Command::default()]);
        }
        let tower = d.siege.as_ref().unwrap().posts[fort];
        assert!(tower.hp < tower.max, "{hero:?} never hit the tower");
    }
}

#[test]
fn elder_can_open_the_forest_beyond_shot_range() {
    let (mut d, _) = Duel::new(art(), [Elder, Colossus]).unwrap();
    d.stage([HOME, add(HOME, [500., 0.])]);
    d.phase = Phase::Live(LIMIT);
    let mut bot = ArenaBot::default();
    bot.command(&d, 0);
    d.frame = SAMPLE;
    let cmd = bot.command(&d, 0);
    assert_eq!(cmd.buttons & TAP_MASK, 1 << R);
    assert!(!cmd.keys().hero.attack_held);
}
