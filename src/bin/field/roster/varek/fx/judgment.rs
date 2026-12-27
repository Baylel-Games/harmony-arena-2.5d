use super::*;

const MARK: f32 = 8.;
const HIT: f32 = 29.;

pub(super) fn draw(a: &mut Arena, c: &Cast) {
    let f = c.f;
    let fx = &mut a.fx;
    let light = gate(f, 2., 8., 32., 46.);
    if light > 0. {
        let p = model::hand(c, f);
        let flare = gate(f, 5., 8., 8., 13.) + gate(f, 17., 22., 24., 28.5);
        fx.glow(p, GOLD, 0.7 * light);
        fx.star(p, 7. + 10. * flare, IVORY, light);
        for i in 0..7 {
            let t = f * 0.18 + i as f32 * 2.4;
            let h = 3. + (t * 1.33).sin() * 9.;
            let orb = offset(xy(p), polar(t), 6. + h * 0.46);
            fx.piece("mote", pt(orb, p[2] + h), 0.51, 0., WAX, light);
        }
    }
    if f == 26. || f == 67. {
        dust(fx, a.p, mul(c.axis, -1.), if f == 26. { 1. } else { 0.65 });
    }
    if f < MARK {
        return;
    }
    let q = f - HIT;
    let p = c.goal;
    if f < 65. {
        let charge = smooth((f - MARK) / 17.);
        let open = 1. - (1. - sat((f - MARK + 0.85) / 8.)).powi(3);
        let radius = SEAL_RADIUS * open;
        let alpha = gate(f, MARK - 1., MARK + 2., 38., 65.);
        fx.piece(
            "varek-sigil",
            pt(p, 1.2),
            radius / 105.,
            (f - MARK) * 0.018,
            WHITE,
            alpha,
        );
        let inner = open * (SEAL_CORE + 24. * charge);
        fx.piece(
            "varek-dial",
            pt(p, 2.2),
            inner / 69.,
            0.37 - (f - MARK) * 0.028,
            WHITE,
            alpha,
        );
        fx.ring(p, SEAL_CORE * open, WAX, charge * 0.73 * alpha);
        let dial = gate(f, 10., 14., 28., 31.);
        fx.ring(p, radius * (0.9 - 0.81 * charge), IVORY, dial);
        fx.glow(pt(p, 15.), GOLD, (0.64 + 0.59 * charge) * alpha);
        if q < 0. {
            fx.star(
                pt(p, 3.),
                7. + 14. * gate(f, 7.8, 10.5, 11., 15.),
                IVORY,
                alpha,
            );
        }
    }
    let rush = gate(f, 13., 26., 32., 55.);
    if rush > 0. {
        let radius = 27. + 31. * smooth((f - 17.) / 11.);
        for i in 0..10 {
            let ray = offset(p, polar(i as f32 * 2.4), radius * grain(19 + i));
            let h = 10. + 139. * smooth(-q / 17.) + 31. * grain(i + 8);
            let shift = (f * 0.22 + i as f32 * 1.7).sin();
            let top = h + 235. + 128. * grain(i + 23);
            fx.streak(
                pt(ray, h),
                pt(ray, top),
                3.5,
                if i % 4 == 0 { IVORY } else { GOLD },
                rush * (0.23 + 0.1 * shift),
            );
        }
    }
    let show = gate(f, 15., 21., 40., 58.);
    if show > 0. {
        let fall = sat((f - 15.) / 14.);
        let lift = (1. - fall) * (1. + 0.53 * fall) * 340.;
        let flash = gate(f, 27.5, 29.4, 29.5, 36.);
        let scale = 1. + 0.12 * (1. - fall) - 0.05 * smooth((f - 36.) / 19.);
        let centre = pt(p, lift + 149. * scale);
        // Face the viewer while the point stays pinned to its world target.
        // As the top and the guard burn back, hold the last frame, not a loop.
        let mut cross = fx.obj(
            "varek-cross",
            pt(p, lift + 109. * scale),
            scale,
            -a.view_angle,
            WHITE,
            show,
        );
        cross.pitch = -PI * 0.5;
        cross.speed = 0.;
        cross.phase = (5. * smooth((f - 39.) / 16.)).round() / 24.;
        fx.still.push(cross);
        fx.star(
            centre,
            19. + 4. * (f * 0.47).sin() + 16. * flash,
            IVORY,
            show,
        );
        fx.star(pt(p, lift + 4.), 15. + flash * 17., WAX, rush);
    }
    // Glints leave the rim, then travel up the falling shafts.
    for i in 0..36 {
        let high = i >= 16;
        let start = if high { 20. } else { 9. } + 21. * grain(i);
        let u = (f - start) / (13. + 14. * grain(42 + i));
        if !(0. ..1.).contains(&u) {
            continue;
        }
        let orbit = polar(i as f32 * 2.4 + u * 0.13);
        let radius = if high {
            17. + grain(i + 18) * 62.
        } else {
            91. + 17. * grain(i + 36)
        };
        let h = if high { 22. + 168. * grain(i + 23) } else { 2. };
        let pos = pt(
            offset(p, orbit, radius),
            h + u * (12. + 32. * grain(i + 30)),
        );
        let fade = (PI * u).sin();
        if i % 4 == 0 {
            fx.star(pos, 5. + 2. * fade, IVORY, fade);
        } else {
            fx.piece("mote", pos, 0.48 + 0.27 * fade, 0., GOLD, fade);
        }
    }
    if q >= 0. {
        strike(fx, p, q);
    }
}

fn strike(fx: &mut Effects, p: V, q: f32) {
    let u = sat((q + 0.1) / 18.);
    let radius = 12. + 126. * (1. - (1. - u).powf(2.4));
    fx.ring(p, radius, IVORY, 1. - u);
    fx.ring(p, radius * 1.16, GOLD, (1. - u) * 0.85);
    let fracture = smooth(q / 6.);
    fx.piece(
        "rime",
        pt(p, 1.8),
        1.45 * fracture,
        0.,
        [255, 164, 64],
        1. - smooth(q / 43.),
    );
    if q == 0. {
        let mid = pt(p, 9.);
        fx.flash(mid, 53., IVORY);
        fx.glow(mid, GOLD, 2.);
        for i in 0..19 {
            let yaw = i as f32 * 2.4;
            let dir = polar(yaw);
            let speed = 64. + 204. * grain(i);
            let tint = if i % 3 == 0 { IVORY } else { GOLD };
            let mut ray = fx.obj("dart", mid, 0.51 + 0.61 * grain(19 + i), yaw, tint, 1.);
            ray.pitch = -0.5;
            let v = pt(mul(dir, speed), 75. + 204. * grain(43 + i));
            fx.fade(ray, 0.03, v, 524., 0., 0.44);
        }
    }
}
