use super::actors::*;
use super::*;
use crate::tests::{art, start};
use susuki::ui::UiInput;

mod grove;
mod night_road;
mod old_road;
mod upgrades;

fn game() -> (Run, Scene) {
    let (mut scene, f) = start();
    let args = app::parse_with(DIRS, std::iter::empty(), HELP).unwrap();
    let mut run = Run::new(&args, art(), &mut scene, f).unwrap();
    run.seed = 1729;
    (run, scene)
}
fn step(game: &mut Run, s: &mut Scene, k: Keys) {
    game.frame_step(s, art(), &k, 0., 1. / 60.);
}
fn fake(game: &mut Run, k: Kind, p: V) -> usize {
    let id = game.monsters.len();
    let mut o = Actor::new(k, p, k.hp(), false, 0.);
    o.spawn = 0.;
    game.monsters.push(o);
    id
}
fn tick_n(game: &mut Run, s: &mut Scene, n: usize) {
    for _ in 0..n {
        game.tick(s, art(), &Keys::default());
    }
}

#[test]
fn english_copy_fits_the_picker_skill_columns_cards_and_bestiary() {
    let font = susuki::ui::BitmapFont::default();
    let fits = |text: &str, size: f32, budget: f32| {
        assert!(
            !text.is_empty() && text.chars().all(|c| font.contains(c)),
            "{text}"
        );
        assert!(susuki::ui::width(text, size) <= budget, "Too wide: {text}");
    };
    for (i, hero) in ROSTER.iter().enumerate() {
        let (role, first, second) = BIOS[i];
        fits(role, 1., 200.);
        fits(first, 1., 410.);
        fits(second, 1., 410.);
        for (name, hint) in hero.moves().iter().zip(SKILL_HELP[i]) {
            fits(name, 1., 130.);
            fits(hint, 1., 300.);
        }
    }
    fits("ROOMS  1-9  /  0 FOR 10", 1.5, 216.);
    for room in ROOMS {
        fits(room.title, 1., 116.);
        fits(room.hint, 1., 708.);
    }
    for gift in GIFTS {
        let (name, a, b, _) = gift.info();
        fits(name, 2., 218.);
        fits(name, 1., 106.);
        fits(a, 1., 218.);
        fits(b, 1., 218.);
    }
    for (kind, guide) in BESTIARY.into_iter().zip(GUIDEBOOK.iter()) {
        fits(kind.name(), 2., 190.);
        fits(guide.move_name, 1., 190.);
        fits(guide.counter, 1., 696.);
        fits(guide.variant, 1., 696.);
    }
}

#[test]
fn run_screens_draw_english_prompts_with_the_default_font() {
    let (mut g, mut s) = game();
    let mut ui = Ui::default();
    // Susuki emits one quad per visible glyph. Spaces advance the cursor.
    let mut expect = |g: &mut Run, prompts: &[&str]| {
        ui.clear([960., 540.]);
        g.ui(&mut ui, &UiInput::default());
        let text: String = ui
            .quads
            .iter()
            .filter(|q| q.uv[1..] == [0., 5., 7.])
            .map(|q| (b' ' + (q.uv[0] / susuki::ui::ADVANCE) as u8) as char)
            .collect();
        for prompt in prompts {
            assert!(
                text.contains(&prompt.replace(' ', "")),
                "{:?} missing {prompt}: {text}",
                g.state
            );
        }
    };
    assert_eq!(g.status(), "CHOOSE YOUR HERO");
    expect(
        &mut g,
        &["CHOOSE YOUR HERO", "BESTIARY", "START RUN", "ECHO LEGION"],
    );
    g.transition(Screen::Gallery);
    expect(
        &mut g,
        &["THE WEEPING GROVE", "BELL DANCER", "KNELL", "FINAL BOSS"],
    );
    g.begin(&mut s, art());
    expect(&mut g, &["THE FIRST WHISTLE", "KILLS", "GLOBE", "WAVE"]);
    g.tab = true;
    expect(&mut g, &["ECHOES", "No echoes yet.", "FULL HEAL"]);
    g.tab = false;
    g.pause = true;
    expect(&mut g, &["PAUSED", "RESUME", "RESTART RUN", "QUIT GAME"]);
    g.pause = false;
    g.transition(Screen::Offer);
    expect(&mut g, &["CHOOSE A SKILL", "NEXT"]);
    g.stage = 4;
    g.transition(Screen::Spring);
    g.f.position = WELL;
    expect(&mut g, &["HEALING FOUNTAIN", "G DRINK", "RESTORE FULL HP"]);
    g.transition(Screen::Blessing);
    expect(&mut g, &["FULL HEALTH"]);
    g.transition(Screen::Defeat);
    expect(&mut g, &["RUN OVER", "PLAY AGAIN", "CHOOSE HERO"]);
    g.stage = 9;
    g.transition(Screen::Victory);
    expect(
        &mut g,
        &["THE BELL FALLS SILENT", "You cleared all ten rooms."],
    );
    g.start_room = Some(road::MARSH);
    expect(&mut g, &["You cleared rooms 06 to 10 and defeated Knell."]);
    g.start_room = Some(road::KNELL);
    expect(&mut g, &["You defeated Knell in the High Belfry."]);
    g.environment = Environment::Archive;
    expect(&mut g, &["You defeated Knell in the Cathedral of Chains."]);
}

