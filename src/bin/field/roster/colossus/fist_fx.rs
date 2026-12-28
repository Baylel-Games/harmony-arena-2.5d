//! Frost Fists. The compressed front leaves the knuckles in world space.
//! The raised crest and tumbling chips keep their depth as the camera turns.
use super::*;

const BLUE: Tint = [104, 194, 255];

pub(super) fn punch(a: &mut Arena, i: usize, axis: V, contact: f32) {
    if !(-0.115..0.096).contains(&contact) {
        return;
    }
    // Damage begins three frames before the jab reaches full extension.
    // Send the burst along its line of travel, away from the raised fist.
    let socket = a.socket(i);
    let at = offset(a.p, axis, 51.);
    let hand = pt(at, if i == 0 { 44. } else { 40. });
    let pressure = smooth(1. - contact.abs() / 0.114);
    a.fx.glow(socket, ICE, 0.78 * pressure);
    a.fx.orb(socket, 5. + 6. * pressure, BLUE, 0.61 * pressure);
    if !cross_at(contact, 0.) {
        return;
    }
    let hook = i == 1;
    let yaw = facing(axis);
    a.fx.flash(hand, 21., SNOW);
    let half = brawler::ARC[i].to_radians() * 0.5;
    let reach = brawler::REACH[i];
    for k in -4..=4 {
        let x = k as f32 * 0.225;
        let angle = yaw + half * x;
        let d = polar(angle);
        let life = 0.18 + 0.035 * x.abs();
        let end = a.reach(a.p, d, reach, 1.);
        let r = dist(a.p, end);
        if r < 31. {
            continue;
        }
        let at = offset(a.p, d, 29.);
        let bright = 1. - x.abs() * 0.48;
        let speed = mul(d, (r - 29.) / life);
        // A bank of compacted powder rolls out below the airborne ice.
        let mut crest = a.fx.obj(
            "spindrift",
            pt(at, 21.),
            0.28,
            angle + PI * 0.5,
            SNOW,
            bright,
        );
        crest.pitch = if hook { -0.22 } else { 0.22 };
        a.fx.fade(crest, 0.77, pt(speed, 38.), 1150., 0., life);
        let mut chip =
            a.fx.obj("shard", hand, 0.18 + 0.19 * bright, angle, ICE, 0.96);
        chip.tilt_at = 9.;
        chip.pitch = 3.2 * x;
        let tumble = if k % 2 == 0 { 14. } else { -11. };
        let velocity = pt(mul(sub(end, xy(hand)), 3.2), 34. + 81. * (x * 9.).sin());
        a.fx.fade(chip, 0.025, velocity, 730., tumble, 0.31);
    }
}

pub(super) fn slam(a: &mut Arena, center: V, radius: f32, heavy: bool) {
    let life = if heavy { 0.26 } else { 0.17 };
    let floor = pt(center, 1.6);
    let crack = a.fx.obj(
        "rime",
        floor,
        0.53,
        a.yaw,
        SNOW,
        if heavy { 0.89 } else { 0.54 },
    );
    a.fx.fade(crack, radius / 48., [0.; 3], 0., 0., life * 1.48);
    let ring = a.fx.obj("rim", floor, 0.12, a.yaw, ICE, 0.96);
    a.fx.fade(ring, radius / 104., [0.; 3], 0., 0., life);
    a.fx.flash(pt(center, 7.), if heavy { 33. } else { 21. }, SNOW);
    a.fx.debris(
        "shard",
        floor,
        if heavy { 15 } else { 7 },
        ICE,
        if heavy { 205. } else { 155. },
    );
    for k in 0..12 {
        let angle = a.yaw + TAU * k as f32 / 12.;
        let d = polar(angle);
        let p = pt(offset(center, d, 16.), 1.5);
        let plume = a.fx.obj(
            "spindrift",
            p,
            0.29,
            angle + PI * 0.5,
            SNOW,
            if heavy { 0.92 } else { 0.56 },
        );
        let lift = if heavy { 105. } else { 64. };
        let velocity = pt(mul(d, (radius - 16.) / life), lift);
        a.fx.fade(plume, 1.04, velocity, 2. * lift / life, 0., life);
    }
}
