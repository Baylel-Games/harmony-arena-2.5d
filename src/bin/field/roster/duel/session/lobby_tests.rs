use super::*;
use crate::{
    net::lobby::State,
    tests::{art, start},
};
use app::TextKey;
use std::{
    io::Write,
    process::{Child, Command as Process, Stdio},
    time::{Duration, Instant},
};

fn player() -> (Game, Scene) {
    let args = app::parse_with(DIRS, std::iter::empty(), HELP).unwrap();
    let (mut scene, mut field) = start();
    field.roster.picking = true;
    let game = Game::new(field, art(), &args, &mut scene).unwrap();
    (game, scene)
}

#[test]
fn online_kill_feed_waits_for_confirmation_and_stays_in_its_round() {
    let (g, _) = player();
    let mut m = sync::Match::new(art(), [Scorch, Colossus], 0).unwrap();
    m.view.phase = Phase::Live(LIMIT);
    m.view.feed.record(
        m.view.frame,
        feed::Actor::Hero(0, Scorch),
        feed::Actor::Hero(1, Colossus),
    );
    let mut ui = Ui::default();
    ui.clear([480., 270.]);
    g.kill_feed(&mut ui, &m);
    assert!(ui.quads.is_empty());
    m.confirmed = m.view.clone();
    g.kill_feed(&mut ui, &m);
    assert!(!ui.quads.is_empty());
    ui.quads.clear();
    m.view.round += 1;
    g.kill_feed(&mut ui, &m);
    assert!(ui.quads.is_empty());
}

#[test]
fn the_join_field_owns_game_shortcuts_and_can_recover_from_typos() {
    let (mut g, mut scene) = player();
    assert!(!g.text_input(TextKey::Type("v")));
    g.select_room(&mut scene, 2);
    for text in ["Mv", "rA", "qW", "cF", "Yz", "E8", "more"] {
        assert!(g.text_input(TextKey::Type(text)));
    }
    let entry = |g: &Game| {
        g.room
            .as_ref()
            .unwrap()
            .party
            .as_ref()
            .unwrap()
            .edit
            .as_ref()
            .unwrap()
            .display()
    };
    assert_eq!(entry(&g), "MVRA-QWCF-YZE8");
    g.text_input(TextKey::Erase);
    g.text_input(TextKey::Type("0"));
    assert_eq!(entry(&g), "MVRA-QWCF-YZE0");
    g.text_input(TextKey::Submit);
    g.update(&mut scene, art(), &Keys::default(), 0., 1. / 60.);
    let p = g.room.as_ref().unwrap().party.as_ref().unwrap();
    assert!(p.edit.as_ref().unwrap().warning.is_some() && p.network.is_none());
    assert!(g.text_input(TextKey::SelectAll));
    g.text_input(TextKey::Type("qfnb"));
    assert_eq!(entry(&g), "QFNB");
    g.text_input(TextKey::Clear);
    assert_eq!(entry(&g), "");
    assert!(g.text_input(TextKey::Cancel));
    g.update(&mut scene, art(), &Keys::default(), 0., 1. / 60.);
    assert!(g.room.is_none() && g.solo.roster.picking);
}

#[test]
fn match_weather_follows_the_rendered_tick_even_after_a_long_lobby_wait() {
    let (mut game, mut scene) = player();
    game.preview_lobby("ffa", &mut scene, art()).unwrap();
    game.preview = false;
    let mut m = game.four.take().unwrap();
    m.view.frame = 15 * 60;
    for time in [0., 123.] {
        scene.time = time;
        game.draw_match(&mut m, &mut scene, art(), 0.);
        assert_eq!(scene.day, Some(0.765));
        assert_eq!(scene.weather.rain, 0.55);
        assert_eq!(scene.weather.fog, 0.);
    }
    m.view.frame = 30 * 60;
    game.draw_match(&mut m, &mut scene, art(), 0.);
    assert_eq!(scene.weather.rain, 0.);
    assert_eq!(scene.weather.fog, 0.22);
}

