use super::*;
use crate::tests::art;
#[cfg(not(target_arch = "wasm32"))]
mod boran_gates;
mod expansion;
mod late_levels;
mod wells;
fn match_with(heroes: [Hero; 2]) -> (Duel, Boards) {
    let (mut d, b) = Duel::new(art(), heroes).unwrap();
    d.set_siege();
    d.phase = Phase::Live(LIMIT);
    (d, b)
}

// Isolate each ability's base numbers from XP-based stat bonuses.
fn full_kits(heroes: [Hero; 2]) -> (Duel, Boards) {
    let (mut d, b) = match_with(heroes);
    d.siege
        .as_mut()
        .unwrap()
        .progress
        .fill(Progress::base_kit());
    (d, b)
}

#[test]
fn frostbone_nearby_ground_recalls_but_a_minion_still_gets_an_attack_order() {
    use super::super::kit_tests::{at as order, play};
    let (mut d, mut b) = full_kits([Ghoul, Scorch]);
    let owner = at(0., -ROAD);
    d.stage([owner, base(1)]);
    play(&mut d, &mut b, 0, order(B, owner), 48);
    let map = d.siege.as_mut().unwrap();
    map.spawn(0);
    let minion = add(owner, [38., 0.]);
    map.units[TROOPS].p = minion;
    map.units[TROOPS].held = 185;
    for (point, expected) in [
        (minion, "ATTACK"),
        (add(owner, [-60., 0.]), "FOLLOW"),
        (add(owner, [-70., 0.]), "GUARD"),
    ] {
        play(&mut d, &mut b, 0, order(B, point), 1);
        assert_eq!(d.players[0].roster.a.last, expected);
    }
}

#[test]
fn ghoul_swarm_damages_a_lane_unit_and_the_tower_behind_it_over_time() {
    let (mut d, mut b) = full_kits([Ghoul, Scorch]);
    let post = post_id(1, 0, 0);
    let p = d.siege.as_ref().unwrap().posts[post].p;
    d.stage([add(p, [-292., 0.]), base(1)]);
    let m = d.siege.as_mut().unwrap();
    m.spawn(0);
    let tower_hp = m.posts[post].hp;
    let minion = &mut m.units[TROOPS];
    minion.p = add(p, [-113., 0.]);
    minion.hp = 100.;
    minion.held = 185;
    let mut keys = Keys::default();
    keys.skills[1] = true;
    d.step(&mut b, art(), [Command::free_point(&keys, p), Command::default()]);
    for _ in 1..60 {
        d.step(&mut b, art(), [Command::default(); 2]);
    }
    let m = d.siege.as_ref().unwrap();
    let first = (m.units[TROOPS].hp, m.posts[post].hp);
    assert!(first.0 < 100. && first.1 < tower_hp, "{first:?}");
    for _ in 0..82 {
        d.step(&mut b, art(), [Command::default(); 2]);
    }
    let m = d.siege.as_ref().unwrap();
    assert!(m.units[TROOPS].hp < first.0);
    assert!(m.posts[post].hp < first.1);
}

#[test]
fn six_players_summon_tags_keep_owner_index_and_cast_distinct() {
    let mut seen = std::collections::HashSet::new();
    for owner in 0..MAX_PLAYERS {
        for index in 0..elder::SAPLINGS {
            for cast in 0..4 {
                let target = Target::Sapling { owner, cast, index };
                assert!(seen.insert(target.tag()), "{target:?}");
            }
        }
    }
}

#[test]
fn moving_heroes_push_lane_units_and_only_advancing_units_push_idle_heroes() {
    let p = at(0., -ROAD);
    for hero in HEROES {
        let (mut initial, mut boards) = match_with([hero, Scorch]);
        initial.stage([p, base(1)]);
        let mut d = initial.clone();
        let unit = Unit {
            team: 0,
            lane: 0,
            file: 1,
            hp: MAX_SWORD_HP,
            p: add(p, [-25., 0.]),
            ..Default::default()
        };
        d.siege.as_mut().unwrap().units[0] = unit;
        d.step(&mut boards, art(), [Command::default(); 2]);
        let pushed = d.players[0].position;
        assert!(pushed[0] > p[0] && dist(pushed, p) <= 2.11, "{hero:?}");
        assert_eq!(pushed, d.players[0].roster.a.p);
        for team in 0..2 {
            let mut d = initial.clone();
            let m = d.siege.as_mut().unwrap();
            let id = team * TROOPS;
            m.units[id] = Unit {
                team,
                p: add(p, [24., 0.]),
                held: 20,
                ..unit
            };
            d.step(&mut boards, art(), [Command::default(); 2]);
            assert_eq!(d.players[0].position, p, "{hero:?} stationary contact");
            let walk = Command {
                mv: [127, 0],
                ..Default::default()
            };
            for _ in 0..6 {
                d.step(&mut boards, art(), [walk, Command::default()]);
            }
            let hero_x = d.players[0].position[0];
            let unit_x = d.siege.as_ref().unwrap().units[id].p[0];
            assert!(
                hero_x > p[0] && unit_x > p[0] + 24.,
                "{hero:?} vs team {team}"
            );
            assert!(unit_x - hero_x >= 25.9);
        }
    }
}

#[test]
fn fault_line_runs_under_groves_and_through_towers_without_opening_a_path_for_walkers() {
    for tree in [true, false] {
        let (mut d, mut boards) = full_kits([Colossus, Scorch]);
        let id = post_id(1, 0, 0);
        let map = d.siege.as_mut().unwrap();
        let obstacle = if tree {
            at(754.5, -607.5)
        } else {
            map.posts[id].p
        };
        let from = add(obstacle, [-230., 0.]);
        let to = add(obstacle, [230., 0.]);
        d.stage([from, to]);
        if tree {
            let a = &d.players[0].roster.a;
            assert!(a.free(from, RADIUS) && a.free(to, RADIUS));
            assert!(!a.clear(from, to));
            let walls = a.fault_walls.as_deref().unwrap();
            assert!(walls.depth(obstacle, RADIUS, HEIGHT) < 0.01);
            assert!(walls.depth(at(454.5, -12.), RADIUS, HEIGHT) > 0.);
            assert!(walls.depth(at(HALF[0] + 1., 0.), RADIUS, HEIGHT) > 0.);
        }
        let mut cast = Command::from_keys(
            &Keys {
                secondary: true,
                ..Default::default()
            },
            0.,
            Some([1., 0.]),
            Some(to),
            false,
        );
        for _ in 0..90 {
            d.step(&mut boards, art(), [cast, Command::default()]);
            cast = cast.hold();
        }
        assert!(d.players[1].roster.a.hp < Scorch.hp(), "grove={tree}");
        assert_eq!(d.players[0].roster.a.foes[0].hit_count, 1);
        if !tree {
            let m = d.siege.as_ref().unwrap();
            assert!(m.posts[id].hp < m.posts[id].max);
            assert_eq!(m.posts[id + 1].hp, m.posts[id + 1].max);
        }
    }
}

#[test]
fn each_lane_has_stronger_towers_but_cores_keep_their_own_stats() {
    let m = Siege::default();
    for team in 0..2 {
        let hero = Target::Hero(1 - team);
        let minion = Target::Unit((1 - team) * TROOPS);
        let core = m.posts[core_id(team)];
        assert_eq!((core.hp, core.max), (656., 656.));
        assert_eq!(core.shot_damage(hero), 27.);
        assert_eq!(core.shot_damage(minion), 25.);
        for lane in 0..2 {
            let bastion = m.posts[bastion_id(team, lane)];
            assert_eq!((bastion.hp, bastion.max), (605., 605.));
            for (tier, hp) in [680., 745., 815.].into_iter().enumerate() {
                let tower = m.posts[post_id(team, lane, tier)];
                assert_eq!((tower.hp, tower.max), (hp, hp));
                assert_eq!(tower.shot_damage(hero), 28.75);
                assert_eq!(tower.shot_damage(minion), 31.25);
            }
        }
    }
}

#[test]
fn three_towers_on_each_side_of_each_road_have_an_order() {
    let mut m = Siege::default();
    assert_eq!(m.posts.iter().filter(|p| !p.core()).count(), 16);
    for team in 0..2 {
        let core = core_id(team);
        assert!(!m.vulnerable(core));
        for lane in 0..2 {
            for (tier, &x) in ROWS.iter().enumerate() {
                let id = post_id(team, lane, tier);
                assert_eq!(m.vulnerable(id), tier == 0);
                assert_eq!(m.posts[id].p, lane_at(lane, sign(team) * x, 58.));
                let next = if tier == 2 { core } else { id + 1 };
                assert!(
                    dist(m.posts[id].p, m.posts[next].p)
                        > m.posts[id].reach() + m.posts[next].reach() + 150.
                );
            }
        }
        let lane = team;
        let gate = post_id(team, lane, 2);
        let hp = m.posts[gate].max;
        m.damage_post(gate, 100., Some((Scorch, HitSound::Normal)));
        assert_eq!(m.posts[gate].hp, hp);
        for tier in 0..3 {
            let id = post_id(team, lane, tier);
            assert!(m.vulnerable(id));
            m.damage_post(id, 5000., None);
            assert!(!m.posts[id].alive());
            assert_eq!(m.vulnerable(core), tier == 2);
        }
        assert!(m.posts[post_id(team, 1 - lane, 0)].alive());
        m.damage_post(core, 10000., None);
        assert_eq!(m.winner(), Some(if team == 0 { 1 } else { DRAW }));
    }
}

#[test]
fn three_crossings_and_both_spawn_yards_are_walkable() {
    let w = terrain();
    for x in [-CROSS, 0., CROSS, -SPAWN, SPAWN] {
        let p = at(x, -ROAD);
        // A single sweep is limited to 128 radii by World::move_circle.
        let mid = w.move_circle(p, [0., ROAD], RADIUS, HEIGHT).pos;
        assert!(dist(mid, at(x, 0.)) < 1.);
        let q = w.move_circle(mid, [0., ROAD], RADIUS, HEIGHT).pos;
        assert!(dist(q, at(x, ROAD)) < 1.);
    }
    for (p, _) in islands() {
        assert!(w.depth(p, RADIUS, HEIGHT) > 0.);
        let from = [p[0], HOME[1] - ROAD];
        assert!(w.move_circle(from, [0., 2. * ROAD], RADIUS, HEIGHT).pos[1] < HOME[1]);
    }
}

#[test]
fn expanded_valley_seals_all_four_diagonal_edges_and_both_spawn_yards() {
    let w = terrain();
    assert_eq!(HALF, [4650., 2075.]);
    for side in [-1., 1.] {
        for rail in [-1., 1.] {
            for step in 0..=20 {
                let x = HALF[0] - (HALF[0] + HALF[1] - CORNER) * step as f32 / 20.;
                let edge = at(side * x, rail * (CORNER - x));
                assert!(w.depth(edge, RADIUS, HEIGHT) > 0., "open corner {edge:?}");
            }
            let yard = at(side * SPAWN, rail * 80.);
            let end = w.move_circle(yard, [side * 700., 0.], RADIUS, HEIGHT).pos;
            assert!((sub(end, HOME)[0].abs() - HALF[0] + RADIUS).abs() < 0.1);
        }
    }
}

#[test]
fn opening_wave_is_symmetric_and_has_two_roles() {
    let (mut d, mut boards) = match_with([Scorch, Kumbaba]);
    for _ in 0..FIRST_WAVE {
        d.step(&mut boards, art(), [Command::default(); 2]);
    }
    let s = d.siege.as_ref().unwrap();
    for team in 0..2 {
        for lane in 0..2 {
            let us = s
                .units
                .iter()
                .filter(|u| u.alive() && u.team == team && u.lane == lane)
                .collect::<Vec<_>>();
            assert_eq!(us.len(), PACK);
            assert_eq!(us.iter().filter(|u| u.kind.ranged()).count(), 1);
        }
    }
    assert_eq!(s.next_wave(), WAVE - OPENING_LEAD);
    for _ in 0..WAVE * 3 {
        d.step(&mut boards, art(), [Command::default(); 2]);
    }
    let s = d.siege.as_ref().unwrap();
    assert_eq!(s.wave, 4);
    let hp = |team| {
        s.units
            .iter()
            .filter(|u| u.team == team)
            .map(|u| u.hp)
            .sum::<f32>()
    };
    assert!((hp(0) - hp(1)).abs() < 2., "blue {} red {}", hp(0), hp(1));
    assert!(s.posts.iter().all(|p| p.hp == p.max));
}

