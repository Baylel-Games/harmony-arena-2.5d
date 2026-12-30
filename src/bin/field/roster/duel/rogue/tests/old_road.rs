//! Campaign and direct launches share the same terrain and triggers.
use super::super::{mechanics::*, road::*};
use super::*;

fn put_hero(g: &mut Run, p: V) {
    g.f.position = p;
    g.f.roster.a.p = p;
}
fn go(g: &mut Run, s: &mut Scene, stage: usize) {
    g.stage = stage;
    g.enter(s, art(), g.hero().hp());
}

#[test]
fn shortcuts_offer_the_same_ten_safe_landings_and_launch_the_selected_fight() {
    let (mut g, mut s) = game();
    let mut ui = Ui::default();
    g.act(Action::Visit(WHISTLE), &mut s, art());
    for stage in [
        HOLLOW, WATCH, WHISTLE, STITCH, DANCER, MARSH, LOOM, CLOISTER, BASTION, KNELL,
    ] {
        let map = road::get(stage).unwrap();
        let mut keys = Keys::default();
        keys.hero.number = stage as u8 + 1;
        step(&mut g, &mut s, keys);
        assert!(g.overview && !g.pause && g.monsters.is_empty());
        assert_eq!(
            (g.state, g.stage, g.start_room),
            (Screen::Landing, stage, Some(stage))
        );
        assert_eq!(g.f.position, map.entry);
        assert_eq!(road::preview(map.scene).unwrap().stage, stage);
        ui.clear([960., 540.]);
        g.ui(
            &mut ui,
            &UiInput {
                click: true,
                pointer: Some([370., 478.]),
                ..Default::default()
            },
        );
        step(&mut g, &mut s, Keys::default());
        assert_eq!((g.state, g.stage, g.wave), (Screen::Fight, stage, 1));
        assert_eq!(g.monsters.len(), ROOMS[stage].waves[0].len());
        assert!(!g.overview);
        for m in &g.monsters {
            assert!(
                map.free(m.p, m.kind.radius() + 2.),
                "{} {:?}",
                map.place,
                plan(m.p)
            );
        }
        g.pause = true;
        g.act(Action::Visit(stage), &mut s, art());
    }
    for i in (0..COUNT).rev() {
        ui.clear([960., 540.]);
        g.ui(
            &mut ui,
            &UiInput {
                click: true,
                pointer: Some([738. + 43. * (i % 5) as f32, 49. + 33. * (i / 5) as f32]),
                ..Default::default()
            },
        );
        step(&mut g, &mut s, Keys::default());
        assert_eq!(g.stage, i);
    }
    g.act(Action::Visit(DANCER), &mut s, art());
    step(
        &mut g,
        &mut s,
        Keys {
            mv: [1., 0.],
            ..Default::default()
        },
    );
    assert_eq!(
        (g.state, g.stage, g.monsters[0].kind),
        (Screen::Fight, DANCER, Dancer)
    );
    g.transition(Screen::Spring);
    ui.clear([960., 540.]);
    g.ui(
        &mut ui,
        &UiInput {
            toggle_follow: true,
            ..Default::default()
        },
    );
    assert!(g.overview);
}

