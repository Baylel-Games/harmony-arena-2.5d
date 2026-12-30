//! Campaign parity, level interactions and opening routes for the ascent.
use super::super::{mechanics::*, road::*};
use super::*;

fn move_hero(g: &mut Run, p: V) {
    let from = g.f.position;
    g.f.position = p;
    g.f.roster.a.p = p;
    g.road_movement(road::get(g.stage).unwrap(), from, &Keys::default());
}
fn prepare(stage: usize) -> (Run, Scene) {
    let (mut g, mut s) = game();
    g.stage = stage;
    g.enter(&mut s, art(), g.hero().hp());
    g.monsters.clear();
    g.grace = 0.;
    (g, s)
}
#[test]
fn desktop_number_row_and_clicks_open_exact_rooms_without_triggering_combat() {
    let (mut g, mut s) = game();
    g.act(Action::Visit(MARSH), &mut s, art());
    for stage in (MARSH..=KNELL).rev() {
        let mut k = Keys::default();
        match stage {
            KNELL => k.hero.selector = true,
            LOOM..=BASTION => k.hero.choose = stage as u8 + 1,
            _ => k.hero.number = stage as u8 + 1,
        }
        step(&mut g, &mut s, k);
        assert_eq!(
            (g.state, g.stage, g.start_room),
            (Screen::Landing, stage, Some(stage))
        );
        assert!(g.monsters.is_empty());
        assert_eq!(g.f.position, road::get(stage).unwrap().entry);
        for size in [[800., 450.], [960., 540.], [1920., 1080.], [1024., 768.]] {
            let scale = (size[0] / 960.0f32).min(size[1] / 540.);
            let org = mul(sub(size, mul([960., 540.], scale)), 0.5);
            let mut ui = Ui::default();
            ui.clear(size);
            let q = [744. + 43. * (stage % 5) as f32, 85.];
            g.ui(
                &mut ui,
                &UiInput {
                    click: true,
                    pointer: Some(add(org, mul(q, scale))),
                    ..Default::default()
                },
            );
            assert!(matches!(g.intent,Some(Action::Visit(i)) if i==stage));
            step(&mut g, &mut s, Keys::default());
            assert_eq!(g.stage, stage);
        }
    }
}

#[test]
fn travel_between_the_two_looms_cuts_only_threads_on_the_route() {
    let (mut g, _) = prepare(LOOM);
    let [a, b] = GATES;
    let mid = mix(a, b, 0.54);
    let n = side(towards(a, b));
    let owners = [
        fake(&mut g, Spider, at(695., 339.)),
        fake(&mut g, Spider, at(340., 537.)),
    ];
    for (i, p) in [mid, at(337., 508.)].into_iter().enumerate() {
        g.danger.push(Danger {
            owner: owners[i],
            what: Hazard::Thread {
                a: offset(p, n, -61.),
                b: offset(p, n, 61.),
                ttl: 2.4,
                again: true,
            },
        });
    }
    move_hero(&mut g, b);
    assert_eq!(g.f.position, a);
    assert!(g.grace > 0.5 && g.devices.rift_wait > 2.9);
    assert_eq!(g.danger.len(), 1);
    assert_eq!(g.danger[0].owner, owners[1]);
    g.bind_targets();
    assert!(g.f.roster.a.foes[SLOTS].hidden);
    assert!(!g.f.roster.a.foes[SLOTS + 2].hidden);
    for _ in 0..370 {
        move_hero(&mut g, a);
    }
    assert_eq!(g.f.position, a);
    move_hero(&mut g, add(a, [93., 0.]));
    move_hero(&mut g, a);
    assert_eq!(g.f.position, b);
}

