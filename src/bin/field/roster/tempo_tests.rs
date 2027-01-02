use super::*;
use tempo::{fault, inferno};

#[test]
fn distant_lightpath_target_stays_visible_through_cannon_contact() {
    for (w, h) in [(480., 270.), (640., 360.), (800., 450.)] {
        for angle in [0., PI * 0.5, 1.21, -1.95] {
            let (mut scene, mut f) = practice(StarBoy);
            f.display_keys = true;
            f.combat.target = Some(1);
            f.picture_width = w;
            f.picture_height = h;
            let mut ui = Ui::default();
            ui.clear([w, h]);
            for frame in 0..235 {
                let mut k = Keys::default();
                k.skills[0] = frame == 0;
                k.hero.guard_held = (9..199).contains(&frame);
                k.skills[2] = frame == 9;
                f.update(&mut scene, art(), &k, angle, 1. / 60.);
                if !(29..=221).contains(&frame) {
                    continue;
                }
                ui.view.center = app::whole(f.focus());
                ui.view.angle = angle;
                ui.view.squash = f.tilt.to_radians().sin();
                ui.view.rise = f.tilt.to_radians().cos() * susuki::scene::SLICE_THICK;
                ui.zoom = f.court_zoom;
                let margin = if h < 295. { 66. } else { 82. };
                for (p, z) in [(f.position, 92. + f.roster.height()), (TARGETS[1], 76.)] {
                    let [x, y] = ui.over(p, 0.);
                    let top = ui.over(p, z / susuki::scene::SLICE_THICK)[1];
                    assert!(
                        x > 14. && x < w - 14. && y < h - margin && top > 12.,
                        "frame {frame} at {angle} view {w} {h}, x {x} y {top}..{y}, zoom {}",
                        f.court_zoom
                    );
                }
            }
            close(f.roster.a.foes[1].damage, 85.);
        }
    }
}

#[test]
fn a_fast_bolt_cannot_hit_the_far_side_of_fresh_cover() {
    for hero in [StarBoy, Bekonto] {
        let (_, mut f) = practice(hero);
        f.roster.a.foes[1].p = add(HOME, [130., 0.]);
        let p = pt(add(HOME, [74., 0.]), 40.);
        let q = pt(add(HOME, [140., 0.]), 40.);
        assert_eq!(f.roster.a.trace_shot(p, q, 3.).1, Some(1));
        wall(&mut f);
        let (stop, hit, blocked) = f.roster.a.trace_shot(p, q, 3.);
        assert!(stop[0] <= HOME[0] + 90. && blocked && hit.is_none());
    }
}

#[test]
fn phase_uses_the_short_acceleration_then_keeps_its_bearing_past_the_target() {
    let (mut scene, mut f) = practice(Abaraku);
    f.combat.target = Some(1);
    let mut k = press(JUMP);
    k.hero.space_held = true;
    repeat(&mut scene, &mut f, k, 36);
    let before = f.position;
    let mut held = Keys::default();
    held.hero.space_held = true;
    repeat(&mut scene, &mut f, held, 60);
    assert!((dist(before, f.position) - tempo::court(2400.) * 0.5).abs() < 0.1);
    assert!(f.position[0] > TARGETS[1][0]);
}

