//! Run-only upgrades. Exercise the real card pool, room transitions and combat
//! controllers so a card cannot accidentally live in the UI alone.
use super::*;

#[test]
fn nine_choices_never_offer_duplicates_overflows_or_unearned_specials() {
    let mut seen = [[false; 3]; 8];
    for seed in 1..=4096 {
        let mut rng = Rng(seed * 2 + 1);
        let mut build = Build::default();
        for room in 0..9 {
            let injured = (room + seed as usize) % 3 == 0;
            let choices = build.options(&mut rng, injured, room);
            let mut skill_mask = 0u8;
            let mut specials = 0;
            for (index, &reward) in choices.iter().enumerate() {
                assert!(!choices[..index].contains(&reward));
                if room == 0 {
                    assert!(matches!(reward, Reward::Rank(_)));
                }
                let skill = match reward {
                    Reward::Rank(i) => {
                        assert_ne!(room, road::DANCER);
                        let rank = build.skills.rank[i] as usize;
                        assert!(rank < 2);
                        seen[i][rank] = true;
                        Some(i)
                    }
                    Reward::Special(i) => {
                        assert_eq!(room, road::DANCER);
                        assert!(build.skills.special.is_none() && build.skills.rank[i] > 0);
                        seen[i][2] = true;
                        specials += 1;
                        Some(i)
                    }
                    Reward::Echo(g) => {
                        assert!(injured || g != Gift::Feast);
                        assert!(
                            build.echoes[g as usize]
                                < match g {
                                    Gift::Ward => 2,
                                    Gift::Mail => 4,
                                    Gift::Feast => 12,
                                    _ => 5,
                                }
                        );
                        None
                    }
                };
                if let Some(i) = skill {
                    assert_eq!(skill_mask & (1 << i), 0);
                    skill_mask |= 1 << i;
                }
            }
            if room == road::DANCER {
                let bought = build.skills.rank.iter().filter(|&&r| r != 0).count();
                assert_eq!(specials, bought.min(3));
            }
            build.take(choices[rng.below(3)]);
        }
        let total = build.skills.rank.iter().chain(&build.echoes).sum::<u8>();
        assert_eq!(total + u8::from(build.skills.special.is_some()), 9);
        assert!(build.skills.rank.iter().all(|&rank| rank <= 2));
    }
    assert!(seen.into_iter().flatten().all(|offered| offered));
}

#[test]
fn all_skill_cards_fit_and_change_a_stat_at_both_ranks() {
    let font = susuki::ui::BitmapFont::default();
    let fits = |label: &str, size: f32, max: f32| {
        assert!(
            !label.is_empty() && label.chars().all(|c| font.contains(c)),
            "{label}"
        );
        assert!(susuki::ui::width(label, size) <= max, "{label}");
    };
    let mut specials = std::collections::BTreeSet::new();
    for hero in ROSTER {
        for slot in 0..8 {
            let up = hero.upgrade(slot);
            fits(up.stat, 1., 218.);
            fits(up.name, 2., 226.);
            fits(
                &format!(
                    "POSSIBLE SPECIAL   /   {}   /   {}",
                    up.name.to_uppercase(),
                    up.effect
                ),
                1.,
                900.,
            );
            fits(&format!("ROOM 5  /  {}", up.name.to_uppercase()), 1., 218.);
            fits(&up.delta(0), 2., 218.);
            fits(&up.delta(1), 2., 218.);
            assert!(specials.insert(up.name), "duplicate {}", up.name);
            for (width, limit) in [(220., 4), (176., 5)] {
                let lines = panel::lines(up.effect, width);
                assert!(lines.len() <= limit, "{}", up.name);
                for line in lines {
                    fits(&line, 1., width);
                }
            }
            let mut b = Build::default();
            let base = b.skills.value(hero, slot);
            b.take(Reward::Rank(slot));
            let one = b.skills.value(hero, slot);
            b.take(Reward::Special(slot));
            b.take(Reward::Rank(slot));
            let two = b.skills.value(hero, slot);
            assert!(b.skills.has(slot));
            assert!(
                (base < one && one < two) || (base > one && one > two),
                "{}",
                up.name
            );
        }
    }
    assert_eq!(specials.len(), 80);
}