#[test]
fn roster_and_zone_are_closed_sets() {
    assert_eq!(ROSTER.len(), 10);
    for (i, &h) in ROSTER.iter().enumerate() {
        assert!(!matches!(h, Ghoul | WindDancer));
        assert!(!ROSTER[..i].contains(&h));
    }
    assert!(ROSTER.contains(&Saya) && ROSTER.contains(&Boran));
    assert_eq!(ROOMS.len(), 10);
    for (j, room) in ROOMS.iter().enumerate() {
        let mut kinds = Vec::new();
        for kind in room.waves.iter().flat_map(|w| w.iter()) {
            if !kinds.contains(kind) {
                kinds.push(*kind);
            }
        }
        assert!((2..=3).contains(&kinds.len()));
        assert!(room.count() <= SLOTS && room.elite.iter().all(|i| *i < room.count()));
        assert_eq!(kinds.contains(&Dancer), j == 4);
        assert_eq!(kinds.contains(&Bell), j == 9);
        if j < 4 {
            assert!(room.elite.is_empty() && room.life < 1. && room.attack < 1.);
        }
        if (5..9).contains(&j) {
            assert!(!room.elite.is_empty() && room.life > 1. && room.attack > 1.);
        }
    }
    for k in BESTIARY {
        assert!(ROOMS.iter().any(|r| r.waves.iter().any(|w| w.contains(&k))));
    }
}
#[test]
fn actual_ui_has_ten_clickable_portraits_and_cannot_switch_after_start() {
    let (mut g, mut scene) = game();
    for size in [[960., 540.], [800., 450.], [1280., 720.]] {
        let mut ui = Ui::default();
        for (i, &h) in ROSTER.iter().enumerate() {
            ui.clear(size);
            g.ui(&mut ui, &UiInput::default());
            let frames: Vec<_> = ui
                .quads
                .iter()
                .filter(|q| q.uv[2..] == [144., 168.])
                .collect();
            assert_eq!(frames.len(), 10);
            assert_eq!(frames[i].uv[0], h as u8 as f32 * 144.);
            let [x, y, w, b] = frames[i].rect;
            let p = [x + w * 0.5, y + b * 0.5];
            ui.clear(size);
            g.ui(
                &mut ui,
                &UiInput {
                    pointer: Some(p),
                    click: true,
                    ..Default::default()
                },
            );
            step(&mut g, &mut scene, Keys::default());
            assert_eq!(g.f.roster.hero(), h);
        }
    }
    for code in [10, 12] {
        let mut k = Keys::default();
        k.hero.choose = code;
        step(&mut g, &mut scene, k);
        assert_eq!(g.hero(), Boran);
    }
    let mut ui = Ui::default();
    ui.clear([960., 540.]);
    g.ui(
        &mut ui,
        &UiInput {
            accept: true,
            ..Default::default()
        },
    );
    let mut k = Keys::default();
    k.hero.choose = 8;
    k.hero.change = true;
    k.hero.selector = true;
    k.hero.reset = true;
    k.hero.spar = true;
    step(&mut g, &mut scene, k);
    assert_eq!(g.state, Screen::Fight);
    assert_eq!(g.f.roster.hero(), Boran);
    assert!(!g.f.roster.a.spar && !g.f.roster.picking);
    ui.clear([960., 540.]);
    g.ui(
        &mut ui,
        &UiInput {
            back: true,
            ..Default::default()
        },
    );
    assert!(g.pause);
    let t = g.elapsed;
    step(&mut g, &mut scene, Keys::default());
    assert_eq!(g.elapsed, t);
    ui.clear([960., 540.]);
    g.ui(
        &mut ui,
        &UiInput {
            back: true,
            ..Default::default()
        },
    );
    step(&mut g, &mut scene, Keys::default());
    assert!(!g.pause && g.elapsed > t);
}
#[test]
fn every_tenth_kill_carries_over_and_caps_at_max_health() {
    let (mut g, mut s) = game();
    g.begin(&mut s, art());
    g.monsters.clear();
    g.f.roster.a.hp = 70.;
    let hp = g.max_hp();
    for n in 1..=10 {
        let i = fake(&mut g, Ibis, g_point(n));
        g.damage_enemy(i, 1000., true);
        g.damage_enemy(i, 1000., true);
        assert_eq!(g.kills, n as u32);
        assert_eq!(g.orbs.len(), n / 10);
    }
    assert_eq!(g.drops, 1);
    assert_eq!(g.f.roster.a.hp, 70.);
    let p = g.orbs[0].p;
    g.f.position = p;
    for _ in 0..50 {
        g.collect_orbs(false);
    }
    assert_eq!(g.collected, 1);
    assert_eq!(g.f.roster.a.hp, 70. + hp * 0.1);
    g.f.roster.a.hp = hp - 1.;
    g.orbs.push(Orb { p: HOME, age: 0. });
    for _ in 0..175 {
        g.collect_orbs(true);
    }
    assert_eq!(g.f.roster.a.hp, hp);
    fn g_point(i: usize) -> V {
        add(HOME, [i as f32 * 10., 100.])
    }
}
#[test]
fn ten_rooms_drink_and_run_reset() {
    let (mut g, mut s) = game();
    g.begin(&mut s, art());
    let mut total = 0;
    for stage in 0..10 {
        assert_eq!(g.stage, stage);
        assert_eq!(g.state, Screen::Fight);
        assert!(g.monsters.iter().all(|m| m.alive()));
        total += g.room().count() as u32;
        for _ in 0..1600 {
            if g.state != Screen::Fight {
                break;
            }
            for i in 0..g.monsters.len() {
                g.damage_enemy(i, 5000., true);
            }
            tick_n(&mut g, &mut s, 1);
        }
        assert_eq!(g.state, Screen::Clear);
        assert_eq!(g.kills, total);
        assert_eq!(g.drops, total / 10);
        tick_n(&mut g, &mut s, 192);
        assert_eq!(g.collected, g.drops);
        if road::has_gate(stage) {
            assert_eq!(g.state, Screen::Clear);
            g.f.position = road::GATE;
            g.f.roster.a.p = g.f.position;
            tick_n(&mut g, &mut s, 1);
        }
        if stage == 4 {
            assert_eq!(g.state, Screen::Spring);
            g.f.roster.a.hp = 12.;
            g.f.position = add(WELL, [146., 0.]);
            g.act(Action::Drink, &mut s, art());
            assert_eq!(g.state, Screen::Spring);
            g.f.position = WELL;
            let mut k = Keys::default();
            k.hero.interact = true;
            step(&mut g, &mut s, k);
            assert_eq!(g.f.roster.a.hp, g.max_hp());
            assert_eq!(g.state, Screen::Blessing);
            tick_n(&mut g, &mut s, 108);
        }
        if stage == 9 {
            assert_eq!(g.state, Screen::Victory);
            break;
        }
        assert_eq!(g.state, Screen::Offer);
        assert_ne!(g.offers[0], g.offers[1]);
        assert_ne!(g.offers[0], g.offers[2]);
        assert_ne!(g.offers[2], g.offers[1]);
        let hp = g.f.roster.a.hp;
        let index = if stage == road::DANCER { 0 } else { 1 };
        let reward = g.offers[index];
        let before = g.build;
        g.act(Action::Take(index), &mut s, art());
        match reward {
            Reward::Echo(gift) => assert_eq!(g.build.stacks(gift), before.stacks(gift) + 1.),
            Reward::Rank(i) => assert_eq!(g.build.skills.rank[i], before.skills.rank[i] + 1),
            Reward::Special(i) => {
                assert_eq!(stage, road::DANCER);
                assert!(before.skills.rank[i] > 0);
                assert_eq!(g.build.skills.special, Some(i));
            }
        }
        assert_eq!(g.build.skills, g.f.roster.a.boons);
        assert!(g.f.roster.a.hp >= hp - 0.001);
    }
    assert!(g.build.skills.special.is_some());
    assert_eq!(
        g.build
            .echoes
            .iter()
            .chain(&g.build.skills.rank)
            .sum::<u8>()
            + 1,
        9
    );
    g.act(Action::Begin, &mut s, art());
    assert_eq!(g.stage, 0);
    assert_eq!(g.kills, 0);
    assert_eq!(g.build.echoes, [0; 8]);
    assert_eq!(g.build.skills, Boons::default());
    assert_eq!(g.f.roster.a.boons, Boons::default());
    assert_eq!(g.f.roster.a.hp, g.hero().hp());
    g.f.roster.a.hp = 0.;
    tick_n(&mut g, &mut s, 170);
    assert_eq!(g.state, Screen::Defeat);
    g.act(Action::Menu, &mut s, art());
    assert_eq!(g.state, Screen::Select);
}
#[test]
fn causeway_has_three_clear_crossings_and_solid_banks() {
    use road::*;
    let map = road::get(STITCH).unwrap();
    // The full ram body fits on all three bridges, even along both
    // edges of the main span. Walking sideways must stop at water.
    let r = Ram.radius() + 2.;
    for (x, n, s) in [
        (204., 260., 548.),
        (578., 330., 550.),
        (720., 196., 636.),
        (863., 307., 520.),
        (1225., 279., 550.),
    ] {
        let a = at(x, n);
        let b = at(x, s);
        assert!(map.free(a, r), "bridge entrance {x}, {n}");
        assert_eq!(map.trace(a, b, r), b, "{x}");
        assert_eq!(map.trace(b, a, r), a, "{x}");
    }
    let w = map.world();
    for (x, y) in [(420., 417.), (1010., 389.)] {
        let deep = at(x, y);
        assert!(!map.land(deep));
        assert!(w.depth(deep, RADIUS, HEIGHT) > 0.);
        assert_eq!(w.depth(deep, RADIUS, [2., 48.]), 0.);
        let bank = map.slide(HOME, deep, RADIUS);
        assert!(map.free(bank, RADIUS - 0.1));
        assert!(dist(bank, deep) > 100.);
    }
    for &(p, rad, _) in map.posts {
        assert!(w.depth(p, 1., [2., 48.]) >= rad);
    }
    for pos in [GATE, map.entry, TRAP[0], TRAP[1]] {
        assert!(map.free(pos, RADIUS));
        assert!(dist(at(plan(pos)[0], plan(pos)[1]), pos) < 0.001);
    }
    for player in [map.entry, at(1218., 385.), at(428., 223.), at(580., 602.)] {
        let mut group = Vec::new();
        for (i, &kind) in ROOMS[STITCH].waves[1].iter().enumerate() {
            let p = map.spawn(1, i, player, &group);
            assert!(map.free(p, r) && dist(p, player) > 245.);
            assert!(group.iter().all(|m| dist(m.p, p) > 163.));
            group.push(Actor::new(kind, p, kind.hp(), false, 0.));
        }
    }
}