#[test]
fn four_views_find_elevated_targets_from_both_teams_and_never_lock_an_ally() {
    for twin in [false, true] {
        let (mut g, mut scene) = player();
        g.preview_lobby(if twin { "twins" } else { "ffa" }, &mut scene, art())
            .unwrap();
        g.preview = false;
        for local in 0..4 {
            for target in 0..4 {
                if local == target {
                    continue;
                }
                let mut ui = Ui::default();
                let angle = 0.31 * local as f32 - 0.18;
                ui.clear([826., 460.]);
                let m = g.four.as_mut().unwrap();
                m.local = local;
                let d = &mut m.view;
                let center = if twin {
                    siege::at(0., siege::ROAD)
                } else {
                    HOME
                };
                d.stage(
                    [[-157., -93.], [146., -85.], [-123., 88.], [132., 92.]]
                        .map(|p| add(center, p)),
                );
                for f in &mut d.players {
                    f.roster.a.z = 0.;
                }
                d.switch_hero(local, Saya);
                d.players[target].roster.a.z = 38.;
                g.camera.angle = angle;
                g.camera.viewer = Some(local);
                g.camera.fit(d, ui.size, 0., true);
                let (squash, rise) = g.camera.tilt.to_radians().sin_cos();
                ui.view = susuki::ui::View {
                    center: g.camera.center,
                    angle,
                    squash,
                    rise,
                };
                ui.zoom = g.camera.zoom;
                let pointer = ui.over(d.players[target].position, 80. / susuki::scene::SLICE_THICK);
                ui.zoom = 1.;
                g.ui(
                    &mut ui,
                    &UiInput {
                        moved: true,
                        pointer: Some(pointer),
                        ..Default::default()
                    },
                );
                let cmd = Command::from_keys(
                    &Keys::default(),
                    angle,
                    g.aim.heading,
                    g.aim.point,
                    g.aim.lock,
                );
                let d = &g.four.as_ref().unwrap().view;
                assert_eq!(
                    cmd.lock(local, d.players[local].position, &d.snapshot(), twin),
                    enemy_slot(local, target, twin),
                    "hero {local} target {target} twin {twin}"
                );
            }
        }
        g.leave(&mut scene);
        assert!(g.four.is_none() && g.room.is_none());
    }
}

fn spawn_clients(code: &str) -> Vec<Child> {
    (1..=3)
        .map(|id| {
            let mut start = Process::new(std::env::current_exe().unwrap());
            start
                .env("ARENA_LOBBY_CHILD", id.to_string())
                .args([
                    "--exact",
                    "roster::duel::session::lobby_tests::four_process_lobby",
                    "--ignored",
                    "--nocapture",
                ])
                .stdin(Stdio::piped())
                .stdout(Stdio::piped());
            #[cfg(windows)]
            {
                use std::os::windows::process::CommandExt;
                start.creation_flags(0x0800_0000);
            }
            let mut child = start.spawn().unwrap();
            writeln!(child.stdin.take().unwrap(), "{code}").unwrap();
            child
        })
        .collect()
}

