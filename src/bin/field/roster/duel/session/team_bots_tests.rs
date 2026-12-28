use super::*;
use crate::tests::{art, start};

#[test]
fn all_bot_drafts_keep_both_explicit_picks_and_unique_teammates() {
    for hero in HEROES {
        for rival in HEROES {
            let lineup = Game::team_lineup(hero, rival);
            assert_eq!(lineup[..2], [hero, rival]);
            for i in 0..6 {
                for j in (i + 2..6).step_by(2) {
                    assert_ne!(lineup[i], lineup[j]);
                }
            }
        }
    }
}

#[test]
fn twin_gates_button_starts_five_bots_and_can_pause_rematch_and_leave() {
    let args = app::parse_with(DIRS, std::iter::empty(), HELP).unwrap();
    let (mut scene, mut field) = start();
    field.roster.picking = true;
    let mut game = Game::new(field, art(), &args, &mut scene).unwrap();
    game.twin = true;
    game.bot_hero = Saya;
    let mut ui = Ui::default();
    for (size, pointer) in [
        ([320., 180.], [160., 168.]),
        ([416., 234.], [208., 220.]),
        ([800., 450.], [334., 430.]),
    ] {
        ui.clear(size);
        game.ui(&mut ui, &UiInput::default());
        let portrait = |hero: Hero| {
            let [x, y, w, h] = ui
                .quads
                .iter()
                .find(|q| q.uv[0] == hero as usize as f32 * 144. && q.uv[2..] == [144., 168.])
                .unwrap()
                .rect;
            [x + w * 0.5, y + h * 0.5]
        };
        let pick = portrait(Varek);
        let crossing = portrait(Elder);
        if size[0] == 320. {
            game.solo.roster.cursor = Scorch;
            ui.clear(size);
            game.ui(
                &mut ui,
                &UiInput {
                    moved: true,
                    pointer: Some(pick),
                    ..Default::default()
                },
            );
            let mut cycle = Keys::default();
            cycle.hero.spar = true;
            game.update(&mut scene, art(), &cycle, 0., 1. / 60.);
            assert_eq!(game.bot_hero, Varek);
        } else if size[0] == 416. {
            game.solo.roster.cursor = Saya;
            ui.clear(size);
            game.ui(
                &mut ui,
                &UiInput {
                    right: true,
                    ..Default::default()
                },
            );
        } else {
            game.solo.roster.cursor = Ghoul;
            ui.clear(size);
            game.ui(
                &mut ui,
                &UiInput {
                    click: true,
                    pointer: Some(pick),
                    ..Default::default()
                },
            );
        }
        assert_eq!(game.solo.roster.cursor, Varek);
        for _ in 0..4 {
            ui.clear(size);
            game.ui(
                &mut ui,
                &UiInput {
                    moved: true,
                    pointer: Some(crossing),
                    dt: 1. / 60.,
                    ..Default::default()
                },
            );
            game.update(&mut scene, art(), &Keys::default(), 0., 1. / 60.);
            assert!(game.room.is_none());
            assert_eq!(game.solo.roster.cursor, Varek);
        }
        ui.clear(size);
        game.ui(
            &mut ui,
            &UiInput {
                pointer: Some(pointer),
                click: true,
                ..Default::default()
            },
        );
        assert_eq!(game.action, TEAM_BOTS);
        if size[0] != 800. {
            game.action = 0;
        }
    }
    let idle = Keys::default();
    let dt = 1. / 60.;
    game.update(&mut scene, art(), &idle, 0., dt);
    assert!(game
        .room
        .as_ref()
        .is_some_and(|r| r.offline && r.party.is_none()));
    assert!(game.battle.is_none() && !game.options().online);
    let m = game.six.as_ref().unwrap();
    assert_eq!(m.local, 0);
    assert!(m.view.siege.is_some());
    let lineup = Game::team_lineup(Varek, Varek);
    assert_eq!(m.view.players.each_ref().map(|p| p.roster.hero()), lineup);
    let start = m.view.players.each_ref().map(|p| p.position);

    game.settings.open = true;
    game.update(&mut scene, art(), &idle, 0., dt);
    assert_eq!(game.six.as_ref().unwrap().view.frame, 0);
    game.settings.close();
    for _ in 0..READY + 120 {
        game.update(&mut scene, art(), &idle, 0., dt);
    }
    ui.clear([800., 450.]);
    game.ui(&mut ui, &UiInput::default());
    assert!(ui
        .quads
        .iter()
        .all(|q| q.rect.iter().all(|v| v.is_finite())));
    let d = &mut game.six.as_mut().unwrap().view;
    assert!(matches!(d.phase, Phase::Live(_)));
    assert!(dist(start[0], d.players[0].position) < 10.);
    for i in 1..6 {
        assert!(dist(start[i], d.players[i].position) > 80., "idle bot {i}");
    }
    assert!(d.players[1].position[1] < HOME[1] - siege::BANK);
    assert!(d.players[2].position[1] > HOME[1] + siege::BANK);
    assert!(d.players[3].position[1] > HOME[1] + siege::BANK);
    d.phase = Phase::Won(0);
    game.update(&mut scene, art(), &idle, 0., dt);
    assert_eq!(
        game.six.as_ref().unwrap().view.votes,
        [false, true, true, true, true, true]
    );
    let mut again = Keys::default();
    again.hero.reset = true;
    game.update(&mut scene, art(), &again, 0., dt);
    let d = &game.six.as_ref().unwrap().view;
    assert_eq!(d.phase, Phase::Ready(READY));
    assert_eq!(d.players.each_ref().map(|p| p.roster.hero()), lineup);
    let mut leave = Keys::default();
    leave.hero.online = 3;
    game.update(&mut scene, art(), &leave, 0., dt);
    assert!(game.room.is_none() && !game.in_match() && game.solo.roster.picking);
}

