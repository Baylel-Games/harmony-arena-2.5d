//! Both bells and the eventual ground hit use the normal two-substep resolver.
use super::*;
use crate::roster::duel::kit_tests::{at, game, play};

const STRIKE_FRAME: usize = varek::BELL_STRIKE as usize;

fn bell(f: &Field) -> &varek::Chime {
    f.roster.varek.bell.as_ref().unwrap()
}

fn pillar(f: &mut Field, at: V) {
    let mut walls = f.roster.a.walls.colliders.clone();
    walls.push(Collider::new(Solid::Round(12.), at, 0., 1., HEIGHT, 42));
    f.roster.a.walls = World::new(walls);
}

#[test]
fn varek_bell_sweeps_a_fixed_480_semicircle_with_a_35_second_cooldown() {
    for (delta, hit) in [
        ([480., 0.], true),
        ([481., 0.], false),
        ([0., -153.], true),
        ([-1., 153.], false),
    ] {
        let (mut d, mut b) = game([Varek, Scorch], false, [O, delta]);
        let aim = add(HOME, [65., 0.]);
        play(&mut d, &mut b, 0, at(R, aim), 1);
        let c = d.players[0].roster.varek.cast.unwrap();
        assert_eq!(c.kind, varek::Move::Bell);
        assert_eq!(c.goal, add(HOME, [480., 0.]));
        play(&mut d, &mut b, 0, at(R, add(HOME, [-200., 0.])).hold(), 28);
        assert_eq!(d.players[1].roster.a.hp, Scorch.hp());
        assert!(d.players[0].roster.varek.bell.is_none());
        play(&mut d, &mut b, 0, Command::default(), 1);
        let actor = &d.players[0];
        assert_eq!(bell(actor).f, 30.);
        assert_eq!(bell(actor).marks.len(), hit as usize);
        assert_eq!(actor.roster.varek.cast.unwrap().hit, hit);
        assert_eq!(actor.roster.a.total[R], 35.);
        assert_eq!(
            d.players[1].roster.a.hp,
            Scorch.hp() - if hit { 20. } else { 0. }
        );
        play(&mut d, &mut b, 0, at(R, aim), 30);
        assert!(d.players[0].roster.varek.cast.is_none());
        play(&mut d, &mut b, 0, at(R, aim), 70);
        assert_eq!(d.players[0].roster.a.uses[R], 1);
        assert!(d.players[0].roster.varek.bell.is_none());
        assert_eq!(
            d.players[1].roster.a.hp,
            Scorch.hp() - if hit { 75. } else { 0. }
        );
    }
}

#[test]
fn varek_bell_keeps_its_pressed_direction_when_buffered_behind_a_lash() {
    let (mut d, mut b) = game([Varek, Scorch], false, [[-205., 0.], O]);
    let behind = add(d.players[0].position, [-120., 0.]);
    play(&mut d, &mut b, 0, at(L, HOME), 20);
    play(&mut d, &mut b, 0, at(R, behind), 1);
    assert_eq!(d.players[0].roster.a.uses[R], 0);
    play(&mut d, &mut b, 0, at(R, HOME).hold(), 6);
    let c = d.players[0].roster.varek.cast.unwrap();
    assert_eq!(c.kind, varek::Move::Bell);
    assert!(c.axis[0] < -0.99);
    play(&mut d, &mut b, 0, at(R, HOME).hold(), 29);
    assert!(bell(&d.players[0]).marks.is_empty());
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 14.);
}