#[test]
fn charged_leap_shows_the_destination_before_release_and_has_no_camera_cut() {
    let (mut scene, mut f) = practice(Colossus);
    f.combat.aim = Some([0., 1.]);
    f.display_keys = true;
    let mut k = press(JUMP);
    k.hero.space_held = true;
    repeat(&mut scene, &mut f, k, 120);
    let landing = f.roster.ice.landing_preview.unwrap();
    assert!(dist(landing, f.position) > 680.);
    for [w, h] in [[480., 270.], [640., 360.], [800., 450.]] {
        f.picture_width = w;
        f.picture_height = h;
        for tilt in [22., 33.] {
            f.tilt = tilt;
            for angle in [0., PI * 0.25, PI * 0.5, PI, -2.27, -PI * 0.5] {
                f.angle = angle;
                f.frame_court(&mut scene);
                let mut ui = Ui::default();
                ui.clear([w, h]);
                ui.view.center = app::whole(f.focus());
                ui.view.angle = angle;
                ui.view.squash = tilt.to_radians().sin();
                ui.zoom = f.court_zoom;
                for p in [f.position, landing] {
                    let [x, y] = ui.over(p, 0.);
                    let bottom = if h < 295. { 66. } else { 82. };
                    assert!(
                        x > 12. && x < w - 12. && y > 16. && y < h - bottom,
                        "{w}x{h} at {tilt} / {angle}, projected {x} {y}"
                    );
                }
            }
        }
    }
    let (center, zoom) = (f.focus(), f.court_zoom);
    f.update(&mut scene, art(), &Keys::default(), f.angle, STEP);
    assert!(
        dist(center, f.focus()) < 2.,
        "from {center:?} zoom {zoom} to {:?} zoom {}, angle {}, shift {:?} pos {:?}",
        f.focus(),
        f.court_zoom,
        f.angle,
        f.framing_shift,
        f.position
    );
    assert!((zoom - f.court_zoom).abs() < 0.02);
}

#[test]
fn each_hero_runs_at_their_base_speed_and_brakes_promptly() {
    for hero in HEROES {
        let (mut scene, mut f) = practice(hero);
        let k = Keys {
            mv: [0., 1.],
            ..Default::default()
        };
        // The quadrupedal run enters through a 14-frame drop to all fours.
        // Sample a full second once the planted hands reach cruising speed.
        repeat(&mut scene, &mut f, k, if hero == Boran { 40 } else { 18 });
        let start = f.position;
        repeat(&mut scene, &mut f, k, 120);
        let expected = match hero {
            Boran => brawler::RUN_SPEED,
            Colossus => 216.,
            Kumbaba | Saya | Varek | Ghoul => 252.,
            _ => 240.,
        };
        assert!((dist(f.position, start) - expected).abs() < 0.1, "{hero:?}");
        let stop = f.position;
        idle(&mut scene, &mut f, 15);
        assert!(dist(f.position, stop) < 11., "{hero:?} brakes too late");
        let rest = f.position;
        idle(&mut scene, &mut f, 15);
        close(dist(f.position, rest), 0.);
    }
}

#[test]
fn inferno_keeps_its_ue_expansion_and_front_only_hits_at_every_rate() {
    close(inferno::NOSE + inferno::TRAVEL, 675.);
    close(inferno::TRAVEL / inferno::SPEED, (3000. - 118.) / 4300.);
    close(inferno::radius(0.), 21.15);
    close(inferno::radius(inferno::OPEN), 94.5);
    assert!(!inferno::crosses(0., 7., 6., 64., 15.));
    assert!(!inferno::crosses(400., 410., 315., 0., 15.));
    for hz in [30, 60, 120, 144] {
        for (off, expected) in [(108., 1), (112., 0)] {
            let (mut s, mut f) = practice(Scorch);
            f.position = add(TARGETS[0], [-326., off]);
            f.combat.aim = Some([1., 0.]);
            for n in 0..(hz * 3) {
                let k = Keys {
                    secondary: n == 0,
                    ..Default::default()
                };
                f.update(&mut s, art(), &k, 0., 1. / hz as f32);
            }
            // The first dummy grazes the fully expanded fist. The second
            // lies 686 units down the same line, past the end of the cast.
            assert_eq!(f.combat.hits, [expected, 0], "hz={hz}, offset={off}");
            assert_eq!(f.combat.skills.fists, 1);
        }
    }
}

