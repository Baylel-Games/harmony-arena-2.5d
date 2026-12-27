//! The actual end of the chain drives the light, not a second projectile.
//! Timings here are in authored frames, including intermediate half steps.
use super::super::grip::SNARE_GAP;
use super::*;
use susuki::scene::SLICE_THICK;

const WINE: Tint = [184, 34, 68];
const BRASS: Tint = [255, 187, 67];
const WIND: Tint = [131, 173, 255];

// Draw a short, tapered wake along the mace's actual path. Never sample
// across a reversal: the returning mace should not paint the outgoing arc.
fn tip_wake(a: &mut Arena, c: &Cast, start: f32, span: f32, strength: f32, edge: Tint) {
    let length = (c.f - start).min(span);
    if strength < 0.02 || length <= 0. {
        return;
    }
    let sample = |a: &Arena, t| match c.kind {
        Move::Vault => model::vault_tip(c, t),
        _ => model::tether(a, c, t),
    };
    let mut head = sample(a, c.f);
    let mut fringe = head;
    a.fx.glow(head, edge, 0.88 * strength);
    for i in 1..=7 {
        let u = i as f32 / 7.;
        let past = sample(a, c.f - u * length);
        let arc = (u * PI).sin();
        let light = strength * (1. - u * u);
        let outer = pt(offset(xy(past), side(c.axis), 6. * arc), past[2] + 7. * arc);
        ribbon(&mut a.fx, past, head, false, light);
        a.fx.streak(fringe, outer, 4., edge, 0.8 * light * arc);
        head = past;
        fringe = outer;
    }
}

pub(super) fn vault(a: &mut Arena, c: &Cast) {
    let f = c.f;
    if f >= 8. && !c.hit {
        if f == 8. {
            dust(&mut a.fx, xy(model::vault_tip(c, f)), c.axis, 0.52);
        }
        return;
    }
    if f < 10. {
        // Let the downward stroke fade at the contact point for two
        // frames, without following the tip back up the retracting chain.
        let snap = Cast { f: f.min(8.), ..*c };
        let power = gate(f, 0., 3., 8., 10.);
        tip_wake(a, &snap, 0., 3.1, power, STEEL);
        a.fx.star(model::vault_tip(c, snap.f), 6. + 4. * power, PEARL, power);
    }
    if f < 8. {
        return;
    }
    let age = f - 8.;
    if age < 9. {
        let impact = model::vault_tip(c, 8.);
        if f == 8. {
            contact(&mut a.fx, Move::Vault, impact);
        }
        let open = 1. - (1. - age / 9.).powi(2);
        a.fx.rim(
            impact,
            7. + 27. * open,
            facing(c.axis),
            0.16,
            ICE,
            1. - open,
        );
    }
    tip_wake(a, c, 8., 2.4, 0.68 * gate(f, 8., 11., 16., 23.), ICE);

    // Two silver streamers open sideways below the boots. Trace only the
    // flight since impact, so a rebound high in the air has no floor FX.
    let lift = gate(f, 8., 11., 17., 25.);
    if lift <= 0. {
        return;
    }
    let feet = a.feet();
    a.fx.glow(raise(feet, 10.), ICE, 0.96 * lift);
    for sign in [-1., 1.] {
        let wake = |u: f32| {
            let dt = u * age.min(8.) / 60.;
            let height = (feet[2] - dt * (a.vz + 0.5 * G * dt)).max(0.);
            let p = offset(xy(feet), a.vel, -dt);
            let arc = (u * PI).sin();
            let pos = local(p, c.axis, sign * (9. + 16. * arc), sign * (4. - 16. * u));
            pt(pos, height + 12. * (1. - u))
        };
        let mut last = wake(0.);
        for j in 1..=6 {
            let u = j as f32 / 6.;
            let p = wake(u);
            let alpha = lift * (1. - 0.94 * u * u);
            a.fx.streak(last, p, 4., ICE, alpha);
            a.fx.streak(raise(last, 2.), raise(p, 2.), 1.6, PEARL, alpha);
            last = p;
        }
        let t = sat((age - if sign > 0. { 1. } else { 4. }) / 10.);
        a.fx.star(wake(t), 6., SNOW, lift * (t * PI).sin());
    }
}