#[test]
fn uncontested_lanes_stay_even_across_recycled_unit_slots() {
    // Simulate ten minutes of only the lane logic. Neither hero leaves
    // the fountain, so both teams should meet on equal terms repeatedly.
    let (mut d, _) = match_with([Scorch, Scorch]);
    let map = d.siege.as_mut().unwrap();
    let mut peak = 0;
    for tick in 1..=600 * 60 {
        map.begin(&mut d.players, &d.initial, &mut d.labels);
        map.finish(&mut d.players);
        let alive = map.units.iter().filter(|u| u.alive()).count();
        peak = peak.max(alive);
        for id in 0..LINE_UNITS {
            let west = &map.units[id];
            let east = &map.units[id + TROOPS];
            if west.alive() || east.alive() {
                let [x, y] = sub(west.p, HOME);
                assert_eq!(
                    ([-x, y], west.hp, west.cooldown),
                    (sub(east.p, HOME), east.hp, east.cooldown),
                    "formation drift at tick {tick}, slot {id}"
                );
            }
        }
        if tick % (60 * 60) == 0 {
            for lane in 0..2 {
                let hp = [0, 1].map(|i| {
                    map.units
                        .iter()
                        .filter(|u| u.alive() && u.team == i && u.lane == lane)
                        .map(|u| u.hp)
                        .sum::<f32>()
                });
                assert!((hp[0] - hp[1]).abs() < 0.1, "lane {lane} at {tick}: {hp:?}");
            }
        }
    }
    assert!(map.wave >= 33);
    assert!(peak < 2 * TROOPS, "a lane is stalled");
    assert!(
        map.posts.iter().all(|p| p.hp == p.max),
        "idle pressure favours one lane"
    );
}

#[test]
fn respawn_gains_one_second_per_full_match_minute_at_death() {
    for (death_tick, seconds) in [
        (1, 12),
        (60 * 60 - 1, 12),
        (60 * 60, 13),
        (120 * 60 - 1, 13),
        (120 * 60, 14),
        (525 * 60, 20),
        (2400 * 60, 52),
    ] {
        let (mut d, mut b) = match_with([Kumbaba, Scorch]);
        let m = d.siege.as_mut().unwrap();
        m.time = death_tick - 1;
        for player in &mut d.players {
            player.roster.a.hp = 0.;
        }
        let idle = [Command::default(); 2];
        d.step(&mut b, art(), idle);
        for remaining in (1..=seconds * 60).rev() {
            let map = d.siege.as_ref().unwrap();
            assert_eq!(map.respawn, [remaining; 2]);
            assert_eq!(map.respawn_total, [seconds * 60; 2]);
            assert!(d.players.iter().all(|f| f.roster.a.hp <= 0.));
            d.step(&mut b, art(), idle);
        }
        assert_eq!(d.siege.as_ref().unwrap().respawn, [0; 2]);
        for (i, player) in d.players.iter().enumerate() {
            // Passive XP can cross level two during a long respawn.
            assert_eq!(player.roster.a.hp, player.roster.a.max_hp());
            assert_eq!(player.position, base(i));
        }
    }
}

#[test]
fn knockouts_respawn_without_resetting_structures_or_ending_match() {
    let (mut d, mut b) = match_with([StarBoy, Bekonto]);
    d.siege.as_mut().unwrap().posts[2].hp = 140.;
    d.players[0].roster.a.hp = 0.;
    d.players[0].roster.check_impact(base(0), 0.);
    for _ in 0..=BASE_RESPAWN {
        d.step(&mut b, art(), [Command::default(); 2]);
    }
    let s = d.siege.as_ref().unwrap();
    assert_eq!(s.deaths, [1, 0]);
    assert!(s.safe[0] > 0 && !s.down(0));
    assert_eq!(d.players[0].roster.a.hp, StarBoy.hp());
    assert_eq!(s.posts[2].hp, 140.);
    assert!(matches!(d.phase, Phase::Live(_)));
}

#[test]
#[ignore = "balance report, play a full deterministic siege per hero"]
fn lane_report() {
    let dual = std::env::var_os("DUAL_BOTS").is_some();
    let rivals = std::env::var_os("LANE_RIVALS").is_some();
    let rematch = std::env::var_os("LANE_REMATCH").is_some();
    let trace = std::env::var("LANE_TRACE")
        .ok()
        .map(|s| Hero::from_scene(&s));
    let limit = std::env::var("LANE_LIMIT")
        .ok()
        .and_then(|v| v.parse::<u32>().ok())
        .unwrap_or(if dual && trace.is_none() { 5400 } else { 720 });
    let enemy = std::env::var("LANE_HERO")
        .ok()
        .map_or(Scorch, |s| Hero::from_scene(&s));
    std::thread::scope(|scope| {
        for h in HEROES {
            if trace.is_some_and(|hero| hero != h) {
                continue;
            }
            scope.spawn(move || {
                let rival = if rivals {
                    super::super::session::Game::rival(h)
                } else {
                    enemy
                };
                let (mut d, mut boards) = match_with([h, rival]);
                if rematch {
                    // Same reset as a real rematch. With two intact lanes
                    // the bots now start south, but can still rotate freely.
                    d.reset_round();
                    d.phase = Phase::Live(LIMIT);
                }
                let mut stats = vec![];
                let mut milestones = [[0u32;2];2];
                let mut standing = [(0u32,O);2];
                let mut stalled = [0u32;2];
                let mut pickups = [0u32;2];
                let mut last = 0;
                for n in 0..(60 * limit) {
                    let m = d.siege.as_ref().unwrap();
                    let first = m.bot(&d, 0);
                    let second = if dual {
                        m.bot(&d, 1)
                    } else {
                        Command::default()
                    };
                    d.step(&mut boards, art(), [first, second]);
                    let m = d.siege.as_ref().unwrap();
                    for (i,c) in [first,second].into_iter().enumerate() {
                        let p = sub(d.players[i].position,HOME);
                        if m.regen[i]==globes::REGEN {pickups[i]+=1;}
                        for (j,lv) in [4,7].into_iter().enumerate() {
                            if m.progress[i].level()>=lv && milestones[i][j]==0 {milestones[i][j]=(n+1)/60;}
                        }
                        if m.down(i) || dist(standing[i].1,p)>36. || (c.mv==[0,0] && c.buttons & (1<<8)!=0) {
                            standing[i]=(n,p);
                        }
                        stalled[i]=stalled[i].max(n-standing[i].0);
                        if trace.is_some() && n%120==0 {
                            println!("TRACE {i} t={} p={:.0},{:.0} hp={:.0} mv={:?} at={:?} target={:?} kills={} camps={} idle={}", n/60,p[0],p[1],d.players[i].roster.a.hp,c.mv,c.point.map(|d| d/4),m.selected[i],m.kills[i],m.claims[i],(n-standing[i].0)/60);
                        }
                    }
                    let dead = m.posts.iter().filter(|p| !p.alive()).count();
                    if dead != last {
                        let taken = m
                            .posts
                            .iter()
                            .enumerate()
                            .filter(|(_, p)| !p.alive())
                            .map(|(i, _)| i)
                            .collect::<Vec<_>>();
                        stats.push((n / 60, taken));
                        last = dead;
                    }
                    if n % 3600 == 3599 {
                        let p = d.players[0].position;
                        let fort = m.posts.iter().map(|b| b.hp as i32).collect::<Vec<_>>();
                        println!(
                    "{h:?} t={} p={:.0},{:.0} hp={:.0}, posts={fort:?}, deaths={:?} kills={:?}",
                    (n + 1) / 60,
                    p[0],
                    p[1],
                    d.players[0].roster.a.hp,
                    m.deaths,
                    m.kills
                );
                    }
                    if matches!(d.phase, Phase::Finish(..)) {
                        break;
                    }
                }
                let m = d.siege.as_ref().unwrap();
                println!("PACE {h:?}/{rival:?} skills {milestones:?} globes {pickups:?} stationary {:?}", stalled.map(|n|n/60));
                println!("ENDSTATS {h:?}/{rival:?} xp {:?} levels {:?} camps {:?} takedowns {:?} personal towers {:?}",
                    m.progress.map(|p| p.xp), m.progress.map(|p| p.level()), m.claims, m.takedowns, m.tower_kills);
                println!(
                    "RESULT {h:?}/{rival:?} {:?} sec {} kills {:?} deaths {:?} towers {stats:?}",
                    m.winner(),
                    m.time / 60,
                    m.kills,
                    m.deaths
                );
                // Short single-hero traces may deliberately stop mid-match.
                // A balance run may not count an unfinished game as a result.
                if dual && trace.is_none() {
                    assert!(m.winner().is_some(),
                        "{h:?}/{rival:?} unfinished after {limit}s, increase LANE_LIMIT");
                }
            });
        }
    });
}

fn attack(p: V, target: V, frame: u32) -> Command {
    let mut keys = Keys {
        primary: frame.is_multiple_of(18),
        ..Keys::default()
    };
    keys.hero.attack_held = true;
    Command::from_keys(&keys, 0., Some(towards(p, target)), Some(target), false)
}

#[test]
fn actual_primary_shots_reach_structures_and_the_last_troop_slot() {
    for h in HEROES {
        for unit in [true, false] {
            for i in 0..2 {
                let (mut d, mut boards) = match_with([h, h]);
                let foe = 1 - i;
                let id = (foe + 1) * TROOPS - 1;
                let fort = post_id(foe, 1, 0);
                let m = d.siege.as_mut().unwrap();
                let p = if unit { at(0., ROAD) } else { m.posts[fort].p };
                if unit {
                    assert_eq!(Target::Unit(id).slot(), PER_SIDE + TROOPS);
                    m.units[id] = Unit {
                        team: foe,
                        lane: 1,
                        hp: MAX_SWORD_HP,
                        held: u8::MAX,
                        p,
                        ..Unit::default()
                    };
                }
                let radius = if matches!(h, Kumbaba | Colossus | Saya | Ghoul) {
                    57.
                } else {
                    161.
                };
                let mut start = [base(0), base(1)];
                start[i] = add(p, [sign(i) * radius, 0.]);
                d.stage(start);
                let mut damaged = false;
                for frame in 0..120 {
                    let mut keys = [Command::default(); 2];
                    keys[i] = attack(start[i], p, frame);
                    d.step(&mut boards, art(), keys);
                    let m = d.siege.as_ref().unwrap();
                    damaged = if unit {
                        m.units[id].hp < MAX_SWORD_HP
                    } else {
                        m.posts[fort].hp < m.posts[fort].max
                    };
                    if damaged {
                        break;
                    }
                }
                assert!(damaged, "{h:?} side {i} vs unit={unit} did not connect");
                assert_eq!(d.players[foe].roster.a.hp, h.hp(), "phantom hero hit");
            }
        }
    }
}

#[test]
fn the_core_has_the_final_word_and_rematch_starts_cleanly() {
    let (mut d, mut boards) = match_with([Scorch, Kumbaba]);
    let map = d.siege.as_mut().unwrap();
    let core = core_id(1);
    let at = map.posts[core].p;
    for tier in 0..3 {
        map.posts[post_id(1, 0, tier)].hp = 0.;
    }
    map.posts[core].hp = 1.;
    let start = add(at, [-170., 0.]);
    d.stage([start, base(1)]);
    for n in 0..94 {
        let c = attack(start, at, n);
        d.step(&mut boards, art(), [c, Command::default()]);
        if matches!(d.phase, Phase::Finish(..)) {
            break;
        }
    }
    assert!(matches!(d.phase, Phase::Finish(_, 0)));
    let map = d.siege.as_ref().unwrap();
    assert!(map.events.iter().any(|e| e.kind == EventKind::Shatter));
    let before = map.time;
    let hp = d.players[0].roster.a.hp;
    for _ in 0..FINISH {
        d.step(&mut boards, art(), [Command::default(); 2])
    }
    assert!(matches!(d.phase, Phase::Won(0)));
    assert_eq!(d.players[0].roster.a.hp, hp);
    let m = d.siege.as_ref().unwrap();
    assert!(m.events.is_empty() && m.time > before);
    d.step(
        &mut boards,
        art(),
        [Command::vote(Colossus), Command::default()],
    );
    assert!(matches!(d.phase, Phase::Won(0)));
    d.step(
        &mut boards,
        art(),
        [Command::default(), Command::vote(Bekonto)],
    );
    assert!(matches!(d.phase, Phase::Ready(_)));
    assert_eq!(d.round, 2);
    let m = d.siege.as_ref().unwrap();
    assert_eq!(m.wave, 0);
    assert!(m.posts.iter().all(|p| p.hp == p.max));
    for (i, p) in d.players.iter().enumerate() {
        assert_eq!(p.roster.hero(), [Colossus, Bekonto][i]);
        assert_eq!(p.roster.a.foes.len(), Siege::SLOTS);
        assert_eq!(m.progress[i], Progress::default());
        assert!(dist(p.position, base(i)) < 1.);
    }
}

