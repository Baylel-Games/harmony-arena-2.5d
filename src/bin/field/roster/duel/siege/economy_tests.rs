use super::*;
use crate::roster::progression::THRESHOLDS;

fn team_game() -> (Contest<4>, Stages<4>) {
    let (mut d, b) = Contest::new(art(), [Scorch, StarBoy, Kumbaba, Abaraku]).unwrap();
    d.set_siege();
    d.phase = Phase::Live(LIMIT);
    (d, b)
}

#[test]
fn varek_can_buy_all_seven_skills_on_the_wire_without_casting() {
    let (mut d, mut boards) = match_with([Varek, Saya]);
    d.siege.as_mut().unwrap().progress[0].gain(0, THRESHOLDS[6]);
    for slot in [B, R, SHIFT, JUMP, Q, E, C] {
        let packet = Command::learn(slot).encode(d.frame, 0, 0);
        let cmd = Command::decode(packet, d.frame).unwrap().0;
        d.step(&mut boards, art(), [cmd, Command::default()]);
        let p = d.siege.as_ref().unwrap().progress[0];
        assert_eq!(p.has(slot), Varek.supports_slot(slot));
    }
    let p = d.siege.as_ref().unwrap().progress[0];
    assert_eq!(p.points(), 0);
    assert!(p.has(JUMP) && p.has(R));
    assert_eq!(p.bot_pick(Varek), None);
    assert_eq!(d.players[0].action_counts(), [0; 8]);
}

#[test]
fn command_on_wire_cannot_buy_early_double_spend_or_stand_in_for_a_vote() {
    let (mut d, mut b) = team_game();
    for key in B..=JUMP {
        let c = Command::learn(key);
        let wire = c.encode(8, 3, 111);
        assert_eq!(Command::decode(wire, 8).unwrap().0, c);
        assert_eq!(c.learn_slot(), Some(key));
        assert_eq!(c.switch_to(), None);
        assert_eq!(c.hold(), Command::default());
        let keys = c.keys();
        assert!(!keys.primary && !keys.secondary && !keys.hero.giant && !keys.hero.jump);
    }
    for bad in [LEARN, LEARN | 8, LEARN | SWITCH | 2, LEARN | AIM | 3] {
        let packet = Command {
            buttons: bad,
            ..Default::default()
        }
        .encode(10, 9, 12);
        assert!(Command::decode(packet, 10).is_err());
    }
    d.phase = Phase::Ready(2);
    d.step(
        &mut b,
        art(),
        [
            Command::learn(R),
            Command::learn(B),
            Command::learn(C),
            Command::learn(E),
        ],
    );
    d.step(&mut b, art(), [Command::learn(SHIFT); 4]);
    let map = d.siege.as_mut().unwrap();
    for (i, key) in [SHIFT, B, C, E].into_iter().enumerate() {
        let p = map.progress[i];
        assert_eq!((p.xp, p.level(), p.points()), (0, 1, 0));
        assert!(p.has(key) && p.has(L) && !p.has(R));
    }
    map.progress[2].gain(0, THRESHOLDS[3]);
    d.step(&mut b, art(), [Command::learn(R); 4]);
    let map = d.siege.as_ref().unwrap();
    assert_eq!(map.progress.map(|p| p.has(R)), [false, false, true, false]);
    assert_eq!(map.progress[2].points(), 2);
    d.phase = Phase::Won(0);
    d.step(&mut b, art(), [Command::learn(C); 4]);
    assert_eq!(d.votes, [false; 4]);
    d.step(&mut b, art(), [Command::vote(Scorch); 4]);
    let map = d.siege.as_ref().unwrap();
    assert_eq!(map.progress, [Progress::default(); 4]);
}