#[test]
fn fault_line_damage_arrives_on_the_rising_row_with_no_gaps_or_repeat() {
    for row in 1..=9 {
        let (mut s, mut f) = practice(Colossus);
        f.combat.aim = Some([1., 0.]);
        let station = fault::FIRST + (row as f32 - 0.45) * fault::SPACING;
        f.roster.a.foes[0].p = add(HOME, [station, fault::HALF_WIDTH + 14.]);
        f.roster.a.foes[1].p = add(HOME, [station, -fault::HALF_WIDTH - 16.]);
        let delay = 0.9 + row as f32 * fault::INTERVAL + fault::CONTACT;
        let before = (delay / STEP).floor() as usize - 2;
        repeat(&mut s, &mut f, press(R), before);
        assert_eq!(f.combat.hits, [0, 0], "early row {row}");
        idle(&mut s, &mut f, 4);
        assert_eq!(f.combat.hits, [1, 0], "row {row}");
        assert!((46. ..47.).contains(&f.roster.a.foes[0].damage));
        idle(&mut s, &mut f, 120);
        assert_eq!(f.combat.hits, [1, 0], "second contact at row {row}");
    }
}

#[test]
fn fault_line_spikes_settle_clear_and_cannot_reach_through_a_wall() {
    for late in [false, true] {
        let (mut s, mut f) = practice(Colossus);
        f.combat.target = Some(1);
        if !late {
            toggle_wall(&mut s, &mut f);
        }
        repeat(&mut s, &mut f, press(R), 109);
        if late {
            toggle_wall(&mut s, &mut f);
        }
        idle(&mut s, &mut f, 36);
        let blade = f.roster.a.fx.def_for("fault-blade");
        assert!(f.combat.fire.pieces.iter().any(|o| o.def == blade));
        assert_eq!(f.combat.hits, [0, 0]);
        idle(&mut s, &mut f, 660);
        assert!(f.roster.ice.fault_view().is_none());
        assert!(f.combat.fire.pieces.iter().all(|o| o.def != blade));
        assert_eq!(f.combat.hits, [0, 0]);
    }
}

#[test]
fn released_ultimates_open_the_view_only_after_lock_and_restore_it() {
    for (hero, windup) in [(Colossus, 108), (Scorch, 82)] {
        for mode in [
            MotionLevel::Standard,
            MotionLevel::Reduced,
            MotionLevel::Off,
        ] {
            let (mut s, mut f) = practice(hero);
            f.camera_motion = mode;
            f.combat.target = Some(1);
            repeat(&mut s, &mut f, press(R), windup - 1);
            assert_eq!(f.framing_shift, O);
            idle(&mut s, &mut f, 2);
            f.combat.target = Some(0);
            idle(&mut s, &mut f, 47);
            if mode == MotionLevel::Off {
                close(f.court_zoom, 1.);
                assert_eq!(f.framing_shift, O);
            } else {
                assert!(
                    f.court_zoom < 0.95 && f.framing_shift[0] > 45.,
                    "{hero:?} {mode:?} {} {:?}",
                    f.court_zoom,
                    f.framing_shift
                );
            }
            idle(&mut s, &mut f, 204);
            assert_eq!(f.framing_shift, O);
            assert_eq!(f.combat.hits, [0, 1]);
        }
    }
}

#[test]
fn single_early_dodge_keeps_its_direction_and_does_not_erase_the_ultimate() {
    for hz in [30, 60, 120, 144, 240] {
        for (hero, ready) in [(Scorch, 41. / 60.), (Colossus, 1.183)] {
            for lead in [0.12, 0.32] {
                let (mut scene, mut f) = practice(hero);
                f.combat.target = Some(1);
                let tap = ((ready - lead) * hz as f32).floor() as i32;
                let mut first = None;
                for n in 0..hz * 2 {
                    let k = if n == 0 {
                        press(R)
                    } else if n == tap {
                        Keys {
                            mv: [-1., 0.],
                            ..press(SHIFT)
                        }
                    } else {
                        Keys::default()
                    };
                    f.update(&mut scene, art(), &k, 0., 1. / hz as f32);
                    let count = if hero == Scorch {
                        f.combat.skills.casts[5]
                    } else {
                        f.roster.a.uses[SHIFT] as usize
                    };
                    assert!(count < 2);
                    if count > 0 {
                        first.get_or_insert((n + 1) as f32 / hz as f32);
                    }
                }
                let context = format!("{hero:?} hz={hz} lead={lead} pos={:?}", f.position);
                // The roll can hit the other dummy on the way out.
                assert_eq!(f.combat.hits[1], 1, "{context}");
                if lead < tempo::BUFFER_TIME {
                    let t = first.expect(&context);
                    assert!(
                        t >= ready - 0.001 && t < ready + STEP * 2. + 1. / hz as f32,
                        "{context} {t}"
                    );
                    assert!(f.position[0] < HOME[0] - 75., "{context}");
                } else {
                    assert!(first.is_none(), "{context}");
                }
            }
        }
    }
}

