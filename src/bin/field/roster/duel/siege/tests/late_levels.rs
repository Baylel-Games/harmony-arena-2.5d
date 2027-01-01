//! Twin Gates stat growth before and after the seventh skill point.
use super::*;
use crate::roster::duel::kit_tests::{at as cast, game, play};

fn level_seven_game<const N: usize>(heroes: [Hero; N], pos: [V; N]) -> (Contest<N>, Stages<N>) {
    let (mut d, boards) = game(heroes, true, pos);
    d.siege.as_mut().unwrap().progress.fill(Progress::complete());
    (d, boards)
}

fn level_seven_duel(heroes: [Hero; 2]) -> (Duel, Boards) {
    let (mut d, boards) = match_with(heroes);
    d.siege.as_mut().unwrap().progress.fill(Progress::complete());
    (d, boards)
}

fn near(got: f32, expected: f32) {
    assert!((got - expected).abs() < 0.01, "{got} vs {expected}");
}

#[test]
fn early_level_adds_stats_and_a_skill_point_without_healing_missing_health() {
    let (mut d, mut boards) = match_with([Scorch, Bekonto]);
    d.stage([at(-100., ROAD), at(100., ROAD)]);
    d.players[0].roster.a.hp *= 0.5;
    let map = d.siege.as_mut().unwrap();
    map.progress[0].gain(0, 89);
    map.time = 29;
    d.step(&mut boards, art(), [Command::default(); 2]);
    let p = d.siege.as_ref().unwrap().progress[0];
    assert_eq!((p.level(), p.points()), (2, 2));
    let a = &mut d.players[0].roster.a;
    near(a.max_hp(), Scorch.hp() * 1.05);
    near(a.hp, a.max_hp() * 0.5);
    a.hit(0, 20., SUN);
    d.step(&mut boards, art(), [Command::default(); 2]);
    near(Bekonto.hp() - d.players[1].roster.a.hp, 21.);
}

#[test]
fn primary_damage_and_max_health_scale_for_every_hero() {
    for hero in HEROES {
        let (mut base, mut boards) = game([hero, Scorch], true, [[-58., 0.], O]);
        let mut leveled = base.clone();
        leveled.siege.as_mut().unwrap().progress[0] = Progress::complete();
        leveled.siege.as_mut().unwrap().progress[0].gain(0, 660);
        for frame in 0..120 {
            let cmd = attack(base.players[0].position, base.players[1].position, frame);
            for d in [&mut base, &mut leveled] {
                d.step(&mut boards, art(), [cmd, Command::default()]);
            }
            if base.players[1].roster.a.hp < Scorch.hp() {
                break;
            }
        }
        let first = Scorch.hp() - base.players[1].roster.a.hp;
        assert!(first > 0., "{hero:?} missed");
        near(Scorch.hp() - leveled.players[1].roster.a.hp, first * 1.55);
        near(leveled.players[0].roster.a.max_hp(), hero.hp() * 1.55);
        near(leveled.players[0].roster.a.hp, hero.hp() * 1.55);
        assert_eq!(leveled.players[1].roster.a.max_hp(), Scorch.hp());
    }
}

#[test]
fn abilities_burn_ticks_and_replayed_commands_use_one_personal_bonus() {
    let (mut d, mut boards) = level_seven_game([Scorch, Bekonto], [[-182., 0.], O]);
    d.siege.as_mut().unwrap().progress[0].gain(0, 330);
    let goal = d.players[1].position;
    play(&mut d, &mut boards, 0, cast(Q, goal), 1);
    let mut replay = d.clone();
    for run in [&mut d, &mut replay] {
        play(run, &mut boards, 0, Command::default(), 264);
        assert_eq!(run.players[0].combat.skills.landed, 4);
        near(
            Bekonto.hp() * 1.30 - run.players[1].roster.a.hp,
            (44. + 12.) * 1.425,
        );
    }
    assert_eq!(d.signature(), replay.signature());
}

#[test]
fn grants_and_partially_spent_shields_scale_without_refilling() {
    for (hero, key, amount) in [
        (Boran, Q, 45.),
        (Varek, C, 45.),
        (Abaraku, Q, 30.),
        (Colossus, E, 45.),
    ] {
        let (mut d, mut boards) = level_seven_game([hero, Scorch], [[-170., 0.], O]);
        d.siege.as_mut().unwrap().progress[0].gain(0, 330);
        let goal = d.players[1].position;
        play(&mut d, &mut boards, 0, cast(key, goal), 28);
        let a = &mut d.players[0].roster.a;
        near(a.total_shield(), amount * 1.425);
        a.absorb(amount * 1.425 * 0.5);
        d.siege.as_mut().unwrap().progress[0].gain(28, 330);
        play(&mut d, &mut boards, 0, Command::default(), 8);
        let kit = &d.players[0].roster;
        near(kit.a.total_shield(), amount * 1.55 * 0.5);
        near(kit.shield_fraction(), 0.5);
    }
}