#[test]
fn keys_clicks_and_tab_keep_the_build_on_the_chosen_hero() {
    let (mut g, mut s) = game();
    g.roster_idx = 4; // Bekonto also uses 1, 2 and 3 in combat.
    g.begin(&mut s, art());
    g.offer();
    let Reward::Rank(slot) = g.offers[1] else {
        unreachable!()
    };
    g.time = 1.;
    let mut key = Keys::default();
    key.hero.number = 2;
    step(&mut g, &mut s, key);
    assert_eq!(g.stage, 1);
    assert_eq!(g.f.roster.a.boons.rank[slot], 1);
    assert!(g.f.roster.hunter.arrowhead() == bekonto::Tip::Blast);
    let mut ui = Ui::default();
    ui.clear([960., 540.]);
    g.stage = road::DANCER;
    g.offer();
    g.time = 1.;
    assert_eq!(g.offers[0], Reward::Special(slot));
    let input = UiInput {
        pointer: Some([220., 280.]),
        click: true,
        ..Default::default()
    };
    let mut tab = Keys::default();
    tab.hero.tab_held = true;
    tab.hero.number = 1;
    step(&mut g, &mut s, tab);
    assert!(g.tab);
    g.ui(&mut ui, &input);
    assert!(g.intent.is_none() && g.state == Screen::Offer);
    step(&mut g, &mut s, Keys::default());
    ui.clear([960., 540.]);
    g.ui(&mut ui, &input);
    step(&mut g, &mut s, Keys::default());
    assert_eq!(g.stage, road::DANCER + 1);
    assert_eq!(g.f.roster.a.boons.special, Some(slot));
    let mut key = Keys::default();
    key.hero.tab_held = true;
    step(&mut g, &mut s, key);
    assert!(g.tab);
    ui.clear([960., 540.]);
    g.ui(&mut ui, &UiInput::default());
    let text: String = ui
        .quads
        .iter()
        .filter(|q| q.uv[1..] == [0., 5., 7.])
        .map(|q| (b' ' + (q.uv[0] / susuki::ui::ADVANCE) as u8) as char)
        .collect();
    assert!(text.contains(
        &g.hero()
            .upgrade(slot)
            .name
            .to_ascii_uppercase()
            .replace(' ', "")
    ));
    g.transition(Screen::Victory);
    step(&mut g, &mut s, tab);
    assert!(g.tab);
    ui.clear([960., 540.]);
    g.ui(
        &mut ui,
        &UiInput {
            accept: true,
            ..Default::default()
        },
    );
    assert!(g.intent.is_none() && g.state == Screen::Victory);
    g.act(Action::Menu, &mut s, art());
    assert_eq!(g.build.skills, Boons::default());
    assert_eq!(g.f.roster.a.boons, Boons::default());
}