#[test]
fn varek_bell_tracks_until_the_second_chime_then_allows_a_last_moment_escape() {
    for siege in [false, true] {
        let (mut d, mut b) = game([Varek, Scorch], siege, [[-252., 0.], O]);
        let [caster, victim] = d.players.each_ref().map(|f| f.position);
        play(&mut d, &mut b, 0, at(R, victim), 40);
        let lock = add(victim, [0., 95.]);
        d.stage([caster, lock]);
        play(&mut d, &mut b, 0, at(SHIFT, add(caster, [-210., 0.])), 25);
        let actor = &d.players[0];
        assert_eq!(actor.roster.a.uses[SHIFT], 1);
        assert_eq!(bell(actor).f, 65.);
        assert_eq!(bell(actor).marks[0].target, Some(0));
        assert_eq!(bell(actor).marks[0].p, lock);
        play(&mut d, &mut b, 0, Command::default(), 1);
        assert_eq!(bell(&d.players[0]).f, 66.);
        assert_eq!(bell(&d.players[0]).marks[0].target, None);
        let moved = d.players[0].position;
        for (gap, amount) in [(78., 75.), (79., 20.)] {
            let mut state = d.clone();
            state.stage([moved, add(lock, [gap, 0.])]);
            // Judgment lands exactly 21 frames (0.35 seconds) after the lock.
            play(&mut state, &mut b, 0, Command::default(), 20);
            assert_eq!(bell(&state.players[0]).f, 86.);
            assert_eq!(bell(&state.players[0]).marks[0].p, lock);
            assert_eq!(state.players[1].roster.a.hp, Scorch.hp() - 20.);
            let mut replay = state.clone();
            for round in [&mut state, &mut replay] {
                play(round, &mut b, 0, Command::default(), 1);
                assert_eq!(round.players[1].roster.a.hp, Scorch.hp() - amount);
                assert_eq!(bell(&round.players[0]).f, 87.);
            }
            assert_eq!(state.signature(), replay.signature());
        }
    }
}

#[test]
fn varek_bell_overlap_hits_each_enemy_once_and_spares_the_ally() {
    let (mut d, mut b) = game(
        [Varek, Scorch, Saya, Elder],
        true,
        [[-244., 0.], [0., -32.], O, [0., 32.]],
    );
    let center = d.players[2].position;
    play(&mut d, &mut b, 0, at(R, center), 30);
    assert_eq!(bell(&d.players[0]).marks.len(), 2);
    play(&mut d, &mut b, 0, Command::default(), 90);
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 75.);
    assert_eq!(d.players[2].roster.a.hp, Saya.hp());
    assert_eq!(d.players[3].roster.a.hp, Elder.hp() - 75.);
}

#[test]
fn varek_bell_hits_new_arrivals_and_checks_cover_from_the_locked_seal() {
    let (mut d, mut b) = game([Varek, Scorch, Saya], false, [[-245., 0.], O, [-342., 0.]]);
    let start = d.players[0].position;
    let mut screened = d.clone();
    pillar(&mut screened.players[0], add(start, [110., 0.]));
    play(&mut screened, &mut b, 0, at(R, HOME), STRIKE_FRAME);
    assert!(bell(&screened.players[0]).marks.is_empty());
    assert_eq!(screened.players[1].roster.a.hp, Scorch.hp());
    play(&mut d, &mut b, 0, at(R, HOME), 66);
    assert_eq!(bell(&d.players[0]).marks.len(), 1);
    d.stage([start, add(HOME, [121., 0.]), add(HOME, [72., 0.])]);
    for (wall, damage) in [([-105., 0.], 55.), ([36., 0.], 0.)] {
        let mut state = d.clone();
        pillar(&mut state.players[0], add(HOME, wall));
        play(&mut state, &mut b, 0, Command::default(), STRIKE_FRAME - 66);
        assert_eq!(state.players[1].roster.a.hp, Scorch.hp() - 20.);
        assert_eq!(state.players[2].roster.a.hp, Saya.hp() - damage);
    }
}