#[test]
fn tower_sight_and_a_flying_shot_use_the_shooters_side_of_a_branch_wall() {
    for team in 0..2 {
        let enemy = 1 - team;
        for owner in [team, enemy] {
            let (mut d, mut boards) = full_kits([Elder; 2]);
            let id = post_id(team, 0, 0);
            let map = d.siege.as_mut().unwrap();
            map.wave = 3;
            let tower = map.posts[id].p;
            let mut pos = [O; 2];
            pos[team] = add(tower, [sign(enemy) * 48., 0.]);
            pos[enemy] = add(tower, [sign(enemy) * 232., 0.]);
            d.stage(pos);
            let mut keys = Keys::default();
            keys.skills[2] = true;
            let cast = Command::free_point(&keys, pos[1 - owner]);
            for frame in 0..80 {
                let mut cmds = [Command::default(); 2];
                if frame >= 9 {
                    cmds[owner] = if frame == 9 { cast } else { cast.hold() };
                }
                d.step(&mut boards, art(), cmds);
                if frame == 33 {
                    let map = d.siege.as_ref().unwrap();
                    assert_eq!(map.posts[id].focus, Some(Target::Hero(enemy)));
                    assert!(map.shots.iter().any(|b| b.source == Actor::Post(id)));
                }
            }
            let friendly = owner == team;
            assert_eq!(d.players[team].roster.a.clear(tower, pos[enemy]), friendly);
            let map = d.siege.as_ref().unwrap();
            assert_eq!(
                map.posts[id].focus,
                friendly.then_some(Target::Hero(enemy)),
                "team={team}, wall={owner}"
            );
            assert_eq!(
                d.players[enemy].roster.a.hp,
                Elder.hp() - if friendly { 28.75 } else { 0. }
            );
        }
    }
}

#[test]
fn allied_archers_see_and_hit_through_a_partners_wall_but_not_enemy_branches() {
    for owner in [2, 3] {
        let (mut d, mut boards) = Contest::new(art(), [Scorch, Scorch, Elder, Elder]).unwrap();
        d.set_siege();
        d.phase = Phase::Live(LIMIT);
        let m = d.siege.as_mut().unwrap();
        m.wave = 3;
        assert!(m.progress[owner].learn(B));
        let pos = [base(0), base(1), at(-130., -ROAD), at(68., -ROAD)];
        d.stage(pos);
        let mut keys = Keys::default();
        keys.skills[2] = true;
        let mut cmd = Command::free_point(&keys, pos[owner ^ 1]);
        for _ in 0..65 {
            let mut input = [Command::default(); 4];
            input[owner] = cmd;
            d.step(&mut boards, art(), input);
            cmd = cmd.hold();
        }
        let map = d.siege.as_mut().unwrap();
        let origin = at(-82., -ROAD);
        map.units[0] = Unit {
            team: 0,
            lane: 0,
            hp: MAX_SWORD_HP,
            kind: UnitKind::Archer,
            p: origin,
            ..Unit::default()
        };
        map.advance(&mut d.players);
        let arrow = map.shots.iter().any(|b| b.target == Target::Hero(3));
        assert_eq!(arrow, owner == 2);
        // The archer's side sees its partner's wall as open. A neutral
        // shooter at that same location is stopped by either wall.
        assert!(!Battlefield::clear_shot(
            &d.players, NEUTRAL, origin, pos[3]
        ));
        map.units[0].held = u8::MAX;
        for _ in 0..28 {
            map.advance(&mut d.players);
        }
        let hit = Elder.hp() - d.players[3].roster.a.hp;
        assert!((hit - if owner == 2 { 9. * 0.62 } else { 0. }).abs() < 0.001);
    }
}

// Grow a real wall, then keep the same collision snapshot while advancing
// just the siege actors. Changing the caster's seat must not move the wall.
fn wall_at(owner: usize, center: V) -> Duel {
    let (mut d, mut boards) = full_kits([Elder; 2]);
    d.siege.as_mut().unwrap().wave = 3;
    let mut pos = [base(0), base(1)];
    pos[owner] = add(center, [tempo::body(230.), 0.]);
    d.stage(pos);
    let mut keys = Keys::default();
    keys.skills[2] = true;
    let mut input = [Command::default(); 2];
    input[owner] = Command::free_point(&keys, center);
    for _ in 0..65 {
        d.step(&mut boards, art(), input);
        input[owner] = input[owner].hold();
    }
    assert_eq!(d.players[owner].roster.grove.branches(), 9);
    assert!(!d.players[owner ^ 1].roster.a.free(center, 1.));
    d
}

#[test]
fn returning_warden_is_stopped_by_either_teams_branch_wall() {
    let spawn = Unit::neutral(0).p;
    let center = add(spawn, [45., 0.]);
    let start = add(spawn, [90., 0.]);
    let stops = [0, 1].map(|owner| {
        let mut d = wall_at(owner, center);
        let m = d.siege.as_mut().unwrap();
        m.wild[0].p = start;
        for _ in 0..80 {
            m.jungle_turn(&d.players);
        }
        let stop = m.wild[0].p;
        assert!(
            stop[0] < start[0] && stop[0] > center[0],
            "owner={owner}, stop={stop:?}"
        );
        assert!(d.players[owner ^ 1].roster.a.free(stop, 16.));
        stop
    });
    assert_eq!(stops[0], stops[1]);
}

#[test]
fn marching_swords_pass_only_their_own_branch_wall() {
    let center = at(0., -ROAD);
    for owner in 0..2 {
        let initial = wall_at(owner, center);
        for team in 0..2 {
            let mut d = initial.clone();
            let mut pos = [base(0), base(1)];
            pos[team ^ 1] = add(center, [-sign(team) * 92., 0.]);
            d.stage(pos);
            let m = d.siege.as_mut().unwrap();
            let id = team * TROOPS;
            m.units[id] = Unit {
                team,
                file: 1,
                hp: MAX_SWORD_HP,
                p: add(center, [sign(team) * 74., 0.]),
                ..Unit::default()
            };
            for _ in 0..80 {
                m.advance(&mut d.players);
            }
            let stop = m.units[id].p;
            let crossed = (stop[0] - center[0]) * sign(team) < 0.;
            assert_eq!(
                crossed,
                team == owner,
                "team={team}, wall={owner}, stop={stop:?}"
            );
            assert_eq!(
                d.players[team].roster.a.clear(stop, pos[team ^ 1]),
                team == owner
            );
            assert!(d.players[team].roster.a.free(stop, 11.));
        }
    }
}

#[test]
fn a_yielding_or_displaced_sword_uses_its_own_teams_branch_wall_map() {
    let center = at(0., -ROAD);
    let start = add(center, [-24., 0.]);
    for owner in 0..2 {
        let initial = wall_at(owner, center);
        for team in 0..2 {
            for yield_to_hero in [true, false] {
                let mut d = initial.clone();
                d.stage([add(start, [-18., 0.]), base(1)]);
                let m = d.siege.as_mut().unwrap();
                let id = team * TROOPS;
                m.units[id] = Unit {
                    team,
                    held: 20,
                    hp: MAX_SWORD_HP,
                    p: start,
                    ..Unit::default()
                };
                if yield_to_hero {
                    d.players[0].input.mv = [1., 0.];
                    m.advance(&mut d.players);
                } else {
                    let slot = Target::Unit(id).slot();
                    d.players[team ^ 1].roster.a.foes[slot].p = add(start, [7., 0.]);
                    m.after_strikes(&mut d.players);
                }
                let stop = m.units[id].p;
                assert!(d.players[team].roster.a.free(stop, 11.));
                assert_eq!(
                    stop == add(start, [7., 0.]),
                    team == owner,
                    "team={team}, wall={owner}, yield={yield_to_hero}, stop={stop:?}"
                );
            }
        }
    }
}

#[test]
fn wave_escort_and_retaliation_change_tower_priority() {
    let (mut d, mut b) = match_with([Colossus, Scorch]);
    let id = post_id(1, 0, 0);
    let m = d.siege.as_mut().unwrap();
    let p = m.posts[id].p;
    let ally = add(p, [-190., 0.]);
    let rival = add(p, [60., 0.]);
    m.units[0] = Unit {
        p: add(p, [-212., 0.]),
        hp: MAX_SWORD_HP,
        ..Default::default()
    };
    d.stage([ally, rival]);
    d.step(&mut b, art(), [Command::default(); 2]);
    let m = d.siege.as_mut().unwrap();
    assert!(m.pushing[id]);
    assert_eq!(m.posts[id].focus, Some(Target::Unit(0)));
    m.hero_hit(1, rival, ally);
    d.step(&mut b, art(), [Command::default(); 2]);
    let m = d.siege.as_ref().unwrap();
    assert_eq!(m.posts[id].focus, Some(Target::Hero(0)));
    for _ in 0..45 {
        d.step(&mut b, art(), [Command::default(); 2]);
    }
    let m = d.siege.as_ref().unwrap();
    let alerts = m
        .events
        .iter()
        .filter(|e| e.kind == EventKind::Targeted && e.team == 0)
        .count();
    assert_eq!(alerts, 1, "one acquisition cue, not a ping on every shot");
}

#[test]
fn bots_on_both_sides_open_on_the_other_lane_after_a_rematch() {
    for h in HEROES {
        let (mut d, mut boards) = match_with([h, h]);
        for lane in 0..2 {
            if lane == 1 {
                d.reset_round();
                d.phase = Phase::Live(LIMIT);
            }
            for _ in 0..40 {
                let m = d.siege.as_ref().unwrap();
                let cmds = [m.bot(&d, 0), m.bot(&d, 1)];
                d.step(&mut boards, art(), cmds);
            }
            for (i, p) in d.players.iter().enumerate() {
                let delta = sub(p.position, HOME);
                assert!(
                    delta[1] * sign(lane) > 60.,
                    "{h:?} on team {i}, lane {lane}: {delta:?}"
                );
            }
        }
    }
}

#[test]
fn bot_rotates_through_a_passable_bridge_to_defend_either_side() {
    for i in 0..2 {
        let (mut d, mut boards) = match_with([Scorch, Scorch]);
        let mut start = [O; 2];
        start[i] = at(203. * sign(i), -ROAD);
        start[1 - i] = at(604. * sign(i), ROAD);
        d.stage(start);
        let mut crossed = false;
        for _ in 0..455 {
            let m = d.siege.as_ref().unwrap();
            let mut keys = [Command::default(); 2];
            keys[i] = m.bot(&d, i);
            d.step(&mut boards, art(), keys);
            let f = &d.players[i];
            assert!(f.roster.a.walls.depth(f.position, RADIUS, HEIGHT) < 0.6);
            if f.position[1] > HOME[1] + BANK {
                crossed = true;
                break;
            }
        }
        assert!(crossed, "team {i} stuck at {:?}", d.players[i].position);
    }
}

#[test]
fn respawn_protection_survives_movement_and_ends_on_offensive_inputs() {
    let (mut d, mut boards) = full_kits([Kumbaba, Scorch]);
    d.siege.as_mut().unwrap().safe = [SAFE; 2];
    let jog = Keys {
        mv: [0., -1.],
        ..Default::default()
    };
    let c = Command::from_keys(&jog, 0., Some([1., 0.]), None, false);
    d.step(&mut boards, art(), [c; 2]);
    assert_eq!(d.siege.as_ref().unwrap().safe, [SAFE - 1; 2]);
    let mut tab = Keys::default();
    tab.hero.tab = true;
    tab.hero.tab_held = true;
    let look = Command::from_keys(&tab, 0., None, None, false);
    assert_eq!(look.buttons, 0);
    d.step(&mut boards, art(), [look; 2]);
    assert_eq!(d.siege.as_ref().unwrap().safe, [SAFE - 2; 2]);
    let flurry = Keys { secondary: true, ..Default::default() };
    let mut fire = Keys::default();
    fire.hero.attack_held = true;
    let cmd = [flurry, fire].map(|k| Command::from_keys(&k, 0., None, None, false));
    d.step(&mut boards, art(), cmd);
    assert_eq!(d.siege.as_ref().unwrap().safe, [0; 2]);
}