#[test]
fn causeway_routes_carry_enemies_around_both_pools_and_back_to_the_gate() {
    use road::*;
    let map = road::get(STITCH).unwrap();
    for (from, to) in [
        (at(420., 227.), at(428., 558.)),
        (at(991., 226.), at(997., 567.)),
        (at(183., 408.), at(1247., 409.)),
        (at(1210., 394.), at(195., 396.)),
        (at(1235., 546.), GATE),
        (at(191., 535.), GATE),
        (at(383., 604.), GATE),
        (at(182., 227.), map.entry),
        (at(1209., 382.), map.entry),
    ] {
        for r in [RADIUS, Ram.radius() + 2.] {
            let mut p = from;
            for _ in 0..180 {
                if dist(p, to) < 46. {
                    break;
                }
                let target = map.waypoint(p, to, r);
                p = map.slide(p, limited(p, target, 15.), r);
                assert!(map.free(p, r - 0.1), "collision at {:?}", plan(p));
            }
            assert!(
                dist(p, to) < 46.,
                "{:?} to {:?} stuck at {:?} r={r}",
                plan(from),
                plan(to),
                plan(p)
            );
        }
    }
}

#[test]
fn all_heroes_can_walk_the_outer_bridges_and_leave_without_a_teleport() {
    use road::*;
    let map = road::get(STITCH).unwrap();
    let (mut g, mut scene) = game();
    g.stage = STITCH;
    for (i, h) in ROSTER.iter().enumerate() {
        g.roster_idx = i;
        // Walk from the landing to each outside crossing, beyond the
        // bounds of the old arena, and then north with normal movement.
        for (x, y) in [(206., 611.), (1225., 575.), (720., 540.)] {
            g.enter(&mut scene, art(), h.hp());
            g.monsters.clear();
            g.transition(Screen::Clear);
            for dest in [at(744., y), at(x, y), at(x, 232.), at(720., 232.), GATE] {
                for _ in 0..400 {
                    if dist(g.f.position, dest) < 4. || g.state == Screen::Offer {
                        break;
                    }
                    let k = Keys {
                        mv: towards(g.f.position, dest),
                        ..Default::default()
                    };
                    step(&mut g, &mut scene, k);
                    assert!(
                        map.free(g.f.position, RADIUS - 0.1),
                        "{} off map {:?}",
                        h.name(),
                        plan(g.f.position)
                    );
                }
                if dest == GATE {
                    assert_eq!(g.state, Screen::Offer, "{} on bridge {x}", h.name());
                } else {
                    assert!(
                        dist(g.f.position, dest) < 4.,
                        "{} stuck at {:?} on the way to {:?}",
                        h.name(),
                        plan(g.f.position),
                        plan(dest)
                    );
                }
            }
        }
    }
}