#[test]
fn varek_bell_works_midair_and_allows_movement_stake_whipnado_or_pursuit_from_frame_40() {
    let (mut d, mut b) = game([Varek, Scorch], false, [[-246., 0.], O]);
    let mut airborne = d.clone();
    play(&mut airborne, &mut b, 0, at(JUMP, HOME), 4);
    play(&mut airborne, &mut b, 0, at(R, HOME), 30);
    assert_eq!(airborne.players[0].roster.a.uses[R], 1);
    assert!(airborne.players[0].roster.a.z > 0.);
    assert_eq!(airborne.players[1].roster.a.hp, Scorch.hp() - 20.);
    play(
        &mut airborne,
        &mut b,
        0,
        Command::default(),
        STRIKE_FRAME - 30,
    );
    assert_eq!(airborne.players[0].roster.a.z, 0.);
    assert_eq!(airborne.players[1].roster.a.hp, Scorch.hp() - 75.);
    play(&mut d, &mut b, 0, at(R, HOME), 39);
    let mut keys = Keys::default();
    keys.mv = [0., 1.];
    let start = d.players[0].position;
    play(&mut d, &mut b, 0, Command::free_point(&keys, HOME), 1);
    assert_eq!(d.players[0].position, start);
    assert_eq!(d.players[0].roster.varek.cast.unwrap().f, 40.);
    for slot in [C, B, SHIFT] {
        let mut state = d.clone();
        play(&mut state, &mut b, 0, at(slot, HOME), 1);
        assert_eq!(state.players[0].roster.a.uses[slot], 1);
        assert_eq!(bell(&state.players[0]).f, 41.);
    }
    play(&mut d, &mut b, 0, Command::free_point(&keys, HOME), 4);
    assert!(dist(start, d.players[0].position) > 2.);
    assert!(d.players[0].roster.varek.cast.is_none());
    play(&mut d, &mut b, 0, Command::default(), STRIKE_FRAME - 44);
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 75.);
}

#[test]
fn varek_bell_strikes_on_time_during_whipnado() {
    let (mut d, mut b) = game([Varek, Scorch], false, [[-150., 0.], O]);
    play(&mut d, &mut b, 0, at(R, HOME), 40);
    play(&mut d, &mut b, 0, at(B, HOME), 46);
    // Two spin hits have landed since the first toll, at frames 55 and 85.
    let before_judgment = Scorch.hp() - 20. - 2. * 11.;
    assert!((d.players[1].roster.a.hp - before_judgment).abs() < 0.0001);
    play(&mut d, &mut b, 0, Command::default(), 1);
    assert!((d.players[1].roster.a.hp - (before_judgment - 55.)).abs() < 0.0001);
}

#[test]
fn varek_bell_stun_stops_the_windup_but_not_an_already_released_mark() {
    for (tick, damage) in [(28, 0.), (30, 75.)] {
        let (mut d, mut b) = game([Varek, Scorch], false, [[-257., 0.], O]);
        play(&mut d, &mut b, 0, at(R, HOME), tick);
        d.players[1].roster.a.foes[0].stun = 0.35;
        play(&mut d, &mut b, 0, Command::default(), STRIKE_FRAME - tick);
        assert!(d.players[0].roster.varek.cast.is_none());
        assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - damage);
        assert!(!d.players[0].roster.a.ready(R));
    }
}

#[test]
fn varek_bell_ignores_projectile_guard_but_respects_phase_and_saya_parry() {
    for hero in [Abaraku, Saya, Kumbaba] {
        let (mut d, mut b) = game([Varek, hero, Scorch], false, [[-285., 0.], O, [0., 140.]]);
        let caster = d.players[0].position;
        play(&mut d, &mut b, 0, at(R, HOME), 18);
        let mut keys = Keys::default();
        keys.hero.jump = hero == Abaraku;
        keys.hero.space_held = hero == Abaraku;
        keys.skills[1] = hero == Saya;
        keys.skills[2] = hero == Kumbaba;
        keys.hero.guard_held = hero == Kumbaba;
        play(&mut d, &mut b, 1, Command::free_point(&keys, caster), 12);
        if hero == Kumbaba {
            assert_eq!(d.players[1].roster.a.hp, Kumbaba.hp() - 20.);
            assert_eq!(bell(&d.players[0]).marks.len(), 2);
        } else {
            assert_eq!(d.players[1].roster.a.hp, hero.hp(), "{hero:?}");
            assert_eq!(bell(&d.players[0]).marks.len(), 1);
            assert_eq!(bell(&d.players[0]).marks[0].target, Some(1));
        }
        match hero {
            Abaraku => assert!(d.players[1].roster.a.immune),
            Saya => assert_eq!(d.players[1].roster.swallow.parries, 1),
            Kumbaba => assert_eq!(d.players[0].roster.a.hp, Varek.hp()),
            _ => unreachable!(),
        }
        play(&mut d, &mut b, 0, Command::default(), STRIKE_FRAME - 30);
        assert_eq!(d.players[2].roster.a.hp, Scorch.hp() - 75.);
    }
}