#[test]
fn the_three_seals_have_independent_cooldowns_and_interrupt_both_tethers() {
    let (mut g, _) = prepare(CLOISTER);
    let center = SEALS[0];
    let victim = fake(&mut g, Maul, add(center, [105., 0.]));
    let other = fake(&mut g, Moth, add(center, [0., -92.]));
    let keeper = fake(&mut g, Keeper, add(center, [46., 0.]));
    let distant = fake(&mut g, Maul, add(center, [FROST_RANGE + 6., 0.]));
    g.damage_enemy(victim, 999., true);
    g.damage_enemy(other, 999., true);
    g.monsters[keeper].elite = true;
    g.monsters[distant].delay = 4.;
    g.advance_actors();
    assert_eq!(g.monsters[keeper].reviving.iter().flatten().count(), 2);
    g.f.roster.a.z = ABOVE + 1.;
    move_hero(&mut g, center);
    assert_eq!(g.devices.seal_wait, [0.; 3]);
    g.f.roster.a.z = 0.;
    move_hero(&mut g, center);
    assert!(g.monsters[keeper].cast.is_none());
    assert_eq!(g.monsters[keeper].reviving, [None; 2]);
    assert!(g.monsters[keeper].stagger >= 1.6);
    assert_eq!(g.monsters[keeper].hp, Keeper.hp() - 16.);
    assert_eq!(g.monsters[distant].hp, Maul.hp());
    assert!(g.devices.seal_wait[0] >= 8.99 && g.devices.seal_wait[1] == 0.);
    for _ in 0..340 {
        move_hero(&mut g, center);
        g.advance_actors();
    }
    assert_eq!(g.monsters[keeper].hp, Keeper.hp() - 16.);
    assert!(!g.monsters[victim].alive() && !g.monsters[other].alive());
    move_hero(&mut g, SEALS[1]);
    assert!(g.devices.seal_wait[1] > 8.99);
    for _ in 0..763 {
        move_hero(&mut g, at(720., 541.));
    }
    assert_eq!(g.devices.seal_wait[0], 0.);
    assert!(g.devices.seal_wait[1] > 0.);
}

#[test]
fn foundry_switchbacks_use_their_own_offsets_and_hit_the_ram_only_once() {
    for p in SPIKES {
        let (mut g, _) = prepare(BASTION);
        let id = fake(&mut g, Ram, p);
        for _ in 0..108 {
            g.advance_plates();
        }
        assert_eq!(g.monsters[id].hp, Ram.hp());
        assert!(g.devices.plates.iter().any(|q| q.warning()));
        for _ in 0..63 {
            g.advance_plates();
        }
        assert!(g.monsters[id].stagger > 1.);
        assert_eq!(g.monsters[id].hp, Ram.hp() - 32.);
        assert_eq!(g.f.roster.a.hp, g.max_hp());
    }
}

#[test]
fn a_moth_can_cross_a_pool_and_land_safely_after_a_midair_interrupt() {
    let (mut g, _) = prepare(MARSH);
    let map = road::get(MARSH).unwrap();
    let a = at(680., 520.);
    let b = at(224., 520.);
    let id = fake(&mut g, Moth, a);
    assert!(map.free(a, 22.) && map.free(b, 22.));
    assert_ne!(map.trace(a, b, 22.), b);
    g.monsters[id].begin(Cast::new(Dive, a, b, 0.85, false));
    let mut over_water = false;
    for _ in 0..107 {
        g.advance_actors();
        let m = &g.monsters[id];
        assert!(map.free(m.p, 21.9));
        if !map.land(m.body()) {
            assert!(m.lift() > 0.);
            over_water = true;
            g.monsters[id].stun(1.);
            assert!(map.free(g.monsters[id].body(), 21.9));
            break;
        }
    }
    assert!(over_water);
    g.monsters[id].stagger = 0.;
    g.monsters[id].begin(Cast::new(Dive, a, b, 0.85, false));
    for _ in 0..104 {
        g.advance_actors();
    }
    assert!(dist(g.monsters[id].p, b) < 0.2);
}

#[test]
fn knell_changes_orbits_and_a_true_cut_silences_each_one() {
    for second in [false, true] {
        let r = if second { DIAL_OUTER } else { DIAL_INNER };
        for (offset, aligned, airborne) in [
            (0., false, false),
            (0., true, false),
            (0., false, true),
            (DIAL_HALF + 0.25, false, false),
        ] {
            let (mut g, _) = prepare(KNELL);
            let id = fake(&mut g, Bell, at(720., 310.));
            let ally = fake(&mut g, Moth, at(1055., 400.));
            g.monsters[ally].delay = 2.;
            let b = &mut g.monsters[id];
            b.phase2 = second;
            b.link = road::get(KNELL).unwrap().link(b.p, second);
            let y = if aligned { 0. } else { 63. };
            let mut c = Cast::new(
                Seal,
                add(b.link, [-112., y]),
                add(b.link, [112., y]),
                2.2,
                false,
            );
            assert_eq!(ringing_orbit(b, c), Some(r));
            c.age = c.span - STEP;
            assert_eq!(ringing_orbit(b, c), (!aligned).then_some(r));
            b.begin(c);
            if aligned {
                g.danger.push(Danger {
                    owner: id,
                    what: Hazard::Wave {
                        p: HOME,
                        r: 133.,
                        speed: 303.,
                        wait: 0.,
                        again: false,
                        spent: false,
                        bell: true,
                    },
                });
            }
            move_hero(&mut g, add(HOME, [0., r + offset]));
            if airborne {
                g.f.roster.a.z = ABOVE + 1.;
            }
            let hp = g.f.roster.a.hp;
            g.advance_actors();
            assert_eq!(g.monsters[id].broken, aligned);
            assert_eq!(
                g.fx.iter()
                    .any(|e| matches!(e.shape, FlashShape::Toll) && e.p == HOME && e.size == r),
                !aligned
            );
            assert_eq!(
                g.fx.iter().any(|e| matches!(e.shape,
                FlashShape::BrokenChain { right, .. } if right == second)
                    && e.p == g.monsters[id].link),
                aligned
            );
            if aligned {
                assert!(g.monsters[id].stagger >= 2.19 && g.monsters[ally].stagger > 2.1);
                assert!(g.danger.is_empty());
                assert_eq!(ringing_orbit(&g.monsters[id], c), None);
            }
            assert_eq!(
                g.f.roster.a.hp < hp,
                !aligned && !airborne && offset <= DIAL_HALF
            );
        }
    }
}