fn state(g: &Game) -> Option<(State, usize)> {
    let r = g.room.as_ref().expect("lost lobby");
    assert!(r.error.is_none(), "network error {:?}", r.error);
    let p = r.party.as_ref().unwrap();
    assert!(
        p.edit.is_none(),
        "failed to join {:?}",
        p.edit.as_ref().and_then(|e| e.warning)
    );
    p.roster.map(|s| (s, p.id))
}
// Use only the same world-space controls as human players. The defenders
// contest the opening, then hold while the attacking side finishes.
fn play_to_win(d: &Contest<4>, local: usize, angle: f32) -> (Keys, Cursor) {
    let me = &d.players[local];
    let point = me.position;
    let mut keys = Keys::default();
    let mut cursor = Cursor::default();
    if !matches!(d.phase, Phase::Live(_)) || me.roster.a.hp <= 0. {
        return (keys, cursor);
    }
    let mut walk = None;
    let mut target = None;
    let mut lock = false;
    if let Some(map) = &d.siege {
        let rel = sub(point, HOME);
        if local & 1 == 1 {
            if map.time < 180 {
                keys.mv = screen_to_world([0., 1.], -angle);
            }
            return (keys, cursor);
        }
        let tower = (0..3)
            .map(|tier| siege::PER_SIDE + tier)
            .find(|&n| map.posts[n].alive());
        let index = tower.unwrap_or(siege::PER_SIDE + siege::CORE);
        let post = map.posts[index];
        // Run the two attackers along the actual curved north lane. One
        // clears the western camp while the other carries on to the tower.
        let [x, y] = rel;
        let camp_target = if local == 0 && (x + siege::CROSS).abs() < 325. && map.time < 60 * 60 {
            (0..2)
                .filter_map(|id| {
                    let p = me.roster.a.foes[siege::Target::Wild(id).slot()].p;
                    (p != ABSENT).then_some(p)
                })
                .min_by(|&a, &b| dist(point, a).total_cmp(&dist(point, b)))
        } else {
            None
        };
        let destination = if x < -siege::FORK && y > -siege::ROAD + 210. {
            siege::at(-siege::FORK - 144., -siege::ROAD + 100.)
        } else if camp_target.is_some() {
            siege::at(-siege::CROSS, -siege::CAMP_Y - 194.)
        } else if tower.is_none() && x > siege::FORK - 100. {
            add(post.p, [-283., -156. + local as f32 * 32.])
        } else {
            let end = post.p[0] - HOME[0] - if map.pushing[index] { 199. } else { 333. };
            let ahead = (x + 299.).min(end);
            siege::at(ahead, -siege::lane_y(ahead) + local as f32 * 19.)
        };
        if dist(point, destination) > 14. {
            walk = Some(destination);
        }
        let near = map
            .units
            .iter()
            .filter(|u| u.alive() && u.team != local & 1 && dist(point, u.p) < 369.)
            .min_by(|a, b| dist(point, a.p).total_cmp(&dist(point, b.p)));
        if let Some(q) = camp_target {
            if dist(point, q) < 331. && me.roster.a.clear(point, q) {
                target = Some(q);
            }
        } else if dist(point, post.p) < 410.
            && me.roster.a.clear(point, post.p)
            && (map.pushing[index] || near.is_none() || tower.is_none())
        {
            target = Some(post.p);
        } else if let Some(unit) = near {
            target = Some(unit.p);
        }
    } else {
        let rival = d
            .players
            .iter()
            .enumerate()
            .filter(|(j, f)| *j != local && f.roster.a.hp > 0.)
            .min_by(|(_, a), (_, b)| dist(point, a.position).total_cmp(&dist(point, b.position)));
        if let Some((_, f)) = rival {
            if local != 0 && d.frame > READY as u32 + 110 {
                return (keys, cursor);
            }
            let distance = dist(point, f.position);
            if distance > 200. {
                walk = Some(f.position);
            }
            target = Some(f.position);
            lock = true;
        }
    }
    if let Some(p) = walk {
        keys.mv = screen_to_world(towards(point, p), -angle);
    }
    if let Some(p) = target {
        let t = d.frame + local as u32 * 7;
        cursor = Cursor {
            ground: None,
            over_self: false,
            lock,
            point: Some(p),
            heading: Some(towards(point, p)),
        };
        keys.hero.attack_held = true;
        keys.primary = t % 19 < 2;
        keys.secondary = t % 115 < 2;
        keys.skills[0] = t % 83 < 2;
        keys.skills[1] = t % 101 < 2;
        keys.skills[2] = t % 143 < 2;
        keys.hero.giant = t % 133 < 2;
    }
    (keys, cursor)
}

#[test]
fn full_matches_and_rematches_finish_from_only_gameplay_commands() {
    for siege in [false, true] {
        let (mut d, mut boards) =
            Contest::new(art(), [Scorch, Colossus, StarBoy, Abaraku]).unwrap();
        if siege {
            d.set_siege();
        }
        let mut won = None;
        let mut recruited = false;
        for t in 0..22000 {
            let input = std::array::from_fn(|i| {
                if let Some(map) = &d.siege {
                    if let Some(slot) = map.progress[i].bot_pick(d.players[i].roster.hero()) {
                        return Command::learn(slot);
                    }
                }
                let (k, c) = play_to_win(&d, i, 0.);
                Command::from_keys(&k, 0., c.heading, c.point, c.lock)
            });
            d.step(&mut boards, art(), input);
            if let Some(map) = &d.siege {
                recruited |= map.units.iter().any(|u| u.alive() && u.owner == Some(0))
                    && map.progress[0].xp != map.progress[2].xp;
            }
            if let Phase::Won(w) = d.phase {
                won = Some(w);
                break;
            }
            if t % 3600 == 3599 {
                if let Some(m) = &d.siege {
                    eprintln!(
                        "siege tick {t} posts {:?} positions {:?}",
                        m.posts.each_ref().map(|p| p.hp as i32),
                        d.players.each_ref().map(|f| sub(f.position, HOME))
                    );
                }
            }
        }
        eprintln!("two lanes={siege} end tick {} winner {won:?}", d.frame);
        assert!(won.is_some(), "did not finish");
        if siege {
            let map = d.siege.as_ref().unwrap();
            assert!(recruited, "never saw a personal camp reward");
            assert!(!map.posts[siege::PER_SIDE + siege::CORE].alive());
            assert!(map.posts[siege::PER_SIDE..siege::PER_SIDE + 3]
                .iter()
                .all(|p| !p.alive()));
        }
        let picks = [Colossus, Kumbaba, Scorch, Bekonto];
        d.step(&mut boards, art(), picks.map(Command::vote));
        assert_eq!(d.phase, Phase::Ready(READY));
        assert_eq!(d.players.each_ref().map(|p| p.roster.hero()), picks);
        assert_eq!(d.score, [0; 4]);
        assert!(d
            .players
            .iter()
            .all(|f| f.roster.a.hp == f.roster.hero().hp()));
    }
}