fn arena(g: &mut Run, s: &mut Scene, hero: Hero, rank: [u8; 8], special: Option<usize>, gap: f32) {
    g.roster_idx = ROSTER.iter().position(|&h| h == hero).unwrap();
    g.stage = road::DANCER;
    g.build = Build {
        skills: Boons { rank, special },
        ..Default::default()
    };
    g.enter(s, art(), hero.hp());
    g.monsters.clear();
    g.blocked = false;
    g.f.position = HOME;
    g.f.roster.a.p = HOME;
    for offset in [[0., -gap], [0., -gap - 100.], [98., -gap]] {
        let id = fake(g, Maul, add(HOME, offset));
        let m = &mut g.monsters[id];
        m.hp = 10000.;
        m.cap = 10000.;
        m.stagger = 120.;
    }
    g.bind_targets();
}
fn press(slot: usize) -> Keys {
    let mut k = Keys::default();
    match slot {
        L => k.primary = true,
        B => k.skills[2] = true,
        C => k.hero.giant = true,
        Q => k.skills[0] = true,
        E => k.skills[1] = true,
        R => k.secondary = true,
        SHIFT => k.hero.dash = true,
        JUMP => k.hero.jump = true,
        _ => unreachable!(),
    }
    k
}
fn aim_step(g: &mut Run, s: &mut Scene, k: Keys) {
    let target = g.monsters[0].p;
    g.f.combat.target = Some(0);
    g.f.combat.aim = Some(towards(g.f.position, target));
    g.f.combat.skills.ground = Some(target);
    step(g, s, k);
}
fn cast(g: &mut Run, s: &mut Scene, slot: usize, n: usize) {
    for frame in 0..n {
        let mut k = if frame == 0 {
            press(slot)
        } else {
            Keys::default()
        };
        if slot == B {
            k.hero.guard_held = frame < 90;
        }
        if slot == L {
            k.hero.attack_held = true;
        }
        aim_step(g, s, k);
    }
}

#[test]
fn all_eighty_upgraded_actions_run_through_the_normal_input_path() {
    let (mut g, mut s) = game();
    let mut rejected = Vec::new();
    for hero in ROSTER {
        for slot in 0..8 {
            // Stress simultaneous charge pools and maximum projectile counts.
            arena(
                &mut g,
                &mut s,
                hero,
                [2; 8],
                Some(slot),
                if slot == Q && hero == Colossus {
                    220.
                } else {
                    72.
                },
            );
            if hero == Abaraku && matches!(slot, B | C | R | SHIFT) {
                // Voids open on a miss. Place one just in front of the foe.
                g.f.combat.target = None;
                g.f.combat.aim = Some([0., -1.]);
                g.f.combat.skills.ground = Some(add(HOME, [0., -48.]));
                step(&mut g, &mut s, press(L));
                for _ in 0..10 {
                    step(&mut g, &mut s, Keys::default());
                }
            }
            if slot == L && matches!(hero, Kumbaba | Saya) {
                cast(&mut g, &mut s, JUMP, 13);
            }
            for frame in 0..205 {
                let mut k = if frame == 0 {
                    press(slot)
                } else {
                    Keys::default()
                };
                if slot == JUMP {
                    k.hero.space_held = frame < 90;
                    if frame == 14 {
                        k.hero.jump = true;
                    }
                    if hero == Elder && frame >= 14 {
                        k.mv = [1., 0.];
                    }
                    if hero == Colossus && frame == 108 {
                        k.primary = true;
                    }
                    if hero == Saya && frame == 37 {
                        k.skills[2] = true;
                    }
                }
                if slot == B {
                    k.hero.guard_held = frame < 92;
                }
                if slot == L
                    || (slot == E && hero == Abaraku && frame > 35)
                    || (slot == R && hero == Abaraku && frame > 50)
                {
                    k.hero.attack_held = true;
                }
                if slot == SHIFT && frame < 14 {
                    k.mv = [1., 0.];
                }
                if slot == C && hero == Kumbaba && frame == 47 {
                    k.hero.giant = true;
                }
                if slot == E && hero == Elder && frame == 52 {
                    k.skills[1] = true;
                }
                if slot == R && hero == Bekonto && frame >= 42 && frame % 22 == 0 {
                    k.primary = true;
                }
                if slot == SHIFT && hero == Bekonto && frame == 46 {
                    k.primary = true;
                }
                if slot == SHIFT && hero == Abaraku && frame == 28 {
                    k.hero.dash = true;
                }
                if slot == SHIFT && hero == Kumbaba && frame == 12 {
                    k.hero.jump = true;
                }
                if slot == SHIFT && hero == Kumbaba && frame == 24 {
                    k.primary = true;
                }
                if slot == SHIFT && hero == Elder && frame == 32 {
                    k.primary = true;
                }
                if slot == E && hero == Boran && frame == 58 {
                    k.primary = true;
                }
                if slot == E && hero == Varek && frame == 26 {
                    k.skills[1] = true;
                }
                aim_step(&mut g, &mut s, k);
                let a = &g.f.roster.a;
                assert!(
                    a.shield.is_finite() && a.p.iter().all(|x| x.is_finite()) && a.z >= 0.,
                    "{hero:?} {slot}"
                );
                assert!(g
                    .monsters
                    .iter()
                    .all(|m| m.hp.is_finite() && m.p.iter().all(|x| x.is_finite())));
            }
            if g.f.action_counts()[slot] == 0 {
                rejected.push((hero, slot, g.f.roster.a.last));
            }
            match (hero, slot) {
                (Bekonto, R) => assert_eq!(g.f.roster.hunter.salvos, 7),
                (Bekonto, SHIFT) => assert_eq!(g.f.roster.hunter.shots, 3),
                (Abaraku, B) => assert_eq!(g.f.roster.a.charges[B], Some(4)),
                (Abaraku, SHIFT) => assert!(dist(g.f.position, HOME) < 1.),
                (Scorch, Q) => assert_eq!(g.f.combat.skills.landed, 8),
                (Colossus, Q) => assert_eq!(g.f.roster.a.ice_wall.standing().count(), 5),
                (Elder, C) => assert_eq!(g.f.roster.a.charges[C], Some(3)),
                (Elder, R) => assert_eq!(
                    (0..elder::CAPACITY)
                        .filter(|&j| g.f.roster.grove.pet(j).is_some())
                        .count(),
                    10
                ),
                (Elder, Q) => assert_eq!(
                    (0..elder::CAPACITY)
                        .filter(|&j| g.f.roster.grove.pet(j).is_some())
                        .count(),
                    4
                ),
                _ => {}
            }
        }
    }
    assert!(rejected.is_empty(), "Uncast skills: {rejected:?}");
}