#[test]
fn respawning_does_not_refresh_ultimates_or_replay_an_attack() {
    for pair in [[Bekonto, StarBoy], [Kumbaba, Scorch], [Abaraku, Colossus]] {
        let (mut d, mut b) = full_kits(pair);
        for f in &mut d.players {
            f.roster.a.cd[R] = 45.;
            f.roster.a.total[R] = 45.;
            f.roster.a.cd[C] = 3.;
            f.combat.skills.cooldown[2] = 25.;
            f.ward.inherit_recharge(R, f.ward.recharge(R).1);
            f.roster.a.hp = 0.;
            f.roster.check_impact(f.position, 0.);
        }
        let mut keys = Keys {
            primary: true,
            ..Keys::default()
        };
        keys.skills[2] = true;
        let spam = Command::from_keys(&keys, 0., None, None, false);
        for _ in 0..BASE_RESPAWN {
            d.step(&mut b, art(), [spam; 2]);
        }
        assert!(d.players.iter().all(|f| f.roster.a.foes[0].hidden));
        d.step(&mut b, art(), [Command::default(); 2]);
        for f in &d.players {
            let a = &f.roster.a;
            assert_eq!(a.hp, a.hero.hp());
            assert_eq!(a.cd[C], 0.);
            assert_eq!(a.total[R], 45.);
            assert!((a.cd[R] - 33.).abs() < 0.05, "{:?}: {}", a.hero, a.cd[R]);
            assert!((f.ward.recharge(R).0 - 13.).abs() < 0.05);
            assert!((f.combat.skills.cooldown[2] - 13.).abs() < 0.05);
            assert_eq!(f.action_counts(), [0; 8]);
        }
    }
}

#[test]
fn tower_armor_reduces_minion_hits_on_both_lanes_and_at_base_but_not_the_core() {
    let mut m = Siege::default();
    for team in 0..2 {
        for lane in 0..2 {
            for id in (0..3).map(|tier| post_id(team, lane, tier))
                .chain([bastion_id(team, lane)])
            {
                let before = m.posts[id].hp;
                m.damage_post(id, 100., None);
                assert_eq!(m.posts[id].hp, before - 90.);
                m.damage_post(id, 1000., None);
            }
        }
        let core = core_id(team);
        let before = m.posts[core].hp;
        m.damage_post(core, 100., None);
        assert_eq!(m.posts[core].hp, before - 100.);
    }
}

#[test]
fn escorted_and_solo_post_damage_stays_specific_to_the_hero() {
    for hero in HEROES {
        let (solo, core, wave) = match hero {
            Kumbaba | Colossus | Saya | Varek | Ghoul | Boran => (0.86, 1.15, 1.40),
            Scorch | Abaraku | Bekonto | StarBoy | Elder | WindDancer => (0.34, 0.72, 1.),
        };
        for supported in [false, true] {
            let mut m = Siege::default();
            m.posts[post_id(1, 1, 2)].hp = 0.;
            for (id, rate, received) in [
                (post_id(1, 0, 0), solo, 0.90),
                (bastion_id(1, 0), solo, 0.90),
                (core_id(1), core, 1.),
            ] {
                m.pushing[id] = supported;
                let before = m.posts[id].hp;
                m.damage_post(id, 100., Some((hero, HitSound::Normal)));
                let dealt = before - m.posts[id].hp;
                let expected = 100. * received * if supported { wave } else { rate };
                assert!(
                    (dealt - expected).abs() < 0.01,
                    "{hero:?} {id} dealt {dealt}"
                );
            }
        }
    }
}

#[test]
fn lash_and_blast_deal_full_minion_damage_up_to_their_range_on_both_sides() {
    for (hero, reach, damage) in [(Varek, 335., 14.), (Bekonto, 450., 14.144)] {
        let (initial, mut boards) = match_with([hero; 2]);
        let target = at(0., -ROAD);
        for side in [0, 1] {
            let foe = 1 - side;
            let id = (foe + 1) * TROOPS - 1;
            for range in [110., 173., 236., reach, reach + 1.] {
                let mut d = initial.clone();
                let mut start = [base(0), base(1)];
                start[side] = add(target, [range * sign(side), 0.]);
                d.stage(start);
                d.siege.as_mut().unwrap().units[id] = Unit {
                    team: foe,
                    hp: MAX_SWORD_HP,
                    held: u8::MAX,
                    p: target,
                    ..Default::default()
                };
                for frame in 0..25 {
                    let mut commands = [Command::default(); 2];
                    commands[side] = attack(start[side], target, frame);
                    d.step(&mut boards, art(), commands);
                }
                let dealt = MAX_SWORD_HP - d.siege.as_ref().unwrap().units[id].hp;
                let expected = if range <= reach { damage } else { 0. };
                assert!(
                    (dealt - expected).abs() < 0.001,
                    "{hero:?} side {side}, {range} dealt {dealt}"
                );
                assert_eq!(d.players[side].action_counts()[L], 1);
            }
        }
    }
}

#[test]
fn varek_bot_saves_whipnado_for_a_wave_and_hits_both_sides_of_the_lane() {
    let (mut d, mut boards) = full_kits([Varek, Scorch]);
    let p = at(0., -ROAD);
    d.stage([p, base(1)]);
    d.siege.as_mut().unwrap().units[TROOPS] = Unit {
        team: 1,
        lane: 0,
        hp: MAX_SWORD_HP,
        held: u8::MAX,
        p: add(p, [94., 0.]),
        ..Default::default()
    };
    assert!(!d.siege.as_ref().unwrap().bot(&d, 0).keys().skills[2]);
    let map = d.siege.as_mut().unwrap();
    map.units[TROOPS + 1] = Unit {
        p: add(p, [-98., 0.]),
        ..map.units[TROOPS]
    };
    for frame in 0..45 {
        let cmd = d.siege.as_ref().unwrap().bot(&d, 0);
        let k = cmd.keys();
        assert_eq!(k.skills[2], frame == 0);
        assert!(!k.hero.dash && !k.primary && !k.hero.attack_held);
        d.step(&mut boards, art(), [cmd, Command::default()]);
    }
    assert_eq!(d.players[0].roster.a.uses[B], 1);
    for soldier in &d.siege.as_ref().unwrap().units[TROOPS..TROOPS + 2] {
        assert!((MAX_SWORD_HP - soldier.hp - 2. * 11.).abs() < 0.0001);
    }
}

#[test]
fn varek_stake_flips_only_after_the_inner_post_is_exposed() {
    use crate::roster::duel::kit_tests::{at as cast, play};
    let (initial, mut boards) = full_kits([Varek, Scorch]);
    let post = post_id(1, 0, 1);
    for exposed in [false, true] {
        let mut d = initial.clone();
        let m = d.siege.as_mut().unwrap();
        if exposed {
            m.posts[post_id(1, 0, 0)].hp = 0.;
        }
        let p = m.posts[post].p;
        let before = m.posts[post].hp;
        d.stage([add(p, [-112., 0.]), base(1)]);
        play(&mut d, &mut boards, 0, cast(C, p), 22);
        let c = d.players[0].roster.varek.cast.unwrap();
        assert_eq!(c.hit, exposed);
        assert_eq!(c.target, exposed.then_some(Target::Post(post).slot()));
        let damage = before - d.siege.as_ref().unwrap().posts[post].hp;
        let expected = if exposed { 34. * 0.86 * 0.90 } else { 0. };
        assert!((damage - expected).abs() < 0.01);
        play(&mut d, &mut boards, 0, Command::default(), 27);
        assert_eq!(d.players[0].roster.a.z, if exposed { 74. } else { 0. });
        assert_eq!(d.players[0].action_counts()[C], 1);
    }
}

#[test]
fn varek_lethal_stake_detaches_from_the_vacant_slot_but_keeps_the_flip() {
    use crate::roster::duel::kit_tests::{at as cast, play};
    let (mut d, mut boards) = full_kits([Varek, Scorch]);
    let p = at(0., -ROAD);
    d.stage([add(p, [-110., 0.]), base(1)]);
    let id = 2 * TROOPS - 1;
    d.siege.as_mut().unwrap().units[id] = Unit {
        team: 1,
        hp: 1.,
        held: u8::MAX,
        p,
        ..Default::default()
    };
    play(&mut d, &mut boards, 0, cast(C, p), 22);
    let slot = Target::Unit(id).slot();
    assert_eq!(d.players[0].roster.varek.cast.unwrap().target, Some(slot));
    assert!(!d.siege.as_ref().unwrap().units[id].alive());
    play(&mut d, &mut boards, 0, Command::default(), 1);
    let c = d.players[0].roster.varek.cast.unwrap();
    assert!(c.hit);
    assert_eq!(c.target, None);
    play(&mut d, &mut boards, 0, Command::default(), 26);
    assert_eq!(d.players[0].roster.a.z, 74.);
}

#[test]
fn minion_hits_keep_their_damage_at_every_distance_for_all_heroes() {
    let ranges = [85., 173., 250., 450.];
    for hero in HEROES {
        let (mut d, _) = match_with([hero, Scorch]);
        let origin = at(0., -ROAD);
        d.stage([origin, base(1)]);
        let m = d.siege.as_mut().unwrap();
        let a = &mut d.players[0].roster.a;
        for (i, range) in ranges.into_iter().enumerate() {
            let id = TROOPS + i;
            m.units[id] = Unit {
                team: 1,
                p: add(origin, [range, 0.]),
                hp: MAX_SWORD_HP,
                ..Unit::default()
            };
            let slot = Target::Unit(id).slot();
            a.foes[slot].p = m.units[id].p;
            a.hit(slot, 10., [255; 3]);
        }
        m.after_strikes(&mut d.players);
        for (i, range) in ranges.into_iter().enumerate() {
            let dealt = MAX_SWORD_HP - m.units[TROOPS + i].hp;
            assert!((dealt - 10.).abs() < 0.001, "{hero:?} at {range} dealt {dealt}");
        }
    }
}

#[test]
fn melee_splash_reaches_both_edges_of_a_pack_without_repeated_contact() {
    // A single real Colossus punch sweeps two different hit-mask bits.
    let (mut d, mut boards) = match_with([Colossus, Scorch]);
    let center = at(0., -ROAD);
    d.stage([add(center, [-56., 0.]), base(1)]);
    let indexes = [TROOPS, 2 * TROOPS - 1];
    let m = d.siege.as_mut().unwrap();
    for (i, &id) in indexes.iter().enumerate() {
        m.units[id] = Unit {
            team: 1,
            lane: 0,
            hp: MAX_SWORD_HP,
            held: u8::MAX,
            p: add(center, [0., sign(i) * 22.]),
            ..Default::default()
        };
    }
    for n in 0..45 {
        let hit = if n == 0 {
            attack(d.players[0].position, center, 0)
        } else {
            Command::default()
        };
        d.step(&mut boards, art(), [hit, Command::default()]);
    }
    let m = d.siege.as_ref().unwrap();
    for id in indexes {
        let u = m.units[id];
        assert!(
            (MAX_SWORD_HP - u.hp - 13.).abs() < 0.1,
            "id {id} hp {}",
            u.hp
        );
    }
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp());
    assert_eq!(d.players[0].action_counts()[L], 1);
}

#[test]
fn return_fire_and_mega_waves_remain_fair_after_a_breach() {
    let mut m = Siege::default();
    let core = core_id(1);
    m.time = 5;
    m.damage_post(core, 12., Some((Scorch, HitSound::Normal)));
    assert!(m.posts.iter().all(|p| p.hit_at.is_none()));
    for tier in 0..3 {
        m.posts[post_id(1, 1, tier)].hp = 0.;
    }
    m.spawn(0);
    for team in 0..2 {
        for lane in 0..2 {
            let officers = m
                .units
                .iter()
                .filter(|u| {
                    u.alive() && u.team == team && u.lane == lane && u.kind == UnitKind::Mega
                })
                .count();
            assert_eq!(officers, usize::from(team == 0 && lane == 1));
        }
    }
    for t in [10, 16, 222, 230, 496] {
        m.time = t;
        m.damage_post(core, 12., None);
    }
    assert_eq!(
        m.events
            .iter()
            .filter(|e| e.kind == EventKind::Alarm)
            .count(),
        2
    );
    assert_eq!(m.posts[core].hit_at, Some(496));
    assert!(m.posts[core_id(0)].hit_at.is_none());
    assert_eq!(m.posts[core].hp, m.posts[core].max - 60.);
}

#[test]
fn the_map_flashes_only_damaged_living_structures() {
    let mut m = Siege::default();
    let outer = post_id(0, 0, 0);
    let next = outer + 1;
    assert_eq!(m.posts[outer].percent(), 100);
    m.time = 10;
    m.damage_post(next, 100., Some((Colossus, HitSound::Normal)));
    assert!(!m.posts[next].under_attack(10));
    m.damage_post(outer, 0.25, None);
    let tower = m.posts[outer];
    assert_eq!(tower.percent(), 99);
    assert!(tower.under_attack(10));
    assert!(tower.under_attack(153));
    assert!(!tower.under_attack(154));
    m.time = 155;
    m.damage_post(outer, (tower.hp - 0.25) / (1. - TOWER_ARMOR), None);
    assert_eq!(m.posts[outer].percent(), 1);
    assert!(m.posts[outer].under_attack(156));
    m.damage_post(outer, 5., None);
    assert_eq!(m.posts[outer].percent(), 0);
    assert!(!m.posts[outer].under_attack(156));
}