#[test]
fn playable_crimson_stitch_launch_and_real_map_controls_do_not_leak_into_the_run() {
    use road::*;
    let map = road::get(STITCH).unwrap();
    let (mut s, f) = start();
    let args = app::parse_with(
        DIRS,
        ["--scene", map.scene].into_iter().map(str::to_string),
        HELP,
    )
    .unwrap();
    let mut g = Run::new(&args, art(), &mut s, f).unwrap();
    assert!(!g.scripted);
    assert_eq!(g.hero(), Varek);
    assert_eq!(g.state, Screen::Landing);
    assert_eq!(g.f.position, map.entry);
    let mut ui = Ui::default();
    ui.clear([960., 540.]);
    tick_n(&mut g, &mut s, 12 * 120);
    assert!(g.monsters.is_empty() && g.overview && g.elapsed == 0.);
    g.ui(
        &mut ui,
        &UiInput {
            accept: true,
            ..Default::default()
        },
    );
    step(&mut g, &mut s, Keys::default());
    assert_eq!(
        (g.stage, g.state, g.kills, g.wave),
        (STITCH, Screen::Fight, 0, 1)
    );
    assert_eq!(g.f.position, map.entry);
    assert_eq!(g.monsters.len(), 3);
    assert!(g
        .monsters
        .iter()
        .all(|m| map.free(m.p, m.kind.radius() + 2.)));
    for _ in 0..36 {
        step(&mut g, &mut s, Keys::default());
    }
    let follow = g.zoom;
    let toggle = UiInput {
        toggle_follow: true,
        ..Default::default()
    };
    for expected in [true, false, true] {
        ui.clear([960., 540.]);
        g.ui(&mut ui, &toggle);
        step(&mut g, &mut s, Keys::default());
        assert_eq!(g.overview, expected);
        assert_eq!(g.center == HOME, expected);
        assert_eq!(g.zoom < follow, expected);
    }
    g.act(Action::Menu, &mut s, art());
    assert!(!g.overview);
    g.roster_idx = 1;
    g.act(Action::Begin, &mut s, art());
    assert_eq!((g.hero(), g.stage), (Scorch, STITCH));
    assert_ne!(g.center, HOME);
    g.offer();
    g.act(Action::Take(0), &mut s, art());
    assert_eq!(g.stage, 2);
    assert_eq!(g.f.world.depth(at(420., 417.), RADIUS, HEIGHT), 0.);
    ui.clear([960., 540.]);
    g.ui(&mut ui, &toggle);
    assert!(g.overview);
    for stage in MARSH..=KNELL {
        g.stage = stage;
        g.enter(&mut s, art(), g.hero().hp());
        assert!(!g.overview);
        ui.clear([960., 540.]);
        g.ui(&mut ui, &toggle);
        assert!(g.overview);
    }
}