#[test]
fn passive_xp_and_all_four_sources_are_personal_even_for_the_second_hero() {
    let (mut d, mut b) = team_game();
    for _ in 0..60 {
        d.step(&mut b, art(), [Command::default(); 4]);
    }
    let map = d.siege.as_mut().unwrap();
    assert_eq!(map.progress.map(|p| p.xp), [2; 4]);
    let id = TROOPS;
    let tower = post_id(1, 0, 0);
    let enemy_camp = 4;
    for target in [
        Target::Unit(id),
        Target::Post(tower),
        Target::Wild(enemy_camp),
    ] {
        let slot = target.slot();
        assert_eq!(Target::from_slot(1, slot), target);
        d.players[2].roster.a.hit(slot, 5000., SUN);
    }
    map.after_strikes(&mut d.players);
    assert_eq!(
        map.progress.map(|p| p.xp),
        [2, 2, 2 + MINION_XP + TOWER_XP + ELDER_XP, 2]
    );
    assert_eq!(map.kills, [0, 0, 1, 0]);
    assert_eq!(map.tower_kills, [0, 0, 1, 0]);
    assert_eq!(map.claims, [0; 4]);
    d.players[2]
        .roster
        .a
        .hit(Target::Hero(3).slot(), 5000., SUN);
    d.step(&mut b, art(), [Command::default(); 4]);
    let m = d.siege.as_ref().unwrap();
    assert_eq!(m.takedowns, [0, 0, 1, 0]);
    assert_eq!(m.deaths, [0, 0, 0, 1]);
    assert_eq!(
        m.progress.map(|p| p.xp),
        [2, 2, 2 + MINION_XP + TOWER_XP + ELDER_XP + HERO_XP, 2]
    );
    for _ in 0..48 {
        d.step(&mut b, art(), [Command::default(); 4]);
    }
    let m = d.siege.as_ref().unwrap();
    assert_eq!(m.takedowns, [0, 0, 1, 0]);
    assert_eq!(m.progress[3].xp, 3);
}

#[test]
fn minion_xp_includes_the_edge_and_never_stacks_with_the_last_hit() {
    for (offset, reward) in [(550., 8), (550.25, 0)] {
        let (mut d, _) = team_game();
        let p = at(0., -ROAD);
        d.stage([
            add(p, [-offset, 0.]),
            p,
            add(p, [35., 0.]),
            add(p, [72., 0.]),
        ]);
        let m = d.siege.as_mut().unwrap();
        m.spawn(0);
        m.units[TROOPS].p = p;
        m.units[TROOPS].globe = true;
        let slot = Target::Unit(TROOPS).slot();
        d.players[2].roster.a.foes[slot].p = p;
        // Two lethal contacts in the same step count as one kill.
        for _ in 0..2 {
            d.players[2].roster.a.hit(slot, 999., SUN);
        }
        m.after_strikes(&mut d.players);
        assert_eq!(m.progress.map(|v| v.xp), [reward, 0, 12, 0]);
        assert_eq!(m.kills, [0, 0, 1, 0]);
        assert_eq!(m.globes.len(), 1);
    }
}

#[test]
fn tower_minion_and_recruited_guard_kills_reward_each_nearby_enemy_of_the_victim() {
    for (kind, owner) in [
        (EventKind::Tower, None),
        (EventKind::Arrow, None),
        (EventKind::Sword, Some(3)),
    ] {
        let (mut d, _) = team_game();
        let p = at(0., -ROAD);
        // Seat 3 recruits the guard, then heads to the opposite lane.
        let other = if owner.is_some() {
            at(0., ROAD)
        } else {
            add(p, [300., 400.])
        };
        d.stage([p, add(p, [200., 0.]), add(p, [40., 0.]), other]);
        let m = d.siege.as_mut().unwrap();
        m.spawn(0);
        m.units[0].p = p;
        m.shots.push(Missile {
            source: if kind == EventKind::Tower {
                Actor::Post(post_id(1, 0, 0))
            } else {
                owner.map_or(Actor::Minion(1), Actor::Guard)
            },
            kind,
            team: 1,
            target: Target::Unit(0),
            start: pt(p, 30.),
            to: p,
            age: 0,
            travel: 1,
            force: 999.,
        });
        m.advance(&mut d.players);
        assert_eq!(
            m.progress.map(|v| v.xp),
            [0, 8, 0, if owner.is_some() { 12 } else { 8 }]
        );
        assert_eq!(m.kills, [0, 0, 0, u32::from(owner.is_some())]);
    }
}