#[test]
fn tailwind_extends_a_walk_and_leaves_dashes_and_stationary_frames_alone() {
    let (mut g, mut s) = game();
    let k = Keys {
        mv: [1., 0.],
        ..Default::default()
    };
    let map = road::get(WHISTLE).unwrap();
    for i in 0..ROSTER.len() {
        g.roster_idx = i;
        go(&mut g, &mut s, WHISTLE);
        let p = WINDS[0];
        let stride = g.hero().ground_speed(&k) * STEP;
        put_hero(&mut g, p);
        g.road_movement(map, p, &Keys::default());
        assert_eq!(g.f.position, p);
        assert!(g.devices.tailwind > 2.1 && g.devices.wind_wait[0] > 3.9);
        let walk = add(p, [stride, 0.]);
        put_hero(&mut g, walk);
        g.road_movement(map, p, &k);
        assert!(
            (dist(p, g.f.position) / stride - 1.6).abs() < 0.001,
            "{}",
            g.hero().name()
        );
        assert_eq!(g.f.position, g.f.roster.a.p);
        let dash = add(p, [26., 0.]);
        put_hero(&mut g, dash);
        g.road_movement(map, p, &k);
        assert_eq!(g.f.position, dash);
    }
    put_hero(&mut g, map.entry);
    for _ in 0..282 {
        g.road_movement(map, map.entry, &k);
    }
    assert_eq!(g.devices.tailwind, 0.);
    assert!(g.devices.wind_wait[0] > 0.);
    for _ in 0..216 {
        g.road_movement(map, map.entry, &k);
    }
    assert_eq!(g.devices.wind_wait[0], 0.);
    put_hero(&mut g, WINDS[0]);
    g.road_movement(map, WINDS[0], &k);
    assert!(g.devices.tailwind > 2.);
    go(&mut g, &mut s, STITCH);
    assert_eq!(g.devices.tailwind, 0.);
}

#[test]
fn both_rifts_work_and_an_occupied_receiver_cannot_cause_a_bounce() {
    let (mut g, mut s) = game();
    let map = road::get(HOLLOW).unwrap();
    let [a, b] = RIFTS;
    let k = Keys::default();
    go(&mut g, &mut s, HOLLOW);
    g.monsters.clear();
    fake(&mut g, Ram, b);
    put_hero(&mut g, a);
    g.road_movement(map, a, &k);
    let q = g.f.position;
    assert!(map.free(q, RADIUS) && dist(q, b) > Ram.radius() + RADIUS && dist(q, b) <= RIFT_RADIUS);
    assert!(g.grace > 0.5 && g.devices.rift_wait > 2.9);
    assert_eq!(g.center, g.road_focus());
    for _ in 0..400 {
        g.road_movement(map, q, &k);
    }
    assert_eq!(g.devices.rift_wait, 0.);
    assert_eq!(g.f.position, q);
    let rim = add(b, [0., 96.]);
    put_hero(&mut g, rim);
    g.road_movement(map, rim, &k);
    put_hero(&mut g, b);
    g.road_movement(map, b, &k);
    assert_eq!(g.f.position, a);
    assert_eq!(g.f.roster.a.p, a);
    assert!(!map.land(HOME));
    assert_ne!(map.trace(a, b, RADIUS), b);
    assert_eq!(map.arrow(a, b), b);
    go(&mut g, &mut s, WATCH);
    assert_eq!(g.devices.rift_wait, 0.);
}