#[test]
fn ability_movement_keeps_every_kit_inside_the_world() {
    // Approach the edge of a bank, then turn across a bridge and dash at
    // the outer wall. Test with the same quantised aim and input as a peer.
    for pair in [[StarBoy, Colossus], [Bekonto, Abaraku], [Scorch, Kumbaba]] {
        for at_edge in [false, true] {
            let (mut d, mut b) = full_kits(pair);
            d.stage(std::array::from_fn(|i| {
                at(
                    sign(i) * 486.,
                    sign(i) * if at_edge { HALF[1] - 102. } else { BANK + 105. },
                )
            }));
            for n in 0..410 {
                let cmds = std::array::from_fn(|i| {
                    let p = d.players[i].position;
                    let axis = if at_edge { sign(i) } else { -sign(i) };
                    let v = dir([
                        if (115..248).contains(&n) {
                            -sign(i) * 3.
                        } else {
                            0.
                        },
                        axis,
                    ]);
                    let mut keys = Keys {
                        mv: v,
                        ..Keys::default()
                    };
                    keys.skills[0] = n == 0;
                    keys.hero.jump = matches!(n, 3 | 17 | 74 | 251 | 298);
                    keys.hero.space_held = (17..60).contains(&n) || (251..283).contains(&n);
                    keys.hero.dash = matches!(n, 1 | 82 | 158 | 231 | 315);
                    keys.skills[1] = n == 95;
                    keys.skills[2] = n == 167;
                    keys.secondary = n == 268;
                    keys.primary = n % 19 == 0;
                    Command::from_keys(&keys, 0., Some(v), Some(offset(p, v, 512.)), false)
                });
                d.step(&mut b, art(), cmds);
                for f in &d.players {
                    let a = &f.roster.a;
                    let depth = a.walls.depth(f.position, RADIUS, HEIGHT);
                    assert!(
                        depth.is_finite()
                            && f.position.iter().all(|v| v.is_finite())
                            && a.z.is_finite()
                    );
                    if !a.crossing && a.z < 1. {
                        assert!(
                            depth < 0.9,
                            "{:?} tick {n} depth {depth} at {:?}, edge {at_edge}",
                            a.hero,
                            f.position
                        );
                    }
                    let v = sub(f.position, HOME);
                    assert!(
                        v[0].abs() < HALF[0] + 1. && v[1].abs() < HALF[1] + 1.,
                        "{:?} escaped the arena in frame {n}",
                        a.hero
                    );
                }
            }
        }
    }
}

#[test]
fn one_wave_threatens_a_hero_without_bursting_them() {
    // No allied wave, tower or healing aura. The four troops must be a
    // real threat, while leaving time for a player to respond or cross.
    let (mut d, _) = match_with([Scorch, Kumbaba]);
    let place = at(0., -ROAD);
    d.stage([place, base(1)]);
    let m = d.siege.as_mut().unwrap();
    m.spawn(0);
    for u in &mut m.units {
        if u.team != 1 || u.lane != 0 || !u.alive() {
            *u = Unit::default();
            continue;
        }
        let [dx, dy] = match u.file {
            0 => [16., -31.],
            1 => [33., 0.],
            2 => [16., 31.],
            _ => [116., 0.],
        };
        u.p = add(place, [dx, dy]);
    }
    for tick in 1..=60 * 24 {
        m.time = tick;
        m.advance(&mut d.players);
        let hp = d.players[0].roster.a.hp;
        if tick == 60 * 5 {
            println!("Unassisted wave at five seconds: {hp:.2} HP remaining");
            assert!(hp > Scorch.hp() * 0.47 && hp < Scorch.hp() * 0.81);
        }
        if hp <= 0. {
            println!("Unassisted wave vs idle Scorch: {:.2}s", tick as f32 / 60.);
            assert!((11 * 60..=19 * 60).contains(&tick));
            return;
        }
    }
    panic!("wave cannot finish a stationary hero");
}

#[test]
fn patrol_precedes_the_next_wave_by_one_march_interval() {
    let (mut d, mut boards) = match_with([Scorch, Abaraku]);
    let mut times = Vec::new();
    for tick in 1..60 * 34 {
        d.step(&mut boards, art(), [Command::default(); 2]);
        let m = d.siege.as_ref().unwrap();
        let slot = times.len() * 2 * MAX_PACK + 1;
        if m.units[slot].alive() && dist(m.units[slot].p, at(0., -ROAD)) < 100. {
            times.push(tick);
            if times.len() == 2 {
                break;
            }
        }
    }
    assert_eq!(times.len(), 2);
    let delta = (times[1] - times[0]) as f32 / 60.;
    println!(
        "Patrol at {:.2}s, second wave +{delta:.2}s",
        times[0] as f32 / 60.
    );
    assert!((6 * 60..9 * 60).contains(&times[0]));
    assert!((16.5..=19.5).contains(&delta));
}

#[test]
fn poisoned_arrows_cannot_keep_ticking_on_stone() {
    let (mut d, mut boards) = match_with([Bekonto, Colossus]);
    let id = post_id(1, 0, 0);
    let fort = d.siege.as_ref().unwrap().posts[id];
    let place = add(fort.p, [-162., 0.]);
    d.stage([place, base(1)]);
    let mut shot = attack(place, fort.p, 0);
    shot.number = 1;
    d.step(&mut boards, art(), [shot, Command::default()]);
    for _ in 0..225 {
        d.step(&mut boards, art(), [Command::default(); 2]);
    }
    let lost = fort.hp - d.siege.as_ref().unwrap().posts[id].hp;
    // One unescorted hit. Poison would otherwise inflict six more ticks.
    assert!(
        (lost - 26. * 0.52 * 0.85 * 0.34 * 0.90).abs() < 0.02,
        "stone took {lost}"
    );
}

#[test]
fn saya_level_one_can_use_the_enemy_wave_to_land_on_a_hero() {
    use crate::roster::duel::kit_tests::{at as cast, play};
    let (mut d, mut boards) = match_with([Saya, Scorch]);
    let center = at(0., -ROAD);
    d.stage([add(center, [-254., 0.]), add(center, [204., 0.])]);
    let map = d.siege.as_mut().unwrap();
    assert_eq!(map.progress[0].level(), 1);
    assert!(!map.progress[0].has(JUMP));
    for (j, x) in [-102., 52.].into_iter().enumerate() {
        map.units[TROOPS + j] = Unit {
            team: 1,
            lane: 0,
            file: j,
            p: add(center, [x, 0.]),
            hp: MAX_SWORD_HP,
            held: u8::MAX,
            ..Default::default()
        };
    }
    play(&mut d, &mut boards, 0, cast(JUMP, center), 10);
    for j in 0..2 {
        let q = d.siege.as_ref().unwrap().units[TROOPS + j].p;
        play(&mut d, &mut boards, 0, cast(L, q), 16);
        let unit = &d.siege.as_ref().unwrap().units[TROOPS + j];
        assert!((unit.hp - (MAX_SWORD_HP - 16.)).abs() < 0.01);
        assert!(d.players[0].roster.a.z > 0.);
        assert_eq!(d.players[0].roster.swallow.rebounds, j as u32 + 1);
    }
    let goal = d.players[1].position;
    play(&mut d, &mut boards, 0, cast(L, goal), 19);
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 16.);
    assert_eq!(d.players[0].roster.a.z, 0.);
    assert_eq!(d.players[0].roster.swallow.rebounds, 2);
}

#[test]
fn each_hero_can_clear_a_sword_minion_with_base_attacks() {
    // Character-specific power, travel time and combo timing are real.
    // Hold the opponent in place so the clock excludes following a wave.
    for h in HEROES {
        let (mut d, mut boards) = match_with([h, StarBoy]);
        let target = at(0., -ROAD);
        let distance = if matches!(h, Kumbaba | Colossus | Saya | Ghoul) {
            57.
        } else {
            167.
        };
        let hero = add(target, [-distance, 0.]);
        d.stage([hero, base(1)]);
        let id = TROOPS;
        let m = d.siege.as_mut().unwrap();
        m.units[id] = Unit {
            team: 1,
            lane: 0,
            file: 1,
            p: target,
            hp: MAX_SWORD_HP,
            held: u8::MAX,
            ..Default::default()
        };
        let mut contacts = 0;
        let mut last_hp = MAX_SWORD_HP;
        let mut clear = None;
        let limit = 6 * 60;
        for tick in 0..limit {
            d.siege.as_mut().unwrap().units[id].held = u8::MAX;
            d.step(
                &mut boards,
                art(),
                [attack(hero, target, tick), Command::default()],
            );
            let hp = d.siege.as_ref().unwrap().units[id].hp;
            if hp < last_hp {
                contacts += 1;
            }
            if hp == 0. {
                clear = Some(tick + 1);
                break;
            }
            last_hp = hp;
        }
        let frames = clear.unwrap_or(limit);
        println!(
            "{h:?} vs sword unit: {:.2}s, {contacts} hits",
            frames as f32 / 60.
        );
        assert!(
            clear.is_some() && (2..=18).contains(&contacts),
            "{h:?} could not clear or one-shot a full soldier"
        );
    }
}

#[test]
fn an_unescorted_basic_pack_cannot_demolish_a_full_outer_tower() {
    let (mut d, _) = match_with([Scorch, Colossus]);
    let m = d.siege.as_mut().unwrap();
    let id = post_id(1, 0, 0);
    let tower = m.posts[id];
    m.spawn(0);
    for u in &mut m.units {
        if u.team == 0 && u.lane == 0 && u.alive() {
            u.p = add(
                tower.p,
                [
                    if u.kind.ranged() { -369. } else { -303. },
                    -58. + (u.file as f32 - 1.) * 39.,
                ],
            );
        } else {
            *u = Unit::default();
        }
    }
    for tick in 1..=60 * 24 {
        m.time = tick;
        m.advance(&mut d.players);
        if !m.units.iter().any(|u| u.alive()) {
            let lost = tower.hp - m.posts[id].hp;
            println!(
                "Unescorted tower wave: {:.1} HP ({:.1}%), cleared in {:.2}s",
                lost,
                100. * lost / tower.hp,
                tick as f32 / 60.
            );
            assert!(lost > tower.hp * 0.1 && lost < tower.hp * 0.78);
            return;
        }
    }
    panic!("wave survived tower too long");
}

#[test]
fn one_sky_volley_cannot_concentrate_a_whole_wave_on_the_hero() {
    // At a choke point every soldier can be under the same projected
    // footprint as a hero. Each guided arrow still has exactly one mark.
    let (mut d, mut boards) = full_kits([Bekonto, Scorch]);
    let target = at(0., -ROAD);
    d.stage([add(target, [-255., 0.]), target]);
    let m = d.siege.as_mut().unwrap();
    m.wave = 1;
    for u in &mut m.units[TROOPS..TROOPS + 4] {
        *u = Unit {
            team: 1,
            lane: 0,
            p: target,
            hp: MAX_SWORD_HP,
            held: u8::MAX,
            ..Default::default()
        };
    }
    for tick in 0..96 {
        for u in &mut d.siege.as_mut().unwrap().units[TROOPS..TROOPS + 4] {
            u.p = target;
        }
        let cmd = Command {
            buttons: LOCK
                | match tick {
                    0 => 1 << R,
                    51 => 1 << L,
                    _ => 0,
                },
            ..Default::default()
        };
        d.step(&mut boards, art(), [cmd, Command::default()]);
    }
    assert_eq!(d.players[0].roster.hunter.salvos, 1);
    let hp = d.players[1].roster.a.hp;
    assert!(
        (hp - (Scorch.hp() - 15.561)).abs() < 0.1,
        "hero has {hp} HP"
    );
    let m = d.siege.as_ref().unwrap();
    assert!(m.units[TROOPS..TROOPS + 4]
        .iter()
        .all(|u| u.hp > 0. && u.hp < MAX_SWORD_HP));
}