pub(super) fn snare(a: &mut Arena, c: &Cast) {
    let f = c.f;
    let tip = model::tether(a, c, f);
    if f <= 14. {
        let alpha = smooth((f - 1.) / 5.);
        tip_wake(a, c, 0., 3.2, alpha, BRASS);
        a.fx.star(raise(tip, 4.), 7. + 5. * alpha, WAX, alpha);
    }
    if c.hit && (14. ..=34.).contains(&f) {
        if f < 19. {
            tip_wake(a, c, 14., 1.8, smooth((19. - f) / 2.), CRIMSON);
        }
        cuff(a, c, tip);
    }
    let release = if c.hit { 34. } else { 14. };
    if f > release {
        // A miss retracts cleanly with no false impact or target marker.
        let fade = gate(f - release, 0., 3., 10., 17.);
        tip_wake(a, c, release, 2.5, 0.62 * fade, STEEL);
    }
}

fn cuff(a: &mut Arena, c: &Cast, tip: Point) {
    let f = c.f;
    // At frame 34 the grip has already released its target slot. The mace
    // still marks the final height for the last glints on the opening cuff.
    let z = c
        .target
        .and_then(|i| a.foes.get(i))
        .map_or(tip[2], |t| t.z + 42.);
    let centre = pt(c.goal, z);
    let wind = smooth((f - 14.) / 4.);
    let closing = gate(f, 14., 18., 19., 24.);
    let fade = smooth((35. - f) / 3.);
    // At point-blank range the mace turns a tighter circle. Follow its
    // true radius while winding, then seat the band outside the torso.
    let orbit = dist(xy(tip), c.goal);
    let r = orbit + (20. - orbit) * smooth((f - 18.) / 2.);
    let yaw = facing(c.axis);
    let fx = &mut a.fx;
    fx.glow(tip, BRASS, 0.58 + 0.72 * closing);
    // Start on the near side and lay down each link in the mace's wake,
    // with the same local Z axis and pivot as the links on the weapon.
    let at = |t: f32| {
        let angle = t * TAU;
        let base = offset(c.goal, polar(yaw + PI + angle), r);
        pt(base, z + 4. * angle.sin())
    };
    const LINKS: usize = 16;
    for i in 0..LINKS {
        let amount = sat(wind * LINKS as f32 - i as f32);
        if amount <= 0. {
            break;
        }
        let p = at(i as f32 / LINKS as f32);
        let q = at((i + 1) as f32 / LINKS as f32);
        let delta = sub(xy(q), xy(p));
        let mid = mix3(p, q, 0.5);
        let scale = len(delta).hypot(q[2] - p[2]) / 8.6;
        let mut link = fx.obj(
            if i % 2 == 0 { "iron-0" } else { "iron-1" },
            raise(mid, -2.5 * SLICE_THICK * scale),
            scale,
            facing(delta),
            WHITE,
            fade * amount,
        );
        link.tilt_at = 2.5;
        link.pitch = len(delta).atan2(q[2] - p[2]);
        link.roll = 0.0001;
        link.flash = 0.4 * closing;
        fx.still.push(link);
    }
    let light = wind * fade;
    if light > 0.02 {
        fx.rim(centre, r + 4., yaw + PI * 0.5, 0.43, WINE, light);
        fx.rim(
            raise(centre, 2.),
            r + 2.,
            yaw + PI * 0.5,
            -0.43,
            BRASS,
            light,
        );
        for i in 0..4 {
            let p = at(i as f32 * 0.25);
            fx.star(p, if i == 0 { 9. + 7. * closing } else { 6. }, WAX, light);
        }
    }
    // Two short strokes drag behind the held body, vanishing as it comes
    // to rest. A target already inside the catch distance has no drag.
    let pull = gate(f, 18., 22., 29., 34.) * smooth((dist(c.goal, c.start) - SNARE_GAP) / 64.);
    if pull > 0. {
        for sign in [-1., 1.] {
            let p = local(c.goal, c.axis, sign * r * 0.75, 4.);
            let q = offset(p, c.axis, pull * 46.);
            fx.streak(pt(p, z - 6.), pt(q, z - 9.), 4., CRIMSON, pull * 0.86);
            fx.streak(pt(p, z - 2.), pt(q, z - 4.), 2., WAX, pull);
        }
    }
    if f == 34. {
        // Release particles keep their world positions on a follow-up cast.
        for i in 0..8 {
            let p = at(i as f32 / 8.);
            let dir = towards(c.goal, xy(p));
            let o = fx.obj(
                "mote",
                p,
                0.89,
                0.,
                if i % 2 == 0 { BRASS } else { STEEL },
                1.,
            );
            fx.fade(
                o,
                0.04,
                pt(mul(dir, 64.), 34. + grain(i) * 58.),
                462.,
                0.,
                0.19,
            );
        }
    }
}

