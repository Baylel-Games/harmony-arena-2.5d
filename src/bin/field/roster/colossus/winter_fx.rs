//! Heart of Winter. Armor follows the animated torso, snow marks the
//! gameplay radius, and only the burst lingers after the aura is spent.
use super::*;

// The slow and burst check 3D distance. As Colossus leaps, telegraph
// only the part of his sphere that can still reach a grounded enemy.
fn ground_radius(z: f32) -> f32 {
    (STORM_RADIUS * STORM_RADIUS - z * z).max(0.).sqrt()
}

fn armor(a: &mut Arena, age: f32, shield: f32, beat: f32) {
    // Boulder Roll replaces the body. Don't leave shoulder plates hanging
    // above the boulder or a fighter being knocked through the air.
    if a.alpha <= 0. || a.tumbling() {
        return;
    }
    let spine = mix3(a.socket(5), a.socket(4), 0.49);
    let forward = polar(a.yaw);
    let chest = pt(offset(xy(spine), forward, 15.), spine[2]);
    let rise = smooth(age / 0.18);
    if shield > 0. && rise > 0. {
        let size = (0.72 + 0.28 * sat(shield / a.level_bonus.apply(WINTER_SHIELD))) * rise;
        // The pauldrons lean out over the arms. The wrist follows through
        // a punch while the socket between the pelvis and head turns.
        for (i, sign) in [-1., 1.].into_iter().enumerate() {
            let arm = a.socket(i);
            let shoulder = mix3(spine, arm, 0.23);
            let base = offset(xy(shoulder), side(forward), sign * 15.);
            let yaw = a.yaw - sign * 2.26;
            a.fx.piece(
                "fault-blade",
                pt(base, shoulder[2]),
                0.39 * size,
                yaw,
                WHITE,
                1.,
            );
            a.fx.piece("icicle", raise(arm, -8.), 0.24 * size, yaw, SNOW, 0.94);
        }
    }
    // A dimmer core remains when the shield breaks. The player can still
    // shatter the field until the last heartbeat.
    let strength = if shield > 0. { 1. } else { 0.6 };
    a.fx.orb(chest, 6. * rise, ICE, strength);
    a.fx.star(chest, (7. + beat * 5.) * rise, SNOW, strength);
    a.fx.glow(chest, ICE, (0.56 + beat * 0.32) * strength);
}

pub(super) fn aura(a: &mut Arena, age: f32, shield: f32) {
    let last = smooth((age - 3.2) / 0.8);
    let beat = 0.5 + 0.5 * (age * 8. + last * 6.).cos();
    armor(a, age, shield, beat);
    let reach = ground_radius(a.z);
    if reach <= 0. {
        return;
    }
    a.fx.ring(a.p, reach, ICE, 0.67 + 0.15 * beat + 0.17 * last);
    let wind_scale = reach / STORM_RADIUS;
    let clock = age * 1.37 + 0.34 * last;
    for i in 0..6 {
        let theta = i as f32 * TAU / 6. + clock;
        let edge = offset(a.p, polar(theta), reach);
        a.fx.piece("snow", pt(edge, 2.), 0.83 * wind_scale, -theta, SNOW, 0.9);
        // Tangential banks of powder stay low to keep aim cues visible.
        for k in 0..3 {
            let t = k as f32 / 2.;
            let angle = theta + t * 0.57;
            let pos = offset(a.p, polar(angle), reach * (0.93 - 0.15 * t * t));
            let mut wind = a.fx.obj(
                "spindrift",
                pt(pos, 2. + t * 13.),
                (1. + 0.14 * t) * wind_scale,
                angle + PI / 2. + t * 0.35,
                SNOW,
                0.68 - t * 0.39,
            );
            wind.pitch = -0.17 * t;
            a.fx.still.push(wind);
        }
    }
    for i in 0..32 {
        let seed = i as f32 * 2.39996;
        let radius = reach * (0.19 + 0.76 * (seed * 11.83).fract());
        let angle = seed + clock * (1.21 + 0.32 * seed.cos());
        let fall = (seed * 0.57 - age * (0.74 + 0.31 * seed.sin())).rem_euclid(1.);
        let p = pt(offset(a.p, polar(angle), radius), 4. + fall * 84.);
        let alpha = sat(fall * 5.) * sat((1. - fall) * 5.) * wind_scale;
        if i % 6 == 0 {
            a.fx.piece("snow", p, 0.55, angle, SNOW, 0.77 * alpha);
        } else {
            a.fx.piece("mote", p, 0.73, angle, SNOW, 0.91 * alpha);
        }
    }
}