#[test]
fn varek_bell_late_parry_and_ice_wall_resolve_at_the_actual_hit() {
    for hero in [Saya, Colossus] {
        let (mut d, mut b) = game([Varek, hero], false, [[-275., 0.], O]);
        let caster = d.players[0].position;
        let delay = STRIKE_FRAME - if hero == Saya { 7 } else { 45 };
        play(&mut d, &mut b, 0, at(R, HOME), delay);
        let defend = at(if hero == Saya { E } else { Q }, caster);
        play(&mut d, &mut b, 1, defend, STRIKE_FRAME - delay);
        if hero == Saya {
            assert_eq!(d.players[1].roster.swallow.parries, 1);
            assert_eq!(d.players[1].roster.a.hp, Saya.hp() - 20.);
        } else {
            // The wall now faces Varek, but the seal was under the target.
            let a = &d.players[1].roster.a;
            assert!(a.ice_wall.intercept(caster, a.p).is_some());
            assert_eq!(a.hp, Colossus.hp() - 75.);
        }
    }
}

#[test]
fn varek_bell_checks_elder_branches_on_the_sweep_and_from_the_fixed_mark() {
    let (mut d, mut b) = game([Elder, Varek], false, [[-130., 0.], [130., 0.]]);
    let caster = d.players[1].position;
    play(&mut d, &mut b, 0, at(B, caster), 74);
    let trunk = d.players[0].roster.grove.obstacles().next().unwrap().pos;
    let behind = add(trunk, [-34., 0.]);
    let front = add(trunk, [34., 0.]);
    let hand = add(trunk, [144., 0.]);
    let mut blocked = d.clone();
    blocked.stage([behind, hand]);
    play(&mut blocked, &mut b, 1, at(R, behind), 30);
    assert_eq!(blocked.players[0].roster.a.hp, Elder.hp());
    assert!(bell(&blocked.players[1]).marks.is_empty());
    d.stage([front, hand]);
    play(&mut d, &mut b, 1, at(R, front), 66);
    assert_eq!(bell(&d.players[1]).marks[0].p, front);
    // Both heroes are now behind the branch. Only the seal is across it.
    d.stage([behind, add(trunk, [-160., 0.])]);
    play(&mut d, &mut b, 0, Command::default(), STRIKE_FRAME - 66);
    assert!(d.players[1].roster.a.branch_cover(front, behind));
    assert_eq!(d.players[0].roster.a.hp, Elder.hp() - 20.);
}

#[test]
fn varek_bell_does_not_transfer_an_unlocked_mark_to_a_recycled_slot() {
    let (mut d, mut b) = game([Varek, Scorch, Saya], false, [[-255., 0.], O, [-380., 0.]]);
    d.players[1].roster.a.hp = 10.;
    play(&mut d, &mut b, 0, at(R, HOME), 31);
    assert_eq!(d.players[1].roster.a.hp, 0.);
    assert!(bell(&d.players[0]).marks.is_empty());
    let start = d.players[0].position;
    d.stage([start, add(HOME, [144., 0.]), HOME]);
    play(&mut d, &mut b, 0, Command::default(), STRIKE_FRAME - 31);
    assert_eq!(d.players[2].roster.a.hp, Saya.hp());
}

