use super::*;

const SKY: Tint = [75, 181, 255];

pub(super) fn draw(fx: &mut Effects, w: &Water) {
    let f = w.f;
    if f < 14. {
        return;
    }
    for i in 0..3 {
        let hit = if w.cut { 40. + 2. * i as f32 } else { LAND };
        if f < hit {
            let p = model::flask(w, i, f);
            let u = smooth((f - 14.) / 8.);
            fx.glow(p, SKY, 0.54 * u);
            if f >= 22. {
                let q = model::flask(w, i, (f - 3.4).max(22.));
                let tail = model::flask(w, i, (f - 7.).max(22.));
                fx.streak(q, p, 5., ICE, 0.81);
                fx.streak(tail, q, 2., SKY, 0.66);
                fx.streak(raise(tail, -4.), raise(p, -2.), 1.8, PEARL, 0.71);
                fx.star(
                    raise(p, 3.),
                    5. + 2. * (f * 0.56 + i as f32).sin(),
                    PEARL,
                    0.85,
                );
            }
        } else if f < hit + 35. {
            let p = model::flask(w, i, hit);
            spray(fx, w, i, p, f - hit);
        }
    }
    if w.cut {
        if f >= 40. {
            wave(fx, w);
        }
    } else if f >= LAND {
        field(fx, w);
    }
}

fn place(fx: &mut Effects, mut object: Object, phase: f32) {
    if object.opacity > 0.015 {
        object.speed = 0.;
        object.phase = phase.floor() / 24.;
        fx.still.push(object);
    }
}

fn field(fx: &mut Effects, w: &Water) {
    let q = w.f - LAND;
    let fade = smooth((w.life - q) / 8.);
    let spread = 1. - (1. - sat((q + 1.) / 16.)).powf(2.5);
    let fire = gate(q, 1., 8., 11., 26.);
    for (i, &centre) in w.centres.iter().enumerate() {
        let radius = GROUND_RADIUS * spread;
        let pos = pt(centre, 1.1);
        let bed = fx.obj(
            "varek-basin",
            pos,
            radius / 83.,
            facing(w.axis),
            WHITE,
            0.78 * fade,
        );
        place(fx, bed, q * 0.27 + i as f32 * 2.);
        fx.glow(raise(pos, 18.), SKY, (0.66 + fire * 0.52) * fade);
        if q < 16. {
            fx.ring(centre, radius + 7., SNOW, 1. - q / 16.);
        }
        for j in 0..21 {
            let k = 31 * i + j;
            let rim = j < 12;
            let a = if rim {
                (j as f32 + 0.33 * grain(k)) * TAU / 12.
            } else {
                TAU * grain(k)
            };
            let r = if rim {
                0.78 + 0.13 * grain(k + 70)
            } else {
                0.08 + 0.55 * grain(k + 18)
            };
            let base = offset(centre, polar(a), r * GROUND_RADIUS);
            // Only the closest basin owns fire in the overlap.
            if w.centres
                .iter()
                .any(|&p| dist(p, base) < r * GROUND_RADIUS - 1.)
            {
                continue;
            }
            let age = q - (3. + 6. * r * r + 4. * grain(k + 36));
            if age <= 0. {
                continue;
            }
            let open = smooth(age / 9.);
            let phase = q * (0.28 + 0.16 * grain(k + 4)) + 12. * grain(k + 17);
            let pulse = 0.92 + 0.13 * (phase * 0.46).sin();
            let height = (if rim { 0.43 } else { 0.63 }) + grain(k + 81) * 0.43;
            let scale = height * open * pulse * (1. + 0.41 * fire) * fade;
            let flame = fx.obj(
                "varek-flame",
                pt(base, 2.),
                scale,
                a,
                WHITE,
                0.87 * fade * open,
            );
            place(fx, flame, phase);
            if j % 2 == 0 {
                let u = (age / (21. + 15. * grain(k + 91))).fract();
                let p = offset(base, polar(a + u * 2.7), 12. * u);
                let lift = pt(p, 9. + (35. + 46. * grain(k + 3)) * u);
                let alpha = (u * PI).sin() * fade * open;
                if j % 8 == 0 {
                    fx.star(lift, 4. + grain(k + 7) * 3., PEARL, alpha);
                } else {
                    fx.piece("mote", lift, 0.63, 0., ICE, alpha);
                }
            }
        }
    }
}

// Each lane starts at its own fracture. Once the three lanes join, the
// curved lip samples the same lateral bounds and depth as the hit test.
fn crest(w: &Water, i: usize, start: Point, f: f32, across: f32) -> Point {
    let impact = 40. + 2. * i as f32;
    let x = (i as f32 - 1. + across) * wave_width(f) * (2. / 3.);
    let at = local(w.start, w.axis, x, wave_depth(f, x));
    let y = 16. + (1. - 4. * across * across) * 8. + (f * 0.36 + i as f32).sin() * 4.;
    let pos = mix(xy(start), at, smooth((f - impact) / 5.));
    let z = start[2] + (y - start[2]) * smooth((f - impact) / 16.);
    pt(pos, z)
}

