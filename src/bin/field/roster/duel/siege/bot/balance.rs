//! Repeatable first-round comparison. Run with --ignored --nocapture nikas_balance.
//! Keep both bots on normal controls and vary court position and starting seat.
use super::*;

fn compare(hero: Hero, rival: Hero) {
    let art = crate::tests::art();
    for seat in 0..2 {
        let mut heroes = [rival; 2];
        heroes[seat] = hero;
        let (base, mut boards) = Duel::new(art, heroes).unwrap();
        for index in 0..12 {
            let gap = [190., 340., 490.][index % 3];
            let delta = mul(polar(index as f32 * 2.3999631), gap * 0.5);
            let mut duel = base.clone();
            duel.stage([sub(HOME, delta), add(HOME, delta)]);
            duel.phase = Phase::Live(LIMIT);
            let mut bots = [ArenaBot::default(), ArenaBot::default()];
            for _ in 0..LIMIT {
                let input = std::array::from_fn(|i| bots[i].command(&duel, i));
                duel.step(&mut boards, art, input);
                if let Phase::Finish(_, winner) = duel.phase {
                    let us = &duel.players[seat];
                    let them = &duel.players[1 - seat];
                    println!(
                        "{hero:?} {rival:?} {index} {seat} {winner} {} {} {} {:?}",
                        duel.frame,
                        us.roster.a.hp,
                        them.roster.a.hp,
                        us.action_counts()
                    );
                    break;
                }
            }
            assert!(matches!(duel.phase, Phase::Finish(..)));
        }
    }
}

macro_rules! matchup {
    ($($name:ident => $rival:ident),*) => {$(
        #[test]
        #[ignore = "diagnostic, not a human win rate"]
        fn $name() {
            compare(WindDancer, $rival);
        }
    )*};
}
matchup!(
    nikas_balance_star => StarBoy, nikas_balance_scorch => Scorch,
    nikas_balance_bekonto => Bekonto, nikas_balance_kumbaba => Kumbaba,
    nikas_balance_elder => Elder, nikas_balance_abaraku => Abaraku,
    nikas_balance_saya => Saya, nikas_balance_varek => Varek,
    nikas_balance_colossus => Colossus, nikas_balance_ghoul => Ghoul,
    nikas_balance_silver_storm => Boran
);

#[test]
#[ignore = "diagnostic, not a human win rate"]
fn silver_storm_balance() {
    // Nikas's head-to-head above already exercises both seats.
    for rival in HEROES {
        if !matches!(rival, Boran | WindDancer) {
            compare(Boran, rival);
        }
    }
}