#[test]
fn each_quarter_cracks_once_and_only_the_first_lane_breaks_the_seal() {
    for team in 0..2 {
        let mut m = Siege::default();
        let outer = post_id(team, 0, 0);
        let heart = core_id(team);
        let cracks = |s: &Siege, core: bool| {
            s.events
                .iter()
                .filter(|e| e.kind == EventKind::Fracture { core })
                .count()
        };
        let opens = |s: &Siege| {
            s.events
                .iter()
                .filter(|e| e.kind == EventKind::Breach)
                .count()
        };
        // Locked and zero damage contacts should not leave scars.
        m.damage_post(heart, 800., None);
        assert_eq!(cracks(&m, true), 0);
        let quarter = TOWER_HP[0] * 0.25 / (1. - TOWER_ARMOR);
        m.damage_post(outer, quarter - 1., None);
        assert_eq!(cracks(&m, false), 0);
        m.damage_post(outer, 1., None);
        m.damage_post(outer, 3., None);
        assert_eq!(cracks(&m, false), 1);
        m.damage_post(outer, 2. * quarter, None);
        assert_eq!(m.posts[outer].damage_stage(), 3);
        assert_eq!(cracks(&m, false), 2);
        for lane in 0..2 {
            for tier in 0..3 {
                m.damage_post(post_id(team, lane, tier), 1000., None);
                assert_eq!(opens(&m), usize::from(lane > 0 || tier == 2));
            }
        }
        assert_eq!(cracks(&m, false), 2);
        assert_eq!(
            m.events
                .iter()
                .find(|e| e.kind == EventKind::Breach)
                .unwrap()
                .p,
            m.posts[heart].p
        );
        for n in 1..=4 {
            m.damage_post(heart, 164., None);
            assert_eq!(cracks(&m, true), n.min(3));
        }
        assert_eq!(opens(&m), 1);
        assert_eq!(m.winner(), Some((1 - team) as u8));
    }
}

#[test]
fn penetrating_attacks_do_not_ask_for_a_different_tower_while_sieging_the_right_one() {
    // A missed orb, Inferno Fist or Fault Line can reach a protected
    // building off screen while the player is still hitting the front one.
    for h in [Scorch, Colossus] {
        let (mut d, mut boards) = full_kits([h, Colossus]);
        let outer = post_id(1, 0, 0);
        let mut contacts = 0;
        // Allow the full march from the sanctuary on the expanded lane.
        for _ in 0..1980 {
            let input = d.siege.as_ref().unwrap().bot(&d, 0);
            d.step(&mut boards, art(), [input, Command::default()]);
            let map = d.siege.as_ref().unwrap();
            if map.selected[0] == Some(Target::Post(outer)) && map.posts[outer].alive() {
                contacts += 1;
                assert_eq!(map.backdoor[0], 0, "{h:?} on frame {}", d.frame);
                // The next check needs the second tower to still be locked.
                if contacts > 50 && map.posts[outer].hp < map.posts[outer].max {
                    break;
                }
            }
        }
        let m = d.siege.as_mut().unwrap();
        assert!(contacts > 20 && m.posts[outer].hp < m.posts[outer].max);
        let mid = post_id(1, 0, 1);
        assert_eq!(m.posts[mid].hp, m.posts[mid].max);
        m.selected[0] = Some(Target::Post(mid));
        m.damage_post(mid, 60., Some((h, HitSound::Normal)));
        assert!(m.backdoor[0] > 0 && m.posts[mid].hp == m.posts[mid].max);
        m.selected[0] = Some(Target::Post(outer));
        m.damage_post(outer, 9., Some((h, HitSound::Normal)));
        assert_eq!(m.backdoor[0], 0);
    }
}

#[test]
fn dying_during_flurry_releases_the_switch_lock_on_the_first_respawn_frame() {
    for frames in [1, 14] {
        let (mut d, mut boards) = full_kits([Kumbaba, Scorch]);
        d.stage([at(-80., ROAD), at(80., ROAD)]);
        let idle = Command::default();
        let mut keys = Keys {
            secondary: true,
            ..Default::default()
        };
        let cast = Command::from_keys(&keys, 0., Some([1., 0.]), None, false);
        for n in 0..frames {
            d.step(&mut boards, art(), [if n == 0 { cast } else { idle }, idle]);
        }
        assert!(d.players[0].ward.flurry_active());
        let f = &mut d.players[0];
        f.roster.a.hp = 0.;
        f.roster.check_impact(f.position, 0.);
        d.step(&mut boards, art(), [idle; 2]);
        assert_eq!(d.siege.as_ref().unwrap().respawn[0], BASE_RESPAWN);
        assert!(!d.captured(1));
        keys.secondary = false;
        keys.hero.choose = Bekonto as u8 + 1;
        let swap = Command::from_keys(&keys, 0., None, None, false);
        d.step(&mut boards, art(), [swap, idle]);
        assert_eq!(d.players[0].roster.hero(), Bekonto);
        assert_eq!(d.players[0].roster.a.hp, 0.);
        assert_eq!(d.siege.as_ref().unwrap().respawn[0], BASE_RESPAWN - 1);
        for _ in 1..BASE_RESPAWN {
            d.step(&mut boards, art(), [idle; 2]);
        }
        assert_eq!(d.players[0].roster.hero(), Bekonto);
        assert_eq!(d.players[0].roster.a.hp, Bekonto.hp());
        assert!(d.players[0].recharge(R).0 > 1.);
    }
}

#[test]
fn picking_while_down_keeps_the_timer_and_returns_the_new_hero_at_base() {
    let (mut d, mut boards) = match_with([Colossus, Scorch]);
    d.siege.as_mut().unwrap().time = 5 * 60 * 60;
    let duration = 17 * 60;
    let f = &mut d.players[0];
    f.roster.a.cd[R] = 30.;
    f.roster.a.hp = 0.;
    f.roster.check_impact(f.position, 0.);
    let idle = Command::default();
    d.step(&mut boards, art(), [idle; 2]);
    for t in 0..duration {
        let map = d.siege.as_ref().unwrap();
        assert_eq!(map.respawn[0], duration - t);
        assert!(map.down(0));
        assert_eq!(d.players[0].roster.a.hp, 0.);
        let mut keys = Keys::default();
        keys.hero.choose = match t {
            30 => 1,
            500 => 2,
            _ if t == duration - 1 => 5,
            _ => 0,
        };
        let choice = Command::from_keys(&keys, 0., None, None, false);
        d.step(&mut boards, art(), [choice, idle]);
    }
    let map = d.siege.as_ref().unwrap();
    assert!(!map.down(0));
    assert_eq!(map.safe[0], SAFE);
    assert_eq!(map.deaths[0], 1);
    let p = &d.players[0];
    assert_eq!(p.roster.hero(), Bekonto);
    assert_eq!(p.roster.a.hp, Bekonto.hp());
    assert_eq!(p.position, base(0));
    assert!((p.recharge(R).0 - 13.).abs() < 0.1);
}

#[test]
fn towers_respond_to_the_actual_aggressor_on_either_team_in_two_vs_two() {
    for home in 0..2 {
        let enemy = home ^ 1;
        let (mut d, mut boards) = Contest::new(art(), [Scorch; 4]).unwrap();
        d.set_siege();
        d.phase = Phase::Live(LIMIT);
        let id = post_id(home, 0, 0);
        let map = d.siege.as_mut().unwrap();
        let p = map.posts[id].p;
        let side = sign(enemy);
        let unit = enemy * TROOPS;
        map.units[unit] = Unit {
            team: enemy,
            hp: MAX_SWORD_HP,
            p: add(p, [212. * side, 0.]),
            ..Default::default()
        };
        let mut positions = d.players.each_ref().map(|p| p.position);
        positions[home + 2] = add(p, [-70. * side, 0.]);
        positions[enemy] = add(p, [85. * side, 0.]);
        positions[enemy + 2] = add(p, [155. * side, 0.]);
        d.stage(positions);
        d.step(&mut boards, art(), [Command::default(); 4]);
        assert_eq!(
            d.siege.as_ref().unwrap().posts[id].focus,
            Some(Target::Unit(unit))
        );
        d.players[enemy + 2]
            .roster
            .a
            .hit(Target::Hero(home + 2).slot(), 12., SUN);
        d.step(&mut boards, art(), [Command::default(); 4]);
        let map = d.siege.as_ref().unwrap();
        assert_eq!(map.posts[id].focus, Some(Target::Hero(enemy + 2)));
        assert_eq!(map.posts[id].aggressor, Some(enemy + 2));
        for _ in 0..67 {
            d.step(&mut boards, art(), [Command::default(); 4]);
        }
        assert!(d.players[enemy + 2].roster.a.hp < Scorch.hp());
        assert_eq!(d.players[enemy].roster.a.hp, Scorch.hp());
        assert_eq!(d.players[home].roster.a.hp, Scorch.hp());
    }
}

#[test]
fn archers_can_pick_both_enemies_and_will_not_damage_their_other_ally() {
    for home in 0..2 {
        for target in [home ^ 1, (home ^ 1) + 2] {
            let (mut d, mut boards) = Contest::new(art(), [Colossus; 4]).unwrap();
            d.set_siege();
            d.phase = Phase::Live(LIMIT);
            let center = at(0., -ROAD);
            let mut positions = d.players.each_ref().map(|p| p.position);
            positions[target] = add(center, [95., 0.]);
            positions[home + 2] = add(center, [22., 0.]);
            d.stage(positions);
            let map = d.siege.as_mut().unwrap();
            map.units[home * TROOPS] = Unit {
                team: home,
                hp: MAX_ARCHER_HP,
                kind: UnitKind::Archer,
                p: center,
                ..Default::default()
            };
            d.step(&mut boards, art(), [Command::default(); 4]);
            assert_eq!(
                d.siege.as_ref().unwrap().shots[0].target,
                Target::Hero(target)
            );
            for _ in 0..29 {
                d.step(&mut boards, art(), [Command::default(); 4]);
            }
            assert!(d.players[target].roster.a.hp < Colossus.hp());
            assert_eq!(d.players[home + 2].roster.a.hp, Colossus.hp());
        }
    }
}

#[test]
fn bots_do_not_read_a_sudden_dodge_or_snap_back_to_the_rival() {
    for h in HEROES {
        let (mut d, mut boards) = full_kits([h, Scorch]);
        let p = at(-130., -ROAD);
        let q = at(130., -ROAD);
        d.stage([p, q]);
        for _ in 0..15 {
            d.step(&mut boards, art(), [Command::default(); 2]);
        }
        let m = d.siege.as_ref().unwrap();
        let original = m.bot(&d, 0);
        assert!(original.unassisted());
        assert_eq!(original.buttons & LOCK, 0);
        assert_eq!(
            Command::decode(original.encode(10, 9, 0), 10).unwrap().0,
            original
        );
        // Keep the new position inside the normal aim magnet. There should
        // be no change in heading and no implicit hero selection.
        d.stage([p, add(q, [0., -5.])]);
        let bot = d.siege.as_ref().unwrap().bot(&d, 0);
        assert_eq!(original, bot);
        d.step(&mut boards, art(), [bot, Command::default()]);
        assert_eq!(d.players[0].combat.target, None, "{h:?}");
        assert!(d.players[0].roster.a.unassisted);
        // A normal human cursor still gets the original targeting rules.
        let mouse = attack(p, q, 1);
        d.step(&mut boards, art(), [mouse, Command::default()]);
        assert_eq!(d.players[0].combat.target, Some(0), "{h:?}");
        assert!(!d.players[0].roster.a.unassisted);
    }
}

#[test]
fn bot_fault_line_keeps_the_first_warning_and_allows_a_sidestep() {
    for dodge in [false, true] {
        let (mut d, mut boards) = full_kits([Colossus, Scorch]);
        d.stage([at(-135., -ROAD), at(135., -ROAD)]);
        for _ in 0..35 {
            d.step(&mut boards, art(), [Command::default(); 2]);
        }
        let ice = d.siege.as_ref().unwrap().bot(&d, 0);
        assert!(ice.keys().secondary);
        d.step(&mut boards, art(), [ice, Command::default()]);
        let axis = d.players[0].roster.ice.fault_windup().unwrap();
        let mut released = false;
        for t in 0..82 {
            let cmd = if released {
                Command::default()
            } else {
                d.siege.as_ref().unwrap().bot(&d, 0)
            };
            let mut k = Keys::default();
            if dodge && t < 55 {
                k.mv = [0., -1.];
            }
            d.step(
                &mut boards,
                art(),
                [cmd, Command::from_keys(&k, 0., None, None, false)],
            );
            if let Some((dir, ..)) = d.players[0].roster.ice.fault_view() {
                assert!(dist(axis, dir) < 0.001);
                released = true;
            }
        }
        assert!(released);
        assert_eq!(d.players[1].roster.a.hp == Scorch.hp(), dodge);
    }
}