const OPENERS: [usize; 4] = [Q, C, E, Q];

fn run_match(g: &mut Game, scene: &mut Scene, player_id: usize, stage: usize) -> u32 {
    let host = player_id == 0;
    let begin = Instant::now();
    let long = stage < 2 && std::env::var_os("ARENA_FULL_MATCH").is_some();
    let mut won = None;
    let mut rematch = None;
    let mut last_ready = None;
    let mut sent = false;
    let mut changed = None;
    let click = |g: &mut Game, at: V| {
        let mut ui = Ui::default();
        ui.clear([640., 360.]);
        g.ui(
            &mut ui,
            &UiInput {
                pointer: Some(at),
                click: true,
                ..Default::default()
            },
        );
    };
    let mut overlay = Ui::default();
    while !g.in_match() {
        g.poll(scene, art()).unwrap();
        if let Some((s, id)) = state(g) {
            assert_eq!(id, player_id);
            if s.playing {
                break;
            }
            let correct = match stage {
                0 => !s.siege && s.four && s.count() == 4,
                1 => s.siege && s.order()[2] == 1 && s.four,
                2 => !s.siege && s.four && s.count() == 3,
                _ => !s.siege && !s.four,
            };
            if host && !correct {
                // Exercise the real map, teammate and capacity controls.
                // Only act once per snapshot, even on a delayed connection.
                let change = match stage {
                    1 => true,
                    2 => s.count() == 3,
                    3 => s.count() == 2,
                    _ => false,
                };
                if change && changed != Some(s.generation) {
                    if stage == 2 || (stage == 1 && !s.siege) {
                        let mut keys = Keys::default();
                        keys.hero.tab = true;
                        g.update(scene, art(), &keys, 0., 1. / 60.);
                    } else if stage == 1 {
                        click(g, [393., 149.]); // first EAST card, P2
                    } else if s.four {
                        click(g, [149., 71.]); // SET 1V1
                    } else {
                        click(g, [61., 71.]); // TAB MAP
                    }
                    changed = Some(s.generation);
                }
            } else if correct && !host && last_ready != Some(s.generation) {
                if id == 2 {
                    click(g, [231., 277.]); // F4, Colossus
                } else {
                    let mut keys = Keys::default();
                    keys.hero.choose = [2, 6, 4, 7][id];
                    g.update(scene, art(), &keys, 0., 1. / 60.);
                }
                overlay.clear([640., 360.]);
                if id == 3 {
                    click(g, [533., 325.]); // READY
                } else {
                    g.ui(
                        &mut overlay,
                        &UiInput {
                            accept: true,
                            ..Default::default()
                        },
                    );
                }
                last_ready = Some(s.generation);
            } else if host && correct && s.can_start() && !sent {
                overlay.clear([640., 360.]);
                g.ui(
                    &mut overlay,
                    &UiInput {
                        accept: true,
                        ..Default::default()
                    },
                );
                sent = true;
            }
        }
        assert!(
            begin.elapsed() < Duration::from_secs(60),
            "lobby step {stage}"
        );
        std::thread::sleep(Duration::from_millis(3));
    }
    let (s, id) = state(g).unwrap();
    assert_eq!(s.siege, stage == 1);
    let local = s.seat(id);
    if stage == 1 {
        assert_eq!(s.seat(1), 2);
    }
    if stage == 2 {
        let m = g.three.as_ref().unwrap();
        assert_eq!(s.order()[..3], [0, 2, 3]);
        assert_eq!(m.local, local);
        assert!(m.view.siege.is_none());
        assert_eq!(
            m.confirmed.players.each_ref().map(|p| p.roster.hero()),
            [Scorch, Colossus, Elder]
        );
    }
    if let Some(m) = &g.four {
        assert_eq!(m.local, local);
        assert_eq!(
            m.confirmed.players[local].roster.hero(),
            [Scorch, StarBoy, Colossus, Elder][id]
        );
    }
    let start = Instant::now();
    let fps = [60., 45., 75., 90.][id];
    let dt = 1. / fps;
    let mut tick = 0u32;
    let mut digest = None;
    let mut returned = false;
    let mut hitch = false;
    let mut pause = Duration::ZERO;
    let check = match stage {
        0 => 493,
        1 => 813,
        _ => 265,
    };
    let mut worst = Duration::ZERO;
    let mut waiting = 0;
    let mut paths = Vec::new();
    let mut elapsed = None;
    let mut missing = Duration::ZERO;
    let mut continuous = Duration::ZERO;
    let mut longest = Duration::ZERO;
    let mut waits = 0;
    let mut last_wait = None;
    let mut recruited = false;
    while g.in_match() {
        let (frame, confirmed) = if let Some(m) = &g.four {
            (m.view.frame, m.confirmed.frame)
        } else if let Some(m) = &g.three {
            (m.view.frame, m.confirmed.frame)
        } else {
            let m = g.battle.as_ref().unwrap();
            (m.view.frame, m.confirmed.frame)
        };
        let mut k = Keys::default();
        let angle = id as f32 * 0.18;
        if long {
            let m = g.four.as_ref().unwrap();
            (k, g.aim) = play_to_win(&m.view, local, angle);
            if let Phase::Won(w) = m.confirmed.phase {
                let won_at = *won.get_or_insert_with(|| {
                    println!("winner {w} stage {stage} player {id} at {confirmed}");
                    confirmed
                });
                k.hero.choose = [4, 1, 2, 5][local];
                k.hero.reset = confirmed > won_at + 31 + local as u32 * 7;
            } else if won.is_some()
                && rematch.is_none()
                && matches!(m.confirmed.phase, Phase::Ready(_))
            {
                let heroes = m.confirmed.players.each_ref().map(|p| p.roster.hero());
                assert_eq!(heroes, [Colossus, Kumbaba, Scorch, Bekonto]);
                assert_eq!(m.confirmed.score, [0; 4]);
                rematch = Some(confirmed);
                println!("rematch stage {stage} player {id} at {confirmed}");
            }
        } else if frame > READY.into() {
            let t = frame - READY as u32;
            let x = if local & 1 == 0 { 1. } else { -1. };
            let y = if local < 2 { -1. } else { 1. };
            let walk = if stage == 1 && t < 109 {
                [0., y]
            } else if stage == 1 || t < 36 {
                [x, 0.]
            } else {
                O
            };
            k.mv = screen_to_world(walk, -angle);
            k.primary = t % 28 == 2;
            k.secondary = t % 139 == 24;
            k.skills[0] = t % 190 == 12;
            k.skills[1] = t % 199 == 71;
            k.hero.giant = t % 238 == 52;
            k.hero.attack_held = t % 30 < 24;
            k.hero.practice_cover = stage == 1 && t == 133;
            g.aim = Cursor {
                lock: true,
                ..Default::default()
            };
        }
        if stage == 1 {
            let d = &g.four.as_ref().unwrap().view;
            let map = d.siege.as_ref().unwrap();
            let start = OPENERS[local];
            if matches!(d.phase, Phase::Ready(_) | Phase::Live(_)) {
                if map.progress[local].available(start) {
                    k = learn_input(start);
                } else if let Some(slot) =
                    map.progress[local].bot_pick(d.players[local].roster.hero())
                {
                    k = learn_input(slot);
                }
            }
        }
        if !hitch && id == 3 && frame >= 221 {
            // A short hitch must not reorder inputs or restart the match.
            hitch = true;
            pause = Duration::from_millis(410);
            std::thread::sleep(pause);
        }
        let done = if long {
            rematch.is_some_and(|n| confirmed > n + 62)
        } else {
            confirmed >= check + 60
        };
        if host && done && !returned {
            k.hero.online = 2;
            returned = true;
        }
        let at = Instant::now();
        g.update(scene, art(), &k, angle, dt);
        worst = worst.max(at.elapsed());
        if let Some(path) = g.room.as_ref().and_then(|r| r.route) {
            paths.push(path.ms);
        }
        if g.four
            .as_ref()
            .is_some_and(|m| m.waiting() && m.view.frame == frame)
            || g.three
                .as_ref()
                .is_some_and(|m| m.waiting() && m.view.frame == frame)
        {
            // Account for consecutive presentation frames separately from
            // the total number of ticks held across this entire match.
            if continuous.is_zero() {
                waits += 1;
            }
            continuous += Duration::from_secs_f32(dt);
            missing += Duration::from_secs_f32(dt);
            if continuous > longest {
                longest = continuous;
                last_wait = Some(frame);
            }
        } else {
            continuous = Duration::ZERO;
        }
        state(g);
        overlay.clear([[640., 360.], [426., 240.], [800., 450.], [960., 540.]][id]);
        g.ui(
            &mut overlay,
            &UiInput {
                dt,
                ..Default::default()
            },
        );
        if let Some(m) = &g.four {
            if m.waiting() {
                waiting += 1;
            }
            if let Some(map) = m.confirmed.siege.as_ref().filter(|_| long && !recruited) {
                if map.units.iter().any(|u| u.alive() && u.owner == Some(0))
                    && map.progress[0].xp != map.progress[2].xp
                {
                    println!(
                        "client {id} confirmed camp allies, XP {:?} at {}",
                        map.progress.map(|p| p.xp),
                        m.confirmed.frame
                    );
                    recruited = true;
                }
            }
            if m.confirmed.frame >= check && digest.is_none() {
                if stage == 1 {
                    let map = m.confirmed.siege.as_ref().unwrap();
                    for (seat, key) in OPENERS.into_iter().enumerate() {
                        assert!(
                            map.progress[seat].has(key),
                            "client {id} missing skill on seat {seat}"
                        );
                    }
                    // The short run sends Q with a simulated hitch and checks
                    // that the remote Elder actually summoned a body on every
                    // client. In the full victory run the defenders stand still.
                    if !long {
                        assert!(
                            m.confirmed.players[3].roster.grove.sapling_id > 0,
                            "client {id} missed Elder's Q"
                        );
                    }
                    println!(
                        "client {id} learned {:?} XP {:?}",
                        map.progress.map(|p| p.learned),
                        map.progress.map(|p| p.xp)
                    );
                }
                digest = m.digest_at(check);
                elapsed = Some(start.elapsed());
            }
        } else if let Some(m) = &g.three {
            if m.waiting() {
                waiting += 1;
            }
            if m.confirmed.frame >= check && digest.is_none() {
                digest = m.digest_at(check);
                elapsed = Some(start.elapsed());
            }
        } else if let Some(m) = &g.battle {
            if m.confirmed.frame >= check && digest.is_none() {
                digest = m.digest_at(check);
                elapsed = Some(start.elapsed());
            }
        }
        assert!(
            start.elapsed() < Duration::from_secs(if long { 450 } else { 55 }),
            "time limit stage {stage}, frame {frame}"
        );
        tick += 1;
        let deadline = Duration::from_secs_f64(tick as f64 / fps as f64) + pause;
        if let Some(wait) = deadline.checked_sub(start.elapsed()) {
            std::thread::sleep(wait);
        }
    }
    if long {
        assert!(rematch.is_some(), "match ended before the rematch");
        if stage == 1 {
            assert!(recruited, "client {id} never confirmed a camp push");
        }
    }
    let digest = digest.expect("did not confirm checkpoint");
    paths.sort_unstable();
    let median = paths.get(paths.len() / 2).copied().unwrap_or_default();
    println!("timing stage {stage} player {id} holds {waits} longest {longest:?} until {last_wait:?} total {missing:?}");
    println!("confirmed stage {stage} digest {digest} at {check} / player {id} / max tick {worst:?} / full buffer {waiting} / held {missing:?} / rtt {median} ms / elapsed {:?}",elapsed.unwrap());
    digest
}