#[test]
fn minion_and_guard_finishing_shots_keep_their_source_and_only_score_once() {
    let (mut d, _) = team_game();
    let p = at(0., -ROAD);
    d.stage([p, base(1), base(0), at(0., ROAD)]);
    let m = d.siege.as_mut().unwrap();
    let tower = post_id(0, 0, 0);
    let minion = Missile {
        source: Actor::Minion(1),
        start: pt(add(p, [60., 0.]), 30.),
        to: p,
        target: Target::Hero(0),
        team: 1,
        age: 0,
        travel: 1,
        force: 9999.,
        kind: EventKind::Arrow,
    };
    let guard = Missile {
        source: Actor::Guard(3),
        target: Target::Post(tower),
        to: m.posts[tower].p,
        ..minion
    };
    m.shots.extend([minion, guard, minion, guard]);
    m.finish(&mut d.players);
    assert_eq!(
        m.eliminations,
        [
            (Actor::Minion(1), Actor::Hero(0, Scorch)),
            (Actor::Guard(3), Actor::Post(tower)),
        ]
    );
    assert_eq!(m.deaths, [1, 0, 0, 0]);
    assert_eq!(m.tower_kills, [0, 0, 0, 1]);
    assert_eq!(d.team_kd(0), (0, 1));
    assert_eq!(d.team_kd(1), (1, 0));
    assert_eq!(d.player_kd(3), (0, 0));
}

#[test]
fn hero_deaths_credit_the_correct_team_or_neutral_source_once() {
    for (source, team, team_kills, owner_kills) in [
        (Actor::Post(post_id(1, 0, 0)), 1, 1, 0),
        (Actor::Guard(3), 1, 1, 1),
        (Actor::Wild("SPROUT"), NEUTRAL, 0, 0),
    ] {
        let (mut d, _) = team_game();
        let p = at(0., -ROAD);
        d.stage([p, base(1), base(0), at(0., ROAD)]);
        let m = d.siege.as_mut().unwrap();
        let shot = Missile {
            source,
            team,
            target: Target::Hero(0),
            start: pt(add(p, [60., 0.]), 30.),
            to: p,
            age: 0,
            travel: 1,
            force: 9999.,
            kind: EventKind::Arrow,
        };
        m.shots.extend([shot, shot]);
        m.finish(&mut d.players);
        m.finish(&mut d.players);
        assert_eq!(d.team_kd(0), (0, 1));
        assert_eq!(d.team_kd(1), (team_kills, 0));
        assert_eq!(d.player_kd(3), (owner_kills, 0));
    }
}

#[test]
fn duels_require_a_living_hero_in_the_circle_at_the_time_of_death() {
    let (mut d, _) = match_with([Scorch, Kumbaba]);
    let p = at(0., -ROAD);
    d.stage([p, add(p, [54., 0.])]);
    let m = d.siege.as_mut().unwrap();
    m.spawn(0);
    for (k, (hp, respawn, delta)) in [
        (0., 0, O),
        (50., 3, O),
        (50., 0, [400., 400.]),
        (50., 0, [330., 440.]),
    ]
    .into_iter()
    .enumerate()
    {
        d.players[0].roster.a.hp = hp;
        d.players[0].position = add(p, delta);
        m.respawn[0] = respawn;
        let id = TROOPS + k;
        m.units[id].p = p;
        m.units[id].hurt(999.);
        m.unit_fell(id, None, &m.xp_positions(&d.players));
        assert_eq!(m.progress.map(|v| v.xp), [if k == 3 { 8 } else { 0 }, 0]);
    }
    assert_eq!(m.kills, [0; 2]);
}