#[test]
fn ghoul_three_on_three_preview_runs_with_six_controllers() {
    let args = app::parse_with(
        DIRS,
        ["--bench", "--scene", "siege-3v3-ghoul"]
            .into_iter()
            .map(String::from),
        HELP,
    )
    .unwrap();
    let (mut scene, f) = setup(art(), &args).unwrap();
    let mut game = Game::new(f, art(), &args, &mut scene).unwrap();
    assert!(game.preview && game.twin);
    let first = game.six.as_ref().unwrap().view.players[0].position;
    for _ in 0..READY + 120 {
        game.auto(&mut scene, art(), 0., 1. / 60.);
    }
    let d = &game.six.as_ref().unwrap().view;
    assert_eq!(d.players[0].roster.hero(), Ghoul);
    assert!(dist(first, d.players[0].position) > 80.);
    assert!(game.report(true));
}

#[test]
fn liora_can_finish_a_three_on_three_match() {
    finish_team_match(WindDancer);
}

#[test]
fn six_bots_can_complete_a_twin_gates_match() {
    finish_team_match(Scorch);
}

#[test]
fn master_ghoul_can_finish_a_three_on_three_match() {
    finish_team_match(Ghoul);
}

fn finish_team_match(hero: Hero) {
    let heroes = Game::team_lineup(hero, Colossus);
    let (mut d, mut stages) = Contest::new(art(), heroes).unwrap();
    d.set_siege();
    for _ in 0..60 * 60 * 20 {
        let map = d.siege.as_ref().unwrap();
        let commands = std::array::from_fn(|i| map.bot(&d, i));
        d.step(&mut stages, art(), commands);
        for player in &d.players {
            assert!(player.position.into_iter().all(f32::is_finite));
            assert!(player.roster.a.hp.is_finite());
        }
        if matches!(d.phase, Phase::Won(_)) {
            break;
        }
    }
    assert!(
        matches!(d.phase, Phase::Won(_)),
        "no winner after 20 minutes"
    );
    println!(
        "Twin Gates 3v3 {heroes:?} {:?} after {}s",
        d.phase,
        d.frame / 60
    );
}
