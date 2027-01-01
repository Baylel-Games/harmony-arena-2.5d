use super::*;

fn close(a: f32, b: f32) {
    assert!((a - b).abs() < 0.001, "{a} vs {b}");
}

#[test]
fn middle_has_clear_banks_and_all_three_crossings_still_reach_both_lanes() {
    let w = terrain();
    close(lane_y(0.) * 2., 2200.);
    close(lane_y(FORK), 930.);
    for sign in [-1., 1.] {
        // A group can now pass between the river and the groves on either bank.
        for x in -130..=130 {
            let p = at(x as f32 * 20., sign * 400.);
            assert!(w.depth(p, 40., HEIGHT) < 0.01, "blocked riverbank {p:?}");
        }
        for bridge in [-CROSS, 0., CROSS] {
            for offset in [-120., 0., 120.] {
                let x = bridge + offset;
                let start = at(x, 0.);
                let end = at(x, sign * lane_y(x));
                let step = mul(sub(end, start), 0.5);
                let mid = w.move_circle(start, step, RADIUS, HEIGHT).pos;
                let arrived = w.move_circle(mid, step, RADIUS, HEIGHT).pos;
                assert!(dist(arrived, end) < 0.1, "blocked crossing {x}");
            }
        }
    }
}

#[test]
fn each_enemy_fort_adds_exactly_one_member_to_future_waves_on_its_road() {
    for team in 0..2 {
        for lane in 0..2 {
            let mut m = Siege::default();
            let defender = 1 - team;
            for step in 0..=4 {
                if step != 0 {
                    let id = m.lane_objective(defender, lane);
                    assert_eq!(
                        id,
                        if step == 4 {
                            bastion_id(defender, lane)
                        } else {
                            post_id(defender, lane, step - 1)
                        }
                    );
                    m.damage_post(id, 5000., None);
                }
                let old = m.units;
                let wave = m.wave;
                m.spawn(23);
                for (u, before) in m.units.iter().zip(&old) {
                    if before.alive() {
                        assert_eq!((u.hp, u.kind, u.p), (before.hp, before.kind, before.p));
                    }
                }
                for side in 0..2 {
                    for road in 0..2 {
                        let bonus = if (side, road) == (team, lane) {
                            step.min(3)
                        } else {
                            0
                        };
                        let fresh = m
                            .units
                            .iter()
                            .zip(&old)
                            .filter(|(u, b)| {
                                u.alive() && !b.alive() && u.team == side && u.lane == road
                            })
                            .map(|(u, _)| u)
                            .collect::<Vec<_>>();
                        let count = |kind| fresh.iter().filter(|u| u.kind == kind).count();
                        assert_eq!(fresh.len(), PACK + bonus);
                        assert_eq!(
                            count(UnitKind::Captain),
                            usize::from((wave + 1).is_multiple_of(3))
                        );
                        assert_eq!(
                            count(UnitKind::Warrior) + count(UnitKind::Captain),
                            3 + usize::from(bonus >= 1)
                        );
                        assert_eq!(count(UnitKind::Archer), 1 + usize::from(bonus >= 2));
                        assert_eq!(count(UnitKind::Mega), usize::from(bonus == 3));
                        assert_eq!(fresh.iter().filter(|u| u.globe).count(), 1);
                    }
                }
                // Keep one previous wave in transit and free any older slots.
                for (u, b) in m.units.iter_mut().zip(old) {
                    if b.alive() {
                        *u = Unit::default();
                    }
                }
            }
            assert_eq!(m.lane_objective(defender, lane), core_id(defender));
        }
    }
}