#[test]
fn the_dial_leaves_room_to_step_on_either_side_of_a_chain_at_the_edge() {
    let map = road::get(KNELL).unwrap();
    for x in (100..1340).step_by(37) {
        for y in (119..744).step_by(23) {
            let p = at(x as f32, y as f32);
            if !map.free(p, Bell.radius() + 2.) {
                continue;
            }
            for phase in [false, true] {
                let link = map.link(p, phase);
                assert!(
                    map.free(link, 53.) && dist(p, link) > 79.,
                    "{:?} -> {:?}",
                    plan(p),
                    plan(link)
                );
            }
        }
    }
}

#[test]
fn live_openings_use_mint_speed_cut_the_first_web_trigger_frost_and_spring_spikes() {
    for stage in [MARSH, LOOM, CLOISTER, BASTION] {
        let (mut g, mut s) = game();
        g.scripted = true;
        g.bench = format!("echo-route{}-Varek", stage + 1);
        g.prepare_demo(&mut s, art());
        let mut activated = false;
        for _ in 0..300 {
            let k = g.pilot();
            step(&mut g, &mut s, k);
            if match stage {
                MARSH => g.devices.tailwind > 1.92,
                LOOM => g.devices.rift_wait > 2.80 && g.pops.iter().any(|p| p.text == "THREAD CUT"),
                CLOISTER => {
                    g.devices.seal_wait[0] > 8.7 && g.monsters.iter().any(|m| m.stagger > 1.35)
                }
                BASTION => g.devices.plates[1].raised() && g.f.roster.a.hp >= g.max_hp(),
                _ => false,
            } {
                activated = true;
                break;
            }
        }
        assert!(
            activated,
            "missed interaction {} at {:?}, hp {}, warps {}, seals {:?}",
            g.room().title,
            plan(g.f.position),
            g.f.roster.a.hp,
            g.devices.rift_wait,
            g.devices.seal_wait
        );
    }
}
#[test]
fn the_loom_interrupts_only_an_unfinished_strand_crossing_the_gate_path() {
    let (mut g, _) = prepare(LOOM);
    let [a, b] = GATES;
    let mid = mix(a, b, 0.54);
    for p in [mid, at(343., 560.)] {
        let i = fake(&mut g, Spider, p);
        let side = side(towards(a, b));
        g.monsters[i].begin(Cast::new(
            Thread,
            offset(p, side, -67.),
            offset(p, side, 67.),
            1.,
            false,
        ));
    }
    move_hero(&mut g, a);
    assert!(g.monsters[0].cast.is_none() && g.monsters[0].stagger > 0.);
    assert!(g.monsters[1].cast.is_some() && g.monsters[1].stagger == 0.);
    for _ in 0..123 {
        g.advance_actors();
    }
    assert!(g.danger.iter().any(|d| d.owner == 1));
    assert!(g.danger.iter().all(|d| d.owner != 0));
}

#[test]
fn knell_can_break_its_own_chain_on_a_real_walking_route() {
    let (mut g, mut s) = game();
    g.scripted = true;
    g.bench = "echo-route10-Varek".to_owned();
    g.prepare_demo(&mut s, art());
    let mut locked = false;
    for _ in 0..60 * 9 {
        let k = g.pilot();
        step(&mut g, &mut s, k);
        let m = &g.monsters[0];
        if let Some(c) = m.cast.filter(|c| c.act == Seal && c.age >= 1.2) {
            assert!(
                cuts_gold(c, m.link),
                "{:?} {:?} {:?}",
                plan(c.from),
                plan(c.to),
                plan(m.link)
            );
            locked = true;
        }
        if m.broken {
            break;
        }
    }
    assert!(locked && g.monsters[0].broken && g.monsters[0].stagger > 2.1);
}

