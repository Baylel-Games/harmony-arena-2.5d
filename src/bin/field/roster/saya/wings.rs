//! Short world-space telegraphs remain visible from either side.
use super::*;

pub(super) fn wake(a: &mut Arena, from: V, t: f32) {
    let b = pt(from, a.z + 21.);
    if pulse(t, 0.04167) {
        a.trail(RED, 0.45, 0.115);
        a.fx.burst(b, 3, SILK, 54.);
    }
    let dir = polar(a.yaw);
    for side_sign in [-1., 1.] {
        let q = offset(a.p, side(dir), side_sign * 13.);
        a.fx.streak(
            pt(offset(q, dir, -38.), a.z + 31.),
            pt(q, a.z + 18.),
            2.3,
            RED,
            0.77,
        );
    }
}
pub(super) fn landing(a: &mut Arena, at: V, left: u32, hint: Landing) {
    let tint = match hint {
        Landing::Empty => RED,
        Landing::Bounce => SILK,
        Landing::Ground => [108, 237, 220],
    };
    a.fx.ring(at, FOOT, tint, 0.95);
    let distance = dist(a.p, at);
    let d = if distance < 1. {
        a.aim
    } else {
        towards(a.p, at)
    };
    // Different shapes remain readable even without distinguishing hue.
    // The rebound mark lifts off the floor. A final strike stays flat.
    match hint {
        Landing::Empty => a.fx.sight(at, 16., RED, -a.time * 2.),
        Landing::Bounce => {
            for sign in [-1., 1.] {
                let q = offset(at, side(d), sign * 13.);
                a.fx.streak(pt(q, 4.), pt(at, 24.), 3.2, SILK, 0.98);
            }
        }
        Landing::Ground => a.fx.ring(at, FOOT * 0.64, tint, 0.87),
    }
    // Keep the original three guide dots for short dives and their spacing
    // on longer paths. Use the actual wall-clipped landing point.
    let segments = ((4. * distance / SHORT_DIVE).round() as usize).max(4);
    for i in 1..segments {
        let p = mix(a.p, at, i as f32 / segments as f32);
        a.fx.orb(pt(p, 2.), 1.8, tint, 0.72);
    }
    for i in 0..left {
        let q = offset(a.p, side(d), if i == 0 { -12. } else { 12. });
        a.fx.piece(
            "saya-feather",
            pt(q, a.z + 100.),
            0.54,
            facing(d),
            WHITE,
            0.97,
        );
    }
}
// Retain the short edge across fixed substeps. A one-tick line can be
// completely skipped when two 120 Hz steps render as a single display frame.
fn thread(a: &mut Arena, from: Point, to: Point, shade: Tint, opacity: f32, life: f32) {
    let n = a.fx.still.len();
    a.fx.streak(from, to, 4., shade, opacity);
    while a.fx.still.len() > n {
        let o = a.fx.still.pop().unwrap();
        let size = o.scale;
        a.fx.fade(o, size, [0.; 3], 0., 0., life);
    }
}

/// Follow the striking toe through its own swing. Use the same sampled
/// frame as the rendered leg; never draw a trail between two different clips.
pub(super) fn heel(a: &mut Arena, slot: usize, before: f32) {
    let p = a.current();
    let from = a.fx.socket(p.id, before, a.feet(), a.yaw, a.scale, slot);
    let to = a.socket(slot);
    let reach = dist(xy(from), xy(to)).hypot(from[2] - to[2]);
    if (1.3..38.).contains(&reach) {
        thread(a, from, to, RED, 0.81, 0.067);
        thread(a, mix3(from, to, 0.24), to, SILK, 0.9, 0.037);
    }
}

pub(super) fn arc(a: &mut Arena, axis: V, r: f32, h: f32, reverse: bool) {
    let sign = if reverse { -1. } else { 1. };
    let boot = a.socket(if reverse { 2 } else { 3 });
    // The full reach stays visible. Taper the outer edge, and connect
    // the point of contact back to the actual kicking foot.
    let at = |x: f32| {
        pt(
            offset(a.p, polar(facing(axis) + x * sign), r * (1. - x * x * 0.2)),
            h + x * h * 0.4,
        )
    };
    let edge: [Point; 10] = std::array::from_fn(|i| at(i as f32 * 1.6 / 9. - 0.8));
    let end = at(0.);
    let mid = raise(mix3(boot, end, 0.52), 3.5);
    thread(a, boot, mid, SILK, 0.82, 0.078);
    thread(a, mid, end, RED, 0.74, 0.082);
    for (i, pair) in edge.windows(2).enumerate() {
        let alpha = 0.73 - (i as f32 - 4.).abs() * 0.108;
        thread(
            a,
            pair[0],
            pair[1],
            if i < 5 { RED } else { SILK },
            alpha,
            0.082,
        );
    }
    a.fx.burst(boot, 4, SILK, 37.);
}
pub(super) fn guard(a: &mut Arena, t: f32) {
    let p = a.chest();
    for i in 0..3 {
        let d = polar(i as f32 * TAU / 3. + t * 8.);
        let at = pt(offset(a.p, d, 35.), p[2] + (i as f32 - 1.) * 12.);
        a.fx.piece("saya-feather", at, 0.96, facing(side(d)), WHITE, 1.);
    }
    a.fx.rim(p, 39., t * 7., 0.6, SILK, 0.85);
    a.fx.ring(a.p, 38., RED, 0.7);
}
pub(super) fn windup(a: &mut Arena, start: V, d: V) {
    let end = a.reach(start, d, KICK, RADIUS);
    a.fx.ring(start, 35., RED, 0.96);
    a.fx.ring(end, 25., SILK, 0.78);
    for i in 0..8 {
        let u = (i as f32 + (a.time * 6.).fract()) / 8.;
        let q = mix(start, end, u);
        a.fx.streak(pt(q, 5.), pt(offset(q, d, 11.), 5.), 2.8, SILK, 0.83);
    }
    for sign in [-1., 1.] {
        let q = offset(offset(end, d, -23.), side(d), 12. * sign);
        a.fx.streak(pt(q, 4.), pt(end, 4.), 3., RED, 0.9);
    }
}