#[test]
fn burn_last_hit_pays_scorch_and_nearby_partner_without_igniting_buildings() {
    let (mut d, mut b) = team_game();
    let p = at(0., -ROAD);
    d.stage([
        add(p, [-300., 0.]),
        base(1),
        add(p, [425., 0.]),
        at(SPAWN, 65.),
    ]);
    let m = d.siege.as_mut().unwrap();
    m.spawn(0);
    let victim = &mut m.units[TROOPS];
    victim.p = p;
    // Leave one HP for the first burn tick after the full 10-damage hit.
    victim.hp = 11.;
    victim.held = 80;
    let tower = Target::Post(post_id(1, 0, 0)).slot();
    let minion = Target::Unit(TROOPS).slot();
    let fire = &mut d.players[0].combat.fire;
    for slot in [tower, minion] {
        fire.contacts[slot].add(10., Strike::touch([1., 0.]));
        fire.ignite(slot, true);
    }
    for _ in 0..27 {
        d.step(&mut b, art(), [Command::default(); 4]);
        assert_eq!(d.players[0].roster.a.foes[tower].burn.signature(), 0);
    }
    assert_eq!(d.siege.as_ref().unwrap().units[TROOPS].hp, 1.);
    d.step(&mut b, art(), [Command::default(); 4]);
    let m = d.siege.as_ref().unwrap();
    assert!(!m.units[TROOPS].alive());
    assert_eq!(m.kills, [1, 0, 0, 0]);
    assert_eq!(m.progress.map(|v| v.xp), [12, 0, 8, 0]);
    assert_eq!(d.players[0].roster.a.foes[minion].burn.signature(), 0);
}

#[test]
fn every_hero_starts_with_an_attack_and_plain_jump_but_no_specials() {
    for h in HEROES {
        let (mut d, mut b) = match_with([h, h]);
        let mut keys = Keys {
            skills: [true; 3],
            secondary: true,
            ..Default::default()
        };
        keys.hero.giant = true;
        keys.hero.dash = true;
        keys.hero.guard_held = true;
        let spam = Command::from_keys(&keys, 0., None, None, false);
        for _ in 0..15 {
            d.step(&mut b, art(), [spam; 2]);
        }
        assert_eq!(d.players[0].action_counts(), [0; 8], "{h:?} locked");
        let p = d.players[0].position;
        let mut peak = 0f32;
        for frame in 0..112 {
            let mut k = Keys::default();
            k.hero.jump = frame == 0 || frame == 11;
            k.hero.space_held = frame < 7 || (11..65).contains(&frame);
            let jump = Command::from_keys(&k, 0., Some([1., 0.]), None, false);
            d.step(&mut b, art(), [jump; 2]);
            peak = peak.max(d.players[0].roster.height());
        }
        let f = &d.players[0];
        assert!(peak > 5. && peak < 100., "{h:?} {peak}");
        assert!(dist(p, f.position) < 30., "{h:?} used special");
        assert!(f.roster.height() < 0.01);
        let v = attack(p, add(p, [340., 0.]), 0);
        for i in 0..61 {
            d.step(&mut b, art(), [if i == 0 { v } else { v.hold() }; 2]);
        }
        assert!(d.players[0].action_counts()[L] > 0, "{h:?} primary");
    }
}

#[test]
fn lifetimes_do_not_regrant_points_or_reset_a_bought_skill() {
    let (mut d, mut b) = match_with([Scorch, Colossus]);
    d.step(&mut b, art(), [Command::learn(Q); 2]);
    d.players[0].roster.a.hp = 0.;
    let mut keys = Keys::default();
    keys.hero.choose = Kumbaba as u8 + 1;
    let swap = Command::from_keys(&keys, 0., None, None, false);
    d.step(&mut b, art(), [Command::default(); 2]);
    d.step(&mut b, art(), [swap, Command::default()]);
    for _ in 0..BASE_RESPAWN {
        d.step(&mut b, art(), [Command::default(); 2]);
    }
    let m = d.siege.as_ref().unwrap();
    assert_eq!(d.players[0].roster.hero(), Kumbaba);
    assert!(!m.down(0));
    assert!(m.progress[0].has(Q));
    assert_eq!(m.progress[0].points(), 0);
    assert_eq!(m.progress[0].xp, 24);
}