#[test]
fn causeway_opening_and_column_stop_the_charge_at_its_warning_tip() {
    use road::*;
    let map = road::get(STITCH).unwrap();
    let (mut g, mut s) = game();
    g.stage = STITCH;
    g.enter(&mut s, art(), g.hero().hp());
    let mut strand = false;
    for _ in 0..(4. / STEP) as usize {
        tick_n(&mut g, &mut s, 1);
        if g.danger
            .iter()
            .any(|d| matches!(d.what,Hazard::Thread{a,b,..} if [a,b]==TRAP))
        {
            strand = true;
        }
        if g.monsters[1].stagger > 1. {
            break;
        }
    }
    assert!(strand && g.danger.is_empty());
    assert!(g.monsters[1].stagger > 1.);
    assert_eq!(g.f.roster.a.hp, g.max_hp());
    g.reset_world();
    let start = at(720., 299.);
    let end = at(382., 299.);
    g.f.position = end;
    g.f.roster.a.p = end;
    let id = fake(&mut g, Ram, start);
    g.bind_targets();
    g.advance_actors();
    let warning = g.monsters[id]
        .cast
        .expect("ram should aim across the pillar");
    let r = Ram.radius() + 2.;
    assert!(map.column(warning.to, r));
    assert!(dist(warning.to, end) > 100.);
    for _ in 0..(2. / STEP) as usize {
        g.advance_actors();
        if g.monsters[id].stagger > 0. {
            break;
        }
    }
    let m = &g.monsters[id];
    assert!(dist(m.p, warning.to) < 0.1 && m.stagger > 1.);
    assert_eq!(g.f.roster.a.hp, g.max_hp());
}

