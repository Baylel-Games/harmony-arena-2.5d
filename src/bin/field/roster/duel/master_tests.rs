//! Master Ghoul in the real match loop. These commands are identical to the
//! ones used by remote players, including the third enemy's fixed slot.
use super::*;
use crate::tests::art;
use kit_tests::{at, game, play};

#[test]
fn master_ghoul_match_paints_the_authored_effects_without_changing_simulation() {
    for (slot, frames, action, effect) in [
        (L, 19, 1, "fx-laser"),
        (B, 25, 3, "be-emerge"),
        (C, 22, 4, "fx-seal"),
        (Q, 8, 11, "gh-jump"),
        (E, 27, 12, "imp-run"),
        (R, 45, 9, "gh-echo"),
    ] {
        let (mut d, mut b) = game([Ghoul, Scorch], false, [O, [88., 0.]]);
        let target = d.players[1].position;
        play(&mut d, &mut b, 0, at(slot, target), frames);
        let signature = d.signature();
        let size = b.boards[0].objects.len();
        let visible = |sc: &Scene, id: &str| {
            let def = art().def(id).unwrap();
            sc.objects
                .iter()
                .filter(|o| o.def == def && o.opacity > 0.)
                .count()
        };
        let lights = d.players[0].roster.ghoul_lighting();
        assert_eq!(lights[1][0], action as f32);
        for _ in 0..2 {
            d.players[0].paint(&mut b.boards[0], art());
            let sc = &b.boards[0];
            assert_eq!(sc.objects.len(), size);
            assert!(visible(sc, "gh-flame") >= 6);
            assert!(visible(sc, effect) > 0, "missing {effect}");
            if slot == E {
                assert_eq!(visible(sc, "imp-run"), 14);
                assert_eq!(visible(sc, "gh-swarm"), 0);
            }
            assert_eq!(signature, d.signature());
        }
        play(&mut d, &mut b, 0, Command::default(), 255);
        d.players[0].paint(&mut b.boards[0], art());
        assert_eq!(visible(&b.boards[0], effect), 0, "stale {effect}");
    }
}

fn battle() -> (Contest<6>, Stages<6>) {
    game(
        [Ghoul, Elder, Scorch, Saya, Varek, StarBoy],
        true,
        [O, [88., -46.], [56., 4.], [88., 46.], [-60., 0.], [98., 0.]],
    )
}

#[test]
fn master_ghoul_rake_and_hunt_hit_all_three_opponents_but_never_allies() {
    let (mut d, mut b) = battle();
    let target = d.players[5].position;
    play(&mut d, &mut b, 0, at(C, target), 39);
    play(&mut d, &mut b, 0, at(L, target), 17);
    for f in &d.players {
        assert_eq!(f.roster.a.hp, f.roster.hero().hp());
    }
    play(&mut d, &mut b, 0, Command::default(), 2);
    for (i, p) in d.players.iter().enumerate() {
        let damage = match i {
            1 | 3 => 17.,
            5 => 22.,
            _ => 0.,
        };
        assert_eq!(p.roster.a.hp, p.roster.hero().hp() - damage, "seat {i}");
    }
    play(&mut d, &mut b, 0, Command::default(), 23);
    play(&mut d, &mut b, 0, at(L, target), 20);
    assert_eq!(d.players[5].roster.a.hp, StarBoy.hp() - 39.);
}

#[test]
fn master_ghoul_buffered_hunt_and_pounce_keep_the_original_target() {
    for spell in [C, Q] {
        let (mut d, mut b) = battle();
        let target = d.players[1].position;
        let other = d.players[3].position;
        play(&mut d, &mut b, 0, at(L, target), 32);
        play(&mut d, &mut b, 0, at(spell, target), 1);
        let away = Command::free_point(&Keys::default(), other);
        play(&mut d, &mut b, 0, away, 45);
        assert_eq!(d.players[0].roster.a.uses[spell], 1);
        if spell == Q {
            assert_eq!(d.control(1).slow, 0.70);
            assert_eq!(d.control(3).slow, 0.);
        } else {
            play(&mut d, &mut b, 0, at(L, target), 20);
            assert_eq!(d.players[1].roster.a.hp, Elder.hp() - 39.);
            assert_eq!(d.players[3].roster.a.hp, Saya.hp() - 34.);
        }
    }
}

