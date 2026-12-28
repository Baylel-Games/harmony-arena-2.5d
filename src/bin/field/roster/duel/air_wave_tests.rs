use super::*;
use crate::tests::art;

#[test]
fn air_wave_interrupts_live_fighters_until_touchdown_and_respects_shields() {
    let left = offset(HOME, [-1., 0.], 210.);
    let mut key = Keys::default();
    key.skills[1] = true;
    let cast = Command::from_keys(&key, 0., Some([1., 0.]), Some(HOME), true);
    let run = Command::from_keys(
        &Keys {
            mv: [0., 1.],
            primary: true,
            ..Default::default()
        },
        0.,
        Some([-1., 0.]),
        Some(left),
        true,
    );
    for (hero, shield) in [(StarBoy, 0.), (Scorch, 0.), (StarBoy, 20.)] {
        let (mut game, mut boards) = Contest::new(art(), [WindDancer, hero]).unwrap();
        game.stage([left, HOME]);
        game.phase = Phase::Live(LIMIT);
        game.players[1].roster.a.shield = shield;
        let mut airtime = 0;
        let mut height = 0_f32;
        // Contest steps two 120 Hz substeps per input frame.
        for frame in 0..97 {
            let moving = (29..60).contains(&frame) && shield == 0.;
            game.step(
                &mut boards,
                art(),
                [
                    if frame == 0 { cast } else { Command::default() },
                    if moving { run } else { Command::default() },
                ],
            );
            let f = &game.players[1];
            let a = &f.roster.a;
            if f.roster.tumbling() {
                airtime += 1;
                height = height.max(a.z);
            }
            assert!(
                dist(f.position, HOME) < 0.1,
                "{hero:?} moved on frame {frame}"
            );
            assert_eq!(f.action_counts()[L], 0);
        }
        let f = &game.players[1];
        assert_eq!(f.roster.a.z, 0.);
        assert!(!f.roster.tumbling());
        if shield == 0. {
            assert_eq!(airtime, 48);
            assert!((height - 84.).abs() < 0.1);
            assert_eq!(f.roster.a.hp, hero.hp() - 12.);
        } else {
            assert_eq!(airtime, 0);
            assert_eq!(f.roster.a.hp, hero.hp());
            assert_eq!(f.roster.a.shield, shield - 12.);
        }
        for _ in 0..10 {
            game.step(&mut boards, art(), [Command::default(), run]);
        }
        assert!(dist(game.players[1].position, HOME) > 1.);
    }
}
