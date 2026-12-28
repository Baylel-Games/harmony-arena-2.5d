use super::*;

fn drink() -> Command {
    let mut keys = Keys::default();
    keys.hero.interact = true;
    Command::from_keys(&keys, 0., None, None, false)
}

#[test]
fn base_heals_sixty_percent_per_second_only_on_its_own_pad() {
    let (mut d, mut boards) = Contest::<4>::new(art(), [Colossus, Kumbaba, Saya, Scorch]).unwrap();
    d.set_siege();
    d.phase = Phase::Live(LIMIT);
    for f in &mut d.players {
        f.roster.a.hp = f.roster.hero().hp() * 0.1;
    }
    for _ in 0..60 {
        d.step(&mut boards, art(), [Command::default(); 4]);
    }
    for f in &d.players {
        assert!((f.roster.a.hp - f.roster.hero().hp() * 0.7).abs() < 0.02);
    }
    for _ in 0..35 {
        d.step(&mut boards, art(), [Command::default(); 4]);
    }
    assert!(d
        .players
        .iter()
        .all(|f| f.roster.a.hp == f.roster.hero().hp()));
    d.stage([
        base(1),
        base(0),
        add(base(0), [0., 112.]),
        add(base(1), [0., 112.]),
    ]);
    for f in &mut d.players {
        f.roster.a.hp = 42.;
    }
    d.siege
        .as_mut()
        .unwrap()
        .begin(&mut d.players, &d.initial, &mut d.labels);
    assert!(d.players.iter().all(|f| f.roster.a.hp == 42.));
}

#[test]
fn fountain_is_an_explicit_single_use_command_not_a_vote_attack_or_learn() {
    let cmd = drink();
    assert_eq!(Command::decode(cmd.encode(3, 1, 0), 3).unwrap().0, cmd);
    assert_eq!(cmd.hold(), Command::default());
    assert!(cmd.keys().hero.interact && !cmd.keys().secondary);
    assert!(cmd.switch_to().is_none() && cmd.learn_slot().is_none());
    let (mut d, mut boards) = match_with([Kumbaba, Scorch]);
    let p = d.siege.as_ref().unwrap().fountains[0].p;
    d.stage([p, base(1)]);
    let step = |d: &mut Duel, b: &mut Boards| d.step(b, art(), [cmd, Command::default()]);
    step(&mut d, &mut boards);
    assert_eq!(d.siege.as_ref().unwrap().fountain_cd[0], 0);
    d.players[0].roster.a.hp = 88.;
    d.players[1].roster.a.foes[0].stun = 1.;
    step(&mut d, &mut boards);
    assert_eq!(d.siege.as_ref().unwrap().fountain_cd[0], 0);
    d.players[1].roster.a.foes[0].stun = 0.;
    d.step(&mut boards, art(), [Command::default(); 2]);
    assert_eq!(d.siege.as_ref().unwrap().fountain_cd[0], 0);
    step(&mut d, &mut boards);
    assert_eq!(d.siege.as_ref().unwrap().fountain_cd[0], FOUNTAIN_CD);
    assert_eq!(d.players[0].action_counts(), [0; 8]);
    d.phase = Phase::Won(0);
    step(&mut d, &mut boards);
    assert_eq!(d.votes, [false; 2]);
}

#[test]
fn fountain_key_preserves_held_charges_and_aim_without_firing_an_ultimate() {
    let mut keys = Keys {
        mv: [0., 1.],
        sprint: true,
        hero: app::HeroKeys {
            guard_held: true,
            space_held: true,
            attack_held: true,
            ..Default::default()
        },
        ..Default::default()
    };
    let command = |k: &Keys| Command::from_keys(k, 0., Some([1., 0.]), Some(HOME), true);
    let held = command(&keys);
    keys.hero.interact = true;
    let c = command(&keys);
    let received = Command::decode(c.encode(12, 9, 0), 12).unwrap().0;
    let actual = received.keys();
    assert!(actual.hero.interact && !actual.secondary && !actual.primary);
    assert!(actual.hero.guard_held && actual.hero.space_held && actual.hero.attack_held);
    assert_eq!(received.hold(), held);
    assert!(actual.sprint);
}