#[test]
fn master_ghoul_wail_controls_the_enemy_team_and_releases_after_four_pulses() {
    let (mut d, mut b) = battle();
    let target = d.players[5].position;
    play(&mut d, &mut b, 0, at(R, target), 35);
    assert_eq!(d.control(5).stun, 0.);
    play(&mut d, &mut b, 0, Command::default(), 2);
    for i in 0..6 {
        assert_eq!(d.control(i).stun > 1.6, i % 2 == 1);
    }
    play(&mut d, &mut b, 0, Command::default(), 104);
    for (i, p) in d.players.iter().enumerate() {
        assert_eq!(d.control(i).stun, 0.);
        assert_eq!(
            p.roster.a.hp,
            p.roster.hero().hp() - if i % 2 == 1 { 16. } else { 0. }
        );
    }
}

#[test]
fn master_ghoul_guardian_has_a_real_enemy_slot_and_recall_preserves_hp() {
    let (mut d, mut b) = game([Ghoul, Scorch], false, [O, [340., 0.]]);
    let target = d.players[1].position;
    play(&mut d, &mut b, 0, at(B, target), 50);
    let slot = 2 + elder::SAPLING;
    let (p, fraction, _) = d.players[0].roster.summon(elder::SAPLING).unwrap();
    assert_eq!(fraction, 1.);
    assert_eq!(d.players[1].roster.a.foes[slot].p, p);
    d.players[1].roster.a.hit(slot, 51., ICE);
    play(&mut d, &mut b, 0, at(B, target), 54);
    assert_eq!(
        d.players[0].roster.summon(elder::SAPLING).unwrap().1,
        149. / 200.
    );
    d.players[1].roster.a.hit(slot, 100., ICE);
    play(&mut d, &mut b, 0, Command::default(), 2);
    assert_eq!(
        d.players[0].roster.summon(elder::SAPLING).unwrap().1,
        49. / 200.
    );
    d.players[1].roster.a.hit(slot, 49., ICE);
    play(&mut d, &mut b, 0, Command::default(), 2);
    assert_eq!(d.players[1].roster.a.foes[slot].p, ABSENT);
    assert!(d.players[0].roster.a.cd[B] > 11.9);
    play(&mut d, &mut b, 0, at(B, target), 32);
    assert!(d.players[0].roster.summon(elder::SAPLING).is_none());
    assert_eq!(d.players[0].roster.a.uses[B], 2);
}

#[test]
fn master_ghoul_swarm_pierces_a_pack_and_ticks_once_per_rank_pair() {
    let (mut d, mut b) = game(
        [Ghoul, Elder, Scorch, Saya, Varek, StarBoy],
        true,
        [
            O,
            [95., -95.],
            [80., 0.],
            [250., -95.],
            [-60., 0.],
            [145., 92.],
        ],
    );
    let target = add(d.players[0].position, [200., 0.]);
    play(&mut d, &mut b, 0, at(E, target), 25);
    assert_eq!(d.players[1].roster.a.hp, Elder.hp() - 20.);
    assert_eq!(d.players[3].roster.a.hp, Saya.hp());
    assert_eq!(d.players[0].roster.a.z, 0.);
    let mut replay = d.clone();
    play(&mut d, &mut b, 0, Command::default(), 30);
    assert_eq!(d.players[1].roster.a.hp, Elder.hp() - 22.);
    assert_eq!(d.players[3].roster.a.hp, Saya.hp() - 20.);
    play(&mut d, &mut b, 0, Command::default(), 109);
    play(&mut replay, &mut b, 0, Command::default(), 139);
    assert_eq!(d.signature(), replay.signature());
    for (i, p) in d.players.iter().enumerate() {
        let damage = if i % 2 == 1 { 26. } else { 0. };
        assert_eq!(p.roster.a.hp, p.roster.hero().hp() - damage, "seat {i}");
    }
}

#[test]
fn master_ghoul_swarm_ignores_enemies_behind_and_outside_the_wave() {
    for point in [[-65., 0.], [195., 165.], [505., 0.]] {
        let (mut d, mut b) = game([Ghoul, Scorch], false, [O, point]);
        let target = add(d.players[0].position, [150., 0.]);
        play(&mut d, &mut b, 0, at(E, target), 112);
        assert_eq!(d.players[1].roster.a.hp, Scorch.hp(), "{point:?}");
    }
}