#[test]
fn two_independent_bastions_cover_each_core_without_changing_the_breach_rule() {
    for team in 0..2 {
        for lane in 0..2 {
            let (mut d, _) = match_with([Scorch; 2]);
            let foe = 1 - team;
            let core = core_id(team);
            let tower = bastion_id(team, lane);
            let other = bastion_id(team, 1 - lane);
            let mut positions = [base(0), base(1)];
            positions[foe] = at(sign(team) * (HEART - 120.), sign(lane) * 124.);
            d.stage(positions);
            let m = d.siege.as_mut().unwrap();
            assert_eq!(m.posts[tower].lane(), Some(lane));
            assert!(dist(m.posts[tower].p, m.posts[core].p) < m.posts[tower].reach());
            m.damage_post(tower, 1500., None);
            assert_eq!(m.posts[tower].hp, BASTION_HP);
            for tier in 0..3 {
                m.damage_post(post_id(team, lane, tier), 5000., None);
            }
            for id in [tower, other, core] {
                assert!(m.vulnerable(id));
            }
            for _ in 0..34 {
                m.advance(&mut d.players);
            }
            for id in [core, tower] {
                assert_eq!(m.posts[id].focus, Some(Target::Hero(foe)));
                assert!(m
                    .shots
                    .iter()
                    .any(|b| matches!(b.source, Actor::Post(i) if i == id)));
            }
            assert!(m.posts[other].focus.is_none());
            m.damage_post(tower, 5000., Some((Scorch, HitSound::Normal)));
            assert!(m.posts[other].alive() && m.posts[core].alive());
            assert_eq!(m.tower_kills[foe], 1);
            assert_eq!(
                m.events
                    .iter()
                    .filter(|e| e.kind == EventKind::Breach)
                    .count(),
                1
            );
            m.damage_post(core, 5000., None);
            assert_eq!(m.winner(), Some(foe as u8));
        }
    }
}

#[test]
fn bastions_fire_once_per_distinct_target_and_keep_the_normal_cadence() {
    for team in 0..2 {
        let rival = 1 - team;
        for (tower, count) in [
            (bastion_id(team, 0), 2),
            (bastion_id(team, 1), 2),
            (post_id(team, 0, 2), 1),
            (core_id(team), 1),
        ] {
            let (mut d, _) = Contest::new(art(), [Scorch; 4]).unwrap();
            d.set_siege();
            d.phase = Phase::Live(LIMIT);
            let p = d.siege.as_ref().unwrap().posts[tower].p;
            let mut seats = [base(0), base(1), base(0), base(1)];
            seats[rival] = add(p, [-sign(team) * 90., 0.]);
            seats[rival + 2] = add(p, [-sign(team) * 145., 0.]);
            d.stage(seats);
            let m = d.siege.as_mut().unwrap();
            for _ in 0..32 {
                m.advance(&mut d.players);
            }
            let volley = |shots: &[Missile]| {
                shots
                    .iter()
                    .filter(|b| matches!(b.source, Actor::Post(i) if i == tower))
                    .map(|b| b.target)
                    .collect::<Vec<_>>()
            };
            let expected = [Target::Hero(rival), Target::Hero(rival + 2)];
            assert_eq!(volley(&m.shots), &expected[..count]);
            assert!(m.posts[tower].targets_hero(rival));
            assert_eq!(m.posts[tower].targets_hero(rival + 2), count == 2);
            let interval = if tower == core_id(team) { 57 } else { 68 };
            assert_eq!(m.posts[tower].cooldown, interval);
            // Removing one opponent must not redirect its shot to the other.
            m.safe[rival] = 100;
            for _ in 0..interval {
                m.advance(&mut d.players);
            }
            assert_eq!(volley(&m.shots), [Target::Hero(rival + 2)]);
            assert!(m.posts[tower].secondary.is_none());
        }
    }
}

#[test]
fn linear_troop_growth_preserves_injuries_and_applies_to_birth_capture_and_respawn() {
    let (mut d, _) = match_with([Scorch; 2]);
    let m = d.siege.as_mut().unwrap();
    m.spawn(0);
    m.units[0].hp *= 0.25;
    m.wild[0].hp *= 0.5;
    m.wild[1].hp = 0.;
    for minute in [5, 10, 20] {
        m.time = minute * 3600 - 1;
        m.begin(&mut d.players, &d.initial, &mut d.labels);
        let k = 1. + minute as f32 * 0.03;
        close(m.units[0].max(), 66. * k);
        close(m.units[0].hp, 16.5 * k);
        close(m.units[0].attack(Target::Unit(TROOPS)).1, 6. * k);
        close(m.wild[0].hp, 62.5 * k);
        assert!(!m.wild[1].alive());
        close(m.wild[8].hp, 100. * k);
        let newest = m
            .units
            .iter()
            .find(|u| u.kind == UnitKind::Archer && u.alive())
            .unwrap();
        close(newest.hp, 46. * k);
    }
    m.strike_wild(0, 0, Scorch, 999., Strike::touch([1., 0.]));
    let recruit = m.units[LINE_UNITS];
    close(recruit.hp, 220. * 1.60);
    close(recruit.attack(Target::Unit(TROOPS)).1, 11. * 1.4 * 1.60);
    m.units[LINE_UNITS..LINE_UNITS + 2].fill(Unit::default());
    m.camp_timer[0] = 1;
    m.jungle_turn(&d.players);
    close(m.wild[0].hp, 125. * 1.60);
    close(m.wild[1].hp, 76. * 1.60);
}