#[test]
fn three_ranks_change_real_cooldowns_damage_charge_pools_and_shields() {
    let (mut g, mut s) = game();
    for rank in 0..=2 {
        let ranks = [rank; 8];
        arena(&mut g, &mut s, Kumbaba, ranks, None, 150.);
        cast(&mut g, &mut s, Q, 120);
        assert_eq!(10000. - g.monsters[0].hp, [28., 40., 52.][rank as usize]);
        assert_eq!(g.f.recharge(C).1, [6., 5., 4.][rank as usize]);
        arena(&mut g, &mut s, Scorch, ranks, None, 150.);
        cast(&mut g, &mut s, L, 1);
        for _ in 0..80 {
            aim_step(&mut g, &mut s, Keys::default());
            if g.monsters[0].hp < 10000. {
                break;
            }
        }
        assert_eq!(10000. - g.monsters[0].hp, [16., 21., 26.][rank as usize]);
        arena(&mut g, &mut s, Abaraku, ranks, None, 150.);
        cast(&mut g, &mut s, Q, 2);
        assert_eq!(g.f.roster.a.shield, [30., 50., 70.][rank as usize]);
        assert_eq!(g.f.roster.a.charges[B], Some(3 + rank as usize));
        arena(&mut g, &mut s, Colossus, ranks, None, 160.);
        cast(&mut g, &mut s, E, 2);
        assert_eq!(g.f.roster.a.shield, [45., 70., 95.][rank as usize]);
        arena(&mut g, &mut s, Bekonto, ranks, None, 150.);
        assert_eq!(g.f.roster.a.charges[SHIFT], Some(3 + rank as usize));
        cast(&mut g, &mut s, Q, 1);
        assert_eq!(g.f.recharge(Q).1, [9., 7.5, 6.][rank as usize]);
        arena(&mut g, &mut s, StarBoy, ranks, None, 150.);
        cast(&mut g, &mut s, SHIFT, 2);
        assert_eq!(g.f.roster.a.shield, [0., 16., 32.][rank as usize]);
        arena(&mut g, &mut s, Elder, ranks, None, 180.);
        assert_eq!(g.f.roster.a.charges[C], Some(2 + rank as usize));
        cast(&mut g, &mut s, B, 73);
        assert_eq!(g.f.roster.a.shield, [0., 20., 40.][rank as usize]);
        arena(&mut g, &mut s, Saya, ranks, None, 50.);
        cast(&mut g, &mut s, C, 60);
        assert_eq!(10000. - g.monsters[0].hp, [18., 26., 34.][rank as usize]);
        arena(&mut g, &mut s, Varek, ranks, None, 65.);
        cast(&mut g, &mut s, B, 202);
        assert_eq!(
            10000. - g.monsters[0].hp,
            11. * [6., 8., 10.][rank as usize]
        );
        arena(&mut g, &mut s, Boran, ranks, None, 70.);
        cast(&mut g, &mut s, B, 75);
        assert_eq!(10000. - g.monsters[0].hp, [20., 28., 36.][rank as usize]);
    }
}