#[test]
#[ignore = "uses the public iroh relay network and three child processes"]
fn four_process_lobby() {
    let (mut g, mut scene) = player();
    let guest = std::env::var_os("ARENA_LOBBY_CHILD").is_some();
    let mut keys = Keys::default();
    g.solo.roster.cursor = Scorch;
    keys.hero.online = if guest { 2 } else { 1 };
    g.update(&mut scene, art(), &keys, 0., 1. / 60.);
    let mut children = Vec::new();
    if guest {
        let mut code = String::new();
        std::io::stdin().read_line(&mut code).unwrap();
        for part in code.trim().to_ascii_lowercase().split('-') {
            assert!(g.text_input(TextKey::Type(part)));
        }
        assert!(g.text_input(TextKey::Submit));
        g.update(&mut scene, art(), &Keys::default(), 0., 1. / 60.);
    }
    let timeout = Instant::now() + Duration::from_secs(45);
    let id = loop {
        g.poll(&mut scene, art()).unwrap();
        if let Some((_, id)) = state(&g) {
            break id;
        }
        assert!(Instant::now() < timeout);
        std::thread::sleep(Duration::from_millis(2));
    };
    if !guest {
        children = spawn_clients(g.room.as_ref().unwrap().invite.as_ref().unwrap());
    }
    let mut checkpoints = Vec::new();
    // P2 leaves after Twin Gates. The other three start FFA with a gap in
    // the lobby IDs, then P3 leaves so P1 and P4 can finish with a duel.
    for stage in 0..[4, 2, 3, 4][id] {
        checkpoints.push(run_match(&mut g, &mut scene, id, stage));
    }
    if !guest {
        // Returning to the lobby and closing it are different operations.
        // Observe the last guest's exit before closing the endpoint, so a
        // slow relay has time to deliver the final roster in both directions.
        let deadline = Instant::now() + Duration::from_secs(22);
        while state(&g).unwrap().0.count() > 1 {
            g.poll(&mut scene, art()).unwrap();
            assert!(Instant::now() < deadline, "guest did not leave the lobby");
            std::thread::sleep(Duration::from_millis(4));
        }
    }
    g.select_room(&mut scene, 3);
    assert!(g.room.is_none() && !g.in_match() && g.solo.roster.picking);
    let mut totals = [0; 4];
    for child in children {
        let output = child.wait_with_output().unwrap();
        let log = String::from_utf8_lossy(&output.stdout);
        assert!(output.status.success(), "child failed {log}");
        for (stage, hash) in checkpoints.iter().enumerate() {
            if log.contains(&format!("confirmed stage {stage} digest {hash} at ")) {
                totals[stage] += 1;
            }
        }
        for line in log.lines().filter(|l| {
            l.contains("confirmed stage")
                || l.contains("winner ")
                || l.contains("rematch stage")
                || l.contains("timing stage")
        }) {
            println!("{line}");
        }
    }
    if !guest {
        assert_eq!(totals, [3, 3, 2, 1]);
    }
}