#[test]
fn floor_and_contact_geometries_agree() {
    let (a, b) = (add(HOME, [-80., -52.]), add(HOME, [80., 52.]));
    let c = Cast::new(Seal, a, b, 2.2, false);
    assert!(cuts_gold(c, HOME));
    assert!(!cuts_gold(c, add(HOME, [0., 140.])));
    assert!(!cuts_gold(Cast::new(Seal, a, a, 2.2, false), a));
    assert!(!cuts_gold(c, a));
    for (p, q) in lanes(c) {
        assert!((near_segment(p, q, HOME) - 55.).abs() < 0.01);
    }
    let cross = cross_clap(c);
    assert!(dot(towards(a, b), towards(cross.from, cross.to)).abs() < 0.001);
    assert!(near_segment(cross.from, cross.to, HOME) < 0.01);
}
#[test]
fn movement_traps_counter_each_other() {
    let (mut g, mut s) = game();
    g.begin(&mut s, art());
    g.monsters.clear();
    g.f.position = add(HOME, [155., 0.]);
    let ram = fake(&mut g, Ram, add(HOME, [-102., 0.]));
    let spider = fake(&mut g, Spider, add(HOME, [0., 140.]));
    let a = add(HOME, [0., -100.]);
    let b = add(HOME, [0., 100.]);
    g.danger.push(Danger {
        owner: spider,
        what: Hazard::Thread {
            a,
            b,
            ttl: 2.4,
            again: true,
        },
    });
    g.bind_targets();
    assert!(g.f.roster.a.foes[SLOTS + 2 * spider].structure);
    let p = g.monsters[ram].p;
    g.monsters[ram].finish(Cast::new(Charge, p, g.f.position, 0.8, false), 0.);
    for _ in 0..15 {
        g.advance_actors();
    }
    assert!(g.monsters[ram].stagger > 1.);
    assert!(g.danger.is_empty());
    g.danger.push(Danger {
        owner: spider,
        what: Hazard::Thread {
            a,
            b,
            ttl: 1.,
            again: true,
        },
    });
    g.danger.push(Danger {
        owner: ram,
        what: Hazard::Wave {
            p: HOME,
            r: WAVE_START,
            speed: 303.,
            wait: 0.,
            again: false,
            spent: false,
            bell: false,
        },
    });
    g.advance_dangers();
    assert_eq!(g.danger.len(), 1);
    g.bind_targets();
    assert_eq!(g.f.roster.a.foes[SLOTS + 2 * spider].p, ABSENT);
}
#[test]
fn bosses_telegraph_from_fixed_positions_and_a_real_seal_breaks_the_chain() {
    let (mut g, mut s) = game();
    g.stage = 9;
    g.enter(&mut s, art(), 200.);
    g.monsters[0].spawn = 0.;
    g.monsters[0].delay = 0.;
    g.monsters[0].attacks = 1;
    let lk = g.monsters[0].link;
    let a = add(lk, [-110., 0.]);
    let b = add(lk, [110., 0.]);
    g.f.position = a;
    g.advance_actors();
    let c = g.monsters[0].cast.unwrap();
    assert_eq!(c.act, Seal);
    assert_eq!(c.from, a);
    g.f.position = b;
    for _ in 0..145 {
        g.advance_actors();
    }
    assert_eq!(g.monsters[0].cast.unwrap().to, b);
    g.f.position = add(b, [0., 127.]);
    for _ in 0..121 {
        g.advance_actors();
    }
    assert!(g.monsters[0].broken && g.monsters[0].stagger > 2.1);
    assert!(g.danger.is_empty());
    g.damage_enemy(0, 430., true);
    assert!(g.monsters[0].phase2 && !g.monsters[0].broken);
    for _ in 0..30 {
        g.next_wave();
    }
    assert_eq!(g.monsters.len(), 3);
    assert_eq!(g.monsters[2].kind, Moth);
    g.stage = 4;
    g.enter(&mut s, art(), 200.);
    g.monsters[0].spawn = 0.;
    g.damage_enemy(0, 181., true);
    for _ in 0..135 {
        g.advance_actors();
    }
    let clap = g.monsters[0].cast.unwrap();
    assert_eq!(clap.act, Clap);
    for _ in 0..110 {
        g.advance_actors();
    }
    assert!(g.monsters[0].cast.unwrap().second);
}
#[test]
fn native_attacks_from_every_kit_reach_the_enemy_slots() {
    let (mut g, mut s) = game();
    let mut misses = Vec::new();
    for (i, &hero) in ROSTER.iter().enumerate() {
        g.roster_idx = i;
        g.begin(&mut s, art());
        g.monsters.clear();
        // Keep three unavailable slots so a hit requires the general path.
        for _ in 0..3 {
            fake(&mut g, Ibis, HOME);
        }
        for m in &mut g.monsters {
            m.hp = 0.;
            m.spent = true;
        }
        let p = add(g.f.position, [0., -68.]);
        let id = fake(&mut g, Maul, p);
        g.monsters[id].stagger = 8.;
        g.bind_targets();
        for j in 0..181 {
            g.f.combat.target = Some(id);
            g.f.combat.aim = Some([0., -1.]);
            g.f.combat.skills.ground = Some(p);
            let mut k = Keys {
                primary: j % 11 == 1,
                ..Default::default()
            };
            k.hero.attack_held = j > 0;
            step(&mut g, &mut s, k);
            if g.monsters[id].hp < g.monsters[id].cap {
                break;
            }
        }
        let m = &g.monsters[id];
        println!(
            "{} {:0.1} inflicted on slot {}",
            hero.name(),
            m.cap - m.hp,
            id
        );
        if m.hp >= m.cap {
            misses.push(hero.name());
        }
    }
    assert!(misses.is_empty(), "Missed with {misses:?}");
}
#[test]
fn simulated_run_uses_the_same_hero_and_enemy_ticks_as_a_real_run() {
    let (mut g, mut s) = game();
    g.bench = "echo-run".into();
    g.scripted = true;
    g.roster_idx = 1;
    g.begin(&mut s, art());
    let mut previous = 0;
    for _ in 0..(60 * 470) {
        g.auto(&mut s, art(), 0., 1. / 60.);
        assert!(g.f.roster.a.hp >= 0. && g.f.position.iter().all(|n| n.is_finite()));
        if previous != g.stage {
            println!("{}", g.stats());
            previous = g.stage;
        }
        if matches!(g.state, Screen::Victory | Screen::Defeat) {
            break;
        }
    }
    println!("{}", g.stats());
    assert_eq!(g.state, Screen::Victory);
    assert!(g.kills >= ROOMS.iter().map(|r| r.count() as u32).sum());
    assert_eq!(g.kills / 10, g.collected);
}