#[test]
fn varek_bell_mirror_and_live_swap_preserve_only_the_surviving_caster() {
    let (mut d, mut b) = game([Varek; 2], false, [[-274., 0.], O]);
    let caster = d.players[0].position;
    d.step(&mut b, crate::tests::art(), [at(R, HOME), at(R, caster)]);
    play(&mut d, &mut b, 0, Command::default(), 35);
    for f in &d.players {
        assert_eq!(bell(f).marks.len(), 1);
        assert_eq!(f.roster.a.hp, Varek.hp() - 20.);
    }
    let mut swapped = d.clone();
    let mut k = Keys::default();
    k.hero.choose = Saya as u8 + 1;
    play(&mut swapped, &mut b, 0, Command::free_point(&k, HOME), 1);
    assert_eq!(swapped.players[0].roster.hero(), Saya);
    assert!(swapped.players[0].roster.varek.bell.is_none());
    let hp = swapped.players[0].roster.a.hp;
    play(&mut swapped, &mut b, 0, Command::default(), STRIKE_FRAME - 37);
    assert_eq!(swapped.players[0].roster.a.hp, hp - 55.);
    assert_eq!(swapped.players[1].roster.a.hp, Varek.hp() - 20.);
    play(&mut d, &mut b, 0, Command::default(), STRIKE_FRAME - 36);
    for f in &d.players {
        assert_eq!(f.roster.a.hp, Varek.hp() - 75.);
    }
}

#[test]
fn varek_bell_practice_counts_one_sweep_and_one_judgment_per_dummy() {
    let (mut scene, mut f) = crate::tests::start();
    let art = crate::tests::art();
    f.select(&mut scene, art, Varek, true);
    let at = add(f.position, [236., 0.]);
    f.roster.a.foes[0].p = at;
    f.roster.a.foes[1].p = add(at, [0., 52.]);
    f.combat.target = Some(0);
    for frame in 0..100 {
        let mut keys = Keys::default();
        keys.secondary = frame == 0;
        f.update(&mut scene, art, &keys, 0., 1. / 60.);
    }
    assert_eq!(f.roster.a.uses[R], 1);
    for target in &f.roster.a.foes[..2] {
        assert_eq!(target.hit_count, 2);
        assert_eq!(target.damage, 75.);
    }
}

#[test]
fn varek_bell_killing_a_minion_drops_its_mark_before_the_slot_is_reused() {
    let (mut d, mut b) = game([Varek, Scorch], true, [[-252., 0.], [450., 0.]]);
    let p = add(d.players[0].position, [274., 0.]);
    let id = siege::TROOPS * 2 - 1;
    let u = &mut d.siege.as_mut().unwrap().units[id];
    u.team = 1;
    u.hp = 8.;
    u.p = p;
    play(&mut d, &mut b, 0, at(R, p), 31);
    assert!(d.siege.as_ref().unwrap().units[id].hp <= 0.);
    assert!(bell(&d.players[0]).marks.is_empty());
    let u = &mut d.siege.as_mut().unwrap().units[id];
    u.hp = u.max();
    u.p = p;
    play(&mut d, &mut b, 0, Command::default(), STRIKE_FRAME - 31);
    let replacement = d.siege.as_ref().unwrap().units[id];
    assert_eq!(replacement.hp, replacement.max());
    assert!(bell(&d.players[0]).marks.is_empty());
}

#[test]
fn varek_bell_dies_with_the_caster_in_a_live_three_player_round() {
    let (mut d, mut b) = game([Varek, Varek, Scorch], false, [[-251., 0.], O, [0., 115.]]);
    d.players[0].roster.a.hp = 10.;
    let caster = d.players[0].position;
    play(&mut d, &mut b, 0, at(R, HOME), 35);
    assert_eq!(bell(&d.players[0]).marks.len(), 2);
    play(&mut d, &mut b, 1, at(Q, caster), STRIKE_FRAME - 35);
    assert_eq!(d.players[0].roster.a.hp, 0.);
    assert!(d.players[0].roster.varek.bell.is_none());
    assert_eq!(d.players[1].roster.a.hp, Varek.hp() - 20.);
    assert_eq!(d.players[2].roster.a.hp, Scorch.hp() - 20.);
}