#[test]
fn secondary_effects_obey_per_burst_hit_caps_and_fire_trail_ticks() {
    let (mut g, mut s) = game();
    arena(&mut g, &mut s, Colossus, [1; 8], Some(Q), 70.);
    let a = &mut g.f.roster.a;
    let at = a.foes[0].p;
    for _ in 0..2 {
        a.scatter_darts(at, a.aim, 5, PI, 6.);
    }
    a.advance_upgrades();
    assert_eq!(a.dealt.damage, 24.);
    a.dealt = Default::default();
    for _ in 0..4 {
        a.grouped_blast(at, 45., 18., 0.1, 1, 1);
    }
    for delay in [0.02, 0.07, 0.11, 0.19] {
        a.grouped_blast(at, 45., 12., delay, 2, 2);
    }
    for _ in 0..16 {
        a.advance_upgrades();
    }
    assert_eq!(a.dealt.damage, 42.);
    arena(&mut g, &mut s, Scorch, [1; 8], Some(SHIFT), 70.);
    let a = &mut g.f.roster.a;
    a.fire_upgrade(combat::FireEffect::Trail(HOME, a.foes[0].p, 2.));
    for _ in 0..300 {
        a.advance_upgrades();
    }
    assert_eq!(a.dealt.damage, 16.);
    arena(&mut g, &mut s, Elder, [1; 8], Some(E), 70.);
    let a = &mut g.f.roster.a;
    a.leave_path(
        vec![HOME, a.foes[0].p, HOME, a.foes[0].p],
        20.,
        20.,
        3.,
        false,
    );
    for _ in 0..380 {
        a.advance_upgrades();
    }
    assert_eq!(a.dealt.damage, 20.);
}

#[test]
fn thunderbolt_hits_a_boss_in_place_and_splashes_its_allies_once() {
    let (mut g, mut s) = game();
    arena(&mut g, &mut s, Boran, [1; 8], Some(E), 75.);
    g.monsters[0].kind = Dancer;
    let start = g.monsters[0].p;
    cast(&mut g, &mut s, E, 96);
    assert_eq!(10000. - g.monsters[0].hp, 22. + 28.);
    assert_eq!(10000. - g.monsters[1].hp, 28.);
    assert_eq!(g.monsters[0].p, start);
    assert!(!g.monsters[0].carried);
    assert!(!g.f.roster.boran.grab.busy());
}