#[test]
fn pressure_plates_warn_hit_each_target_once_rearm_and_respect_height() {
    let (mut g, mut s) = game();
    go(&mut g, &mut s, WATCH);
    let at = GRATES[0];
    put_hero(&mut g, at);
    g.monsters.clear();
    fake(&mut g, Ram, at);
    let hp = g.f.roster.a.hp;
    for _ in 0..105 {
        g.advance_plates();
    }
    assert!(g.devices.plates[0].warning());
    assert_eq!(g.f.roster.a.hp, hp);
    assert_eq!(g.monsters[0].hp, Ram.hp());
    for _ in 0..16 {
        g.advance_plates();
    }
    assert!(g.devices.plates[0].raised() && g.devices.plates[0].rise() > 0.9);
    assert_eq!(g.monsters[0].hp, Ram.hp() - 32.);
    assert!(g.monsters[0].stagger >= 1.);
    let hit = g.f.roster.a.hp;
    assert!(hit < hp);
    // Expiring grace while the spikes are still up must not repeat damage.
    g.grace = 0.;
    let late = fake(&mut g, Ram, add(at, [PLATE_HALF - 0.1, PLATE_DEPTH - 0.1]));
    for _ in 0..68 {
        g.advance_plates();
    }
    assert_eq!(g.f.roster.a.hp, hit);
    assert_eq!(g.monsters[0].hp, Ram.hp() - 32.);
    assert_eq!(g.monsters[late].hp, Ram.hp() - 32.);
    assert!(!g.devices.plates[0].raised());
    g.f.roster.a.z = ABOVE + 1.;
    g.monsters[late].p = add(at, [0., PLATE_DEPTH + 0.25]);
    for _ in 0..510 {
        g.advance_plates();
    }
    assert_eq!(g.f.roster.a.hp, hit);
    assert_eq!(g.monsters[0].hp, Ram.hp() - 64.);
    assert_eq!(g.monsters[late].hp, Ram.hp() - 32.);
    go(&mut g, &mut s, WATCH);
    put_hero(&mut g, GRATES[2]);
    g.advance_plates();
    assert!(g.devices.plates[2].warning());
    put_hero(&mut g, road::get(WATCH).unwrap().entry);
    for _ in 0..123 {
        g.advance_plates();
    }
    assert_eq!(g.f.roster.a.hp, hp);
}

#[test]
fn a_clean_clap_can_ring_two_bells_but_a_hit_or_a_repeat_never_does() {
    let (mut g, mut s) = game();
    go(&mut g, &mut s, DANCER);
    g.monsters[0].spawn = 0.;
    let hp = g.monsters[0].hp;
    let cast = Cast::new(Clap, CHIMES[0], CHIMES[1], STEP, false);
    let strike = |g: &mut Run, c: Cast| {
        for _ in 0..260 {
            if g.monsters[0].rest <= 0. {
                break;
            }
            g.advance_actors();
        }
        assert_eq!(g.monsters[0].rest, 0.);
        g.monsters[0].begin(c);
        g.advance_actors();
        assert!(g.monsters[0].cast.is_none());
    };
    put_hero(&mut g, mix(CHIMES[0], CHIMES[1], 0.5));
    strike(&mut g, cast);
    assert_eq!(g.monsters[0].hp, hp);
    assert_eq!(g.devices.rung, [false; 4]);
    assert!(g.f.roster.a.hp < g.max_hp());
    put_hero(&mut g, HOME);
    strike(&mut g, cast);
    assert_eq!(g.devices.rung, [true, true, false, false]);
    assert_eq!(g.monsters[0].hp, hp - 60.);
    assert_eq!(g.pops.iter().filter(|p| p.text == "60").count(), 1);
    strike(&mut g, cast);
    assert_eq!(g.monsters[0].hp, hp - 60.);
    g.damage_enemy(0, 123., true);
    assert!(g.monsters[0].phase2);
    g.monsters[0].stagger = 0.;
    strike(&mut g, Cast::new(Clap, CHIMES[2], CHIMES[3], STEP, true));
    assert_eq!(g.devices.rung, [true; 4]);
    assert_eq!(g.monsters[0].hp, hp - 243.);
    go(&mut g, &mut s, DANCER);
    assert_eq!(g.devices.rung, [false; 4]);
}