// Slower coverage. In contrast with the short gate above this plays the
// complete run for all ten heroes, with independent builds and skill times.
#[test]
#[ignore = "full combat soak"]
fn roster_soak() {
    let (mut g, mut s) = game();
    g.bench = "echo-run".into();
    g.scripted = true;
    for (i, &hero) in ROSTER.iter().enumerate() {
        g.roster_idx = i;
        g.autosteps = 0;
        g.begin(&mut s, art());
        let mut ui = Ui::default();
        for n in 0..60 * 470 {
            let mut k = g.pilot();
            if g.state == Screen::Fight && g.monsters.iter().any(Actor::targetable) {
                k.secondary = n % 673 == 280;
                k.hero.dash = n % 422 == 77 && k.mv != O;
                k.hero.space_held = n % 313 < 46;
                k.hero.jump |= n % 313 == 1;
                k.hero.guard_held = n % 249 >= 90 && n % 249 < 111;
                if hero == Bekonto && n % 220 == 0 {
                    k.hero.number = (1 + (n / 220) % 3) as u8;
                }
                if let Some(slot) = g.f.combat.target {
                    if let Some(m) = g.monsters.get(slot) {
                        ui.clear([960., 540.]);
                        ui.view.center = app::whole(g.center);
                        ui.zoom = g.zoom;
                        (ui.view.squash, ui.view.rise) = app::tilted(TILT);
                        let q = ui.over(m.p, 42. / susuki::scene::SLICE_THICK);
                        g.pointer = Some(q);
                        if k.primary {
                            k.hero.click_at = Some(q);
                        }
                    }
                }
            }
            step(&mut g, &mut s, k);
            if n % 60 == 0 {
                ui.clear([960., 540.]);
                g.ui(&mut ui, &UiInput::default());
                assert!(s
                    .objects
                    .iter()
                    .all(|obj| obj.scale.is_finite() && obj.pos[0].is_finite()));
                assert!(g.monsters.len() <= SLOTS);
                assert!(g.monsters.iter().all(|m| m.p[0].is_finite() && m.hp >= 0.));
                if let Some(map) = road::get(g.stage) {
                    assert!(
                        map.free(g.f.position, RADIUS - 0.1),
                        "{} off map at {:?}",
                        hero.name(),
                        g.f.position
                    );
                    for m in g.monsters.iter().filter(|m| m.alive()) {
                        assert!(
                            map.free(m.p, m.kind.radius() - 0.1),
                            "{} at {:?}",
                            m.kind.name(),
                            m.p
                        );
                    }
                } else {
                    assert!(
                        g.f.position == safe(g.f.position, -10.),
                        "{} {:?}",
                        hero.name(),
                        g.f.position
                    );
                }
            }
            if matches!(g.state, Screen::Victory | Screen::Defeat) {
                break;
            }
        }
        println!("SOAK   {}", g.stats());
        assert!(
            matches!(g.state, Screen::Victory | Screen::Defeat),
            "No natural ending. {}",
            g.stats()
        );
    }
}