#[test]
fn vortex_seals_and_silver_burst_count_their_extra_hits_once() {
    let (mut g, mut s) = game();
    arena(&mut g, &mut s, Varek, [2; 8], Some(B), 65.);
    cast(&mut g, &mut s, B, 205);
    assert_eq!(10000. - g.monsters[0].hp, 11. * 11.);
    arena(&mut g, &mut s, Varek, [2; 8], Some(Q), 130.);
    g.monsters[1].p = add(g.monsters[0].p, [39., 0.]);
    cast(&mut g, &mut s, Q, 160);
    for m in &g.monsters[..2] {
        assert_eq!(10000. - m.hp, 68. + 18.);
    }
    arena(&mut g, &mut s, Varek, [2; 8], Some(C), 90.);
    let a = &mut g.f.roster.a;
    varek::Hunter::confirm_stake(a, 0);
    assert_eq!(a.absorb(60.), 60.);
    a.advance_upgrades();
    assert_eq!(a.dealt.damage, 0.);
    varek::Hunter::confirm_stake(a, 0);
    a.advance_upgrades();
    assert_eq!(a.dealt.damage, 85.);
    assert_eq!(a.absorb(90.), 85.);
    assert_eq!(a.absorb(5.), 0.);
    for _ in 0..10 {
        a.advance_upgrades();
    }
    assert_eq!(a.dealt.damage, 170.);
}

#[test]
fn guard_grants_one_shield_per_cast_and_the_first_melee_hit_fills_momentum() {
    let (mut g, mut s) = game();
    arena(&mut g, &mut s, Kumbaba, [2; 8], Some(B), 105.);
    cast(&mut g, &mut s, B, 7);
    assert!(g.f.ward.guarding());
    let from = offset(g.f.position, polar(g.f.yaw), 110.);
    g.hurt(0, from, 15., false);
    assert_eq!(g.f.ward.status().1, 1.);
    assert_eq!(g.f.roster.a.shield, 0.);
    g.grace = 0.;
    g.hurt(0, from, 15., true);
    assert_eq!(g.f.roster.a.shield, 40.);
    g.f.roster.a.absorb(9.);
    g.grace = 0.;
    g.hurt(0, from, 15., true);
    assert_eq!(g.f.roster.a.shield, 31.);
    for _ in 0..400 {
        g.f.roster.a.advance_upgrades();
    }
    assert_eq!(g.f.roster.a.shield, 0.);
    arena(&mut g, &mut s, Kumbaba, [2; 8], Some(Q), 150.);
    g.monsters[0].kind = Dancer;
    cast(&mut g, &mut s, Q, 154);
    assert!((10000. - g.monsters[0].hp - 52. * 1.6).abs() < 0.01);
}

#[test]
fn fire_trails_light_targets_for_guided_meteors_and_expire_on_time() {
    let (mut g, mut s) = game();
    arena(&mut g, &mut s, Scorch, [1; 8], Some(Q), 95.);
    let at = g.monsters[0].p;
    g.f.roster
        .a
        .fire_upgrade(combat::FireEffect::Trail(HOME, at, 2.));
    g.bind_targets();
    assert_eq!(g.f.combat.skills.burning, 1);
    for _ in 0..250 {
        g.f.roster.a.advance_upgrades();
    }
    g.bind_targets();
    assert_eq!(g.f.combat.skills.burning, 0);
}

#[test]
fn simultaneous_shots_trigger_lightning_once_per_five_hits_and_never_recurse() {
    let (mut g, mut s) = game();
    arena(&mut g, &mut s, Bekonto, [2; 8], Some(SHIFT), 100.);
    g.build.take(Reward::Echo(Gift::Storm));
    g.hits = 3;
    let a = &mut g.f.roster.a;
    for _ in 0..3 {
        a.strike(0, 12., GOLD, Strike::touch([0., -1.]));
    }
    a.strike(0, 2., GOLD, Strike::touch(O).sounding(HitSound::PoisonTick));
    g.resolve_contacts();
    assert_eq!(g.hits, 6);
    assert_eq!(10000. - g.monsters[0].hp, 38.);
    assert_eq!(10000. - g.monsters[2].hp, 22.);
    arena(&mut g, &mut s, Scorch, [1; 8], Some(B), 100.);
    g.build.take(Reward::Echo(Gift::Storm));
    g.hits = 4;
    for _ in 0..6 {
        g.f.combat.fire.contacts[1].add(17., Strike::touch([0., -1.]));
    }
    g.f.legacy_step(&Keys::default());
    g.resolve_contacts();
    assert_eq!(g.hits, 10);
    assert_eq!(10000. - g.monsters[1].hp, 102.);
    assert_eq!(10000. - g.monsters[0].hp, 44.);
}

