use super::*;
use crate::roster::duel::kit_tests::{at as cast, game, play};

fn crowd() -> (Contest<6>, Stages<6>) {
    let (mut d, boards) = game(
        [Boran, Scorch, Saya, Varek, Bekonto, Colossus],
        true,
        [
            O,
            [125., 0.],
            [-110., -40.],
            [101., 65.],
            [-100., 45.],
            [94., -63.],
        ],
    );
    let origin = d.players[0].position;
    let m = d.siege.as_mut().unwrap();
    m.units[TROOPS + 7] = Unit {
        team: 1,
        lane: 0,
        file: 1,
        hp: MAX_SWORD_HP,
        p: add(origin, [65., -30.]),
        held: 100,
        ..Default::default()
    };
    m.wild[0].p = add(origin, [59., 35.]);
    m.wild[0].held = 100;
    (d, boards)
}

#[test]
fn boran_sweeps_all_three_enemy_seats_troops_and_monsters_but_not_teammates() {
    let (start, mut boards) = crowd();
    let goal = start.players[1].position;
    let wild_hp = start.siege.as_ref().unwrap().wild[0].hp;
    // Both the neutral and the last two heroes use indices above 31.
    for (skill, frames) in [(L, 19), (B, 41), (C, 47), (R, 42), (SHIFT, 36)] {
        let mut d = start.clone();
        play(&mut d, &mut boards, 0, cast(skill, goal), frames);
        let foes = &d.players[0].roster.a.foes;
        for id in [1, 3, 5] {
            let f = &d.players[id].roster;
            assert!(f.a.hp < f.hero().hp(), "skill {skill}, seat {id}");
            assert_eq!(
                foes[Target::Hero(id).slot()].hit_count,
                1,
                "skill {skill}, seat {id}"
            );
        }
        for id in [2, 4] {
            let f = &d.players[id].roster;
            assert_eq!(f.a.hp, f.hero().hp(), "skill {skill}, ally {id}");
        }
        let m = d.siege.as_ref().unwrap();
        assert!(
            m.units[TROOPS + 7].hp < MAX_SWORD_HP,
            "skill {skill} against soldier"
        );
        assert!(m.wild[0].hp < wild_hp, "skill {skill} against neutral");
    }
}

#[test]
fn war_cry_counts_only_three_enemy_heroes_in_a_mixed_wave() {
    let (mut d, mut boards) = crowd();
    play(&mut d, &mut boards, 0, cast(Q, HOME), 1);
    assert_eq!(d.players[0].roster.a.shield, 30. + 3. * 15.);
}

#[test]
fn primal_grab_reaches_the_last_hero_slot_through_a_lane_unit() {
    let (mut d, mut boards) = crowd();
    let goal = d.players[5].position;
    play(&mut d, &mut boards, 0, cast(E, goal), 24);
    assert!(d.captured(5));
    assert!(!d.captured(1) && !d.captured(3));
    assert_eq!(d.siege.as_ref().unwrap().units[TROOPS + 7].hp, MAX_SWORD_HP);
}

#[test]
fn primal_fists_respect_tower_vulnerability() {
    for tier in [0, 1] {
        let (mut d, mut boards) = full_kits([Boran, Scorch]);
        let id = post_id(1, 0, tier);
        let before = d.siege.as_ref().unwrap().posts[id];
        d.stage([add(before.p, [-105., 0.]), base(1)]);
        play(&mut d, &mut boards, 0, cast(L, before.p), 19);
        let after = d.siege.as_ref().unwrap().posts[id];
        assert_eq!(after.hp < before.hp, tier == 0);
        assert_eq!(
            d.players[0].roster.a.foes[Target::Post(id).slot()].hit_count,
            1
        );
    }
}
