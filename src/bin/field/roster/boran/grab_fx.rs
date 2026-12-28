//! A tight spiral at the knuckles. The captive stays readable through the lift.
use super::*;

const VIOLET: Tint = [130, 74, 255];

pub(super) fn trail(
    a: &mut Arena,
    snatch: bool,
    throwing: bool,
    f: f32,
    old: Point,
    hand: Point,
    aim: V,
    caught: bool,
) {
    if caught {
        a.fx.flash(hand, 17., LILAC);
        a.fx.burst(hand, 9, VIOLET, 92.);
        a.fx.shock(a.p, 45., VIOLET, 0.19);
    }
    let release = throwing && f == 14.;
    if release {
        a.fx.flash(hand, 24., WHITE);
        a.fx.burst(hand, 13, LILAC, 143.);
        a.fx.shock(a.p, 62., LILAC, 0.22);
        a.fx.debris("shard", pt(offset(a.p, aim, 23.), 1.), 8, VIOLET, 70.);
    }
    if !(snatch && (7.0..=23.).contains(&f) || throwing && (4.0..=19.).contains(&f)) {
        return;
    }
    let force = sat(1. - (f - 14.).abs() / 10.);
    a.fx.glow(hand, VIOLET, force * 0.68);
    a.fx.streak(old, hand, 4. * force, VIOLET, 0.67);
    a.fx.star(hand, 5. * force, WHITE, 0.84);
    let tangent = side(aim);
    for sign in [-1., 1.] {
        let mut last = hand;
        for i in 1..=6 {
            let u = i as f32 / 6.;
            let theta = 4.8 * u - f * 0.51;
            let r = sign * force * (8. + 6. * u);
            let p = mix3(hand, old, u);
            let pos = offset(offset(xy(p), aim, -u * 24.), tangent, theta.cos() * r);
            let next = pt(pos, p[2] + theta.sin() * r);
            a.fx.streak(
                last,
                next,
                1.7 * force,
                if i < 3 { WHITE } else { LILAC },
                0.9 - u * 0.6,
            );
            last = next;
        }
    }
}

pub(in crate::roster) fn impact(a: &mut Arena, at: Point) {
    a.fx.shock(xy(at), 78., VIOLET, 0.22);
    a.fx.flash(at, 28., WHITE);
    a.fx.burst(at, 16, LILAC, 182.);
    a.fx.debris("shard", pt(xy(at), 1.), 10, LILAC, 118.);
}