#[test]
fn master_ghoul_frostbone_closes_to_ranged_distance_at_a_run() {
    let (mut d, mut b) = game([Ghoul, Scorch], false, [O, [405., 0.]]);
    let target = d.players[1].position;
    play(&mut d, &mut b, 0, at(B, target), 62);
    let at = |d: &Contest<2>| d.players[0].roster.summon(elder::SAPLING).unwrap().0;
    let before = at(&d);
    play(&mut d, &mut b, 0, Command::default(), 16);
    assert!(dist(before, at(&d)) > 56.);
    play(&mut d, &mut b, 0, Command::default(), 18);
    assert!((310. ..=320.).contains(&dist(at(&d), target)));
}

#[test]
fn master_ghoul_frostbone_fires_a_traveling_bolt_and_replays_impact() {
    let (mut d, mut b) = game([Ghoul, Scorch], false, [O, [270., 0.]]);
    let target = d.players[1].position;
    play(&mut d, &mut b, 0, at(B, target), 103);
    let pos = d.players[0].roster.summon(elder::SAPLING).unwrap().0;
    assert!(dist(pos, target) > 250.);
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp());
    let mut replay = d.clone();
    play(&mut d, &mut b, 0, Command::default(), 27);
    play(&mut replay, &mut b, 0, Command::default(), 27);
    assert_eq!(d.signature(), replay.signature());
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 12.);
}

#[test]
fn master_ghoul_wail_hits_out_to_the_new_edge() {
    for (range, hits) in [(315., true), (330., false)] {
        let (mut d, mut b) = game([Ghoul, Scorch], false, [O, [range, 0.]]);
        let target = d.players[1].position;
        play(&mut d, &mut b, 0, at(R, target), 40);
        assert_eq!(d.control(1).stun > 1.5, hits);
        assert_eq!(
            d.players[1].roster.a.hp,
            Scorch.hp() - if hits { 4. } else { 0. }
        );
    }
}

#[test]
fn master_ghoul_pounce_needs_a_valid_target_before_spending_cooldown() {
    for (range, miss) in [(390., O), (200., [0., 130.])] {
        let (mut d, mut b) = game([Ghoul, Scorch], false, [O, [range, 0.]]);
        let target = add(d.players[1].position, miss);
        play(&mut d, &mut b, 0, at(Q, target), 20);
        assert_eq!(d.players[0].roster.a.uses[Q], 0);
        assert!(d.players[0].roster.a.ready(Q));
        assert_eq!(d.players[1].roster.a.hp, Scorch.hp());
    }
}

#[test]
fn master_ghoul_pounce_shadow_and_double_jump_use_the_match_clock() {
    let (mut d, mut b) = game([Ghoul, Ghoul], false, [O, [290., 0.]]);
    let p = d.players[0].position;
    let target = d.players[1].position;
    play(&mut d, &mut b, 0, at(Q, target), 8);
    assert!(d.players[0].roster.a.z > 40.);
    assert_eq!(d.control(1).slow, 0.);
    play(&mut d, &mut b, 0, Command::default(), 6);
    assert_eq!(d.players[0].roster.a.z, 0.);
    assert!(dist(d.players[0].position, target) < 60.);
    assert_eq!(d.control(1).slow, 0.70);
    assert!(d.control(1).chill > 1.98);
    assert_eq!(d.players[1].roster.a.hp, Ghoul.hp() - 17.);
    play(&mut d, &mut b, 0, Command::default(), 118);
    assert!(d.control(1).chill > 0.);
    play(&mut d, &mut b, 0, Command::default(), 3);
    assert_eq!(d.control(1).chill, 0.);
    play(&mut d, &mut b, 0, at(SHIFT, target), 18);
    assert!(d.players[0].roster.a.immune);
    play(&mut d, &mut b, 1, at(L, p), 22);
    assert_eq!(d.players[0].roster.a.hp, Ghoul.hp());
    play(&mut d, &mut b, 0, Command::default(), 55);
    assert!(!d.players[0].roster.a.immune);
    for _ in 0..3 {
        play(&mut d, &mut b, 0, at(JUMP, target), 12);
    }
    assert_eq!(d.players[0].roster.a.uses[JUMP], 2);
    assert!(d.players[0].roster.a.z > 70.);
    play(&mut d, &mut b, 0, Command::default(), 68);
    assert_eq!(d.players[0].roster.a.z, 0.);
}
