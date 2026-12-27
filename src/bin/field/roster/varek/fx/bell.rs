//! The flail is attached to the actor. Everything after first contact
//! belongs to the chime, with a fixed suspension point and live seals.
use super::*;
use susuki::scene::SLICE_THICK;

const WINE: Tint = [168, 29, 55];
const BRASS: Tint = [255, 141, 42];

pub(super) fn swing(a: &mut Arena, c: &Cast) {
    let f = c.f;
    if f > 42. {
        // The free hand calls the bell as the weapon is reeled in.
        let palm = a.socket(1);
        let rise = gate(f, 42., 49., 52., 59.);
        a.fx.star(raise(palm, 5.), 9. + 10. * rise, IVORY, rise);
        a.fx.glow(palm, GOLD, rise * 1.16);
    }
    let fx = &mut a.fx;
    if f == 19. || f == 36. {
        dust(
            fx,
            a.p,
            mul(c.axis, -1.),
            if f == 19. { 0.78 } else { 1.22 },
        );
    }
    let charge = gate(f, 2., 17., 36., 45.);
    if charge <= 0. {
        return;
    }
    let stroke = gate(f, 19., 24., 36., 40.);
    let hand = model::hand(c, f);
    fx.glow(hand, BRASS, charge * 0.86);
    fx.star(hand, 7. + 10. * stroke, WAX, charge);
    for i in 0..6 {
        let t = f * 0.23 + i as f32 * TAU / 6.;
        let r = 6. + 8. * (1. - stroke);
        let p = pt(offset(xy(hand), polar(t), r), hand[2] + t.cos() * r);
        fx.piece(
            "mote",
            p,
            0.68,
            0.,
            if i % 2 == 0 { GOLD } else { STEEL },
            charge,
        );
    }
    if stroke < 0.01 {
        return;
    }

    // Sample the extended weapon, including the entry and the recoil.
    // Separate the warm edge and the silver hairline around a white core.
    let duration = (f - 19.).min(6.6);
    let steps = (duration * 3.35).ceil() as usize;
    let mut head = model::mace(c, f, None);
    let mut outside = head;
    let mut inside = head;
    let crack = gate(f, BELL_HIT - 3., BELL_HIT, BELL_HIT + 1., BELL_HIT + 5.);
    fx.star(head, 17. + 18. * crack, IVORY, stroke);
    fx.glow(head, GOLD, (1.35 + 0.48 * crack) * stroke);
    // At 480 units the heavy tip can leave the viewport. Trace two
    // shorter gold arcs directly from the turning links as well.
    for (joint, length) in [(7, 3.2), (14, 4.7)] {
        let mut at = model::link(c, f, joint);
        fx.star(at, 8. + 6. * crack, WAX, stroke);
        for i in 1..=12 {
            let t = i as f32 / 12.;
            let prev = model::link(c, f - t * length, joint);
            fx.streak(
                prev,
                at,
                4.1,
                if i < 4 { IVORY } else { GOLD },
                stroke * (1. - t * t),
            );
            if i == 5 || i == 9 {
                fx.star(raise(prev, t * 9.), 7. - 3. * t, WAX, stroke * (1. - t));
            }
            at = prev;
        }
    }
    for i in 1..=steps {
        let u = i as f32 / steps as f32;
        let p = model::mace(c, f - u * duration, None);
        let reach = sub(xy(p), c.start);
        let radial = dir(reach);
        let flare = (u * PI).sin() * smooth(len(reach) / BELL_REACH);
        let alpha = stroke * (1. - u * u);
        let outer = pt(offset(xy(p), radial, 13. * flare), p[2] + 4. * flare);
        let inner = pt(offset(xy(p), radial, -18. * flare), p[2] - 4. * flare);
        ribbon(fx, p, head, true, alpha);
        fx.streak(p, head, 5., IVORY, alpha);
        fx.streak(outer, outside, 2., GOLD, alpha * 0.95);
        fx.streak(inner, inside, 2., STEEL, alpha * 0.82);
        if i % 5 == 2 {
            fx.star(outer, 9. - 4. * u, IVORY, alpha);
            fx.piece("mote", raise(inner, 11.), 0.78, 0., SCARLET, alpha);
        }
        head = p;
        outside = outer;
        inside = inner;
    }
}