pub(super) fn pursuit(a: &mut Arena, c: &Cast) {
    let f = c.f;
    if f < 9. {
        tip_wake(a, c, 0., 2.8, gate(f, 0., 2., 6., 9.), ICE);
    } else if f > 11.5 {
        tip_wake(a, c, 11.5, 2., 0.63 * gate(f, 11.5, 15., 18., 23.), WIND);
    }
    if f == 6. {
        let tip = model::tether(a, c, f);
        // A tilted pair of arcs opens at the anchor before the hunter flies.
        a.fx.flash(tip, 22., PEARL);
        a.fx.glow(tip, ICE, 1.55);
        for sign in [-1., 1.] {
            let mut arc = a.fx.obj(
                "sweep",
                tip,
                0.19,
                facing(c.axis) + sign * PI * 0.5,
                if sign > 0. { WIND } else { SNOW },
                0.97,
            );
            arc.pitch = sign * 0.86;
            a.fx.fade(arc, 0.86, [0.; 3], 0., sign * 2.9, 0.17);
        }
        for i in 0..8 {
            let theta = i as f32 * TAU / 8.;
            let dir = side(c.axis);
            let across = theta.cos();
            let along = -0.28 - 0.36 * grain(i);
            let v = pt(add(mul(c.axis, along), mul(dir, across)), theta.sin());
            let mut spark = a.fx.obj("dart", tip, 0.38, facing(xy(v)), SNOW, 1.);
            spark.pitch = -v[2].atan2(len(xy(v)));
            spark.tilt_at = 4.;
            a.fx.fade(
                spark,
                0.02,
                v.map(|n| n * 195.),
                120.,
                0.,
                0.14 + grain(i) * 0.1,
            );
        }
    }
    let pull = gate(f, 6., 9., 16., 22.);
    if pull <= 0. {
        return;
    }
    let tip = model::tether(a, c, f);
    a.fx.star(raise(tip, 3.), 8. + 2. * (f * 0.62).sin(), SNOW, pull);
    let feet = a.feet();
    let travel = dist(c.start, xy(feet));
    let reach = dist(c.start, c.goal);
    let power = pull * smooth(reach / 97.);
    a.fx.glow(raise(feet, 36.), WIND, 0.73 * power);
    // The wake is built from earlier positions on the same dash curve.
    // Reverse the ballistic displacement as well for an airborne cast.
    let path = |u: f32, sign: f32| {
        let age = u * 5.;
        let d = (reach * pursuit_phase(f - age)).min(travel);
        let dt = age / 60.;
        let h = (feet[2] - a.vz * dt - 0.5 * G * dt * dt).max(0.);
        let curl = (u * PI).sin();
        let p = local(c.start, c.axis, sign * (12. + curl * 15.), d);
        pt(p, h + 36. + sign * (8. + 10. * curl))
    };
    for sign in [-1., 1.] {
        let mut front = path(0., sign);
        for j in 1..=6 {
            let u = j as f32 / 6.;
            let tail = path(u, sign);
            let alpha = power * (1. - 0.91 * u * u);
            let color = if sign > 0. { ICE } else { WIND };
            a.fx.streak(front, tail, 5., color, alpha);
            a.fx.streak(raise(front, 3.), raise(tail, 3.), 2., PEARL, alpha);
            if j == 2 || j == 4 {
                a.fx.piece("mote", raise(tail, 7.), 0.68, 0., SNOW, alpha);
            }
            front = tail;
        }
    }
}