#[test]
fn high_refresh_frame_keeps_saya_dive_on_the_pressed_enemy_in_twins() {
    let (mut g, mut scene) = player();
    g.preview_lobby("twins", &mut scene, art()).unwrap();
    let mut m = g.four.take().unwrap();
    m.local = 0;
    m.view.switch_hero(0, Saya);
    m.view.phase = Phase::Live(LIMIT);
    m.view
        .siege
        .as_mut()
        .unwrap()
        .progress
        .fill(progression::Progress::complete());
    let p = siege::at(0., siege::ROAD);
    let target = add(p, [210., 0.]);
    m.view
        .stage([p, target, add(p, [0., 130.]), add(p, [-210., 0.])]);
    m.view.players[0].roster.a.z = 75.;
    g.aim.point = Some(target);
    g.aim.heading = Some(towards(p, target));
    g.aim.lock = true;
    let click = Keys {
        primary: true,
        ..Default::default()
    };
    g.gather(&m, &click, 0.);
    // The pointer crosses to the other opponent before the next simulation tick.
    g.aim.point = Some(m.view.players[3].position);
    g.aim.heading = Some(towards(p, m.view.players[3].position));
    g.gather(&m, &Keys::default(), 0.);
    assert_eq!(
        g.input.lock(0, p, &m.view.snapshot(), true),
        enemy_slot(0, 1, true)
    );
    m.view.step(
        &mut m.boards,
        art(),
        [
            g.input,
            Command::default(),
            Command::default(),
            Command::default(),
        ],
    );
    let saya = &m.view.players[0];
    assert_eq!(saya.action_counts()[L], 1);
    assert!(dist(saya.position, target) < dist(p, target));
}