pub(super) fn chime(a: &mut Arena, b: &Chime) {
    if b.marks.is_empty() {
        return;
    }
    let yaw = -a.view_angle;
    let fx = &mut a.fx;
    let f = b.f;
    toll(fx, b, yaw);
    // Keep every danger circle and falling cross, even when a monster
    // camp and an entire wave are marked together. Spend the spare slots
    // on embroidery, shafts of light and the tips of the impact crown.
    let detail = match b.marks.len() {
        1..=3 => 3,
        4..=6 => 2,
        7..=13 => 1,
        _ => 0,
    };
    for m in &b.marks {
        if f < BELL_LOCK {
            let z = m.target.and_then(|i| a.foes.get(i)).map_or(0., |t| t.z);
            sign(fx, pt(m.p, z), f, yaw, detail);
        } else {
            seal(fx, m.p, f, detail);
            if f > BELL_STRIKE - 17. {
                verdict(fx, m.p, f - BELL_STRIKE, yaw, detail);
            }
        }
    }
}

fn sign(fx: &mut Effects, base: Point, f: f32, yaw: f32, detail: u8) {
    let age = f - BELL_HIT;
    let bloom = gate(age, -1., 3., 4., 10.);
    let fall = smooth((f - BELL_LOCK + 5.) / 5.);
    let height = base[2] + 121. + 4. * (age * 0.25).sin();
    let p = pt(xy(base), 1.4 + height * (1. - fall));
    let size = 1. + 0.22 * bloom;
    let mut mark = fx.obj("varek-cross", p, 0.18 * size, yaw, WHITE, 1.);
    let tilt = -PI * 0.5 * (1. - fall);
    mark.pitch = tilt;
    mark.speed = 0.;
    fx.still.push(mark);
    let radius = 21. * size * (1. - fall) + BELL_RADIUS * fall;
    fx.rim(p, radius, yaw, tilt, GOLD, 0.96);
    if detail > 0 {
        fx.star(raise(p, 6.), 7. + 8. * bloom, IVORY, 0.93);
        fx.glow(p, GOLD, 0.72 + 0.38 * bloom);
    }
    if detail >= 2 {
        let right = side(polar(yaw));
        for dir in [-1., 1.] {
            let at = |r: f32| pt(offset(xy(p), right, dir * r * size), p[2]);
            fx.streak(at(23.), raise(at(33.), 2.), 4., WAX, 0.88 * (1. - fall));
        }
    }
}