#[test]
fn the_campaign_has_a_walkable_route_between_all_mechanisms_and_the_exit() {
    for (stage, points) in [
        (WHISTLE, &WINDS[..]),
        (HOLLOW, &RIFTS[..]),
        (WATCH, &GRATES[..]),
        (DANCER, &CHIMES[..]),
        (MARSH, &REEDS[..]),
        (LOOM, &GATES[..]),
        (CLOISTER, &SEALS[..]),
        (BASTION, &SPIKES[..]),
    ] {
        let map = road::get(stage).unwrap();
        for r in [RADIUS, Ram.radius() + 2.] {
            for (from, to) in std::iter::once(map.entry)
                .chain(points.iter().copied())
                .zip(
                    points
                        .iter()
                        .copied()
                        .chain(std::iter::once(if stage == DANCER { WELL } else { GATE })),
                )
            {
                let mut p = from;
                assert!(map.free(p, r));
                for _ in 0..225 {
                    if dist(p, to) < 46. {
                        break;
                    }
                    let next = map.waypoint(p, to, r);
                    p = map.slide(p, limited(p, next, 13.), r);
                    assert!(map.free(p, r - 0.1), "{} off map {:?}", map.place, plan(p));
                }
                assert!(
                    dist(p, to) < 46.,
                    "{} stuck between {:?} and {:?} at {:?}, r={}",
                    map.place,
                    plan(from),
                    plan(to),
                    plan(p),
                    r
                );
            }
        }
        for &(p, r, _) in map.posts {
            let a = add(p, [r + 64., 0.]);
            let b = add(p, [-r - 64., 0.]);
            assert!(!map.free(p, 1.));
            assert_ne!(map.arrow(a, b), b);
        }
    }
}

#[test]
fn actual_hero_inputs_can_activate_the_four_new_room_interactions() {
    for stage in [WHISTLE, HOLLOW, WATCH, DANCER] {
        let (mut g, mut s) = game();
        g.scripted = true;
        g.bench = format!("echo-route{}-Varek", stage + 1);
        g.prepare_demo(&mut s, art());
        let mut activated = false;
        for _ in 0..264 {
            let k = g.pilot();
            step(&mut g, &mut s, k);
            let triggered = match stage {
                WHISTLE => g.devices.tailwind > 1.9,
                HOLLOW => {
                    g.devices.rift_wait > 2.8 && dist(g.f.position, RIFTS[1]) < RIFT_RADIUS + 7.
                }
                WATCH => g.devices.plates[1].raised() && g.f.roster.a.hp >= g.max_hp(),
                DANCER => {
                    g.devices.rung.iter().filter(|&&b| b).count() >= 2
                        && g.f.roster.a.hp >= g.max_hp()
                }
                _ => false,
            };
            if triggered {
                activated = true;
                break;
            }
        }
        assert!(
            activated,
            "missed interaction {} at {:?}, hp {}",
            g.room().title,
            plan(g.f.position),
            g.f.roster.a.hp
        );
    }
}

#[test]
fn the_receiver_waits_for_a_blocked_gate_and_ignores_airborne_heroes() {
    let (mut g, mut s) = game();
    go(&mut g, &mut s, HOLLOW);
    let room = road::get(HOLLOW).unwrap();
    let [a, b] = RIFTS;
    let k = Keys::default();
    put_hero(&mut g, a);
    let original = g.f.roster.a.walls.clone();
    let mut list = original.colliders.clone();
    list.push(Collider::new(
        Solid::Round(88.),
        b,
        0.,
        1.,
        [0., 128.],
        usize::MAX,
    ));
    g.f.roster.a.walls = World::new(list);
    g.road_movement(room, a, &k);
    assert_eq!(g.f.position, a);
    assert_eq!(g.devices.rift_wait, 0.);
    g.f.roster.a.walls = original;
    g.f.roster.a.z = ABOVE + 1.;
    g.road_movement(room, a, &k);
    assert_eq!(g.f.position, a);
    assert_eq!(g.devices.rift_wait, 0.);
    g.f.roster.a.z = 0.;
    g.road_movement(room, a, &k);
    assert_eq!(g.f.position, b);
    step(&mut g, &mut s, k);
    assert!(dist(g.f.position, b) < 10.);
}

