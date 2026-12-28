use super::*;
use crate::tests::art;

#[test]
fn arena_counts_eliminations_across_rounds_and_clears_on_rematch() {
    let heroes = [Scorch, Colossus];
    let (mut d, mut boards) = Duel::new(art(), heroes).unwrap();
    let idle = [Command::default(); 2];
    // A round decided on remaining health is a win, never an elimination.
    d.phase = Phase::Live(1);
    d.players[1].roster.a.hp = 5.;
    d.step(&mut boards, art(), idle);
    assert_eq!(d.score, [1, 0]);
    assert_eq!(d.team_kd(0), (0, 0));
    assert_eq!(d.team_kd(1), (0, 0));
    d.phase = Phase::Finish(1, 0);
    d.step(&mut boards, art(), idle);

    // A simultaneous trade counts both kills even though it ends in a draw.
    d.phase = Phase::Live(LIMIT);
    for player in &mut d.players {
        player.roster.a.hit(0, 999., SUN);
    }
    d.step(&mut boards, art(), idle);
    assert_eq!(d.player_kd(0), (1, 1));
    assert_eq!(d.player_kd(1), (1, 1));
    d.phase = Phase::Finish(1, DRAW);
    d.step(&mut boards, art(), idle);
    assert_eq!(d.round, 3);
    d.phase = Phase::Live(LIMIT);
    d.players[0].roster.a.hit(0, 999., SUN);
    d.step(&mut boards, art(), idle);
    d.phase = Phase::Finish(1, 0);
    d.step(&mut boards, art(), idle);
    assert_eq!(d.phase, Phase::Won(0));
    assert_eq!(d.team_kd(0), (2, 1));
    assert_eq!(d.team_kd(1), (1, 2));
    d.step(&mut boards, art(), heroes.map(Command::vote));
    assert_eq!(d.team_kd(0), (0, 0));
    assert_eq!(d.team_kd(1), (0, 0));
}

#[test]
fn arena_prediction_is_replaced_by_one_confirmed_credit() {
    let (mut d, boards) = Duel::new(art(), [Scorch, Colossus]).unwrap();
    d.phase = Phase::Live(LIMIT);
    d.players[1].roster.a.hit(0, 999., SUN);
    let mut m = sync::Match::from_contest(d, boards, 0);
    let peer = m.submit(Command::default()).unwrap();
    m.reconcile(art()).unwrap();
    assert_eq!(m.view.player_kd(1), (1, 0));
    assert_eq!(m.confirmed.player_kd(1), (0, 0));
    m.ingest(peer).unwrap();
    m.reconcile(art()).unwrap();
    assert_eq!(m.view.player_kd(1), (1, 0));
    assert_eq!(m.confirmed.player_kd(1), (1, 0));
    assert_eq!(m.confirmed.player_kd(0), (0, 1));
}

#[test]
fn arena_ffa_keeps_each_seat_separate_across_hero_changes() {
    let (mut d, mut boards) = Contest::new(art(), [Scorch, Colossus, Elder]).unwrap();
    d.phase = Phase::Live(LIMIT);
    d.players[2]
        .roster
        .a
        .hit(enemy_slot(2, 0, false).unwrap(), 999., SUN);
    d.step(&mut boards, art(), [Command::default(); 3]);
    d.switch_hero(2, StarBoy);
    assert_eq!(d.team_kd(2), (1, 0));
    assert_eq!(d.team_kd(1), (0, 0));
    assert_eq!(d.team_kd(0), (0, 1));
}

#[test]
fn twin_gates_aggregates_all_three_seats_on_each_side() {
    let heroes = [Scorch, StarBoy, Kumbaba, Abaraku, Elder, Colossus];
    let (mut d, mut boards) = Contest::new(art(), heroes).unwrap();
    d.set_siege();
    d.phase = Phase::Live(LIMIT);
    // Populate the extra hero slots before queuing secondary contacts.
    d.step(&mut boards, art(), [Command::default(); 6]);
    for (killer, victim) in [(0, 1), (2, 3), (4, 5), (5, 0)] {
        let slot = siege::Target::Hero(victim).slot();
        d.players[killer].roster.a.hit(slot, 999., SUN);
    }
    d.step(&mut boards, art(), [Command::default(); 6]);
    assert_eq!(d.team_kd(0), (3, 1));
    assert_eq!(d.team_kd(1), (1, 3));
    assert_eq!(d.player_kd(4), (1, 0));
    assert_eq!(d.player_kd(5), (1, 1));
    d.phase = Phase::Won(0);
    d.step(&mut boards, art(), heroes.map(Command::vote));
    assert_eq!(d.team_kd(0), (0, 0));
    assert_eq!(d.team_kd(1), (0, 0));
}