#[test]
fn full_valley_coordinates_round_trip_and_curves_clear_collision() {
    let w = terrain();
    for p in [
        base(0),
        base(1),
        at(-HALF[0] + 11., -300.),
        at(HALF[0] - 11., 314.),
        at(2100., -HALF[1] + 29.),
    ] {
        let cmd = Command::free_point(&Keys::default(), p);
        let c = Command::decode(cmd.encode(3, 0, 0), 3).unwrap().0;
        assert!(dist(add(HOME, c.point.map(|d| d as f32 / POINT_SCALE)), p) < 0.18);
    }
    for lane in 0..2 {
        for j in -151..=151 {
            for flank in [-101., 0., 101.] {
                let p = lane_at(lane, j as f32 * END / 151., flank);
                assert!(w.depth(p, 16., HEIGHT) < 0.01, "{lane} {p:?}");
            }
        }
        for camp in (lane..CAMPS).step_by(2) {
            let from = camp_center(camp);
            let x = from[0] - HOME[0];
            let road = lane_at(lane, x, 0.);
            assert!(w.depth(from, 160., HEIGHT) < 0.01, "camp {camp}");
            assert!(dist(w.move_circle(from, sub(road, from), 24., HEIGHT).pos, road) < 0.1);
        }
    }
}

#[test]
fn camps_change_sides_on_the_last_kill_and_march_into_the_correct_lane() {
    for camp in 0..CAMPS {
        let (mut d, _) = team_game();
        let m = d.siege.as_mut().unwrap();
        let lane = camp % 2;
        let owner = 2 + (1 - camp_side(camp));
        let team = owner & 1;
        let other = owner ^ 1;
        let id = 2 * camp;
        m.strike_wild(id, other, Scorch, 500., Strike::touch([1., 0.]));
        assert!(!m.wild[id].alive() && m.wild[id + 1].alive());
        let siege = CampKind::of(camp) == CampKind::Siege;
        assert_eq!(m.progress[other].xp, if siege { 32 } else { ELDER_XP });
        assert!(m.units.iter().all(|u| !u.alive()));
        m.strike_wild(id + 1, owner, Abaraku, 500., Strike::touch([1., 0.]));
        m.strike_wild(id + 1, other, Abaraku, 500., Strike::touch([1., 0.]));
        assert_eq!(m.progress[owner].xp, if siege { 32 } else { GUARD_XP });
        assert_eq!(m.progress[owner - 2].xp, 0);
        assert_eq!(m.claims[owner], 1);
        assert_eq!(m.claims[other], 0);
        assert!(m.camp_timer[camp] > 0);
        let group = team * TROOPS + LINE_UNITS + id;
        assert_eq!(m.units.iter().filter(|u| u.alive()).count(), 2);
        for u in &m.units[group..group + 2] {
            assert_eq!(u.owner, Some(owner));
            assert_eq!(u.team, team);
            assert_eq!(u.lane, lane);
        }
        let tower = post_id(1 - team, lane, 0);
        // Keep all enemy structures in the path. Invaders must not run
        // past the outer tower if captured on the opposing half.
        for _ in 0..(60 * 28) {
            m.time += 1;
            m.advance(&mut d.players);
        }
        assert!(
            m.posts[tower].hp < m.posts[tower].max,
            "camp {camp} stayed behind the tower"
        );
        for u in &mut m.units[group..group + 2] {
            *u = Unit::default();
        }
        m.camp_timer[camp] = 1;
        m.jungle_turn(&d.players);
        assert!(m.wild[id].alive() && m.wild[id + 1].alive());
    }
}