#[test]
fn an_ember_step_can_only_be_reclaimed_from_a_paid_dash() {
    let (mut g, mut s) = game();
    arena(&mut g, &mut s, Scorch, [2; 8], Some(SHIFT), 260.);
    cast(&mut g, &mut s, SHIFT, 42);
    assert!(g.f.recharge(SHIFT).0 > 0.);
    let end = g.f.position;
    assert!(dist(end, HOME) > 60.);
    g.f.position = mix(HOME, end, 0.5);
    aim_step(&mut g, &mut s, Keys::default());
    assert_eq!(g.f.recharge(SHIFT), (0., 0.));
    let from = g.f.position;
    cast(&mut g, &mut s, SHIFT, 42);
    assert_eq!(g.f.action_counts()[SHIFT], 2);
    g.f.position = mix(from, g.f.position, 0.5);
    aim_step(&mut g, &mut s, Keys::default());
    // The usual 0.8s recharge has completed by now. A free dash would
    // override both fields with zero, even when the ordinary dash is ready.
    assert_eq!(g.f.recharge(SHIFT), (0., 0.8));
    // With two paid dashes in a line, the older trail is still eligible.
    arena(&mut g, &mut s, Scorch, [2; 8], Some(SHIFT), 360.);
    cast(&mut g, &mut s, SHIFT, 55);
    let first = g.f.position;
    cast(&mut g, &mut s, SHIFT, 36);
    assert!(g.f.recharge(SHIFT).0 > 0.);
    g.f.position = mix(HOME, first, 0.5);
    aim_step(&mut g, &mut s, Keys::default());
    assert_eq!(g.f.recharge(SHIFT), (0., 0.));
    tick_n(&mut g, &mut s, 370);
    assert_eq!(g.f.recharge(SHIFT), (0., 0.8));
}

#[test]
fn dark_armor_spends_only_the_damage_it_absorbed_on_one_detonation() {
    let (mut g, mut s) = game();
    arena(&mut g, &mut s, Abaraku, [2; 8], Some(Q), 72.);
    g.monsters[0].kind = Dancer;
    cast(&mut g, &mut s, Q, 45);
    assert_eq!(g.f.roster.a.absorb(41.), 41.);
    for expected in [59., 18.] {
        g.f.combat.target = None;
        g.f.combat.aim = Some([0., -1.]);
        g.f.combat.skills.ground = Some(add(HOME, [0., -48.]));
        step(&mut g, &mut s, press(L));
        for _ in 0..15 {
            step(&mut g, &mut s, Keys::default());
        }
        let before = g.monsters[0].hp;
        cast(&mut g, &mut s, B, 48);
        assert_eq!(before - g.monsters[0].hp, expected);
    }
}