#[test]
fn scaled_screen_pixels_and_held_info_overlay_follow_the_game_camera() {
    let (mut g, mut s) = game();
    let mut ui = Ui::default();
    let clear =
        |ui: &mut Ui| ui.clear_screen([1600., 900.], 1600. / 960., [0., 0., 1600., 900.], 2.);
    clear(&mut ui);
    // Open the field guide on a 1600x900 window with an 800x450 arena.
    g.ui(
        &mut ui,
        &UiInput {
            pointer: Some([200., 487.]),
            click: true,
            ..Default::default()
        },
    );
    assert_eq!(g.state, Screen::Gallery);
    assert!((g.size[0] - 800.).abs() < 0.01);
    let mut k = Keys::default();
    k.hero.choose = 8;
    step(&mut g, &mut s, k);
    assert_eq!(g.choice, 7);
    clear(&mut ui);
    g.ui(
        &mut ui,
        &UiInput {
            back: true,
            ..Default::default()
        },
    );
    step(&mut g, &mut s, Keys::default());
    assert_eq!(g.state, Screen::Select);
    clear(&mut ui);
    g.ui(
        &mut ui,
        &UiInput {
            pointer: Some([720., 471.]),
            click: true,
            ..Default::default()
        },
    );
    step(&mut g, &mut s, Keys::default());
    assert_eq!(g.state, Screen::Fight);
    for _ in 0..50 {
        step(&mut g, &mut s, Keys::default());
    }
    clear(&mut ui);
    ui.view.center = app::whole(g.center);
    ui.view.angle = g.f.angle;
    (ui.view.squash, ui.view.rise) = app::tilted(TILT);
    let z = ui.zoom;
    ui.zoom *= g.zoom;
    let enemy = &g.monsters[1];
    let p = ui.over(
        enemy.p,
        (enemy.kind.height() * 0.48) / susuki::scene::SLICE_THICK,
    );
    ui.zoom = z;
    g.ui(
        &mut ui,
        &UiInput {
            pointer: Some(p),
            moved: true,
            ..Default::default()
        },
    );
    step(&mut g, &mut s, Keys::default());
    assert_eq!(g.f.combat.target, Some(1));
    let before = g.elapsed;
    let mut tab = Keys::default();
    tab.hero.tab_held = true;
    for _ in 0..20 {
        step(&mut g, &mut s, tab);
    }
    assert_eq!(g.elapsed, before);
    step(&mut g, &mut s, Keys::default());
    assert!(g.elapsed > before);
}
#[test]
fn both_types_of_hero_throw_hit_a_second_monster_once() {
    let (mut g, mut s) = game();
    for (group, hero, damage) in [
        (Group::PrimalThrow, Boran, 16.),
        (Group::Bicycle, Saya, 40.),
    ] {
        g.roster_idx = ROSTER.iter().position(|&k| k == hero).unwrap();
        g.begin(&mut s, art());
        g.monsters.clear();
        let a = fake(&mut g, Ram, add(HOME, [0., -50.]));
        let b = fake(&mut g, Maul, add(HOME, [0., -200.]));
        g.monsters[b].stagger = 4.;
        g.bind_targets();
        g.f.roster
            .a
            .dealt
            .add(12., Strike::blow([0., -1.], 3, 0., 1800.).once(group));
        g.resolve_contacts();
        for _ in 0..86 {
            g.advance_actors();
        }
        assert_eq!(g.monsters[b].hp, Maul.hp() - damage);
        assert!(g.monsters[a].hp < Ram.hp() - 12.);
        assert_eq!(g.f.roster.a.foes[a].z, 0.);
        assert_eq!(g.monsters[a].fly, 0.);
    }
}
#[test]
fn healer_reserves_a_single_attempt_and_moth_interrupts_both_threads() {
    let (mut g, mut s) = game();
    g.begin(&mut s, art());
    g.monsters.clear();
    let dead = fake(&mut g, Maul, HOME);
    let dead2 = fake(&mut g, Moth, add(HOME, [90., 0.]));
    let keeper = fake(&mut g, Keeper, add(HOME, [73., 0.]));
    let flyer = fake(&mut g, Moth, add(HOME, [80., 0.]));
    g.damage_enemy(dead, 400., false);
    g.damage_enemy(dead2, 400., false);
    g.monsters[keeper].elite = true;
    g.monsters[flyer].stagger = 8.;
    g.advance_actors();
    assert_eq!(g.monsters[keeper].reviving.iter().flatten().count(), 2);
    assert!(g.monsters[dead].spent && g.monsters[dead2].spent);
    let m = &mut g.monsters[flyer];
    m.stagger = 0.;
    m.begin(Cast::new(Dive, m.p, m.p, STEP, false));
    g.advance_actors();
    assert!(g.monsters[keeper].cast.is_none());
    assert!(g.monsters[keeper].stagger > 1.);
    for _ in 0..370 {
        g.advance_actors();
    }
    assert!(!g.monsters[dead].alive() && !g.monsters[dead2].alive());
}
#[test]
fn healer_returns_an_ordinary_monster_at_thirty_five_percent_only_once() {
    let (mut g, mut s) = game();
    g.begin(&mut s, art());
    g.monsters.clear();
    let victim = fake(&mut g, Ram, HOME);
    let healer = fake(&mut g, Keeper, add(HOME, [99., 0.]));
    g.damage_enemy(victim, 400., false);
    for _ in 0..290 {
        g.advance_actors();
    }
    assert_eq!(g.monsters[victim].hp, (Ram.hp() * 0.35).ceil());
    assert!(g.monsters[victim].spent);
    g.monsters[victim].spawn = 0.;
    g.damage_enemy(victim, 400., false);
    for _ in 0..615 {
        g.advance_actors();
    }
    assert!(g.monsters[healer].alive() && !g.monsters[victim].alive());
}
#[test]
fn direct_hits_can_remove_one_real_needle_before_a_ram_arrives() {
    let (mut g, mut s) = game();
    g.roster_idx = 1;
    g.begin(&mut s, art());
    g.monsters.clear();
    let i = fake(&mut g, Spider, add(HOME, [240., 0.]));
    g.monsters[i].stagger = 8.;
    let a = add(g.f.position, [0., -155.]);
    let b = add(a, [128., 0.]);
    g.danger.push(Danger {
        owner: i,
        what: Hazard::Thread {
            a,
            b,
            ttl: 2.4,
            again: false,
        },
    });
    g.bind_targets();
    let mut ui = Ui::default();
    ui.clear(g.size);
    ui.view.center = app::whole(g.center);
    (ui.view.squash, ui.view.rise) = app::tilted(TILT);
    ui.zoom = g.zoom;
    g.point(ui.over(a, 14. / susuki::scene::SLICE_THICK), false);
    assert_eq!(g.f.combat.target, Some(SLOTS));
    for n in 0..92 {
        let mut k = Keys::default();
        k.primary = n % 11 == 1;
        k.hero.attack_held = n > 0;
        step(&mut g, &mut s, k);
        if g.danger.is_empty() {
            break;
        }
    }
    assert!(g.danger.is_empty());
    assert_eq!(g.monsters[i].hp, Spider.hp());
}