#[test]
fn clear_uses_the_north_exit_before_offering_the_next_room() {
    for stage in MARSH..KNELL {
        let (mut g, mut s) = prepare(stage);
        g.wave = g.room().waves.len();
        g.transition(Screen::Clear);
        tick_n(&mut g, &mut s, 190);
        assert_eq!(g.state, Screen::Clear);
        g.scripted = true;
        g.bench = "echo-run".to_owned();
        for _ in 0..60 * 11 {
            let k = g.pilot();
            step(&mut g, &mut s, k);
            if g.state == Screen::Offer {
                break;
            }
        }
        assert_eq!(
            g.state,
            Screen::Offer,
            "{} still at {:?}",
            g.room().title,
            plan(g.f.position)
        );
        g.act(Action::Take(1), &mut s, art());
        assert_eq!((g.stage, g.state, g.wave), (stage + 1, Screen::Fight, 1));
        assert_eq!(g.f.position, road::get(stage + 1).unwrap().entry);
        assert!(!g.overview);
    }
}
#[test]
fn the_dial_never_drives_cinematic_exposure_and_warns_on_the_correct_orbit() {
    use bytemuck::Zeroable;
    let (mut g, _) = prepare(KNELL);
    let id = fake(&mut g, Bell, at(720., 302.));
    let mut uniforms = susuki::render::Globals::zeroed();
    // Open and silence each ring without rebuilding the frame globals.
    for phase in [false, true] {
        for broken in [false, true] {
            let m = &mut g.monsters[id];
            m.phase2 = phase;
            m.broken = broken;
            m.link = road::get(KNELL).unwrap().link(m.p, phase);
            let mut cast = Cast::new(Seal, at(666., 531.), at(911., 531.), 2.2, false);
            cast.age = 1.5;
            m.begin(cast);
            g.room_lighting(&mut uniforms);
            assert_eq!(uniforms.game_fx[0], 0.);
            assert_eq!(uniforms.game_fx[2], 10.);
            assert_eq!(
                uniforms.wind2[3],
                (2 * u8::from(phase) + u8::from(broken)) as f32
            );
            let mut rings = (0..uniforms.game_fx[3] as usize)
                .map(|j| uniforms.pushers[j * 2 + 1])
                .filter(|a| a[0] == 12.);
            if !broken {
                let signal = rings.next().unwrap();
                assert_eq!(signal[1], if phase { DIAL_OUTER } else { DIAL_INNER });
                assert_eq!(signal[3], DIAL_HALF);
                assert_eq!(uniforms.pushers[0], [HOME[0], HOME[1], HOME[0], HOME[1]]);
            }
            assert!(rings.next().is_none());
        }
    }
}

#[test]
fn the_ascent_sends_the_live_positions_to_the_floor_before_enemy_telegraphs() {
    use bytemuck::Zeroable;
    for (stage, points, shape) in [
        (MARSH, &REEDS[..], 7.),
        (LOOM, &GATES[..], 8.),
        (CLOISTER, &SEALS[..], 11.),
        (BASTION, &SPIKES[..], 9.),
    ] {
        let (g, _) = prepare(stage);
        let mut u = susuki::render::Globals::zeroed();
        g.room_lighting(&mut u);
        assert_eq!(u.game_fx[3], points.len() as f32);
        for (i, p) in points.iter().enumerate() {
            assert_eq!(&u.pushers[2 * i][..2], p);
            assert_eq!(u.pushers[2 * i + 1][0], shape);
            assert!(road::get(stage).unwrap().free(*p, 32.));
        }
    }
}
#[test]
fn knell_only_fades_when_it_occludes_the_hero_in_the_active_camera() {
    let (mut g, mut s) = prepare(KNELL);
    let id = fake(&mut g, Bell, HOME);
    g.monsters[id].link = road::get(KNELL).unwrap().link(HOME, false);
    let bell = art().def("echo-bell").unwrap();
    let mut opacity = |x, y| {
        move_hero(&mut g, add(HOME, [x, y]));
        g.paint(&mut s, art());
        s.objects
            .iter()
            .find(|o| o.def == bell && o.scale > 0.)
            .unwrap()
            .opacity
    };
    assert!(opacity(0., -50.) < 0.44);
    assert_eq!(opacity(0., 80.), 1.);
    assert_eq!(opacity(117., -30.), 1.);
    assert_eq!(opacity(0., -338.), 1.);

    move_hero(&mut g, add(HOME, [65., -3.]));
    g.paint(&mut s, art());
    let link = art().def("echo-link").unwrap();
    let mut chains = s.objects.iter().filter(|o| o.def == link && o.scale > 0.);
    assert!(chains.clone().any(|o| o.opacity < 0.55));
    assert!(chains.any(|o| o.opacity == 1.));
}