fn toll(fx: &mut Effects, b: &Chime, yaw: f32) {
    let t = b.f - BELL_LOCK;
    let show = gate(t, -17., -8., 10., 21.);
    if show <= 0. {
        return;
    }
    let impact = gate(t, -2., 0., 1., 6.);
    let centre = offset(b.start, b.axis, 107.);
    let right = side(polar(yaw));
    let scale = 0.84 + 0.32 * show;
    let half = 24. * SLICE_THICK * scale;
    // Keep the pendulum clear of the caster's silhouette on a forward
    // shot, and below the top edge when the attack goes away from us.
    let depth = dot(b.axis, polar(yaw));
    let height = 143. + (depth * 69.).max(-39.) + 19. * (1. - show);
    let roll = 0.65 * (t * 0.367).sin() * gate(t, -16., -5., 0., 20.);
    // The top eye stays on its nail. Tilt about slice 24, then move the
    // centre along a pendulum arc to undo the eye's translation.
    let p = offset(centre, right, -half * roll.sin());
    let bottom = height - half * roll.cos();
    let mut bell = fx.obj("varek-bell", pt(p, bottom), scale, yaw, WHITE, show);
    bell.tilt_at = 24.;
    bell.roll = roll;
    bell.flash = 0.075 * impact;
    fx.still.push(bell);
    let hub = pt(centre, height);
    fx.star(raise(hub, half), 8. + 7. * impact, IVORY, show);
    fx.glow(raise(hub, half), GOLD, show * (0.68 + 0.34 * impact));
    let mut face = fx.obj("varek-sigil", hub, 0.71 * scale, yaw, WHITE, 0.86 * show);
    face.pitch = -PI * 0.5;
    fx.still.push(face);
    for delay in [0., 4.] {
        let u = (t - delay) / 15.;
        if (0. ..1.).contains(&u) {
            fx.rim(
                hub,
                80. + 54. * u,
                yaw,
                -PI * 0.5,
                if delay == 0. { WAX } else { STEEL },
                (1. - u) * show,
            );
        }
    }
    for i in 0..8 {
        let angle = i as f32 * TAU / 8. + t * 0.036;
        let pos = offset(centre, right, 85. * angle.cos());
        let s = pt(pos, height + 85. * angle.sin());
        fx.star(s, 4. + 4. * (angle * 2.).cos().abs(), IVORY, show);
    }
}

fn seal(fx: &mut Effects, p: V, f: f32, detail: u8) {
    let age = f - BELL_LOCK;
    let q = f - BELL_STRIKE;
    let fade = 1. - smooth((q - 6.) / 24.);
    let phase = sat(age / (BELL_STRIKE - BELL_LOCK));
    let lock = 1. - smooth(age / 7.);
    fx.piece(
        "varek-sigil",
        pt(p, 1.4),
        BELL_RADIUS / 105.,
        age * 0.015,
        WHITE,
        fade,
    );
    if detail == 0 {
        return;
    }
    fx.piece(
        "varek-dial",
        pt(p, 2.2),
        BELL_RADIUS / 88.,
        -age * 0.032,
        WHITE,
        fade,
    );
    fx.glow(pt(p, 8.), BRASS, (0.63 + 0.55 * lock) * fade);
    if q < 0. {
        // The outer edge is always the real hit radius. This smaller
        // ring counts down to the strike without moving the boundary.
        fx.ring(p, BELL_RADIUS * (1. - 0.86 * phase), IVORY, 0.9);
        if detail >= 2 {
            fx.star(pt(p, 5.), 10. + 12. * lock, IVORY, 1.);
            for i in 0..6 {
                let at = offset(p, polar(i as f32 * TAU / 6. + 0.24), BELL_RADIUS * 0.91);
                let h = 14. + 30. * lock + 31. * phase + 12. * (i as f32 + 0.2 * f).sin();
                fx.streak(pt(at, 2.), pt(at, h), 2., WAX, 0.58);
            }
        }
    }
}