#[test]
fn a_newer_command_replaces_an_older_one_and_a_reset_forgets_both() {
    for hero in [Abaraku, Bekonto, Colossus, StarBoy] {
        for reset in [false, true] {
            let (mut s, mut f) = practice(hero);
            f.roster.a.cd[SHIFT] = 0.18;
            f.roster.a.cd[E] = 0.14;
            repeat(&mut s, &mut f, press(SHIFT), 6);
            repeat(&mut s, &mut f, press(E), 4);
            if reset {
                f.select(&mut s, art(), hero, true);
            }
            idle(&mut s, &mut f, 40);
            assert_eq!(f.roster.a.uses[SHIFT], 0, "{hero:?} reset={reset}");
            assert_eq!(
                f.roster.a.uses[E],
                if reset { 0 } else { 1 },
                "{hero:?} reset={reset}"
            );
        }
    }
}

#[test]
fn a_tap_between_two_simulation_ticks_keeps_the_world_direction() {
    for angle in [0., PI * 0.5, -1.27] {
        let (mut scene, mut f) = practice(Colossus);
        f.combat.target = Some(1);
        let k = Keys {
            mv: [-1., 0.],
            ..press(SHIFT)
        };
        let direction = screen_to_world(k.mv, angle);
        f.update(&mut scene, art(), &k, angle, STEP * 0.5);
        assert_eq!(f.roster.a.uses[SHIFT], 0);
        f.update(&mut scene, art(), &Keys::default(), angle + 0.1, STEP * 0.5);
        idle(&mut scene, &mut f, 17);
        let travel = sub(f.position, HOME);
        assert!(
            dot(travel, direction) > 12. && dot(travel, side(direction)).abs() < 0.1,
            "at angle {angle}, expected {direction:?}, traveled {travel:?}"
        );
    }
}