#[test]
fn catapults_deploy_beyond_turret_range_and_credit_their_recruiter() {
    for team in 0..2 {
        for lane in 0..2 {
            let (mut d, _) = match_with([Scorch; 2]);
            let m = d.siege.as_mut().unwrap();
            let camp = 4 + 2 * team + lane;
            let outer = post_id(1 - team, lane, 0);
            for id in [2 * camp, 2 * camp + 1] {
                m.strike_wild(id, team, Scorch, 999., Strike::touch([1., 0.]));
            }
            for _ in 0..(60 * 45) {
                m.advance(&mut d.players);
                if !m.posts[outer].alive() {
                    break;
                }
                if m.posts[outer].hp < m.posts[outer].max {
                    assert!(m.posts[outer].focus.is_none());
                    for u in m.units.iter().filter(|u| u.alive()) {
                        assert_eq!(u.kind, UnitKind::Catapult);
                        assert!(dist(u.p, m.posts[outer].p) > TURRET_RANGE);
                    }
                }
            }
            assert!(!m.posts[outer].alive(), "camp {camp}");
            assert_eq!(m.tower_kills[team], 1);
            assert_eq!(m.progress[team].xp, 64 + TOWER_XP);
        }
    }
}

#[test]
fn breached_lanes_keep_both_armies_and_all_camps_in_distinct_slots() {
    let mut m = Battlefield::<6>::default();
    for post in &mut m.posts {
        if post.index < CORE {
            post.hp = 0.;
        }
    }
    for id in 0..WILD {
        m.strike_wild(id, 4, Scorch, 999., Strike::touch([1., 0.]));
    }
    for wave in 1..=3 {
        m.spawn(0);
        for team in 0..2 {
            let first = TROOPS * team;
            let line = &m.units[first..first + LINE_UNITS];
            assert_eq!(
                line.iter().filter(|u| u.alive()).count(),
                wave * 2 * MAX_PACK
            );
            assert_eq!(line.iter().filter(|u| u.globe).count(), wave * 2);
            assert_eq!(
                line.iter().filter(|u| u.kind == UnitKind::Mega).count(),
                wave * 2
            );
        }
    }
    assert_eq!(m.claims[4], CAMPS as u32);
    for (id, u) in m.units[LINE_UNITS..TROOPS].iter().enumerate() {
        assert!(u.alive() && u.owner == Some(4) && !m.wild[id].alive());
    }
}

#[test]
fn neutral_attacks_scale_at_launch_without_rescaling_in_flight() {
    for camp in [0, 4] {
        let (mut d, _) = match_with([Scorch; 2]);
        let p = camp_center(camp);
        d.stage([p, base(1)]);
        let m = d.siege.as_mut().unwrap();
        m.time = 10 * 3600 - 1;
        m.begin(&mut d.players, &d.initial, &mut d.labels);
        m.strike_wild(camp * 2, 0, Scorch, 1., Strike::touch([1., 0.]));
        m.jungle_turn(&d.players);
        assert_eq!(m.shots.len(), 2);
        for shot in &m.shots {
            let base = match shot.source {
                Actor::Wild("WARDEN") => 9.,
                Actor::Wild("SPROUT") => 6.5,
                Actor::Wild("CATAPULT") => 10.,
                _ => panic!("unexpected attack"),
            };
            close(shot.force, base * 1.3);
        }
        let damage = m.shots.iter().map(|b| b.force).sum::<f32>();
        m.time = 20 * 3600 - 1;
        m.begin(&mut d.players, &d.initial, &mut d.labels);
        for _ in 0..30 {
            m.advance(&mut d.players);
        }
        close(Scorch.hp() - d.players[0].roster.a.hp, damage);
    }
}

#[test]
fn every_expanded_target_has_a_unique_tag_and_round_trips() {
    let mut tags = std::collections::HashSet::new();
    for team in 0..2 {
        for slot in 0..Battlefield::<6>::SLOTS {
            let t = Target::from_slot(team, slot);
            assert_eq!(t.slot(), slot);
            if team == 0 || !matches!(t, Target::Wild(_)) {
                assert!(tags.insert(t.tag()), "{t:?}");
            }
        }
    }
}