fn wave(fx: &mut Effects, w: &Water) {
    let f = w.f;
    for i in 0..3 {
        let hit = 40. + i as f32 * 2.;
        let show = gate(f, hit, hit + 4., 72., 82.);
        if show <= 0. {
            continue;
        }
        let head = f.min(72.);
        let start = model::flask(w, i, hit);
        let lane = |t, u| crest(w, i, start, t, u);
        let point = lane(head, 0.);
        let tail = lane((f - 14.).max(hit), 0.);
        let span = sub(xy(point), xy(tail));
        let dz = point[2] - tail[2];
        let length = len(span).hypot(dz);
        fx.glow(point, SKY, 1.17 * show);
        if length > 1. {
            // A close lob leaves a long gap from the bottle to the advancing
            // front. Keep the 178-unit sheet's 54-unit half-lip within its
            // third of the cone, and bridge the remaining gap with the ray.
            let scale = (length / 178.).min(wave_width(head) / (3. * 54.));
            let mut sheet = fx.obj(
                "varek-wave",
                mix3(point, tail, 89. * scale / length),
                scale,
                facing(span),
                WHITE,
                show * 0.81,
            );
            sheet.pitch = -dz.atan2(len(span));
            place(fx, sheet, f * 0.42 + i as f32 * 2.);
            fx.streak(tail, point, 4., ICE, show * 0.94);
        }
        // While the hot spray is still aloft, show its contact with the floor.
        if f >= 44. {
            let ground = |u: f32| {
                let x = (i as f32 - 1. + u) * wave_width(head) * (2. / 3.);
                pt(local(w.start, w.axis, x, wave_depth(head, x)), 1.6)
            };
            for u in [-0.5, 0.] {
                fx.streak(ground(u), ground(u + 0.5), 4., SKY, 0.76 * show);
            }
        }
        let mut last = lane(head, -0.5);
        for j in 0..8 {
            let t = (j as f32 + 0.5) / 8. - 0.5;
            let k = 8 * i + j;
            let p = lane(head, t);
            let u = 0.5 + 0.5 * (f * 0.38 + k as f32 * 2.4).sin();
            let scale = (0.61 + u * 0.82) * show;
            let mut flame = fx.obj(
                "varek-flame",
                raise(p, -12. * show),
                scale,
                facing(w.axis),
                WHITE,
                show * 0.96,
            );
            flame.pitch = -0.18 - 0.48 * grain(k);
            place(fx, flame, f * 0.44 + k as f32 * 2.7);
            let q = lane(head, t + 0.0625);
            fx.streak(last, q, 5., PEARL, show);
            last = q;
            if j % 2 == 0 {
                let v = ((f - hit) / 11. + grain(k + 19)).fract();
                let drift = offset(xy(p), w.axis, v * (30. + 18. * grain(k)));
                let spark = pt(drift, p[2] + 13. + 45. * (PI * v).sin());
                let alpha = show * (PI * v).sin();
                if j == 4 {
                    fx.star(spark, 7., SNOW, alpha);
                } else {
                    fx.piece("mote", spark, 0.95, 0., SNOW, alpha);
                }
            }
        }
    }
}

fn spray(fx: &mut Effects, w: &Water, slot: usize, p: Point, q: f32) {
    let air = w.cut;
    let flare = 1. - smooth(q / 8.);
    if flare > 0. {
        fx.glow(p, SKY, 1.6 * flare);
        fx.star(p, 14. + 26. * flare, PEARL, flare);
        fx.rim(
            p,
            4. + 4.7 * q,
            facing(w.axis),
            if air { 1.1 } else { 0. },
            ICE,
            flare,
        );
    }
    // Both the glass and drops are reconstructed from the point of fracture.
    // A ground shard loses most of its energy at the first bounce.
    for i in 0..12 {
        let k = slot * 37 + i;
        let glass = i < 4;
        let t = (q - 1.8 * grain(k + 4)).max(0.);
        let life = if glass && !air { 30. } else { 14. } + 4. * grain(k);
        if t <= 0. || t >= life {
            continue;
        }
        let u = t / life;
        let spin = i as f32 * 2.4 + grain(k + 9);
        let dir = polar(spin);
        let travel = (31. + 44. * grain(k)) * (2. - u) * u;
        let xy = local(
            xy(p),
            w.axis,
            dir[0] * travel,
            (dir[1] + if air { 0.91 } else { 0. }) * travel,
        );
        let height = 13. + 33. * grain(k + 19);
        let z = if air {
            p[2] + u * (1.3 - 1.8 * u) * height
        } else if glass && u > 0.66 {
            2. + ((u - 0.66) * PI / 0.34).sin() * height * 0.18
        } else {
            let v = if glass { u / 0.66 } else { u };
            2. + (p[2] - 2.) * (1. - v) + 4. * v * (1. - v) * height
        };
        let point = pt(xy, z);
        let fade = smooth((1. - u) * 2.4);
        if glass {
            let mut chip = fx.obj("ice-fork", point, 0.31, spin + t * 0.18, PEARL, fade);
            chip.tilt_at = 4.;
            chip.pitch = spin + t * 0.31;
            chip.roll = t * 0.18;
            fx.still.push(chip);
        } else {
            let color = if i % 2 == 0 { ICE } else { PEARL };
            fx.piece("mote", point, 0.44 + 0.57 * fade, 0., color, fade);
            if !air && u < 0.61 {
                fx.streak(mix3(p, point, 0.38 + u), point, 4., SKY, fade);
            }
        }
    }
}