#[test]
fn every_spawned_pack_has_one_random_carrier_and_one_pickup_on_death() {
    let (mut d, _) = team_game();
    let m = d.siege.as_mut().unwrap();
    let mut seen = [[0u8; 2]; 2];
    for wave in 0..18 {
        m.units.fill(Unit::default());
        m.globes.clear();
        m.spawn(0);
        for (team, lanes) in seen.iter_mut().enumerate() {
            for (lane, mask) in lanes.iter_mut().enumerate() {
                let carriers = m
                    .units
                    .iter()
                    .enumerate()
                    .filter(|(_, u)| u.alive() && u.team == team && u.lane == lane && u.globe)
                    .map(|(id, _)| id)
                    .collect::<Vec<_>>();
                assert_eq!(carriers.len(), 1, "{wave} {team} {lane}");
                let id = carriers[0];
                *mask |= 1 << m.units[id].file;
                let slot = Target::Unit(id).slot();
                d.players[1 - team].roster.a.foes[slot].p = m.units[id].p;
                for _ in 0..2 {
                    d.players[1 - team].roster.a.hit(slot, 999., SUN);
                }
            }
        }
        m.after_strikes(&mut d.players);
        assert_eq!(m.globes.len(), 4);
        assert!(m.units.iter().all(|u| !u.globe));
    }
    assert_eq!(seen, [[0b1111; 2]; 2]);
}

#[test]
fn globe_is_reserved_then_open_heals_over_time_and_only_shares_with_nearby_allies() {
    for nearby in [false, true] {
        let (mut d, _) = team_game();
        let p = at(0., -ROAD);
        d.stage([
            p,
            add(p, [4., 0.]),
            add(p, [if nearby { 144. } else { 330. }, 0.]),
            add(p, [98., 0.]),
        ]);
        let m = d.siege.as_mut().unwrap();
        for f in &mut d.players {
            f.roster.a.hp = 50.;
        }
        m.globes.push(globes::Globe {
            p,
            team: 0,
            born: 0,
        });
        m.collect_globes(&mut d.players);
        assert!(m.globes.is_empty());
        assert_eq!(
            m.regen,
            [globes::REGEN, 0, if nearby { globes::REGEN } else { 0 }, 0]
        );
        assert_eq!(d.players[0].roster.a.hp, 50.);
        for t in 1..=globes::REGEN {
            m.time += 1;
            m.collect_globes(&mut d.players);
            if t == globes::REGEN / 2 {
                let delta = d.players[0].roster.a.hp - 50.;
                assert!((delta - Scorch.hp() * 0.048).abs() < 0.02);
            }
        }
        for (i, f) in d.players.iter().enumerate() {
            let expected = if i == 0 || (i == 2 && nearby) {
                f.roster.hero().hp() * 0.096
            } else {
                0.
            };
            assert!((f.roster.a.hp - 50. - expected).abs() < 0.02);
            assert_eq!(m.progress[i].xp, 0);
        }
        d.players[0].position = base(0);
        m.globes.push(globes::Globe {
            p,
            team: 0,
            born: m.time,
        });
        m.time += globes::RESERVED - 1;
        m.collect_globes(&mut d.players);
        assert_eq!(m.globes.len(), 1);
        m.time += 1;
        m.collect_globes(&mut d.players);
        assert!(m.globes.is_empty());
        assert_eq!(m.regen, [0, globes::REGEN, 0, globes::REGEN]);
    }
}

#[test]
fn liora_first_ricochet_hits_the_second_camp_guard_for_seven() {
    let (mut d, mut boards) = match_with([WindDancer, Colossus]);
    let camp = 3;
    let start = add(camp_center(camp), [0., 170.]);
    d.stage([start, base(1)]);
    let first = 2 * camp;
    let target = d.siege.as_ref().unwrap().wild[first].p;
    d.step(&mut boards, art(), [attack(start, target, 0), Command::default()]);
    for _ in 1..30 {
        d.step(&mut boards, art(), [Command::default(); 2]);
    }
    let guards = &d.siege.as_ref().unwrap().wild[first..first + 2];
    assert_eq!(guards[0].max() - guards[0].hp, 11.);
    assert_eq!(guards[1].max() - guards[1].hp, 7.);
}