#[test]
fn late_levels_preserve_health_on_swaps_death_respawn_and_reset_on_rematch() {
    let (mut d, mut boards) = level_seven_game([Scorch, Colossus], [[-200., 0.], O]);
    d.players[0].roster.a.hp *= 0.5;
    let m = d.siege.as_mut().unwrap();
    m.progress[0].gain(0, 329);
    m.time = 29;
    let idle = [Command::default(); 2];
    d.step(&mut boards, art(), idle);
    near(d.players[0].roster.a.hp, Scorch.hp() * 0.5 * 1.425);
    d.switch_hero(0, Elder);
    near(d.players[0].roster.a.hp, Elder.hp() * 0.5 * 1.425);
    d.players[0].roster.a.hp = 0.;
    d.step(&mut boards, art(), idle);
    d.siege.as_mut().unwrap().progress[0].gain(31, 330);
    d.switch_hero(0, Ghoul);
    d.step(&mut boards, art(), idle);
    assert_eq!(d.players[0].roster.a.hp, 0.);
    assert!(d.siege.as_ref().unwrap().down(0));
    d.siege.as_mut().unwrap().respawn[0] = 1;
    d.step(&mut boards, art(), idle);
    near(d.players[0].roster.a.hp, Ghoul.hp() * 1.55);
    d.phase = Phase::Won(0);
    d.step(
        &mut boards,
        art(),
        [Command::vote(Ghoul), Command::vote(Colossus)],
    );
    assert_eq!(d.players[0].roster.a.hp, Ghoul.hp());
    assert_eq!(d.siege.as_ref().unwrap().progress[0], Progress::default());
}

#[test]
fn heals_use_each_recipients_new_max_once_and_clamp_at_full() {
    let (mut d, mut boards) = level_seven_duel([Elder, Scorch]);
    d.siege.as_mut().unwrap().progress[0].gain(0, 660);
    d.players[0].roster.a.hp *= 0.5;
    d.step(&mut boards, art(), [Command::default(); 2]);
    let max = Elder.hp() * 1.55;
    near(d.players[0].roster.a.hp, max * 0.51);
    let station = d.siege.as_ref().unwrap().fountains[0].p;
    d.stage([station, base(1)]);
    let m = d.siege.as_mut().unwrap();
    m.drink(0, &d.players[0]);
    for _ in 0..FOUNTAIN_HOT {
        m.tick_fountains(&mut d.players);
    }
    near(d.players[0].roster.a.hp, max * 0.91);
    m.regen[0] = globes::REGEN;
    for _ in 0..globes::REGEN / 2 {
        m.collect_globes(&mut d.players);
    }
    near(
        d.players[0].roster.a.hp,
        max * (0.91 + globes::FRACTION / 2.),
    );
    for _ in 0..globes::REGEN / 2 {
        m.collect_globes(&mut d.players);
    }
    near(d.players[0].roster.a.hp, max);
}

#[test]
fn one_attack_hits_each_map_target_with_the_same_level_bonus() {
    let (mut d, mut boards) = level_seven_duel([Scorch, Colossus]);
    let m = d.siege.as_mut().unwrap();
    m.progress[0].gain(0, 660);
    m.spawn(0);
    d.step(&mut boards, art(), [Command::default(); 2]);
    let tower = post_id(1, 0, 0);
    let targets = [
        Target::Post(tower),
        Target::Fountain(WELLS),
        Target::Unit(TROOPS),
        Target::Wild(0),
    ];
    for target in targets {
        d.players[0].roster.a.hit(target.slot(), 20., SUN);
    }
    d.step(&mut boards, art(), [Command::default(); 2]);
    let m = d.siege.as_ref().unwrap();
    near(m.posts[tower].max - m.posts[tower].hp, 31. * 0.34 * 0.90);
    near(FOUNTAIN_HP - m.fountains[WELLS].hp, 31.);
    near(m.units[TROOPS].max() - m.units[TROOPS].hp, 31.);
    near(m.wild[0].max() - m.wild[0].hp, 31.);
}