#[test]
fn room_selection_survives_pause_hero_changes_and_scaled_windows() {
    let (mut g, mut s) = game();
    let mut ui = Ui::default();
    g.act(Action::Visit(WHISTLE), &mut s, art());
    for (i, size) in [
        [800., 450.],
        [960., 540.],
        [1280., 720.],
        [1920., 1080.],
        [1024., 768.],
    ]
    .into_iter()
    .enumerate()
    {
        let scale = (size[0] / 960.0f32).min(size[1] / 540.);
        let org = mul(sub(size, mul([960., 540.], scale)), 0.5);
        let mut click = |g: &mut Run, s: &mut Scene, p: V| {
            ui.clear(size);
            g.ui(
                &mut ui,
                &UiInput {
                    click: true,
                    pointer: Some(add(org, mul(p, scale))),
                    ..Default::default()
                },
            );
            step(g, s, Keys::default());
        };
        click(&mut g, &mut s, [740. + i as f32 * 43., 54.]);
        assert_eq!((g.state, g.stage), (Screen::Landing, i));
        click(&mut g, &mut s, [599., 480.]);
        assert_eq!(g.state, Screen::Select);
        let mut k = Keys::default();
        k.hero.number = 10;
        step(&mut g, &mut s, k);
        assert_eq!(g.hero(), ROSTER[9]);
        click(&mut g, &mut s, [374., 488.]);
        assert_eq!(
            (g.state, g.stage, g.hero()),
            (Screen::Landing, i, ROSTER[9])
        );
        click(&mut g, &mut s, [382., 480.]);
        assert_eq!((g.state, g.stage, g.hero()), (Screen::Fight, i, ROSTER[9]));
        g.pause = true;
        click(&mut g, &mut s, [480., 359.]);
        assert_eq!(
            (g.state, g.stage, g.hero()),
            (Screen::Landing, i, ROSTER[9])
        );
        assert!(g.overview && !g.pause && g.monsters.is_empty());
    }
}

#[test]
fn later_waves_have_safe_spread_out_spawns_even_when_the_hero_camps_an_entrance() {
    let (mut g, mut s) = game();
    for stage in WHISTLE..=KNELL {
        go(&mut g, &mut s, stage);
        let room = road::get(stage).unwrap();
        for wave in 1..g.room().waves.len() {
            let mut candidates = Vec::new();
            for y in (144..710).step_by(59) {
                for x in (74..1380).step_by(83) {
                    let p = at(x as f32, y as f32);
                    if room.free(p, RADIUS) {
                        candidates.push(p);
                    }
                }
            }
            candidates.extend([room.entry, GATE]);
            for p in candidates {
                g.monsters.clear();
                for (i, &kind) in ROOMS[stage].waves[wave].iter().enumerate() {
                    let spot = room.spawn(wave, i, p, &g.monsters);
                    assert!(room.free(spot, kind.radius() + 2.) && dist(spot, p) > 245.);
                    assert!(g.monsters.iter().all(|m| dist(m.p, spot) > 163.));
                    if matches!(stage, WATCH | BASTION) {
                        assert!(grates(stage)
                            .iter()
                            .all(|&q| (spot[0] - q[0]).abs() > PLATE_HALF
                                || (spot[1] - q[1]).abs() > PLATE_DEPTH));
                    }
                    fake(&mut g, kind, spot);
                }
            }
        }
    }
}

#[test]
fn the_room_picker_keeps_every_bitmap_dot_at_small_window_sizes() {
    let (mut g, mut s) = game();
    g.act(Action::Visit(WATCH), &mut s, art());
    for screen in [false, true] {
        let mut ui = Ui::default();
        if screen {
            ui.clear_screen([800., 450.], 800. / 960., [0., 0., 800., 450.], 1.);
        } else {
            ui.clear([800., 450.]);
        }
        g.ui(&mut ui, &UiInput::default());
        let letters = ui
            .quads
            .iter()
            .filter(|q| q.uv[1..] == [0., 5., 7.])
            .collect::<Vec<_>>();
        assert!(letters.len() > 90);
        for letter in letters {
            assert!(
                letter.rect[2] * ui.px >= 4.99 && letter.rect[3] * ui.px >= 6.99,
                "{:?}",
                letter.rect
            );
        }
    }
}