#[test]
fn actual_primary_attacks_can_clear_a_whole_camp_with_every_kit() {
    for (camp, h) in [3, 7]
        .into_iter()
        .flat_map(|camp| HEROES.map(|h| (camp, h)))
    {
        let (mut d, mut boards) = match_with([h, Colossus]);
        let first = 2 * camp;
        let home = camp_center(camp);
        let start = add(
            home,
            [
                0.,
                if matches!(h, Kumbaba | Colossus | Saya | Varek | Ghoul) {
                    38.
                } else {
                    170.
                },
            ],
        );
        d.stage([start, base(1)]);
        for n in 0..(60 * 32) {
            let map = d.siege.as_ref().unwrap();
            let Some(u) = map.wild[first..first + 2]
                .iter()
                .filter(|u| u.alive())
                .min_by(|a, b| {
                    dist(a.p, d.players[0].position).total_cmp(&dist(b.p, d.players[0].position))
                })
            else {
                break;
            };
            let p = d.players[0].position;
            let mut k = Keys {
                primary: n % 17 == 0,
                ..Default::default()
            };
            k.hero.attack_held = true;
            if matches!(h, Kumbaba | Colossus | Saya | Ghoul) && dist(p, u.p) > 46. {
                k.mv = towards(p, u.p);
            }
            let shot = Command::from_keys(&k, 0., Some(towards(p, u.p)), Some(u.p), false);
            d.step(&mut boards, art(), [shot, Command::default()]);
        }
        let m = d.siege.as_ref().unwrap();
        assert_eq!(
            m.claims,
            [1, 0],
            "{h:?} camp {camp} hp {} vs {} + {}",
            d.players[0].roster.a.hp,
            m.wild[first].hp,
            m.wild[first + 1].hp
        );
        let camp_xp = if camp == 3 { GUARD_XP + ELDER_XP } else { 64 };
        assert!(m.camp_timer[camp] > 0);
        assert_eq!(m.progress[0].xp, camp_xp + m.time / 30);
        println!(
            "{h:?} camp {camp}: {:.2}s, {:.0} hp left",
            m.time as f32 / 60.,
            d.players[0].roster.a.hp
        );
        assert_eq!(m.progress[1].xp, m.time / 30);
        assert!(m.units.iter().any(|u| u.owner == Some(0)));
        assert_eq!(m.deaths, [0, 0]);
    }
}

#[test]
fn aura_applies_the_right_incoming_factor_to_hero_and_minion_damage() {
    let (mut d, mut b) = full_kits([Abaraku, StarBoy]);
    d.stage([at(-220., -ROAD), at(234., -ROAD)]);
    let r = Command::from_keys(
        &Keys {
            secondary: true,
            ..Default::default()
        },
        0.,
        None,
        None,
        false,
    );
    d.step(&mut b, art(), [r, Command::default()]);
    // At 60 Hz Eclipse lands at tick 90 and expires at tick 630.
    for (tick, factor) in [(12, 0.5), (87, 0.5), (98, 0.7), (620, 0.7), (640, 1.)] {
        while d.frame < tick {
            d.step(&mut b, art(), [Command::default(); 2]);
        }
        let mut trial = d.clone();
        let m = trial.siege.as_mut().unwrap();
        let p = trial.players[0].position;
        m.last_damage[0] = m.time;
        m.shots.clear();
        m.shots.push(Missile {
            source: Actor::Minion(1),
            start: pt(add(p, [61., 0.]), 40.),
            to: p,
            target: Target::Hero(0),
            team: 1,
            age: 0,
            travel: 1,
            force: 10.,
            kind: EventKind::Arrow,
        });
        trial.players[1].roster.a.hit(0, 20., SUN);
        trial.players[0].roster.a.hp = 140.;
        trial.step(&mut b, art(), [Command::default(); 2]);
        let loss = 140. - trial.players[0].roster.a.hp;
        assert!(
            (loss - 30. * factor).abs() < 0.1,
            "tick {tick}, factor {factor} loss {loss}"
        );
    }
}