pub(super) fn frost(a: &mut Arena, slot: usize, count: u8) {
    let f = &a.foes[slot];
    if count == 0 || f.hidden || f.structure || f.p == duel::ABSENT {
        return;
    }
    let level = count.min(3) as f32;
    // One small cluster per troop keeps a packed wave readable. Heroes
    // grow a pair of flanking crystals, then a snowflake at full stacks.
    if !a.hero_target(slot) {
        a.fx.piece("icicle", pt(f.p, f.z), 0.08 + 0.063 * level, 0., SNOW, 0.78);
        return;
    }
    let scale = f.scale.max(1.);
    let angle = facing(sub(f.p, a.p)) + 0.4;
    let height = (0.064 + 0.134 * level) * scale;
    for sign in [-1., 1.] {
        let yaw = angle + sign * PI / 2.;
        let at = offset(f.p, polar(yaw), 14. * scale);
        a.fx.piece("icicle", pt(at, f.z), height, yaw, WHITE, 0.84);
    }
    if count >= 3 {
        a.fx.piece(
            "snow",
            pt(f.p, f.z + 1.8),
            1.97 * scale,
            a.time * 0.81,
            SNOW,
            0.96,
        );
    }
}

pub(super) fn shatter(a: &mut Arena) {
    let origin = a.chest();
    a.fx.flash(origin, 31., SNOW);
    let reach = ground_radius(a.z);
    let scale = reach / STORM_RADIUS;
    if reach > 0. {
        a.fx.shock(a.p, reach, SNOW, 0.26);
        let edge = a.fx.obj("rim", pt(a.p, 1.4), reach / 104., 0., SNOW, 0.98);
        a.fx.fade(edge, reach / 104., [0.; 3], 0., 0., 0.24);
        let crack =
            a.fx.obj("rime", pt(a.p, 1.9), 2.23 * scale, a.yaw, WHITE, 0.95);
        a.fx.fade(crack, 2.48 * scale, [0.; 3], 0., 0., 0.74);
    }
    // Heavy splinters tumble out from the armor. A lower, faster layer
    // of wind sweeps to the perimeter without lingering on the caster.
    for i in 0..18 {
        let yaw = a.yaw + i as f32 * TAU / 18.;
        let d = polar(yaw);
        let size = 0.33 + 0.23 * (yaw * 3.).sin().abs();
        let mut shard = a.fx.obj("shard", origin, size, yaw, WHITE, 1.);
        shard.tilt_at = 9.;
        shard.pitch = yaw;
        let velocity = pt(mul(d, 185. + 220. * size), 95. + 75. * (yaw * 5.).cos());
        a.fx.fade(shard, 0.04, velocity, 730., 12., 0.54);
        if reach <= 0. {
            continue;
        }
        let at = pt(offset(a.p, d, 25. * scale), 3.);
        let wind =
            a.fx.obj("spindrift", at, 0.64 * scale, yaw + PI / 2., SNOW, 0.83);
        a.fx.fade(
            wind,
            1.18 * scale,
            pt(mul(d, (reach - 25. * scale) / 0.32), 36.),
            0.,
            0.,
            0.32,
        );
    }
}

#[test]
fn skyfall_does_not_warn_grounded_targets_beyond_the_sphere() {
    assert_eq!(ground_radius(0.), STORM_RADIUS);
    assert_eq!(ground_radius(126.), 168.);
    assert_eq!(ground_radius(220.), 0.);
}

#[test]
fn frost_crystals_grow_per_stack_and_leave_no_trail_during_mirage() {
    use crate::tests::{art, start};
    let (mut scene, mut f) = start();
    f.select(&mut scene, art(), Colossus, true);
    let a = &mut f.roster.a;
    let crystal = a.fx.def_for("icicle");
    let mut previous = 0.;
    for stacks in 1..=3 {
        a.fx.tick();
        frost(a, 0, stacks);
        let height = a.fx.still.iter().find(|o| o.def == crystal).unwrap().scale;
        assert!(height > previous);
        previous = height;
    }
    a.foes[0].hidden = true;
    a.fx.tick();
    frost(a, 0, 3);
    assert!(a.fx.still.is_empty());
}