#[test]
fn drink_heals_over_ten_seconds_away_from_well_and_shares_personal_cooldown() {
    let (mut d, mut boards) = Contest::<4>::new(art(), [Colossus; 4]).unwrap();
    d.set_siege();
    d.phase = Phase::Live(LIMIT);
    let wells = d.siege.as_ref().unwrap().fountains;
    let p = wells[0].p;
    d.stage([
        add(p, [35., 0.]),
        add(p, [0., 60.]),
        add(p, [-35., 0.]),
        base(1),
    ]);
    for f in &mut d.players {
        f.roster.a.hp = 60.;
    }
    let idle = Command::default();
    d.step(&mut boards, art(), [drink(), drink(), idle, idle]);
    let map = d.siege.as_mut().unwrap();
    assert_eq!(map.fountain_cd, [FOUNTAIN_CD, 0, 0, 0]);
    assert_eq!(map.fountain_hot, [FOUNTAIN_HOT, 0, 0, 0]);
    assert_eq!(d.players[0].roster.a.hp, 60.);
    // Both teammates can use the same well. A second well cannot reset the timer.
    map.drink(2, &d.players[2]);
    assert_eq!(map.fountain_cd[2], FOUNTAIN_CD);
    d.players[0].position = wells[1].p;
    d.players[0].roster.a.p = wells[1].p;
    map.damage_fountain(0, 1, Scorch, 300., HitSound::Normal);
    for tick in 1..=FOUNTAIN_HOT {
        map.tick_fountains(&mut d.players);
        if tick == 300 {
            assert!((d.players[0].roster.a.hp - 120.).abs() < 0.02);
            map.drink(0, &d.players[0]);
            assert_eq!(map.fountain_hot[0], 300);
        }
    }
    assert_eq!(map.fountain_hot, [0; 4]);
    assert!((d.players[0].roster.a.hp - 180.).abs() < 0.02);
    assert_eq!(d.players[1].roster.a.hp, 60.);
    for _ in FOUNTAIN_HOT..FOUNTAIN_CD - 1 {
        map.tick_fountains(&mut d.players);
    }
    map.drink(0, &d.players[0]);
    assert_eq!(map.fountain_cd[0], 1);
    map.tick_fountains(&mut d.players);
    map.drink(0, &d.players[0]);
    assert_eq!(map.fountain_cd[0], FOUNTAIN_CD);
}

#[test]
fn fountain_cooldown_survives_switch_and_death_but_hot_never_revives() {
    let (mut d, mut boards) = match_with([Kumbaba, Bekonto]);
    let p = d.siege.as_ref().unwrap().fountains[0].p;
    d.stage([p, base(1)]);
    d.players[0].roster.a.hp = 110.;
    let idle = Command::default();
    d.step(&mut boards, art(), [drink(), idle]);
    let mut keys = Keys::default();
    keys.hero.choose = Saya as u8 + 1;
    d.step(
        &mut boards,
        art(),
        [Command::from_keys(&keys, 0., None, None, false), idle],
    );
    assert_eq!(d.players[0].roster.hero(), Saya);
    assert_eq!(d.siege.as_ref().unwrap().fountain_cd[0], FOUNTAIN_CD - 1);
    d.players[0].roster.a.hp = 0.;
    d.step(&mut boards, art(), [drink(), idle]);
    assert_eq!(d.siege.as_ref().unwrap().fountain_hot[0], 0);
    assert!(d.siege.as_ref().unwrap().down(0));
    for _ in 0..BASE_RESPAWN {
        d.step(&mut boards, art(), [idle; 2]);
    }
    let map = d.siege.as_ref().unwrap();
    assert!(!map.down(0));
    assert_eq!(
        map.fountain_cd[0] as u32,
        FOUNTAIN_CD as u32 - BASE_RESPAWN - 2
    );
    d.reset_round();
    assert_eq!(d.siege.as_ref().unwrap().fountain_cd, [0; 2]);
}

#[test]
fn every_hero_can_damage_enemy_wells_on_both_sides_without_free_tower_credit() {
    for hero in HEROES {
        for i in 0..2 {
            let (mut d, mut boards) = match_with([hero; 2]);
            let id = (1 - i) * WELLS + 3;
            let p = d.siege.as_ref().unwrap().fountains[id].p;
            let mut start = [base(0), base(1)];
            let radius = if matches!(hero, Kumbaba | Colossus | Saya | Ghoul) {
                58.
            } else {
                161.
            };
            start[i] = add(p, [0., -radius]);
            d.stage(start);
            let mut aimed = false;
            for t in 0..120 {
                let mut cmds = [Command::default(); 2];
                cmds[i] = attack(start[i], p, t);
                d.step(&mut boards, art(), cmds);
                let map = d.siege.as_ref().unwrap();
                aimed |= map.selected[i] == Some(Target::Fountain(id));
                if map.fountains[id].hp < FOUNTAIN_HP {
                    break;
                }
            }
            let map = d.siege.as_mut().unwrap();
            assert!(
                aimed && map.fountains[id].hp < FOUNTAIN_HP,
                "{hero:?} seat {i}"
            );
            let prev = map.progress[i].xp;
            map.damage_fountain(id, i, hero, FOUNTAIN_HP, HitSound::Normal);
            map.damage_fountain(id, i, hero, FOUNTAIN_HP, HitSound::Normal);
            assert_eq!(map.fountains[id].hp, 0.);
            assert_eq!(
                map.events
                    .iter()
                    .filter(|e| e.kind == EventKind::Dry)
                    .count(),
                1
            );
            assert_eq!(map.tower_kills, [0; 2]);
            assert_eq!(map.progress[i].xp, prev);
            assert!(!map.vulnerable(core_id(1 - i)));
            assert_eq!(map.body(Target::Fountain(id)), None);
            d.step(&mut boards, art(), [Command::default(); 2]);
            assert_eq!(
                d.players[i].roster.a.foes[Target::Fountain(id).slot()].p,
                ABSENT
            );
        }
    }
}