#[test]
fn scorch_bot_saves_a_learned_dash_for_close_contacts() {
    let (mut d, mut boards) = full_kits([Scorch, Kumbaba]);
    d.stage([at(-65., -ROAD), at(65., -ROAD)]);
    for _ in 0..14 {
        d.step(&mut boards, art(), [Command::default(); 2]);
    }
    let cmd = d.siege.as_ref().unwrap().bot(&d, 0);
    assert!(cmd.unassisted() && cmd.keys().hero.dash && cmd.mv[0] < -100);
    d.siege.as_mut().unwrap().progress[0] = Progress::default();
    d.siege.as_mut().unwrap().progress[0].learn(Q);
    assert!(!d.siege.as_ref().unwrap().bot(&d, 0).keys().hero.dash);
}

#[test]
fn kumbaba_bot_starts_a_ground_combo_at_range_on_either_team() {
    for i in 0..2 {
        let mut heroes = [Scorch; 2];
        heroes[i] = Kumbaba;
        let (mut d, mut boards) = full_kits(heroes);
        d.stage([at(-56.25, -ROAD), at(56.25, -ROAD)]);
        // Isolate normal attacks from Flurry. Let the bot actually see the rival.
        d.players[i].ward.inherit_recharge(R, 10.);
        for _ in 0..15 {
            d.step(&mut boards, art(), [Command::default(); 2]);
        }
        let mut commands = [Command::default(); 2];
        for tick in 0..40 {
            let cmd = d.siege.as_ref().unwrap().bot(&d, i);
            if tick == 0 {
                assert!(cmd.keys().hero.attack_held && !cmd.keys().hero.jump);
                assert_eq!(cmd.mv, [0, 0]);
            }
            commands[i] = cmd;
            d.step(&mut boards, art(), commands);
        }
        assert!(d.players[i].action_counts()[L] >= 2);
        assert!(d.players[1 - i].roster.a.hp <= Scorch.hp() - 24.);
    }
}

#[test]
fn kumbaba_bot_closes_on_distant_soldiers_and_attacks_from_the_new_range() {
    for (hero, gap, attack) in [
        (Kumbaba, 113., false),
        (Kumbaba, 112.5, true),
        (Colossus, 150., true),
        (Colossus, 152., false),
    ] {
        let (mut d, mut boards) = full_kits([hero, Scorch]);
        let p = at(-80., -ROAD);
        d.stage([p, base(1)]);
        d.siege.as_mut().unwrap().units[TROOPS] = Unit {
            team: 1,
            p: add(p, [gap, 0.]),
            hp: MAX_SWORD_HP,
            held: u8::MAX,
            ..Default::default()
        };
        let cmd = d.siege.as_ref().unwrap().bot(&d, 0);
        assert_eq!(cmd.keys().hero.attack_held, attack);
        // A mobile Colossus can keep advancing during the first swing.
        assert_eq!(cmd.mv[0] > 0, hero == Colossus || !attack);
        if attack {
            for _ in 0..16 {
                let bot = d.siege.as_ref().unwrap().bot(&d, 0);
                d.step(&mut boards, art(), [bot, Command::default()]);
            }
            assert!(d.siege.as_ref().unwrap().units[TROOPS].hp < MAX_SWORD_HP);
        }
    }
}

#[test]
fn kumbaba_bot_uses_its_reach_at_camps_and_escorted_towers() {
    let (mut d, mut boards) = full_kits([Kumbaba, Scorch]);
    let camp = camp_center(0);
    d.stage([add(camp, [0., -100.]), base(1)]);
    d.siege.as_mut().unwrap().time = 24 * 60;
    let bot = d.siege.as_ref().unwrap().bot(&d, 0);
    assert!(bot.keys().hero.attack_held);
    assert_eq!(bot.mv, [0, 0]);
    for _ in 0..12 {
        let bot = d.siege.as_ref().unwrap().bot(&d, 0);
        d.step(&mut boards, art(), [bot, Command::default()]);
    }
    assert!(d.siege.as_ref().unwrap().wild[..2]
        .iter()
        .any(|u| u.hp < u.max()));

    let (mut d, mut boards) = full_kits([Kumbaba, Scorch]);
    let fort = post_id(1, 0, 0);
    let tower = d.siege.as_ref().unwrap().posts[fort].p;
    d.stage([add(tower, [-110., 0.]), base(1)]);
    let retreat = d.siege.as_ref().unwrap().bot(&d, 0);
    assert!(!retreat.keys().hero.attack_held && retreat.mv[0] < 0);
    let m = d.siege.as_mut().unwrap();
    m.escort[fort] = ESCORT_GRACE;
    m.pushing[fort] = true;
    for _ in 0..12 {
        let bot = d.siege.as_ref().unwrap().bot(&d, 0);
        assert!(bot.keys().hero.attack_held);
        d.step(&mut boards, art(), [bot, Command::default()]);
    }
    let post = d.siege.as_ref().unwrap().posts[fort];
    assert!(post.hp < post.max);
}

#[test]
fn kumbaba_auto_hits_the_nearest_hero_or_minion_and_cleaves_the_rest() {
    for first_hero in [true, false] {
        let (mut d, mut boards) = full_kits([Kumbaba, Scorch]);
        let p = at(0., -ROAD);
        let (hero_gap, minion_gap) = if first_hero { (55., 94.) } else { (94., 55.) };
        d.stage([p, add(p, [hero_gap, 0.])]);
        let map = d.siege.as_mut().unwrap();
        for (i, delta) in [[92., 32.], [minion_gap, 0.]].into_iter().enumerate() {
            map.units[TROOPS + i] = Unit {
                team: 1,
                p: add(p, delta),
                hp: MAX_SWORD_HP,
                held: u8::MAX,
                ..Default::default()
            };
        }
        let attack = Command::free_point(
            &Keys {
                primary: true,
                ..Default::default()
            },
            add(p, [150., 0.]),
        );
        for frame in 0..21 {
            d.step(
                &mut boards,
                art(),
                [
                    if frame == 0 { attack } else { attack.hold() },
                    Command::default(),
                ],
            );
        }
        let map = d.siege.as_ref().unwrap();
        let hero = Scorch.hp() - d.players[1].roster.a.hp;
        let soldier = |i: usize| MAX_SWORD_HP - map.units[TROOPS + i].hp;
        let (full, cleave) = if first_hero {
            (hero, soldier(1))
        } else {
            (soldier(1), hero)
        };
        assert!(
            (12.0..12.5).contains(&full),
            "first hero={first_hero} damage={full}"
        );
        assert!((cleave - full * 0.40).abs() < 0.001);
        assert!((soldier(0) - full * 0.40).abs() < 0.001);
    }
}

#[test]
fn melee_bot_does_not_wait_within_a_guarded_archers_range() {
    let (mut d, _) = full_kits([Kumbaba, Scorch]);
    let tower = d.siege.as_ref().unwrap().posts[post_id(1, 0, 0)].p;
    d.stage([add(tower, [-346., 0.]), base(1)]);
    let m = d.siege.as_mut().unwrap();
    m.time = 28;
    m.units[TROOPS] = Unit {
        team: 1,
        lane: 0,
        kind: UnitKind::Archer,
        hp: MAX_ARCHER_HP,
        p: add(tower, [-197., 0.]),
        ..Default::default()
    };
    let c = d.siege.as_ref().unwrap().bot(&d, 0);
    assert!(c.keys().skills[0] && c.mv[0] < -100);
}

#[test]
fn bot_repeater_aims_from_recent_motion_and_can_be_dodged() {
    for dodge in [false, true] {
        let (mut d, mut boards) = full_kits([Bekonto, Scorch]);
        d.stage([at(-155., -ROAD), at(155., -ROAD)]);
        // Isolate normal bolts from trap, net and Sky Volley damage.
        d.players[0].roster.a.cd[1..].fill(10.);
        for _ in 0..10 {
            d.step(&mut boards, art(), [Command::default(); 2]);
        }
        for tick in 0..24 {
            let bot = d.siege.as_ref().unwrap().bot(&d, 0);
            let mut k = Keys::default();
            if dodge && tick >= 2 {
                k.mv = [0., 1.];
            }
            d.step(
                &mut boards,
                art(),
                [bot, Command::from_keys(&k, 0., None, None, false)],
            );
            assert_eq!(d.players[0].combat.target, None);
        }
        assert_eq!(d.players[0].roster.hunter.shots, 1);
        assert_eq!(d.players[1].roster.a.hp == Scorch.hp(), dodge);
    }
}

#[test]
fn treant_obeys_the_second_enemy_slot_until_the_link_breaks_then_fights_the_wave() {
    let (mut original, mut boards) = Contest::new(art(), [Scorch, Scorch, Elder, StarBoy]).unwrap();
    original.set_siege();
    original.phase = Phase::Live(LIMIT);
    let m = original.siege.as_mut().unwrap();
    m.wave = 3;
    assert!(m.progress[2].learn(Q));
    let origin = at(0., -ROAD);
    let rival = add(origin, [61., 0.]);
    original.stage([base(0), base(1), add(origin, [-480., 0.]), rival]);
    let mut keys = Keys::default();
    keys.skills[0] = true;
    let mut summon = Command::free_point(&keys, origin);
    for _ in 0..26 {
        original.step(
            &mut boards,
            art(),
            [
                Command::default(),
                Command::default(),
                summon,
                Command::default(),
            ],
        );
        summon = summon.hold();
    }
    let p = original.players[2]
        .roster
        .grove
        .pet(elder::SAPLING)
        .unwrap()
        .0;
    assert!(dist(p, origin) < 0.1);
    for (range, ordered) in [(550., true), (551., false)] {
        let mut d = original.clone();
        let owner = add(p, [-range, 0.]);
        d.stage([base(0), base(1), owner, rival]);
        d.siege.as_mut().unwrap().units[TROOPS] = Unit {
            team: 1,
            lane: 0,
            hp: MAX_SWORD_HP,
            held: u8::MAX,
            p: add(p, [-53., 0.]),
            ..Unit::default()
        };
        let focus = Command::from_keys(&Keys::default(), 0., Some([1., 0.]), Some(rival), true);
        for _ in 0..48 {
            d.step(
                &mut boards,
                art(),
                [
                    Command::default(),
                    Command::default(),
                    focus,
                    Command::default(),
                ],
            );
        }
        let m = d.siege.as_ref().unwrap();
        assert_eq!(m.selected[2], Some(Target::Hero(3)));
        assert_eq!(
            d.players[3].roster.a.hp,
            StarBoy.hp() - if ordered { 9. } else { 0. }
        );
        assert_eq!(m.units[TROOPS].hp < MAX_SWORD_HP, !ordered);
        assert_eq!(d.players[2].roster.a.uses[Q], 1);
        assert_eq!(d.players[2].roster.grove.spears, 0);
    }
}

#[test]
fn treant_takes_minion_fire_but_a_flying_arrow_does_not_transfer_to_a_new_cast() {
    let (mut d, mut boards) = full_kits([Elder, Scorch]);
    d.siege.as_mut().unwrap().wave = 3;
    let origin = at(0., -ROAD);
    d.stage([add(origin, [-400., 0.]), base(1)]);
    let mut keys = Keys::default();
    keys.skills[0] = true;
    let mut summon = Command::free_point(&keys, origin);
    for _ in 0..26 {
        d.step(&mut boards, art(), [summon, Command::default()]);
        summon = summon.hold();
    }
    for index in 0..elder::SAPLINGS {
        let mut shot_case = d.clone();
        let victim = elder::SAPLING + index;
        let pos = shot_case.players[0].roster.grove.pet(victim).unwrap().0;
        let m = shot_case.siege.as_mut().unwrap();
        m.units[TROOPS] = Unit {
            team: 1,
            lane: 0,
            hp: MAX_SWORD_HP,
            kind: UnitKind::Archer,
            p: add(pos, [150., 0.]),
            ..Unit::default()
        };
        m.advance(&mut shot_case.players);
        let shot = m.shots.iter().find(|b| b.kind == EventKind::Arrow).unwrap();
        assert_eq!(
            shot.target,
            Target::Sapling {
                owner: 0,
                cast: 1,
                index
            }
        );
        for (replacement, expected) in [(false, 56.), (true, 65.)] {
            let mut branch = shot_case.clone();
            if replacement {
                branch.players[0].roster.grove.sapling_id += 1;
            }
            let map = branch.siege.as_mut().unwrap();
            for _ in 0..24 {
                map.advance(&mut branch.players);
            }
            assert!(map.shots.is_empty());
            for slot in elder::SAPLING..elder::PETS {
                let (_, ratio, _) = branch.players[0].roster.grove.pet(slot).unwrap();
                let hp = if slot == victim { expected } else { 65. };
                assert!(
                    (ratio * 65. - hp).abs() < 0.001,
                    "victim {victim}, slot {slot}"
                );
            }
        }
    }
}