#[test]
fn star_cannon_barrage_and_twin_pulse_have_distinct_followups() {
    let (mut g, mut s) = game();
    for (slot, frames) in [(B, 140), (E, 230), (L, 158)] {
        let mut totals = [(0., 0); 2];
        for (i, special) in [None, Some(slot)].into_iter().enumerate() {
            arena(&mut g, &mut s, StarBoy, [2; 8], special, 160.);
            g.monsters[0].kind = Dancer;
            g.hits = 0;
            cast(&mut g, &mut s, slot, frames);
            totals[i] = (10000. - g.monsters[0].hp, g.hits);
        }
        let [(base, hits), (boosted, combos)] = totals;
        assert!(base > 0. && boosted > base, "slot {slot}: {totals:?}");
        match slot {
            B => assert!((boosted - 1.6 * base).abs() < 0.01, "{totals:?}"),
            E => assert_eq!(combos - hits, 5, "{totals:?}"),
            L => assert!(combos >= hits + 2, "{totals:?}"),
            _ => unreachable!(),
        }
    }
}

#[test]
fn an_air_flip_cannot_chain_and_ice_from_permafrost_is_temporary() {
    let (mut g, mut s) = game();
    arena(&mut g, &mut s, Saya, [2; 8], Some(Q), 65.);
    cast(&mut g, &mut s, Q, 18);
    assert!(g.f.roster.swallow.can_flip(&g.f.roster.a));
    cast(&mut g, &mut s, Q, 18);
    assert!(!g.f.roster.swallow.can_flip(&g.f.roster.a));
    cast(&mut g, &mut s, Q, 18);
    assert_eq!(g.f.action_counts()[Q], 2);
    arena(&mut g, &mut s, Colossus, [2; 8], Some(C), 195.);
    cast(&mut g, &mut s, C, 94);
    assert_eq!(g.f.roster.a.ice_wall.standing().count(), 1);
    tick_n(&mut g, &mut s, 6 * 120);
    assert_eq!(g.f.roster.a.ice_wall.standing().count(), 0);
}

#[test]
fn walking_treants_bite_and_a_fully_drawn_impaler_pierces_a_row() {
    let (mut g, mut s) = game();
    let mut damage = [0.; 2];
    for (i, special) in [None, Some(Q)].into_iter().enumerate() {
        arena(&mut g, &mut s, Elder, [2; 8], special, 140.);
        g.monsters[0].kind = Dancer;
        cast(&mut g, &mut s, Q, 190);
        damage[i] = g.monsters.iter().map(|m| 10000. - m.hp).sum();
    }
    assert!(damage[1] >= damage[0] + 4. * 6., "{damage:?}");
    arena(&mut g, &mut s, Bekonto, [2; 8], Some(B), 130.);
    cast(&mut g, &mut s, B, 175);
    assert!(g.monsters[0].hp < 9960.);
    assert!(g.monsters[1].hp < 9960.);
}

#[test]
fn the_shield_bar_tracks_the_actual_cast_with_health_and_rampage_bonuses() {
    let (mut g, mut s) = game();
    for (hero, slot, gap) in [
        (Boran, Q, 85.),
        (Abaraku, Q, 150.),
        (Colossus, E, 150.),
        (StarBoy, SHIFT, 180.),
        (Elder, B, 180.),
    ] {
        arena(&mut g, &mut s, hero, [2; 8], Some(SHIFT), gap);
        g.f.roster.a.set_level_bonus(progression::LevelBonus(20));
        if hero == Boran {
            g.f.roster.a.relics.rampage = vec![4., 4., 4., 4.];
        }
        cast(&mut g, &mut s, slot, if hero == Elder { 66 } else { 2 });
        let cap = g.f.roster.a.shield;
        if hero == Boran {
            let from_foes = 15. * g.f.roster.boran.cry.count() as f32;
            assert!((cap - (70. + from_foes + 36.) * 1.2).abs() < 0.01);
            assert!(g.f.roster.a.relics.rampage.is_empty());
        }
        assert!(
            cap > 0. && (g.f.roster.shield_fraction() - 1.).abs() < 0.001,
            "{hero:?} {cap}"
        );
        g.f.roster.a.absorb(cap / 2.);
        assert!(
            (g.f.roster.shield_fraction() - 0.5).abs() < 0.001,
            "{hero:?}"
        );
    }
}