#[test]
fn fountains_do_not_redirect_or_trap_minions_or_recruited_guards() {
    // Drop soldiers on the exact centre of each basin, as if knocked off
    // the road. Compare their route with the well alive and demolished.
    let (mut d, _) = match_with([Bekonto, Saya]);
    let map = d.siege.as_mut().unwrap();
    for post in &mut map.posts {
        post.hp = 0.;
    }
    for (id, well) in map.fountains.iter().enumerate() {
        let lane = (id % WELLS) / 2;
        let tier = if id.is_multiple_of(2) { 0 } else { 2 };
        let tower = map.posts[post_id(well.team, lane, tier)];
        assert!(lane_progress(well.p).abs() > lane_progress(tower.p).abs());
        assert!(dist(tower.p, well.p) < tower.reach());
        assert!(d.players[well.team].roster.a.free(well.p, 46.));
        for team in 0..2 {
            for (file, guard) in [(0, false), (3, false), (1, true)] {
                let mut live = map.clone();
                let index = team * TROOPS
                    + if guard {
                        LINE_UNITS
                    } else {
                        lane * PACK + file
                    };
                live.units[index] = Unit {
                    team,
                    lane,
                    file,
                    p: well.p,
                    hp: 100.,
                    owner: guard.then_some(team),
                    station: if guard { 3 } else { 1 },
                    kind: if file == 3 {
                        UnitKind::Archer
                    } else if guard {
                        UnitKind::Warden
                    } else {
                        UnitKind::Warrior
                    },
                    ..Default::default()
                };
                let mut broken = live.clone();
                broken.fountains[id].hp = 0.;
                for _ in 0..150 {
                    live.advance(&mut d.players);
                    broken.advance(&mut d.players);
                    assert_eq!(live.units[index].p, broken.units[index].p);
                }
                let unit = live.units[index];
                assert!(
                    dist(unit.p, well.p) > 145.,
                    "stuck at well {id} team {team} file {file}"
                );
                assert!(unit.alive() && unit.swing == 0);
                assert_eq!(live.fountains[id].hp, FOUNTAIN_HP);
            }
        }
    }
}

#[test]
fn fountain_range_team_obstruction_and_destroyed_state_are_enforced() {
    let (mut d, _) = match_with([Scorch, Scorch]);
    let map = d.siege.as_mut().unwrap();
    let f = &mut d.players[0];
    f.roster.a.hp = 70.;
    let well = map.fountains[0];
    f.position = add(well.p, [DRINK_RANGE + 1., 0.]);
    map.drink(0, f);
    assert_eq!(map.fountain_cd[0], 0);
    f.position = add(well.p, [DRINK_RANGE - 1., 0.]);
    f.roster.a.z = 42.;
    map.drink(0, f);
    assert_eq!(map.fountain_cd[0], 0);
    f.roster.a.z = 0.;
    let terrain = f.roster.a.walls.clone();
    f.roster.a.walls = World::new(vec![Collider::new(
        Solid::Round(12.),
        mix(f.position, well.p, 0.5),
        0.,
        1.,
        HEIGHT,
        usize::MAX,
    )]);
    map.drink(0, f);
    assert_eq!(map.fountain_cd[0], 0);
    f.roster.a.walls = terrain;
    map.damage_fountain(0, 0, Scorch, 999., HitSound::Normal);
    assert_eq!(map.fountains[0].hp, FOUNTAIN_HP);
    assert!(well.in_range(0, f));
    assert!(!well.in_range(1, f));
    map.damage_fountain(0, 1, Scorch, 999., HitSound::Normal);
    map.drink(0, f);
    assert_eq!(map.fountain_cd[0], 0);
}

#[test]
fn fountain_slots_and_rollback_keep_wells_distinct_from_neutrals_heroes_and_pets() {
    for team in 0..2 {
        for slot in 0..Battlefield::<MAX_PLAYERS>::SLOTS {
            let target = Target::from_slot(team, slot);
            assert_eq!(slot, target.slot());
            if (WELL_SLOT..WELL_SLOT + WELLS).contains(&slot) {
                assert_eq!(target, Target::Fountain(team * WELLS + slot - WELL_SLOT));
            }
        }
    }
    let (mut d, mut boards) = match_with([Colossus, Scorch]);
    let p = d.siege.as_ref().unwrap().fountains[0].p;
    d.stage([p, base(1)]);
    d.players[0].roster.a.hp = 100.;
    let start = d.clone();
    let mut run = |game: &mut Duel| {
        game.step(&mut boards, art(), [drink(), Command::default()]);
        for _ in 0..80 {
            game.step(&mut boards, art(), [Command::default(); 2]);
        }
        game.signature()
    };
    let hash = run(&mut d);
    let mut replay = start;
    assert_eq!(run(&mut replay), hash);
    replay.siege.as_mut().unwrap().fountain_cd[0] += 1;
    assert_ne!(hash, replay.signature());
    replay.siege.as_mut().unwrap().fountain_cd[0] -= 1;
    replay.siege.as_mut().unwrap().fountains[0].hp -= 5.;
    assert_ne!(hash, replay.signature());
}