#[test]
fn treant_pushes_the_correct_lane_without_granting_itself_structure_support() {
    for (owner, lane) in [(0, 0), (1, 1)] {
        let (mut d, mut boards) = full_kits([Elder; 2]);
        d.siege.as_mut().unwrap().wave = 3;
        let enemy = 1 - owner;
        let sign = sign(enemy);
        let id = post_id(enemy, lane, 0);
        let post = d.siege.as_ref().unwrap().posts[id];
        let here = add(post.p, [-sign * 640., 0.]);
        let origin = add(post.p, [-sign * 200., 0.]);
        let mut positions = [base(0), base(1)];
        positions[owner] = here;
        d.stage(positions);
        let mut keys = Keys::default();
        keys.skills[0] = true;
        for frame in 0..260 {
            let mut cmds = [Command::default(); 2];
            if frame == 0 {
                cmds[owner] = Command::free_point(&keys, origin);
            } else if frame == 25 {
                d.stage([base(0), base(1)]);
            } else if frame == 152 {
                let m = d.siege.as_mut().unwrap();
                let (pos, hp, _) = d.players[owner].roster.grove.pet(elder::SAPLING).unwrap();
                assert!(
                    matches!(m.posts[id].focus, Some(Target::Sapling { owner: i, .. }) if i == owner)
                );
                assert!((hp * 65. - 2.5).abs() < 0.001);
                assert!(
                    dist(pos, post.p) < 64.,
                    "owner {owner}, treant {pos:?}, post {:?}",
                    post.p
                );
                assert_eq!(m.posts[id].hp, post.hp);
                assert!(!m.pushing[id]);
                // A friendly wave can supply the bonus, but stays outside
                // of shooting and melee range so only the Treant does damage.
                m.units[owner * TROOPS] = Unit {
                    p: add(post.p, [-sign * 340., 0.]),
                    team: owner,
                    lane,
                    held: u8::MAX,
                    hp: MAX_SWORD_HP,
                    ..Unit::default()
                };
            }
            d.step(&mut boards, art(), cmds);
        }
        let m = d.siege.as_ref().unwrap();
        assert!(m.pushing[id]);
        assert!(d.players[owner].roster.grove.pet(elder::SAPLING).is_none());
        // The first Treant gets one supported swing before the lethal shot.
        // Its sibling remains in the lane for two more.
        assert!((m.posts[id].hp - (post.hp - 3. * 9. * 0.90)).abs() < 0.001);
        assert_eq!(m.posts[id + 1].hp, m.posts[id + 1].max);
    }
}

#[test]
fn elder_bot_uses_a_leaf_to_dive_on_a_packed_wave() {
    let (mut d, mut boards) = full_kits([Elder, Colossus]);
    let p = at(-285., -ROAD);
    d.stage([p, base(1)]);
    let m = d.siege.as_mut().unwrap();
    for j in 0..3 {
        m.units[TROOPS + j] = Unit {
            team: 1,
            lane: 0,
            hp: MAX_SWORD_HP,
            held: u8::MAX,
            p: add(p, [235., (j as f32 - 1.) * 33.]),
            ..Unit::default()
        };
    }
    let mut clicks = 0;
    for _ in 0..110 {
        let c = d.siege.as_ref().unwrap().bot(&d, 0);
        assert!(c.unassisted());
        let f = &d.players[0].roster;
        if f.grove.can_spiral() {
            assert!(!c.keys().hero.attack_held);
            if c.keys().primary {
                assert!(f.a.z > 25.);
                clicks += 1;
            }
        }
        d.step(&mut boards, art(), [c, Command::default()]);
    }
    assert_eq!(clicks, 1);
    let f = &d.players[0].roster;
    assert_eq!(f.a.uses[SHIFT], 1);
    assert_eq!(f.grove.dives, 1);
    for soldier in &d.siege.as_ref().unwrap().units[TROOPS..TROOPS + 3] {
        // The wave's maximum health grows at frame 60.
        assert!(soldier.max() - soldier.hp >= 25.);
    }
}

#[test]
fn elder_bot_breaks_its_basic_chain_to_raise_a_wall_and_throw_branches() {
    let (mut d, mut boards) = full_kits([Elder, Colossus]);
    let p = at(-165., -ROAD);
    let q = at(165., -ROAD);
    d.stage([p, q]);
    for slot in [R, E, C, SHIFT] {
        d.players[0].roster.a.cd[slot] = 12.;
    }
    d.step(&mut boards, art(), [attack(p, q, 0), Command::default()]);
    for _ in 0..300 {
        let c = d.siege.as_ref().unwrap().bot(&d, 0);
        assert!(c.unassisted());
        d.step(&mut boards, art(), [c, Command::default()]);
    }
    let f = &d.players[0].roster;
    assert!(f.a.uses[L] > 0);
    assert_eq!(f.a.uses[B], 1);
    assert_eq!(f.a.uses[Q], 1);
    assert!(f.grove.spears >= 2);
}

#[test]
fn elder_bot_saves_blooms_and_cover_for_enemies_instead_of_an_empty_tower() {
    let (mut d, mut boards) = full_kits([Elder, Scorch]);
    let fort = post_id(1, 0, 0);
    let tower = d.siege.as_ref().unwrap().posts[fort].p;
    let p = add(tower, [-370., 0.]);
    d.stage([p, base(1)]);
    for _ in 0..150 {
        let c = d.siege.as_ref().unwrap().bot(&d, 0);
        let k = c.keys();
        assert!(c.unassisted() && k.hero.attack_held);
        assert!(!k.hero.giant && !k.skills[2]);
        d.step(&mut boards, art(), [c, Command::default()]);
    }
    let post = d.siege.as_ref().unwrap().posts[fort];
    assert!(post.hp < post.max);

    // Re-evaluate the same sight line when a soldier arrives.
    let m = d.siege.as_mut().unwrap();
    m.units[TROOPS] = Unit {
        team: 1,
        lane: 0,
        hp: MAX_SWORD_HP,
        p: add(p, [205., 0.]),
        ..Unit::default()
    };
    let mut bloom = false;
    for _ in 0..45 {
        let c = d.siege.as_ref().unwrap().bot(&d, 0);
        bloom |= c.keys().hero.giant;
        d.step(&mut boards, art(), [c, Command::default()]);
    }
    assert!(bloom);
}

#[test]
fn bekonto_bot_uses_a_wave_to_attack_the_tower_without_a_hero_lock() {
    let (mut d, mut boards) = full_kits([Bekonto, Scorch]);
    let fort = post_id(1, 0, 0);
    let at = d.siege.as_ref().unwrap().posts[fort].p;
    let p = add(at, [-370., 0.]);
    d.stage([p, base(1)]);
    let m = d.siege.as_mut().unwrap();
    m.time = 8;
    for j in 0..3 {
        m.units[TROOPS + j] = Unit {
            team: 1,
            lane: 0,
            hp: MAX_SWORD_HP,
            held: u8::MAX,
            p: add(p, [150. + j as f32 * 34., 0.]),
            ..Unit::default()
        };
    }
    let opener = d.siege.as_ref().unwrap().bot(&d, 0);
    assert!(opener.keys().secondary);
    d.step(&mut boards, art(), [opener, Command::default()]);
    for _ in 0..160 {
        let c = d.siege.as_ref().unwrap().bot(&d, 0);
        assert!(c.unassisted());
        d.step(&mut boards, art(), [c, Command::default()]);
    }
    assert_eq!(d.players[0].roster.hunter.salvos, 5);
    let post = d.siege.as_ref().unwrap().posts[fort];
    assert!(post.hp < post.max);
}

#[test]
fn a_tower_and_a_soldier_cannot_start_flurry_or_consume_its_cooldown() {
    let (mut game, mut boards) = full_kits([Kumbaba, Colossus]);
    let map = game.siege.as_mut().unwrap();
    map.time = FIRST_WAVE + 1;
    let tower = map.posts[post_id(1, 0, 0)].p;
    let soldier = add(tower, [-29., 0.]);
    map.units[TROOPS] = Unit {
        team: 1,
        lane: 0,
        p: soldier,
        hp: MAX_SWORD_HP,
        held: u8::MAX,
        ..Default::default()
    };
    let start = add(tower, [-233., 0.]);
    game.stage([start, base(1)]);
    let cast = Keys {
        secondary: true,
        ..Default::default()
    };
    for target in [soldier, tower] {
        let aim = Command::from_keys(&cast, 0., Some([1., 0.]), Some(target), false);
        game.step(&mut boards, art(), [aim, Command::default()]);
        let caster = &game.players[0];
        assert_eq!(caster.action_counts()[R], 0);
        assert_eq!(caster.ward.recharge(R).0, 0.);
        assert_eq!(caster.position, start);
    }
}

#[test]
fn flurry_passes_the_tower_and_soldier_to_catch_only_the_second_enemy() {
    let (mut game, mut boards) = Contest::new(art(), [Kumbaba, Colossus, Scorch, Bekonto]).unwrap();
    game.set_siege();
    game.siege
        .as_mut()
        .unwrap()
        .progress
        .fill(Progress::base_kit());
    game.phase = Phase::Live(LIMIT);
    let fort = post_id(1, 0, 0);
    let m = game.siege.as_mut().unwrap();
    m.time = FIRST_WAVE + 1;
    let tower = m.posts[fort];
    let soldier = add(tower.p, [-29., 0.]);
    m.units[TROOPS] = Unit {
        team: 1,
        lane: 0,
        p: soldier,
        hp: MAX_SWORD_HP,
        held: u8::MAX,
        ..Default::default()
    };
    let start = add(tower.p, [-233., 0.]);
    let target = add(tower.p, [36., 0.]);
    game.stage([start, base(1), base(0), target]);
    let cast = Keys {
        secondary: true,
        ..Default::default()
    };
    let aim = Command::from_keys(&cast, 0., Some([1., 0.]), Some(soldier), false);
    for frame in 0..103 {
        let mut keys = [Command::default(); 4];
        keys[0] = if frame == 0 { aim } else { aim.hold() };
        game.step(&mut boards, art(), keys);
        if frame == 33 {
            assert!(game.captured(3));
            assert!(!game.captured(1));
            assert!(!game.captured(2));
        }
    }
    let m = game.siege.as_ref().unwrap();
    assert_eq!(m.posts[fort].hp, tower.hp);
    assert_eq!(m.units[TROOPS].hp, m.units[TROOPS].max());
    assert!((Bekonto.hp() - game.players[3].roster.a.hp - 62.1).abs() < 0.001);
    assert_eq!(
        game.players[0].roster.a.foes[Target::Hero(3).slot()].hit_count,
        5
    );
    assert!(!game.captured(3));
}

#[path = "economy_tests.rs"]
mod economy;

#[test]
fn permafrost_reaches_past_front_minions_and_draws_in_both_lane_and_neutral_targets() {
    let (mut d, mut boards) = full_kits([Colossus, Scorch]);
    let p = at(0., -ROAD);
    d.stage([p, add(p, [287., 0.])]);
    let m = d.siege.as_mut().unwrap();
    let front = add(p, [120., 0.]);
    let back = add(p, [292., -56.]);
    let wild = add(p, [292., 56.]);
    for (id, pos) in [(TROOPS, front), (TROOPS + 1, back)] {
        m.units[id] = Unit {
            team: 1,
            p: pos,
            lane: 0,
            file: 1,
            hp: MAX_SWORD_HP,
            held: 220,
            ..Default::default()
        };
    }
    m.wild[0].p = wild;
    m.wild[0].held = 220;
    let initial = m.wild[0].hp;
    let target = add(p, [290., 0.]);
    let c = super::super::kit_tests::at(C, target);
    for frame in 0..39 {
        let cmd = if frame == 0 { c } else { Command::default() };
        d.step(&mut boards, art(), [cmd, Command::default()]);
    }
    let m = d.siege.as_ref().unwrap();
    assert_eq!(m.units[TROOPS].hp, MAX_SWORD_HP);
    assert_eq!(d.players[1].roster.a.hp, Scorch.hp() - 26.);
    assert!(m.units[TROOPS + 1].hp < MAX_SWORD_HP);
    assert_eq!(m.wild[0].hp, initial - 26.);
    for pos in [m.units[TROOPS + 1].p, m.wild[0].p, d.players[1].position] {
        assert!(
            (140. ..205.).contains(&dist(p, pos)),
            "distance after C = {}",
            dist(p, pos)
        );
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod gates_qa;