#[test]
fn each_source_scales_before_combining_hits_on_a_second_enemy() {
    let (mut d, mut boards) = level_seven_game(
        [Scorch, Saya, StarBoy, Elder],
        [[-195., 0.], [195., 100.], [-195., 100.], O],
    );
    let m = d.siege.as_mut().unwrap();
    m.progress[0].gain(0, 330);
    m.progress[2].gain(0, 990);
    d.step(&mut boards, art(), [Command::default(); 4]);
    d.players[0].roster.a.hit(Target::Hero(3).slot(), 10., SUN);
    d.players[2].roster.a.hit(Target::Hero(3).slot(), 20., SUN);
    d.step(&mut boards, art(), [Command::default(); 4]);
    near(Elder.hp() * 1.30 - d.players[3].roster.a.hp, 14.25 + 33.5);
    assert_eq!(d.players[1].roster.a.hp, Saya.hp() * 1.30);
}

#[test]
fn summoned_guardian_deals_owners_damage_and_takes_opponents_damage() {
    let (mut d, mut boards) = level_seven_game([Ghoul, Scorch], [[-175., 0.], O]);
    let m = d.siege.as_mut().unwrap();
    m.progress[0].gain(0, 660);
    m.progress[1].gain(0, 330);
    let target = d.players[1].position;
    play(&mut d, &mut boards, 0, cast(B, target), 1);
    // Frostbone emerges beside Ghoul and must walk into punching range.
    // Stop at the first contact regardless of the path or wind-up time.
    for _ in 0..240 {
        d.step(&mut boards, art(), [Command::default(); 2]);
        let enemy = &d.players[1].roster.a;
        if enemy.hp < enemy.max_hp() {
            break;
        }
    }
    near(Scorch.hp() * 1.425 - d.players[1].roster.a.hp, 12. * 1.55);
    let slot = Siege::SLOTS + elder::SAPLING;
    d.players[1].roster.a.hit(slot, 20., SUN);
    d.step(&mut boards, art(), [Command::default(); 2]);
    let (_, fraction, _) = d.players[0].roster.summon(elder::SAPLING).unwrap();
    near(fraction * 200., 200. - 28.5);
}

#[test]
fn reflected_hits_use_only_the_reflectors_bonus() {
    let (mut d, mut boards) = level_seven_game([Scorch, Kumbaba], [[-194., 0.], O]);
    let m = d.siege.as_mut().unwrap();
    m.progress[0].gain(0, 660);
    m.progress[1].gain(0, 330);
    let mut guard = cast(B, d.players[0].position);
    guard.buttons |= 1 << 9;
    play(&mut d, &mut boards, 1, guard, 10);
    assert!(d.players[1].ward.guarding());
    d.players[0].roster.a.hit(0, 20., SUN);
    play(&mut d, &mut boards, 1, guard.hold(), 1);
    near(
        Scorch.hp() * 1.55 - d.players[0].roster.a.hp,
        20. * 0.65 * 1.425,
    );
    near(d.players[1].roster.a.hp, Kumbaba.hp() * 1.425);
}

#[test]
fn wind_sphere_returns_the_projectile_with_lioras_bonus_only() {
    let (mut d, mut boards) = level_seven_game([Scorch, WindDancer], [[-178., 0.], O]);
    let map = d.siege.as_mut().unwrap();
    map.progress[0].gain(0, 660);
    map.progress[1].gain(0, 330);
    let [shooter, dancer] = d.players.each_ref().map(|f| f.position);
    d.step(&mut boards, art(), [cast(L, dancer), cast(Q, shooter)]);
    for _ in 1..80 {
        d.step(&mut boards, art(), [Command::default(); 2]);
    }
    assert_eq!(d.players[1].roster.wind.guard.count, 1);
    near(d.players[1].roster.a.hp, WindDancer.hp() * 1.425);
    near(Scorch.hp() * 1.55 - d.players[0].roster.a.hp, 16. * 1.425);
}

#[test]
fn multi_digit_levels_and_xp_fit_the_compact_and_full_hud() {
    let (mut d, mut boards) = level_seven_duel([Boran, Scorch]);
    d.siege.as_mut().unwrap().progress[0].gain(0, 3 * 330 + 165);
    d.step(&mut boards, art(), [Command::default(); 2]);
    let m = d.siege.as_ref().unwrap();
    let mut ui = Ui::default();
    for (size, row) in [([320., 180.], 46.), ([800., 450.], 62.)] {
        ui.clear(size);
        d.players[0].kit_ui(&mut ui, Some((m.progress[0], m.time)));
        let mut end = 0.;
        let mut text = String::new();
        for glyph in ui
            .quads
            .iter()
            .filter(|q| q.rect[1] == row && q.uv[2] == 5.)
        {
            assert!(glyph.rect[0] >= end);
            end = glyph.rect[0] + glyph.rect[2];
            text.push((b' ' + (glyph.uv[0] / 6.) as u8) as char);
        }
        assert_eq!(text, "LV10+67.5%165/330XP");
    }
}
