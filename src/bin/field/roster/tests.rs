use super::super::tests::{art, start};
use super::*;
#[path = "rig_tests.rs"]
mod rig_tests;
#[path = "tempo_tests.rs"]
mod tempo_tests;
fn practice(hero: Hero) -> (Scene, Field) {
    let (mut s, mut f) = start();
    f.select(&mut s, art(), hero, true);
    (s, f)
}
#[test]
fn complete_stacked_kits() {
    let mut passing = vec![];
    for h in [Abaraku, Colossus, Bekonto, StarBoy, Elder, Saya, Varek, Ghoul] {
        let (mut s, mut f) = practice(h);
        while !f.done() {
            f.auto(&mut s, art(), 0., 1. / 60.);
            let a = &f.roster.a;
            if h == Elder {
                if f.frames == 691 {
                    assert_eq!(f.roster.grove.held_target(), Some(1));
                }
                if f.frames == 1175 {
                    assert!(f.roster.grove.recast(E));
                    assert_eq!(f.roster.grove.held_target(), None);
                }
            }
            assert!(
                a.z >= 0. && a.p.iter().all(|x| x.is_finite()) && a.free(a.p, RADIUS),
                "{h:?} {} {:?} height {}",
                f.frames,
                a.p,
                a.z
            );
            assert!(s
                .objects
                .iter()
                .all(|o| o.pos.iter().all(|x| x.is_finite()) && o.def < art().defs.len()));
        }
        if h == Elder {
            assert_eq!(f.roster.grove.spears, 9);
            assert_eq!(
                f.roster.grove.dives, 3,
                "catch, leaf dive and unclaimed vine"
            );
        }
        if f.roster_report(false) {
            passing.push(h)
        }
    }
    assert_eq!(
        passing,
        [Abaraku, Colossus, Bekonto, StarBoy, Elder, Saya, Varek, Ghoul]
    )
}
fn press(i: usize) -> Keys {
    let mut k = Keys::default();
    match i {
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
fn repeat(s: &mut Scene, f: &mut Field, mut k: Keys, ticks: usize) {
    let mut hold = Keys::default();
    hold.hero.attack_held = k.hero.attack_held;
    hold.hero.guard_held = k.hero.guard_held;
    hold.hero.space_held = k.hero.space_held;
    hold.mv = k.mv;
    for _ in 0..ticks {
        f.update(s, art(), &k, 0., STEP);
        k = hold
    }
}
fn idle(s: &mut Scene, f: &mut Field, n: usize) {
    repeat(s, f, Keys::default(), n)
}
fn close(a: f32, b: f32) {
    assert!((a - b).abs() < 0.02, "{a} != {b}")
}
#[test]
fn varek_training_plays_both_bell_hits_from_a_single_press() {
    let (mut scene, mut f) = practice(Varek);
    f.combat.target = Some(1);
    repeat(&mut scene, &mut f, press(R), 63);
    assert_eq!(f.roster.a.uses[R], 1);
    assert_eq!(f.roster.a.foes[1].damage, 20.);
    repeat(&mut scene, &mut f, press(R), 144);
    assert_eq!(f.roster.a.foes[1].damage, 75.);
    assert_eq!(f.roster.a.uses[R], 1);
    assert_eq!(f.roster.a.total[R], varek::BELL_CD);
    assert!(!f.roster.a.ready(R));
}

#[test]
fn varek_training_accepts_one_vault_per_jump() {
    let (mut scene, mut f) = practice(Varek);
    assert_eq!(f.roster.a.hp, 240.);
    let mut jump = press(JUMP);
    jump.hero.space_held = true;
    repeat(&mut scene, &mut f, jump, 25);
    assert!(f.roster.a.z > 30.);
    assert_eq!(f.roster.a.uses[JUMP], 1);
    idle(&mut scene, &mut f, 1);
    repeat(&mut scene, &mut f, press(JUMP), 24);
    assert_eq!(f.roster.a.uses[JUMP], 2);
    assert!(f.roster.a.jump_used && f.roster.varek.air_ready());
    repeat(&mut scene, &mut f, press(JUMP), 4);
    assert_eq!(f.roster.a.uses[JUMP], 2);
    idle(&mut scene, &mut f, 160);
    assert!(f.roster.a.z > 0. && f.roster.a.jump_used);
    idle(&mut scene, &mut f, 48);
    assert!(!f.roster.a.jump_used);
    assert_eq!(f.roster.a.z, 0.);
    f.combat.target = Some(1);
    repeat(&mut scene, &mut f, press(Q), 58);
    assert_eq!(f.roster.a.foes[1].damage, 40.);
    repeat(&mut scene, &mut f, press(Q), 132);
    assert_eq!(f.roster.a.uses[Q], 1);
    assert!(!f.roster.a.ready(Q));
    idle(&mut scene, &mut f, 600);
    assert!(f.roster.a.ready(Q));
}

#[test]
fn varek_training_whipnado_spares_distant_dummy_and_can_dash_out() {
    let (mut scene, mut f) = practice(Varek);
    let p = f.roster.a.p;
    f.combat.target = Some(1);
    f.roster.a.foes[1].p = add(p, [320., 0.]);
    f.roster.a.foes[0].p = add(p, [0., 180.]);
    repeat(&mut scene, &mut f, press(B), 68);
    let first_hit = f.roster.a.foes[0].damage;
    assert_eq!(first_hit, 11.);
    assert_eq!(f.roster.a.foes[1].damage, 0.);
    close(dist(f.roster.a.foes[1].p, p), 320.);
    let mut keys = press(SHIFT);
    keys.mv = [-1., 0.];
    repeat(&mut scene, &mut f, keys, 34);
    assert_eq!(f.roster.a.foes[0].damage, first_hit);
    assert_eq!(f.roster.a.uses[SHIFT], 1);
    assert_eq!(f.roster.a.charges[SHIFT], Some(1));
    assert!(f.roster.a.p[0] < p[0] - 100.);
}

#[test]
fn varek_release_edge_has_a_single_half_open_input_window() {
    for (tick, cut) in [(43, false), (44, true), (79, true), (80, false)] {
        let (mut scene, mut f) = practice(Varek);
        f.combat.target = Some(1);
        repeat(&mut scene, &mut f, press(E), tick);
        assert_eq!(f.roster.varek.followup(&f.roster.a, L), cut);
        repeat(&mut scene, &mut f, press(L), 1);
        assert_eq!(f.roster.varek.water.unwrap().cut, cut);
    }
}
#[test]
fn star_boy_rebounds_through_one_target_hovers_and_releases_at_full_power() {
    for held in [false, true] {
        let (mut s, mut f) = practice(StarBoy);
        f.combat.target = Some(1);
        repeat(&mut s, &mut f, press(Q), 31);
        let mut k = Keys::default();
        k.hero.guard_held = held;
        k.skills[2] = held;
        repeat(&mut s, &mut f, k, 62);
        let apex = f.roster.height();
        assert!(apex > 105. && apex < 125., "apex {apex}");
        repeat(&mut s, &mut f, k, 300);
        let a = &f.roster.a;
        assert_eq!(a.foes[1].hit_count, 1);
        close(a.foes[1].damage, 25.);
        if held {
            assert!(a.z > 75. && a.z < apex);
            close(a.vz, -12.5);
            idle(&mut s, &mut f, 112);
            assert_eq!(f.roster.light.cannon_level, 4);
            close(f.roster.a.foes[1].damage, 85.);
            assert_eq!(f.roster.a.uses[B], 1);
        }
        close(f.roster.height(), 0.);
    }
}
#[test]
fn star_boy_flicker_has_two_charges_and_refills_one_every_four_and_a_half_seconds() {
    const REFILL_TICKS: usize = 540; // 4.5 seconds at 120 Hz
    let (mut s, mut f) = practice(StarBoy);
    idle(&mut s, &mut f, 1);
    assert_eq!(f.roster.a.charges[SHIFT], Some(2));
    repeat(&mut s, &mut f, press(SHIFT), 40);
    assert_eq!(f.roster.a.charges[SHIFT], Some(1));
    repeat(&mut s, &mut f, press(SHIFT), 40);
    assert_eq!(f.roster.a.charges[SHIFT], Some(0));
    repeat(&mut s, &mut f, press(SHIFT), REFILL_TICKS - 80 - 2);
    assert_eq!(f.roster.a.uses[SHIFT], 2);
    assert_eq!(f.roster.a.charges[SHIFT], Some(0));
    idle(&mut s, &mut f, 6);
    assert_eq!(f.roster.a.charges[SHIFT], Some(1));
    idle(&mut s, &mut f, REFILL_TICKS - 6);
    assert_eq!(f.roster.a.charges[SHIFT], Some(1));
    idle(&mut s, &mut f, 6);
    assert_eq!(f.roster.a.charges[SHIFT], Some(2));
}
#[test]
fn star_boy_transfer_keeps_charge_and_all_ten_photons() {
    let (mut s, mut f) = practice(StarBoy);
    f.combat.target = Some(1);
    let mut k = press(E);
    k.hero.guard_held = true;
    k.skills[2] = true;
    repeat(&mut s, &mut f, k, 61);
    let mut k = press(SHIFT);
    k.hero.guard_held = true;
    repeat(&mut s, &mut f, k, 245);
    close(dist(f.position, HOME), dist(HOME, TARGETS[1]) - 25.);
    assert_eq!(f.roster.a.charges[SHIFT], Some(1));
    assert_eq!(f.roster.light.orbs, 10);
    close(f.roster.a.foes[1].damage, 50.);
    idle(&mut s, &mut f, 77);
    assert_eq!(f.roster.light.cannon_level, 4);
    close(f.roster.a.foes[1].damage, 110.);
}
#[test]
fn star_boy_volley_cancels_the_cannon_until_a_new_press() {
    let (mut s, mut f) = practice(StarBoy);
    f.combat.target = Some(1);
    let mut k = press(B);
    k.hero.guard_held = true;
    repeat(&mut s, &mut f, k, 47);
    let mut k = press(C);
    k.hero.guard_held = true;
    repeat(&mut s, &mut f, k, 202);
    idle(&mut s, &mut f, 100);
    close(f.roster.a.foes[1].damage, 35.);
    assert_eq!(f.roster.a.uses[B], 0);
    repeat(&mut s, &mut f, press(B), 100);
    close(f.roster.a.foes[1].damage, 35. + 25.);
}
#[test]
fn divine_punishment_lands_each_hit_once_and_returns_to_ground() {
    let (mut s, mut f) = practice(StarBoy);
    f.combat.target = Some(1);
    repeat(&mut s, &mut f, press(R), 360);
    assert_eq!(f.combat.hits, [0, 4]);
    close(f.roster.a.foes[1].damage, 90.);
    close(f.roster.height(), 0.);
    assert!(!f.roster.a.immune);
}
#[test]
fn colossus_leap_and_skyfall_lock_the_ground_at_click_time() {
    let (mut s, mut f) = practice(Colossus);
    f.combat.target = Some(1);
    let mut k = press(JUMP);
    k.hero.space_held = true;
    repeat(&mut s, &mut f, k, 114);
    close(f.roster.height(), 0.);
    idle(&mut s, &mut f, 98);
    assert!(
        (219. ..221.).contains(&f.roster.ice.peak),
        "{}",
        f.roster.ice.peak
    );
    let dest = add(TARGETS[1], [51., -20.]);
    f.combat.target = None;
    f.combat.skills.ground = Some(dest);
    repeat(&mut s, &mut f, press(L), 1);
    f.combat.skills.ground = Some(TARGETS[0]);
    idle(&mut s, &mut f, 104);
    assert_eq!(f.roster.ice.landings, 1);
    close(dist(f.position, dest), 0.);
    close(f.roster.a.foes[1].damage, 43.7);
    assert_eq!(f.combat.hits, [0, 1]);
    close(f.roster.height(), 0.);
    assert!(f.roster.a.cd[JUMP] > 5.);
}
#[test]
fn colossus_ice_block_can_be_punched_towards_a_target() {
    let (mut s, mut f) = practice(Colossus);
    f.combat.target = Some(1);
    repeat(&mut s, &mut f, press(Q), 181);
    assert_eq!(f.combat.hits, [0, 0]);
    repeat(&mut s, &mut f, press(L), 174);
    assert_eq!(f.roster.ice.launched, 1);
    close(f.roster.a.foes[1].damage, 36.);
    assert_eq!(f.combat.hits, [0, 1]);
}
#[test]
fn colossus_shoulder_and_roll_hit_only_once_per_traversal() {
    for (i, dmg) in [(B, 38.), (SHIFT, 34.)] {
        let (mut s, mut f) = practice(Colossus);
        f.combat.target = Some(1);
        repeat(&mut s, &mut f, press(i), 214);
        close(f.roster.a.foes[1].damage, dmg);
        assert_eq!(f.combat.hits, [0, 1]);
    }
}
#[test]
fn sand_rain_locks_six_paths_and_holds_the_caster_until_release() {
    let (mut s, mut f) = practice(Kumbaba);
    f.combat.target = Some(1);
    repeat(&mut s, &mut f, press(JUMP), 30);
    let z = f.ward.height;
    repeat(&mut s, &mut f, press(L), 1);
    f.combat.target = Some(0);
    let k = Keys {
        mv: [1., 0.],
        ..Default::default()
    };
    repeat(&mut s, &mut f, k, 66);
    close(f.ward.height, z);
    close(dist(HOME, f.position), 0.);
    idle(&mut s, &mut f, 208);
    close(f.ward.height, 0.);
    assert_eq!(f.combat.hits, [0, 6]);
    close(f.roster.a.foes[1].damage, 36.);
}
#[test]
fn kumbaba_prefers_a_nearer_opponent_behind_him() {
    let (mut s, mut f) = practice(Kumbaba);
    f.position = add(TARGETS[0], [84., 0.]);
    f.combat.target = Some(1);
    repeat(&mut s, &mut f, press(R), 216);
    assert_eq!(f.combat.hits, [5, 0]);
    close(f.roster.a.foes[0].damage, 62.1);
    assert!(f.roster.a.foes[0].stun > 0.);
    idle(&mut s, &mut f, 72);
    assert!(f.position[0] < TARGETS[0][0]);
}
#[test]
fn inferno_fist_pierces_both_fighters_once() {
    let (mut s, mut f) = practice(Scorch);
    f.position = add(TARGETS[0], [-80., 0.]);
    f.combat.target = Some(1);
    repeat(&mut s, &mut f, press(R), 420);
    assert_eq!(f.combat.hits, [1, 1]);
    for t in &f.roster.a.foes {
        close(t.damage, 80. + 3. * crate::fire::BURN_DAMAGE);
    }
}

fn wall(f: &mut Field) {
    use susuki::{assets::Solid, collide::Collider};
    let mut list = f.roster.a.walls.colliders.clone();
    list.push(Collider::new(
        Solid::Box([12., 180.]),
        add(HOME, [105., 0.]),
        0.,
        1.,
        [0., 200.],
        77,
    ));
    f.roster.a.walls = World::new(list)
}
#[test]
fn star_boy_lightpath_uses_one_reflection_on_cover() {
    let (mut s, mut f) = practice(StarBoy);
    wall(&mut f);
    f.combat.skills.ground = Some(add(HOME, [350., 0.]));
    repeat(&mut s, &mut f, press(Q), 126);
    let dx = f.position[0] - HOME[0];
    // At most one 6-unit tracing stride of slack on the outward leg.
    let reflection = 2. * (105. - 12. - 11.) - tempo::air(4680.);
    assert!((dx - reflection).abs() <= 12.1, "reflected delta {dx}");
    assert_eq!(f.combat.hits[1], 0);
    close(f.roster.height(), 0.);
}
#[test]
fn inferno_fist_stops_when_its_path_is_blocked() {
    let (mut s, mut f) = practice(Scorch);
    wall(&mut f);
    f.combat.target = Some(1);
    repeat(&mut s, &mut f, press(R), 307);
    assert_eq!(f.combat.hits, [0, 0]);
}
#[test]
fn colossus_cover_absorbs_an_incoming_shot() {
    let (mut s, mut f) = practice(Colossus);
    f.combat.target = Some(1);
    f.roster.a.shooter = 1;
    let mut k = press(Q);
    k.hero.spar = true;
    repeat(&mut s, &mut f, k, 230);
    close(f.roster.a.hp, 300.);
    assert!(f.roster.a.hostile.is_empty());
    assert_eq!(f.roster.a.ice_wall.standing().count(), 3);
    idle(&mut s, &mut f, 175);
    close(f.roster.a.hp, 288.);
}
#[test]
fn bekonto_eleven_bolts_then_reload() {
    let (mut s, mut f) = practice(Bekonto);
    f.combat.target = Some(1);
    let mut k = press(L);
    k.hero.attack_held = true;
    repeat(&mut s, &mut f, k, 463);
    assert!(f.roster.hunter.info().starts_with("2 / 11"));
    assert_eq!(f.roster.hunter.shots, 9);
    repeat(&mut s, &mut f, k, 108);
    assert!(f.roster.hunter.info().starts_with("0 / 11"));
    assert_eq!(f.roster.hunter.shots, 11);
    // The last bolt has left the bow. Let it finish travelling from the
    // muzzle after the 110 ms raise, independently of the reload.
    idle(&mut s, &mut f, 26);
    close(f.roster.a.foes[1].damage, 11. * 32. * 0.52 * 0.85);
    idle(&mut s, &mut f, 160);
    assert!(f.roster.hunter.info().starts_with("11 / 11"));
    repeat(&mut s, &mut f, press(L), 14);
    assert_eq!(f.roster.hunter.shots, 12);
    idle(&mut s, &mut f, 30);
    assert_eq!(f.combat.hits, [0, 12]);
}
#[test]
fn bekonto_four_frost_bolts_freeze_once_through_immunity() {
    let (mut s, mut f) = practice(Bekonto);
    f.combat.target = Some(1);
    let mut k = press(L);
    k.hero.number = 2;
    k.hero.attack_held = true;
    repeat(&mut s, &mut f, k, 204);
    assert_eq!(f.combat.hits, [0, 4]);
    assert!(f.roster.a.foes[1].freeze > 0.7);
    repeat(&mut s, &mut f, k, 225);
    assert_eq!(f.combat.hits, [0, 8]);
    close(f.roster.a.foes[1].freeze, 0.);
    close(f.roster.a.foes[1].slow, 0.);
}
#[test]
fn bekonto_poison_ticks_after_the_last_arrow() {
    let (mut s, mut f) = practice(Bekonto);
    f.combat.target = Some(1);
    let mut k = press(L);
    k.hero.number = 1;
    repeat(&mut s, &mut f, k, 435);
    close(f.roster.a.foes[1].damage, (26. + 6. * 3.) * 0.52 * 0.85);
    assert_eq!(f.combat.hits, [0, 7]);
}
#[test]
fn sky_volley_selects_both_dummies_for_each_of_five_clicks() {
    let (mut s, mut f) = practice(Bekonto);
    f.combat.target = Some(1);
    repeat(&mut s, &mut f, press(R), 102);
    assert!(f.roster.height() > 249.);
    close(f.roster.hunter.salvos as f32, 0.);
    for n in 1..=5 {
        repeat(&mut s, &mut f, press(L), 41);
        assert_eq!(f.roster.hunter.salvos, n)
    }
    idle(&mut s, &mut f, 146);
    close(f.roster.height(), 0.);
    assert_eq!(f.combat.hits, [5, 5]);
    for t in &f.roster.a.foes {
        close(t.damage, 77.805)
    }
}
#[test]
fn hounds_stagger_their_first_three_bites() {
    let (mut s, mut f) = practice(Bekonto);
    f.combat.target = Some(1);
    repeat(&mut s, &mut f, press(C), 178);
    assert_eq!(f.roster.hunter.bites, 0);
    idle(&mut s, &mut f, 66);
    assert_eq!(f.roster.hunter.bites, 1);
    idle(&mut s, &mut f, 80);
    assert_eq!(f.roster.hunter.bites, 3);
    close(f.roster.a.foes[1].damage, 27.);
    idle(&mut s, &mut f, 53);
    assert_eq!(f.roster.hunter.bites, 4);
    close(f.roster.a.foes[1].damage, 36.);
}
#[test]
fn net_holds_then_releases_and_a_trap_cannot_hit_twice() {
    let (mut s, mut f) = practice(Bekonto);
    f.combat.target = Some(1);
    repeat(&mut s, &mut f, press(Q), 102);
    assert!(f.roster.a.foes[1].net > 1.);
    idle(&mut s, &mut f, 260);
    close(f.roster.a.foes[1].net, 0.);
    f.position = add(TARGETS[1], [-61., 0.]);
    repeat(&mut s, &mut f, press(E), 70);
    assert!(f.roster.a.foes[1].stun > 0.51);
    idle(&mut s, &mut f, 218);
    assert_eq!(f.combat.hits, [0, 2]);
}
#[test]
fn abaraku_shades_feed_a_void_pull_and_detonate_at_its_center() {
    let (mut s, mut f) = practice(Abaraku);
    let p = add(TARGETS[1], [-21., 57.]);
    f.combat.skills.ground = Some(p);
    repeat(&mut s, &mut f, press(L), 61);
    repeat(&mut s, &mut f, press(E), 58);
    repeat(&mut s, &mut f, press(L), 60);
    assert!(f.roster.voids.info().starts_with("VOID 3/4"));
    repeat(&mut s, &mut f, press(L), 55);
    assert!(f.roster.voids.info().starts_with("VOID 4/4"));
    assert_eq!(f.roster.voids.echoes, 2);
    repeat(&mut s, &mut f, press(SHIFT), 4);
    close(dist(p, f.position), 0.);
    repeat(&mut s, &mut f, press(C), 152);
    close(dist(p, f.roster.a.foes[1].p), 0.);
    repeat(&mut s, &mut f, press(B), 34);
    close(f.roster.a.foes[1].damage, 18. * 2.8);
    assert_eq!(f.roster.voids.pops, 1);
    assert_eq!(f.roster.a.charges[B], Some(2));
    assert!(f.roster.voids.info().starts_with("VOID 0/4"));
}
#[test]
fn abaraku_all_portals_share_four_levels() {
    let (mut s, mut f) = practice(Abaraku);
    for n in 0..4 {
        f.combat.skills.ground = Some(add(HOME, [-125. + 80. * n as f32, 200.]));
        for _ in 0..4 {
            repeat(&mut s, &mut f, press(L), 56)
        }
        assert!(f.roster.voids.info().starts_with("VOID 4/4"));
    }
}
#[test]
fn seven_direct_beams_stun_and_echoes_do_not_add_marks() {
    let (mut s, mut f) = practice(Abaraku);
    f.combat.target = Some(1);
    repeat(&mut s, &mut f, press(E), 60);
    for _ in 0..6 {
        repeat(&mut s, &mut f, press(L), 60)
    }
    let t = f.roster.a.foes[1];
    close(t.slow, 0.55);
    close(t.stun, 0.);
    repeat(&mut s, &mut f, press(L), 11);
    assert!(f.roster.a.foes[1].stun > 1.65);
    close(f.roster.a.foes[1].damage, 7. * 9.75);
}
#[test]
fn abaraku_mirror_shade_replaces_the_previous_echo_at_six_seconds() {
    let (mut s, mut f) = practice(Abaraku);
    repeat(&mut s, &mut f, press(E), 600);
    close(f.roster.a.total[E], 6.);
    repeat(&mut s, &mut f, press(E), 120);
    assert_eq!(f.roster.a.uses[E], 1);
    repeat(&mut s, &mut f, press(E), 1);
    assert_eq!(f.roster.a.uses[E], 2);
    assert!(f.roster.voids.info().ends_with("SHADE 1/1"));
    f.combat.target = Some(1);
    repeat(&mut s, &mut f, press(L), 1);
    assert_eq!(f.roster.voids.echoes, 1);
    close(f.roster.a.foes[1].damage, 9.75);
    // The replacement has a fresh ten-second lifetime.
    idle(&mut s, &mut f, 500);
    assert!(f.roster.voids.info().ends_with("SHADE 1/1"));
    idle(&mut s, &mut f, 720);
    assert!(f.roster.voids.info().ends_with("SHADE 0/1"));
}
#[test]
fn abaraku_shield_absorbs_damage_then_expires() {
    let (mut s, mut f) = practice(Abaraku);
    let mut k = press(Q);
    k.hero.spar = true;
    repeat(&mut s, &mut f, k, 1);
    close(f.roster.a.shield, 30.);
    close(f.roster.a.meter.value, 1.);
    idle(&mut s, &mut f, 225);
    close(f.roster.a.shield, 18.);
    close(f.roster.a.shield_fraction(), 0.6);
    idle(&mut s, &mut f, 264);
    close(f.roster.a.hp, 200.);
    close(f.roster.a.shield, 0.);
    idle(&mut s, &mut f, 91);
    close(f.roster.a.hp, 188.);
}
#[test]
fn abaraku_phase_is_limited_and_returns_to_ground() {
    let (mut s, mut f) = practice(Abaraku);
    f.combat.target = Some(0);
    let mut k = press(JUMP);
    k.hero.space_held = true;
    repeat(&mut s, &mut f, k, 70);
    assert!(f.roster.a.immune && f.roster.a.alpha < 0.5);
    assert_eq!(f.roster.voids.phase_count, 1);
    for _ in 0..147 {
        idle(&mut s, &mut f, 1);
        if !f.roster.a.ready(JUMP) {
            break;
        }
    }
    assert!(!f.roster.a.immune);
    close(f.roster.height(), 0.);
    close(f.roster.a.cd[JUMP], 5.);
    close(f.roster.a.total[JUMP], 5.);

    // Normal jumps still work but cannot trigger another phase until 5s after landing.
    let mut jump = press(JUMP);
    jump.hero.space_held = true;
    repeat(&mut s, &mut f, jump, 36);
    assert!(f.roster.height() > 0.);
    assert_eq!(f.roster.voids.phase_count, 1);
    idle(&mut s, &mut f, 599 - 36);
    assert!(!f.roster.a.ready(JUMP));
    idle(&mut s, &mut f, 1);
    assert!(f.roster.a.ready(JUMP));
    let mut jump = press(JUMP);
    jump.hero.space_held = true;
    repeat(&mut s, &mut f, jump, 36);
    assert_eq!(f.roster.voids.phase_count, 2);
}
#[test]
fn eclipse_grounding_an_airborne_phase_starts_recharge_immediately() {
    let (mut s, mut f) = practice(Abaraku);
    let mut jump = press(JUMP);
    jump.hero.space_held = true;
    repeat(&mut s, &mut f, jump, 70);
    assert!(f.roster.height() > 0. && f.roster.a.immune);
    repeat(&mut s, &mut f, press(R), 1);
    close(f.roster.height(), 0.);
    close(f.roster.a.cd[JUMP], 5.);
    idle(&mut s, &mut f, 120);
    assert!(f.roster.height() > 0.);
    close(f.roster.a.cd[JUMP], 4.);
}
#[test]
fn eclipse_rises_suspends_falls_and_channels_at_thirty_per_second() {
    let (mut s, mut f) = practice(Abaraku);
    f.combat.target = Some(1);
    repeat(&mut s, &mut f, press(R), 90);
    close(f.roster.a.reduction, 0.5);
    close(f.roster.height(), 170.);
    idle(&mut s, &mut f, 91);
    close(f.roster.height(), 0.);
    close(f.roster.a.scale, 3.);
    close(f.roster.a.reduction, 0.7);
    let mut k = Keys::default();
    k.hero.attack_held = true;
    repeat(&mut s, &mut f, k, 120);
    close(f.roster.a.foes[1].damage, 30.);
    idle(&mut s, &mut f, 958);
    assert!(f.roster.voids.eclipse_active());
    idle(&mut s, &mut f, 2);
    assert!(!f.roster.voids.eclipse_active());
    close(f.roster.a.scale, 1.);
    close(f.roster.a.reduction, 1.);
}

#[test]
fn hero_select_mouse_keyboard_and_held_click_are_isolated_from_combat() {
    use susuki::ui::{Ui, UiInput};
    let (mut s, mut f) = practice(Scorch);
    let mut ui = Ui::default();
    ui.clear([800., 450.]);
    let mut menu = Keys::default();
    menu.hero.selector = true;
    repeat(&mut s, &mut f, menu, 1);
    assert!(f.roster.picking);
    // Click the actual portrait, even when adding a hero changes card widths.
    f.ui(&mut ui, &UiInput::default());
    let [x, y, w, h] = ui
        .quads
        .iter()
        .find(|q| q.uv[0] == StarBoy as usize as f32 * 144. && q.uv[2] == 144.)
        .expect("Star Boy card")
        .rect;
    ui.clear([800., 450.]);
    f.ui(
        &mut ui,
        &UiInput {
            pointer: Some([x + w * 0.5, y + h * 0.5]),
            click: true,
            held: true,
            ..UiInput::default()
        },
    );
    let mut click = press(L);
    click.hero.attack_held = true;
    repeat(&mut s, &mut f, click, 63);
    assert_eq!(f.roster.hero(), StarBoy);
    assert!(!f.roster.picking);
    assert!(f.roster.a.time > 0.5);
    assert_eq!(f.roster.light.pulses, 0);
    idle(&mut s, &mut f, 1);
    repeat(&mut s, &mut f, click, 3);
    assert_eq!(f.roster.light.pulses, 1);
    for (i, h) in HEROES.iter().enumerate() {
        repeat(&mut s, &mut f, menu, 1);
        let mut choose = Keys::default();
        choose.hero.number = (i + 1) as u8;
        repeat(&mut s, &mut f, choose, 1);
        assert_eq!(f.roster.hero(), *h);
        assert!(!f.roster.picking);
        assert_eq!(f.combat.hits, [0, 0]);
        close(f.roster.a.hp, h.hp());
    }
    let mut swap = Keys::default();
    swap.hero.choose = 5;
    repeat(&mut s, &mut f, swap, 1);
    assert_eq!(f.roster.hero(), Bekonto);
    let mut number = Keys::default();
    number.hero.number = 1;
    repeat(&mut s, &mut f, number, 1);
    assert_eq!(f.roster.hero(), Bekonto);
    assert!(f.roster.hunter.info().contains("VENOM"));
    let mut reset = Keys::default();
    reset.hero.reset = true;
    repeat(&mut s, &mut f, reset, 1);
    assert!(f.roster.hunter.info().contains("BLAST"));
}
#[test]
fn fixed_clock_preserves_shot_count_at_different_refresh_rates() {
    for hz in [30, 60, 120, 144, 240] {
        let (mut s, mut f) = practice(StarBoy);
        f.combat.target = Some(1);
        let mut hold = Keys::default();
        hold.hero.attack_held = true;
        for _ in 0..hz * 2 {
            f.update(&mut s, art(), &hold, 0., 1. / hz as f32)
        }
        idle(&mut s, &mut f, 64);
        assert_eq!(f.roster.light.pulses, 8, "{hz} Hz");
        close(f.roster.a.foes[1].damage, 8. * 8.);
    }
}
#[test]
fn indexed_sheets_recover_sprite_colours_glow_and_transparency_in_every_bank() {
    use std::path::Path;
    use susuki::assets::{read_png, ATLAS_W};
    let a = art();
    crate::tests::check_atlas_budget(a);
    let mut formats = [0; 2];
    let mut wrap = 0;
    let mut light = 0;
    let mut clear = 0;
    for (pack, root) in DIRS.iter().enumerate() {
        let folder = Path::new(root);
        let manifest: serde_json::Value =
            serde_json::from_str(&files::read_text(&folder.join("objects.json")).unwrap()).unwrap();
        let paints = manifest["objects"].as_array().unwrap().iter().flat_map(|o| {
            let def = &a.defs[a.def(o["id"].as_str().unwrap()).unwrap()];
            assert_eq!(def.pack, pack);
            let source = o["paints"].as_array().unwrap();
            assert_eq!(source.len(), def.paints.len());
            source
                .iter()
                .zip(&def.paints)
                .map(move |(paint, loaded)| (def, paint, loaded))
        });
        let mut count = 0;
        for (def, paint, loaded) in paints {
            let beacons = paint["blink"].as_array().unwrap();
            let colours = paint["emissive"].as_array().unwrap();
            assert_eq!(paint["frames"].as_array().unwrap().len(), loaded.frames.len());
            for (frame, sheet) in loaded.frames.iter().enumerate() {
                let (px, width, _) =
                    read_png(&folder.join(paint["frames"][frame].as_str().unwrap())).unwrap();
                for (z, slice) in sheet.slices.iter().enumerate() {
                    if slice.w == 0 {
                        continue;
                    }
                    // Auto chooses a bank per paint and can store the paint as RGBA.
                    // Decode the packed coordinates independently of Assets::slice_pixel.
                    let indexed = slice.x & 0x8000 != 0;
                    let bank = ((slice.x >> 13) & 3) | ((slice.y >> 12) & 12);
                    let x = (slice.x & 8191) as u32;
                    let y = if indexed { slice.y & 16383 } else { slice.y };
                    let origin = 4 * (y as u32 * ATLAS_W + x);
                    let w = slice.w as u32;
                    let h = slice.h as u32;
                    let compact = indexed && x & 1 == 1;
                    if indexed {
                        formats[compact as usize] += 1;
                        if 4 * x + w * h > 4 * ATLAS_W {
                            wrap += 1;
                        }
                    } else {
                        assert!(x + w <= ATLAS_W && y as u32 + h <= a.atlas_h);
                    }
                    let x0 = z as u32 * def.w + (def.w as i32 / 2 + slice.ox as i32) as u32;
                    let y0 = (def.h as i32 / 2 + slice.oy as i32) as u32;
                    for i in 0..w * h {
                        let at = ((y0 + i / w) * width + x0 + i % w) as usize * 4;
                        let ix = if compact {
                            let head = (origin + 4 * (i / w)) as usize;
                            let row = &a.atlas[head..head + 4];
                            let start = row[0] as u32;
                            let end = start + row[1] as u32;
                            assert!(end <= w);
                            if !(start..end).contains(&(i % w)) {
                                assert_eq!(px[at + 3], 0, "{} frame {frame} plane {z}", def.id);
                                clear += 1;
                                continue;
                            }
                            let offset = u16::from_le_bytes([row[2], row[3]]) as u32;
                            assert!(offset >= h * 4);
                            offset + i % w - start
                        } else {
                            i
                        };
                        let rgba = if indexed {
                            let code = a.atlas[(origin + ix) as usize] as usize;
                            (bank as usize * 256 + code) * 4
                        } else {
                            (origin + 4 * ((i / w) * ATLAS_W + i % w)) as usize
                        };
                        let expected = if px[at + 3] == 0 {
                            clear += 1;
                            [0; 4]
                        } else {
                            let c = &px[at..at + 3];
                            let same = |v: &serde_json::Value| (0..3).all(|j| v[j] == c[j]);
                            let lamp = colours.iter().any(same) as u8;
                            let blink = beacons
                                .iter()
                                .position(|v| same(&v["c"]))
                                .map_or(0, |j| j as u8 + 1);
                            let alpha = if lamp + blink > 0 {
                                light += 1;
                                2 + lamp + 2 * blink
                            } else {
                                255
                            };
                            [c[0], c[1], c[2], alpha]
                        };
                        assert_eq!(&a.atlas[rgba..rgba + 4], expected, "{} plane {z}", def.id);
                        count += 1;
                    }
                }
            }
        }
        assert!(count > 0, "empty pack {pack}");
    }
    assert!(wrap > 0 && light > 0 && clear > 0);
    assert!(formats.iter().all(|&n| n > 0));
    println!("Verified atlas planes (dense and trimmed) {formats:?}");
}

#[test]
fn fatal_hits_keep_velocity_stop_inputs_and_reset_all_six() {
    for h in HEROES {
        let (mut s, mut f) = practice(h);
        let a = &mut f.roster.a;
        a.spar = true;
        a.hp = 0.;
        a.z = 28.;
        a.last_hit = [0., 1.];
        f.roster.check_impact(add(HOME, [-1., 0.]), 27.);
        repeat(&mut s, &mut f, press(R), 24);
        assert!(f.position[0] > HOME[0] + 22. && f.position[1] > HOME[1] + 12.);
        assert!(f.roster.knocked_out());
        assert_eq!(f.roster.a.uses[R], 0);
        let actor = &s.objects[f.hero];
        let clip = &art().defs[actor.def].id;
        assert!(match h {
            Ghoul => clip == "gh-sink",
            Boran => clip.starts_with("boran-") && actor.pitch < -0.1 && actor.roll > 0.,
            _ => clip.ends_with("-knock"),
        }, "{h:?} {clip}");
        idle(&mut s, &mut f, 180);
        close(f.roster.height(), 0.);
        close(f.roster.a.hp, 0.);
        idle(&mut s, &mut f, 160);
        close(f.roster.a.hp, h.hp());
        close(dist(HOME, f.position), 0.);
        assert!(f.roster.a.spar);
        assert!(!f.roster.knocked_out());
    }
}
#[test]
fn fatal_bolt_during_jump_inherits_air_motion() {
    let (mut s, mut f) = practice(StarBoy);
    repeat(&mut s, &mut f, press(JUMP), 10);
    let z = f.roster.height();
    let a = &mut f.roster.a;
    a.spar = true;
    a.hp = 8.;
    a.hostile.push(Hostile {
        source: 1,
        p: add(a.p, [9., 0.]),
        d: [-1., 0.],
        remaining: 100.,
    });
    idle(&mut s, &mut f, 10);
    assert!(f.roster.knocked_out());
    assert!(f.position[0] < HOME[0] && f.roster.height() > z + 11.);
    idle(&mut s, &mut f, 140);
    close(f.roster.height(), 0.);
}
#[test]
fn reactive_camera_is_optional_without_disabling_sky_framing() {
    let (mut s, mut f) = practice(Colossus);
    let mut k = Keys {
        mv: [1., 0.],
        ..Default::default()
    };
    repeat(&mut s, &mut f, k, 55);
    assert!(f.court_zoom < 0.992);
    let standard = f.court_zoom;
    k.hero.camera_preset = true;
    repeat(&mut s, &mut f, k, 1);
    assert!(f.court_zoom > standard && f.court_zoom < 1.);
    repeat(&mut s, &mut f, k, 1);
    assert_eq!(f.camera_motion, MotionLevel::Off);
    assert_eq!(f.court_zoom, 1.);
    f.picture_height = 360.;
    let mut leap = press(JUMP);
    leap.hero.space_held = true;
    repeat(&mut s, &mut f, leap, 116);
    idle(&mut s, &mut f, 96);
    assert!(f.court_zoom < 0.98);
    idle(&mut s, &mut f, 136);
    assert_eq!(f.court_zoom, 1.);
}
#[test]
fn zoomed_ground_unprojection_survives_tilt_and_rotation() {
    let (mut s, mut f) = practice(Bekonto);
    let _ = &mut s;
    let mut ui = Ui::default();
    for h in [270., 360., 450.] {
        for tilt in [22., 33.] {
            for angle in [0., 1.7, -2.8] {
                f.picture_height = h;
                f.angle = angle;
                f.tilt = tilt;
                f.roster.a.z = 250.;
                f.frame_court(&mut s);
                ui.clear([h * 16. / 9., h]);
                ui.view.center = app::whole(f.focus());
                ui.view.angle = angle;
                ui.view.squash = tilt.to_radians().sin();
                ui.view.rise = tilt.to_radians().cos() * susuki::scene::SLICE_THICK;
                ui.zoom = f.court_zoom;
                let goal = add(HOME, [52., -76.]);
                let p = ui.over(goal, 0.);
                ui.zoom = 1.;
                f.ui(
                    &mut ui,
                    &UiInput {
                        pointer: Some(p),
                        moved: true,
                        ..Default::default()
                    },
                );
                let ground = f.combat.skills.ground.unwrap();
                assert!(dist(ground, goal) < 4., "{angle} {tilt} {h} {ground:?}");
            }
        }
    }
}

#[test]
fn the_sparring_sequence_can_knock_out_and_restores_every_hero() {
    let (mut s, mut f) = practice(Kumbaba);
    f.demo = "impact".into();
    for h in HEROES {
        let mut fell = false;
        for _ in 0..320 {
            f.auto(&mut s, art(), 0., 1. / 60.);
            fell |= f.roster.knocked_out();
        }
        assert_eq!(f.roster.hero(), h);
        assert!(fell, "No knockout {h:?}");
        assert!(!f.roster.knocked_out(), "No reset {h:?}");
        close(f.roster.a.hp, h.hp());
    }
    assert!(f.done())
}

#[test]
fn colossus_follows_the_five_baked_steps_and_does_not_drift_on_recovery() {
    let (mut s, mut f) = practice(Colossus);
    f.combat.aim = Some([0., 1.]);
    let mut k = press(L);
    k.hero.attack_held = true;
    let mut prev = 0;
    // Silver Storm shares a total 18 + 20 + 12 units of fist travel.
    // The last 12 retain Colossus's three planted beats (90:100:130).
    for (frame, expected) in [
        (4, 0.),
        (15, 18.),
        (27, 18.),
        (33, 18.),
        (45, 38.),
        (60, 38.),
        (70, 38.),
        (79, 38. + 12. * 90. / 320.),
        (92, 38. + 12. * 190. / 320.),
        (109, 50.),
        (136, 50.),
    ] {
        repeat(&mut s, &mut f, k, (frame - prev) * 2);
        k.primary = false;
        close(f.position[1] - HOME[1], expected);
        close(f.position[0], HOME[0]);
        prev = frame;
    }
    idle(&mut s, &mut f, 45);
    close(f.position[1] - HOME[1], 50.);
    assert_eq!(f.roster.a.uses[L], 3);
    assert_eq!(f.combat.hits, [0, 0]);
}
#[test]
fn colossus_shortens_each_step_and_resolves_all_three_slam_notifies_once() {
    let (mut s, mut f) = practice(Colossus);
    let enemy = TARGETS[1];
    f.position = add(enemy, [-66., 0.]);
    f.combat.aim = Some([0.94, 0.31]);
    let mut k = press(L);
    k.hero.attack_held = true;
    let mut prev = 0;
    for (frame, damage, hits) in [
        (11, 0., 0),
        (15, 13., 1),
        (30, 13., 1),
        (45, 29., 2),
        (78, 29., 2),
        (79, 35., 3),
        (91, 35., 3),
        (92, 41., 4),
        (108, 41., 4),
        (109, 52., 5),
        (136, 52., 5),
    ] {
        repeat(&mut s, &mut f, k, (frame - prev) * 2);
        k.primary = false;
        if frame >= 15 {
            close(dist(f.position, enemy), 48.);
        }
        close(f.roster.a.foes[1].damage, damage);
        assert_eq!(f.combat.hits, [0, hits], "at frame {frame}");
        prev = frame;
    }
}
#[test]
fn colossus_buffered_click_links_once_even_if_released_before_follow_through() {
    let (mut s, mut f) = practice(Colossus);
    f.combat.aim = Some([0., 1.]);
    repeat(&mut s, &mut f, press(L), 15);
    repeat(&mut s, &mut f, press(L), 183);
    assert_eq!(f.roster.a.uses[L], 2);
    close(f.position[1] - HOME[1], 38.);
}
#[test]
fn colossus_does_not_assist_or_hit_through_a_solid_wall() {
    for slot in [L, B, SHIFT] {
        let (mut s, mut f) = practice(Colossus);
        wall(&mut f);
        f.position = add(HOME, [62., 0.]);
        f.roster.a.foes[1].p = add(HOME, [110., 0.]);
        f.combat.aim = Some([1., 0.]);
        let mut k = press(slot);
        k.hero.attack_held = slot == L;
        // A 22.4 m/s roll now has time to bounce, steer and go AROUND
        // the end of the wall. Check the entire path, including the bounce.
        let mut cleared_end = false;
        let held = k.hero.attack_held;
        for tick in 0..264 {
            let prev = f.position;
            repeat(&mut s, &mut f, k, 1);
            k = Keys::default();
            k.hero.attack_held = held;
            let delta = sub(f.position, HOME);
            cleared_end |= delta[1].abs() >= 180.;
            assert!(
                delta[0] < 83.1 || (slot == SHIFT && cleared_end),
                "slot {slot}, tick {tick}, delta {delta:?}"
            );
            assert!(
                dist(f.position, prev) < 10.,
                "slot {slot}, tick {tick}, from {prev:?} to {:?}",
                f.position
            );
            assert!(f.roster.a.free(f.position, RADIUS));
        }
        assert_eq!(f.combat.hits, [0, 0], "slot {slot}");
    }
}
#[test]
fn colossus_shoulder_opens_fast_and_ends_on_the_3150_cm_mark() {
    let (mut s, mut f) = practice(Colossus);
    f.combat.aim = Some([0., 1.]);
    repeat(&mut s, &mut f, press(B), 92);
    assert!((tempo::court(1790.)..tempo::court(1820.)).contains(&(f.position[1] - HOME[1])));
    idle(&mut s, &mut f, 100);
    close(f.position[1] - HOME[1], tempo::court(3150.));
}

fn court_pointer(f: &mut Field, cursor: Option<V>, moved: bool) -> V {
    let mut ui = Ui::default();
    ui.clear([800., 450.]);
    ui.view.center = app::whole(f.focus());
    ui.view.angle = f.angle;
    ui.view.squash = f.tilt.to_radians().sin();
    ui.view.rise = f.tilt.to_radians().cos() * susuki::scene::SLICE_THICK;
    ui.zoom = f.court_zoom;
    let target = ui.over(f.roster.a.foes[1].p, 42. / susuki::scene::SLICE_THICK);
    let at = cursor.unwrap_or(target);
    ui.zoom = 1.;
    f.ui(
        &mut ui,
        &UiInput {
            pointer: Some(at),
            moved,
            ..Default::default()
        },
    );
    at
}

#[test]
fn star_boy_stationary_pointer_tracks_the_same_hero_across_lightpath_and_release() {
    for (angle, tilt) in [(0., 33.), (1.7, 22.), (-2.2, 33.)] {
        let (mut s, mut f) = practice(StarBoy);
        f.tilt = tilt;
        f.angle = angle;
        let p = court_pointer(&mut f, None, true);
        assert_eq!(f.combat.target, Some(1));
        for n in 0..264 {
            let mut k = Keys::default();
            k.skills[0] = n == 0;
            k.skills[2] = n == 6;
            k.hero.guard_held = (6..212).contains(&n);
            f.update(&mut s, art(), &k, angle, 1. / 60.);
            court_pointer(&mut f, Some(p), false);
            if n < 212 {
                assert_eq!(f.combat.target, Some(1), "frame {n}, angle {angle}");
            }
            if n == 211 {
                assert!(f.roster.height() > 70.);
            }
        }
        assert_eq!(f.roster.light.cannon_level, 4);
        close(f.roster.a.foes[1].damage, 85.);
    }
}
#[test]
fn star_boy_changing_aim_after_q_frees_the_previous_target() {
    let (mut s, mut f) = practice(StarBoy);
    court_pointer(&mut f, None, true);
    let mut k = press(Q);
    k.hero.guard_held = true;
    repeat(&mut s, &mut f, k, 102);
    assert_eq!(f.combat.target, Some(1));
    court_pointer(&mut f, Some([710., 315.]), true);
    assert_eq!(f.combat.target, None);
    court_pointer(&mut f, None, true);
    assert_eq!(f.combat.target, Some(1));
}
#[test]
fn colossus_marker_matches_short_medium_and_full_leaps_with_or_without_steering() {
    for ticks in [19, 39, 68, 124] {
        for mv in [O, [0., 1.]] {
            let (mut s, mut f) = practice(Colossus);
            f.combat.aim = Some([0., 1.]);
            let mut k = press(JUMP);
            k.hero.space_held = true;
            k.mv = mv;
            repeat(&mut s, &mut f, k, ticks);
            let mark = f.roster.ice.landing_preview.unwrap();
            let k = Keys {
                mv,
                ..Default::default()
            };
            repeat(&mut s, &mut f, k, 1);
            for _ in 0..220 {
                repeat(&mut s, &mut f, k, 1);
                if f.roster.height() == 0. {
                    break;
                }
            }
            close(f.roster.height(), 0.);
            let error = dist(f.position, mark);
            assert!(
                error < 0.08,
                "{ticks} ticks {mv:?}, miss {error}, {:?} {mark:?}",
                f.position
            );
        }
    }
}

fn toggle_wall(s: &mut Scene, f: &mut Field) {
    let mut k = Keys::default();
    k.hero.practice_cover = true;
    repeat(s, f, k, 1)
}
#[test]
fn cover_toggles_and_removes_all_collision_on_hero_change() {
    for h in HEROES {
        let (mut s, mut f) = practice(h);
        let pos = add(HOME, [90., -13.]);
        assert!(f.roster.a.free(pos, RADIUS));
        toggle_wall(&mut s, &mut f);
        assert_eq!(f.cover_mask(), cover::FULL);
        assert!(!f.roster.a.free(pos, RADIUS));
        assert!(f.world.depth(pos, RADIUS, HEIGHT) > 0.);
        let panels = s
            .objects
            .iter()
            .filter(|o| o.opacity > 0. && o.def == art().def("fx-masonry").unwrap())
            .count();
        assert_eq!(panels, 5, "{h:?}");
        toggle_wall(&mut s, &mut f);
        assert!(f.roster.a.free(pos, RADIUS));
        assert_eq!(f.world.depth(pos, RADIUS, HEIGHT), 0.);
        toggle_wall(&mut s, &mut f);
        let mut next = Keys::default();
        next.hero.change = true;
        repeat(&mut s, &mut f, next, 1);
        assert_eq!(f.cover_mask(), 0);
        assert!(f.roster.a.free(pos, RADIUS));
        assert_eq!(f.world.depth(pos, RADIUS, HEIGHT), 0.);
    }
}
#[test]
fn cover_single_punch_and_shoulder_open_a_passable_gap() {
    for slot in [L, B] {
        let (mut s, mut f) = practice(Colossus);
        f.position = add(HOME, [48., -13.]);
        f.combat.aim = Some([1., 0.]);
        toggle_wall(&mut s, &mut f);
        repeat(&mut s, &mut f, press(slot), 180);
        assert_eq!(f.cover_mask().count_ones(), 4);
        let at = add(HOME, [90., -13.]);
        assert!(f.roster.a.free(at, RADIUS));
        assert_eq!(f.world.depth(at, RADIUS, HEIGHT), 0.);
        if slot == B {
            assert!(f.position[0] > HOME[0] + 300.)
        }
        let k = Keys {
            mv: [1., 0.],
            ..Default::default()
        };
        repeat(&mut s, &mut f, k, 48);
        assert!(f.position[0] > HOME[0] + 110.);
        toggle_wall(&mut s, &mut f);
        assert_eq!(f.cover_mask(), cover::FULL);
    }
}
#[test]
fn cover_cannot_be_repaired_around_a_fighter() {
    let (mut s, mut f) = practice(Colossus);
    f.position = add(HOME, [90., -13.]);
    toggle_wall(&mut s, &mut f);
    assert_eq!(f.cover_mask(), 0);
    assert!(f.roster.a.free(f.position, RADIUS));
}
#[test]
fn cover_stops_inferno_fist_before_breaking_then_the_next_shot_passes() {
    let (mut s, mut f) = practice(Scorch);
    f.combat.target = Some(1);
    toggle_wall(&mut s, &mut f);
    repeat(&mut s, &mut f, press(R), 276);
    assert_eq!(f.combat.hits, [0, 0]);
    assert_eq!(f.cover_mask().count_ones(), 2);
    repeat(&mut s, &mut f, press(L), 120);
    assert_eq!(f.combat.hits, [0, 1]);
}
#[test]
fn cover_blocks_bolts_beams_sand_flurry_and_star_boys_first_leg() {
    for (h, slot) in [
        (Scorch, L),
        (StarBoy, L),
        (Abaraku, L),
        (Kumbaba, R),
        (Bekonto, L),
        (StarBoy, Q),
    ] {
        let (mut s, mut f) = practice(h);
        f.combat.target = Some(1);
        toggle_wall(&mut s, &mut f);
        repeat(&mut s, &mut f, press(slot), 250);
        assert_eq!(f.combat.hits[1], 0, "{h:?} slot {slot}");
        assert_eq!(f.cover_mask(), cover::FULL);
        if h == StarBoy && slot == Q {
            assert!(f.position[0] < HOME[0] - 220.)
        }
    }
}

#[test]
fn repeater_raises_and_only_buffers_an_actual_late_press() {
    for late in [false, true] {
        let (mut s, mut f) = practice(Bekonto);
        f.combat.target = Some(1);
        repeat(&mut s, &mut f, press(L), 13);
        assert_eq!(f.roster.hunter.shots, 0);
        idle(&mut s, &mut f, 1);
        assert_eq!(f.roster.hunter.shots, 1);
        idle(&mut s, &mut f, if late { 46 } else { 30 });
        repeat(&mut s, &mut f, press(L), 40);
        assert_eq!(f.roster.hunter.shots, if late { 2 } else { 1 });
    }
}
#[test]
fn a_released_hold_and_a_click_during_reload_do_not_fire_the_next_round() {
    for count in [62, 600] {
        let (mut s, mut f) = practice(Bekonto);
        let mut fire = press(L);
        fire.hero.attack_held = true;
        repeat(&mut s, &mut f, fire, count);
        if count > 100 {
            assert!(f.roster.hunter.reload > 0.);
            repeat(&mut s, &mut f, press(L), 1);
        }
        idle(&mut s, &mut f, 254);
        assert_eq!(f.roster.hunter.shots, if count > 100 { 11 } else { 1 });
    }
}
#[test]
fn dodge_roll_scales_speed_and_range_without_extending_the_roll() {
    for d in [[1., 0.], [-1., 0.], [0., 1.], [0., -1.]] {
        let (mut s, mut f) = practice(Bekonto);
        let start = f.position;
        let mut k = press(SHIFT);
        k.mv = d;
        repeat(&mut s, &mut f, k, 21);
        let t = 21. * STEP / 0.62;
        close(
            dist(start, f.position),
            273.4875 * (0.231 + 1.3 * (t - 0.28)) / 1.032,
        );
        assert!(f.roster.a.immune);
        let at_speed = f.position;
        idle(&mut s, &mut f, 12);
        close(dist(at_speed, f.position) / (12. * STEP), 555.6604);
        idle(&mut s, &mut f, 42);
        close(dist(start, f.position), 273.4875);
        assert!(!f.roster.a.immune);
        assert_eq!(f.roster.hunter.rolls, 2);
    }
}
#[test]
fn hound_cannot_redirect_a_committed_bite_to_a_sidestepping_target() {
    let (mut s, mut f) = practice(Bekonto);
    f.combat.target = Some(1);
    repeat(&mut s, &mut f, press(C), 182);
    f.roster.a.foes[1].p = add(TARGETS[1], [51., -23.]);
    idle(&mut s, &mut f, 49);
    assert_eq!(f.roster.hunter.bites, 0);
    idle(&mut s, &mut f, 61);
    assert_eq!(f.roster.hunter.bites, 1);
}
#[test]
fn hounds_route_around_a_wall_raised_during_the_chase() {
    let (mut s, mut f) = practice(Bekonto);
    f.combat.target = Some(1);
    repeat(&mut s, &mut f, press(C), 5);
    f.toggle_cover();
    assert_eq!(f.cover_mask(), cover::FULL);
    idle(&mut s, &mut f, 592);
    assert!(f.roster.hunter.bites >= 3, "{}", f.roster.hunter.bites);
}
#[test]
fn a_perimeter_wire_can_be_dodged_before_arming_but_not_after_contact() {
    for leave_early in [false, true] {
        let (mut s, mut f) = practice(Bekonto);
        let center = add(HOME, [62., 0.]);
        f.combat.skills.ground = Some(center);
        f.combat.aim = Some([1., 0.]);
        // The midpoint of the edge joining slots 1 and 2 is outside both jaws.
        let normal = polar(-PI / 6.);
        let midpoint = offset(center, normal, 126.4 * (PI / 6.).cos());
        f.roster.a.foes[1].p = midpoint;
        repeat(&mut s, &mut f, press(E), 40);
        assert_eq!(f.combat.hits, [0, 0]);
        let outside = offset(midpoint, normal, 18.);
        if leave_early {
            f.roster.a.foes[1].p = outside;
        }
        idle(&mut s, &mut f, 12);
        let expected = [0, u32::from(!leave_early)];
        assert_eq!(f.combat.hits, expected);
        f.roster.a.foes[1].p = outside;
        idle(&mut s, &mut f, 174);
        assert_eq!(f.combat.hits, expected);
    }
}
#[test]
fn moving_attack_keeps_hip_and_stride_aligned_then_resets_all_layers() {
    for hero in [StarBoy, Bekonto] {
        let (mut s, mut f) = practice(hero);
        f.combat.target = Some(1);
        let mut fire = press(L);
        fire.hero.attack_held = true;
        fire.mv = [-1., 0.];
        repeat(&mut s, &mut f, fire, 18);
        let a = &f.roster.a;
        let pair = a
            .aimed_stride(a.current())
            .expect("visible lower-body gait");
        assert_eq!(a.model().layer_range, [pair.waist, u16::MAX]);
        assert_eq!(pair.legs.layer_range[0], 0);
        let pelvis = a.socket(5);
        let gait = if hero == StarBoy {
            "star-run"
        } else {
            "hunt-run"
        };
        let phase = if dot(a.mv, polar(a.yaw)) < -0.5 {
            1. - a.cycle
        } else {
            a.cycle
        };
        let hips = a.fx.socket(gait, phase, a.feet(), pair.legs.turn, 1., 5);
        close(dist(xy(hips), xy(pelvis)), 0.);
        assert!((hips[2] - pelvis[2]).abs() <= susuki::scene::SLICE_THICK);
        f.select(&mut s, art(), Scorch, true);
        idle(&mut s, &mut f, 3);
        assert_eq!(s.objects[f.hero].layer_range, [0, u16::MAX]);
    }
}

#[test]
fn aerial_camera_keeps_the_hero_feet_and_both_targets_out_of_the_hotbar() {
    for (hero, z, scale, travel) in [
        (StarBoy, 106., 1., [202., 241.]),
        (Bekonto, 250., 1., [60., 0.]),
        (Colossus, 212., 1., [144., 65.]),
        (Abaraku, 170., 3., [0., 0.]),
    ] {
        let (mut scene, mut f) = practice(hero);
        f.display_keys = true;
        f.position = add(HOME, travel);
        let a = &mut f.roster.a;
        a.p = f.position;
        a.z = z;
        a.scale = scale;
        a.pan = mul(travel, -0.35);
        for [w, h] in [[480., 270.], [640., 360.], [800., 450.]] {
            let mut ui = Ui::default();
            ui.clear([w, h]);
            f.picture_height = h;
            f.picture_width = w;
            for tilt in [22., 33.] {
                f.tilt = tilt;
                for angle in [0., 1.24, PI * 0.5, 2.1, PI, -2.14, -PI * 0.5, -0.35] {
                    f.angle = angle;
                    f.frame_court(&mut scene);
                    ui.view.center = app::whole(f.focus());
                    ui.view.angle = angle;
                    ui.view.squash = tilt.to_radians().sin();
                    ui.view.rise = tilt.to_radians().cos() * susuki::scene::SLICE_THICK;
                    ui.zoom = f.court_zoom;
                    let head = match hero {
                        Colossus => 120.,
                        Abaraku => 125.,
                        _ => 97.,
                    };
                    for (pos, top) in [
                        (f.position, z + head * scale),
                        (TARGETS[0], 76.),
                        (TARGETS[1], 76.),
                    ] {
                        let top = ui.over(pos, top / susuki::scene::SLICE_THICK)[1];
                        let [x, bottom] = ui.over(pos, 0.);
                        let bottom_margin = if h < 295. { 66. } else { 82. };
                        assert!(
                            top > 12. && x > 10. && x < w - 10. && bottom <= h - bottom_margin,
                            "{hero:?} w {w} yaw {angle} tilt {tilt} x {x} y {top}..{bottom}"
                        );
                    }
                }
            }
        }
        f.roster.a.z = 0.;
        f.roster.a.scale = 1.;
        f.frame_court(&mut scene);
        assert_eq!(f.framing_shift, O);
    }
}
#[test]
fn every_skill_has_a_hover_hint_in_the_picker_and_field() {
    let (_, mut f) = practice(Kumbaba);
    let mut ui = Ui::default();
    for hero in HEROES {
        let (mut scene, _) = practice(hero);
        f.select(&mut scene, art(), hero, true);
        let n = hero.slots().len() as f32;
        for (index, &slot) in hero.slots().iter().enumerate() {
            let column = index as f32 + 0.5 - n * 0.5;
            let input = UiInput {
                pointer: Some([400. + 60. * column, 210.]),
                moved: true,
                ..Default::default()
            };
            ui.clear([800., 450.]);
            f.roster.cursor = hero;
            f.picker(&mut ui, &input);
            assert_eq!(f.roster.cursor, hero);
            assert!(!ui.quads.is_empty());
            ui.clear([800., 450.]);
            // Probe each actual slot of the 324 px belt. The picker above
            // uses a different pitch and must retain its own hit targets.
            let point = [(400. + (324. / n) * column).round(), 417.];
            assert_eq!(hud::BarLayout::new(hero, ui.size).slot(point), Some(slot));
            f.roster.hover = Some(point);
            f.roster_ui(&mut ui);
            let detail = ui.quads.len();
            ui.clear([800., 450.]);
            f.roster.hover = None;
            f.roster_ui(&mut ui);
            assert!(detail > ui.quads.len() + 12, "{hero:?} {slot}");
        }
    }
}

#[test]
fn replacing_a_hero_mid_cast_clears_the_old_projectiles_and_hit_ledger() {
    // Every transition shares the same scene and input system.
    let (mut scene, mut f) = practice(Kumbaba);
    let pool = scene.objects.len();
    let mut swap = Keys::default();
    for (from, slot, ticks) in [
        (Kumbaba, Q, 48), // Flurry blocks switching, so test a live ridge instead.
        (Scorch, R, 88),
        (Abaraku, R, 258),
        (Colossus, R, 147),
        (Bekonto, C, 122),
        (StarBoy, E, 82),
        (Varek, E, 73),
    ] {
        for to in HEROES.into_iter().filter(|h| *h != from) {
            swap.hero.choose = from as u8 + 1;
            swap.hero.reset = true;
            repeat(&mut scene, &mut f, swap, 2);
            f.combat.target = Some(1);
            repeat(&mut scene, &mut f, press(slot), ticks);
            assert_eq!(f.roster.hero(), from);
            assert!(scene.objects.len() == pool);
            swap.hero.choose = to as u8 + 1;
            swap.hero.reset = false;
            repeat(&mut scene, &mut f, swap, 1);
            assert_eq!(f.roster.hero(), to);
            assert_eq!(scene.objects.len(), pool);
            assert_eq!(f.framing_shift, O);
            assert_eq!(f.roster.a.uses, [0; 8]);
            close(f.roster.height(), 0.);
            close(f.roster.a.scale, 1.);
            assert_eq!(
                f.roster
                    .a
                    .foes
                    .iter()
                    .map(|t| t.hit_count)
                    .collect::<Vec<_>>(),
                [0, 0]
            );
            assert_eq!(
                f.roster.a.foes.iter().map(|t| t.p).collect::<Vec<_>>(),
                TARGETS
            );
            assert_eq!(f.cover_mask(), 0);
            idle(&mut scene, &mut f, 182);
            assert_eq!(f.combat.hits, [0, 0], "{from:?} -> {to:?}");
            close(f.roster.a.hp, to.hp());
            assert!(f.roster.a.cd.iter().all(|t| *t <= 0.));
            assert_eq!(
                f.roster.a.foes.iter().map(|t| t.damage).collect::<Vec<_>>(),
                [0.; 2]
            );
            assert_eq!(scene.objects[f.hero].layer_range, [0, u16::MAX]);
        }
    }
}

#[test]
fn sustained_mixed_inputs_stay_finite_across_all_kits_and_camera_turns() {
    let (mut scene, mut f) = practice(Kumbaba);
    let pool = scene.objects.len();
    for (i, hero) in HEROES.into_iter().enumerate() {
        let mut start = Keys::default();
        start.hero.choose = i as u8 + 1;
        start.hero.reset = true;
        repeat(&mut scene, &mut f, start, 2);
        for n in 0..1020 {
            let mut k = Keys::default();
            let phase = n as f32 * 0.019;
            k.mv = polar(phase);
            k.sprint = n % 171 < 31;
            k.hero.jump = n % 197 == 4 || n % 197 == 87;
            k.hero.space_held = (4..=68).contains(&(n % 197));
            k.primary = n % 24 == 0;
            k.hero.attack_held = n % 68 < 31;
            k.skills[2] = n % 175 == 34;
            k.hero.guard_held = (34..105).contains(&(n % 175));
            k.hero.giant = n % 314 == 13;
            k.skills[0] = n % 385 == 114;
            k.skills[1] = n % 412 == 151;
            k.hero.dash = n % 204 == 167;
            k.secondary = n == 659;
            k.hero.spar = n == 0;
            k.hero.practice_cover = n == 38 || n == 292;
            f.combat.target = (n % 160 < 109).then_some((n / 160) % 2);
            f.combat.aim = Some(polar(-phase));
            f.combat.skills.ground = Some(offset(f.position, polar(-phase), 163.));
            f.update(
                &mut scene,
                art(),
                &k,
                phase * 0.24,
                [1. / 30., 1. / 60., 1. / 144., 1. / 240.][n % 4],
            );
            let a = &f.roster.a;
            assert_eq!(f.roster.hero(), hero);
            assert_eq!(scene.objects.len(), pool);
            assert!(
                f.position.iter().all(|x| x.is_finite()) && a.z >= 0. && a.z.is_finite(),
                "{hero:?} frame {n}"
            );
            assert!(f.court_zoom.is_finite() && f.court_zoom > 0. && a.hp.is_finite());
            assert!(
                scene
                    .objects
                    .iter()
                    .filter(|o| o.opacity > 0.)
                    .all(|o| o.def < art().defs.len()
                        && o.scale.is_finite()
                        && o.alt.is_finite()
                        && o.turn.is_finite()
                        && o.pos.iter().all(|p| p.is_finite())),
                "{hero:?} frame {n}"
            );
        }
    }
}