fn verdict(fx: &mut Effects, p: V, q: f32, yaw: f32, detail: u8) {
    let light = gate(q, -17., -7., 4., 20.);
    let hit = gate(q, -1.5, 0., 1., 8.);
    let show = gate(q, -13., -8., 8., 20.);
    let right = side(polar(yaw));
    let t = sat((q + 13.) / 13.);
    let fall = t * (0.25 + 0.75 * t);
    let fade = smooth((q - 7.) / 13.);
    let lift = 282. * (1. - fall) + 32. * fade;
    let scale = 1.29 + 0.05 * hit - 0.22 * fade;
    let shaft = pt(p, lift + 109. * scale);
    let guard = raise(shaft, 40. * scale);
    if show > 0. {
        // Keep the entire upright silhouette through the afterglow.
        // The Q disintegration would leave two detached arms in mid-air.
        let mut cross = fx.obj("varek-cross", shaft, scale, yaw, WHITE, show);
        cross.pitch = -PI * 0.5;
        cross.speed = 0.;
        cross.phase = 0.;
        cross.flash = 0.26 * hit;
        fx.still.push(cross);
        if detail >= 2 {
            let behind = offset(p, polar(yaw), -4.);
            let mut edge = fx.obj(
                "varek-cross",
                pt(behind, shaft[2] - 4.),
                scale * 1.085,
                yaw,
                WINE,
                show * 0.82,
            );
            edge.pitch = -PI * 0.5;
            edge.speed = 0.;
            edge.phase = 0.;
            fx.still.push(edge);
            fx.star(guard, 19. + hit * 17., IVORY, show);
            fx.rim(guard, 39. + 13. * hit, yaw, -PI * 0.5, WAX, show * 0.84);
        }
    }
    if light > 0. {
        // The open sky and the straight shafts remain fixed over the
        // mark while the point of the cross falls all the way to z=0.
        let foot = pt(p, lift + 3.);
        // A translucent slab still writes depth in Susuki. Keep the
        // pillar behind the relief even when the camera rotates, or the
        // last faint frame will cut a hole through the centre of the cross.
        let back = offset(p, polar(yaw), -28.);
        let base = (foot[2] - 28. * susuki::app::SQUASH * SLICE_THICK).max(0.);
        fx.streak(
            pt(back, base),
            pt(back, 377.),
            32.,
            GOLD,
            (0.25 + 0.2 * hit) * light,
        );
        if detail > 0 {
            fx.star(foot, 18. + 36. * hit, IVORY, light);
        }
        if detail >= 2 {
            let width = 24. + 19. * hit;
            for sign in [-1., 1.] {
                let ray = offset(p, right, sign * width);
                fx.streak(pt(ray, lift + 7.), pt(ray, 362.), 3.6, WAX, light * 0.78);
            }
            fx.piece(
                "varek-dial",
                pt(p, 259.),
                1.28 * light,
                q * 0.046,
                WHITE,
                light,
            );
            if detail == 3 {
                let lip = |s: f32| pt(offset(p, right, s * 74. * light), 259.);
                fx.streak(lip(-1.), lip(1.), 3.8, IVORY, light * 0.91);
                for i in 0..6 {
                    let at = offset(p, polar(i as f32 * 2.4), 35. + 23. * grain(i));
                    let height = 24. + 115. * grain(i + 8) + 60. * (1. - fall);
                    let glow = 0.32 + 0.15 * (q * 0.38 + i as f32).sin();
                    fx.streak(
                        pt(at, height),
                        pt(at, height + 215.),
                        3.,
                        GOLD,
                        light * glow,
                    );
                }
            }
        }
    }
    if (0. ..22.).contains(&q) {
        crown(fx, p, q, detail);
    }
}

fn crown(fx: &mut Effects, p: V, q: f32, detail: u8) {
    let u = q / 22.;
    let open = 1. - (1. - u).powi(3);
    let light = 1. - smooth(u);
    fx.glow(pt(p, 24.), GOLD, 1.93 * light);
    if detail == 0 {
        return;
    }
    fx.ring(p, 15. + 81. * open, IVORY, light);
    if detail >= 2 {
        fx.ring(p, 24. + 94. * open, BRASS, light);
    }
    let count = match detail {
        3 => 12,
        2 => 8,
        _ => 4,
    };
    for i in 0..count {
        let yaw = i as f32 * TAU / count as f32;
        let tall = i % 2 == 0;
        let c = if tall { IVORY } else { GOLD };
        let height = if tall { 2.24 } else { 1.34 };
        let scale = height * (0.2 + 0.8 * smooth(q / 4.)) * light;
        let at = offset(p, polar(yaw), 12. + 69. * open);
        let z = 2. + 26. * (PI * u).sin() + 5. * scale;
        let mut spike = fx.obj("dart", pt(at, z), scale, yaw, c, light);
        spike.tilt_at = 4.;
        spike.pitch = -1.13 + 0.39 * open;
        fx.still.push(spike);
        if detail == 3 && tall {
            fx.star(pt(at, z + 22. * scale), 8., WAX, light);
        }
    }
}