#[test]
fn the_far_edge_of_a_released_lane_stays_clear_of_the_skill_bar() {
    for demo in ["inferno", "fault"] {
        let (mut scene, mut f) = practice(Scorch);
        f.demo = demo.into();
        f.scripted = true;
        f.display_keys = true;
        // Inferno starts at frame 18 and leaves the hand 41 frames later.
        let frames = if demo == "inferno" {
            18 + 41 + (60. * inferno::TRAVEL / inferno::SPEED).ceil() as usize
        } else {
            94
        };
        for _ in 0..frames {
            f.auto(&mut scene, art(), 0., 1. / 60.);
        }
        assert_eq!(f.combat.hits, [1, 1]);
        for [w, h] in [[480., 270.], [640., 360.], [800., 450.]] {
            let mut ui = Ui::default();
            ui.clear([w, h]);
            f.picture_width = w;
            f.picture_height = h;
            for tilt in [22., 33.] {
                f.tilt = tilt;
                for i in 0..16 {
                    let angle = i as f32 * TAU / 16.;
                    f.angle = angle;
                    f.frame_court(&mut scene);
                    ui.view.center = app::whole(f.focus());
                    ui.view.angle = angle;
                    ui.view.squash = tilt.to_radians().sin();
                    ui.view.rise = tilt.to_radians().cos() * susuki::scene::SLICE_THICK;
                    ui.zoom = f.court_zoom;
                    for p in [f.position, TARGETS[1]] {
                        let [x, y] = ui.over(p, 0.);
                        let head = ui.over(p, 94. / susuki::scene::SLICE_THICK)[1];
                        let bar = if h < 295. { 65. } else { 81. };
                        assert!(
                            x > 14. && x < w - 14. && head > 12. && y < h - bar,
                            "{demo} {w} {h} tilt {tilt} angle {angle} x={x}, y={head}..{y}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn the_short_ground_jump_buffer_cannot_turn_into_a_double_jump() {
    for (hero, ready) in [(Scorch, 82), (Colossus, 142)] {
        for lead in [10, 23] {
            let (mut scene, mut f) = practice(hero);
            f.combat.target = Some(1);
            repeat(&mut scene, &mut f, press(R), ready - lead);
            repeat(&mut scene, &mut f, press(JUMP), lead);
            assert!(f.roster.height() < 0.1);
            idle(&mut scene, &mut f, 28);
            assert_eq!(f.roster.height() > 15., lead == 10, "{hero:?} lead={lead}");
            idle(&mut scene, &mut f, 140);
            assert_eq!(f.combat.hits, [0, 1]);
            assert_eq!(f.combat.skills.ignitions, 0);
            let jumps = if hero == Scorch {
                f.combat.skills.casts[6]
            } else {
                f.roster.a.uses[JUMP] as usize
            };
            assert_eq!(jumps, usize::from(lead == 10), "{hero:?} lead={lead}");
        }
    }
}

#[test]
fn winter_slows_only_inside_the_live_ring_and_explodes_once_at_four_seconds() {
    let (mut scene, mut f) = practice(Colossus);
    f.roster.a.foes[0].p = add(HOME, [210., 0.]);
    f.roster.a.foes[1].p = add(HOME, [-211., 0.]);
    repeat(&mut scene, &mut f, press(E), 1);
    let a = &f.roster.a;
    close(a.shield, 45.);
    close(a.total[E], 16.);
    close(a.foes[0].slow, 0.20);
    close(a.foes[1].slow, 0.);
    f.roster.a.foes[0].p = add(HOME, [300., 0.]);
    f.roster.a.foes[1].p = add(HOME, [-180., 0.]);
    idle(&mut scene, &mut f, 478);
    let a = &f.roster.a;
    close(a.foes[0].slow, 0.);
    close(a.foes[1].slow, 0.20);
    close(a.shield, 45.);
    assert_eq!(f.combat.hits, [0, 0]);
    idle(&mut scene, &mut f, 1);
    let a = &f.roster.a;
    close(a.shield, 0.);
    close(a.cd[E], 12.);
    close(a.foes[1].damage, 10.);
    assert!(!f.roster.ice.winter_live());
    repeat(&mut scene, &mut f, press(E), 240);
    assert_eq!(f.combat.hits, [0, 1]);
    assert_eq!(f.roster.a.uses[E], 1);
}

#[test]
fn heart_of_winter_preserves_normal_speed_from_a_standing_start() {
    let mut positions = [O; 2];
    for (i, start) in [Keys::default(), press(E)].into_iter().enumerate() {
        let (mut scene, mut f) = practice(Colossus);
        repeat(
            &mut scene,
            &mut f,
            Keys {
                mv: [1., 0.],
                ..start
            },
            82,
        );
        positions[i] = f.position;
        assert!(dist(f.position, HOME) > 120.);
    }
    assert_eq!(positions[0], positions[1]);
}

#[test]
fn near_a_corner_the_camera_leaves_the_player_inside_the_court_and_off_the_hud() {
    let (_, mut f) = practice(Scorch);
    f.position = add(HOME, [meadow::LIMIT - 18.; 2]);
    for (w, h) in [(480., 270.), (800., 450.), (1280., 720.)] {
        f.picture_width = w;
        f.picture_height = h;
        f.display_keys = true;
        for i in 0..16 {
            f.angle = i as f32 * TAU / 16.;
            let (s, c) = f.angle.sin_cos();
            let shift = f.edge_pan();
            let x = w * 0.5 - dot(shift, [c, -s]);
            let (k, rise) = f.tilt.to_radians().sin_cos();
            let y = h * 0.5 + 35. * rise - dot(shift, [s, c]) * k;
            assert!(
                x > 40. && x < w - 40. && y > 85. && y < h - if h < 295. { 66. } else { 82. },
                "{i} at {w} {h} camera {shift:?}, hero at {x} {y}"
            );
        }
    }
    f.camera_motion = MotionLevel::Off;
    assert_eq!(f.edge_pan(), O);
}

#[test]
fn continuous_roster_run_keeps_every_ultimate_and_motion_in_the_live_game() {
    let (mut scene, mut f) = practice(Colossus);
    f.demo = "flow".into();
    f.scripted = true;
    f.display_keys = true;
    for hero in FLOW_HEROES {
        let mut before = HOME;
        let mut travel = 0.;
        let mut power = false;
        for _ in 0..FLOW_TAKE {
            assert!(!f.done());
            f.auto(&mut scene, art(), 0., 1. / 60.);
            assert_eq!(f.roster.hero(), hero);
            travel += dist(f.position, before);
            before = f.position;
            assert!(f.position.iter().all(|v| v.is_finite()));
            assert!(f.court_zoom.is_finite() && f.court_zoom > 0.);
            power |= match hero {
                Kumbaba => f.ward.flurry_view(f.position).is_some(),
                Scorch => f.combat.skills.fists == 1,
                Varek => f.roster.varek.water.is_some_and(|w| w.cut && w.f >= 44.),
                _ => f.roster.a.uses[R] == 1,
            };
        }
        assert!(
            power && travel > 300.,
            "{hero:?} travelled {travel} ultimate={power}"
        );
        assert!(f.combat.hits.iter().sum::<u32>() >= 5, "{hero:?}");
        if hero == Bekonto {
            assert_eq!(f.roster.hunter.salvos, 5);
        }
    }
    assert!(f.done());
}

#[test]
fn walls_end_the_attack_pan_and_a_full_storm_keeps_its_ice_spikes() {
    for h in [Scorch, Colossus] {
        let (mut s, mut f) = practice(h);
        f.position = add(HOME, [meadow::LIMIT - 76., 0.]);
        f.combat.aim = Some([1., 0.]);
        repeat(&mut s, &mut f, press(R), if h == Scorch { 95 } else { 140 });
        assert!(f.framing_shift[0] < -70., "{h:?} {:?}", f.framing_shift);
    }
    let (mut s, mut f) = practice(Colossus);
    f.combat.target = Some(1);
    repeat(&mut s, &mut f, press(E), 96);
    repeat(&mut s, &mut f, press(R), 143);
    let ice = art().def("fx-fault-blade").unwrap();
    let wind = art().def("fx-spindrift").unwrap();
    assert!(s
        .objects
        .iter()
        .any(|o| o.opacity > 0. && o.def == ice && o.scale > 0.4));
    assert!(s.objects.iter().any(|o| o.opacity > 0. && o.def == wind));
    assert_eq!(f.combat.hits, [0, 1]);
}

#[test]
fn the_three_hit_finisher_only_adds_one_frost_per_target_and_never_marks_a_tower() {
    let (mut s, mut f) = practice(Colossus);
    f.roster.a.foes[0].p = add(HOME, [51., 0.]);
    f.roster.a.foes[1].p = add(HOME, [51., 6.]);
    f.roster.a.foes[1].structure = true;
    f.combat.target = Some(0);
    repeat(&mut s, &mut f, press(E), 4);
    let mut keys = press(L);
    keys.hero.attack_held = true;
    let mut hits = 0;
    for _ in 0..270 {
        f.update(&mut s, art(), &keys, 0., STEP);
        keys.primary = false;
        let a = &f.roster.a;
        let count = a.foes[0].hit_count;
        if count > hits {
            hits = count;
            assert_eq!(a.foes[0].frost, hits.min(3) as u8);
            assert_eq!(a.foes[1].frost, 0);
            if hits == 5 {
                break;
            }
        }
    }
    assert_eq!(hits, 5);
    let a = &f.roster.a;
    assert_eq!(a.uses[L], 3);
    let hero = a.foes[0].damage;
    let tower = a.foes[1].damage;
    assert!(tower > 0.);
    repeat(&mut s, &mut f, press(E), 1);
    let a = &f.roster.a;
    close(a.foes[0].damage - hero, 25.);
    close(a.foes[1].damage, tower);
    assert_eq!(a.foes[0].frost, 0);
    close(a.foes[0].freeze, 0.75);
}
