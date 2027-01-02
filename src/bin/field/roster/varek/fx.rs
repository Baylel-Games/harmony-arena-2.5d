//! All of Varek's trails sample the same pose clock and world positions as
//! the carried props. Only contact debris outlives the originating action.
use super::*;
mod bell;
mod judgment;
mod tether;
mod water;

const STEEL: Tint = [203, 234, 255];
const PEARL: Tint = [248, 253, 255];
const CRIMSON: Tint = [246, 47, 76];
const SCARLET: Tint = [255, 104, 115];
const WAX: Tint = [255, 235, 153];
const IVORY: Tint = [255, 250, 224];

impl Hunter {
    pub(super) fn effects(&self, a: &mut Arena) {
        if let Some(c) = &self.cast {
            match c.kind {
                Move::Lash1 | Move::Lash2 | Move::Lash3 | Move::Cut => {
                    lash(&mut a.fx, c, self.water.as_ref())
                }
                Move::Judgment => judgment::draw(a, c),
                Move::Stake | Move::Flip => stake(a, c),
                Move::Whipnado => whipnado::draw(a, c),
                Move::Pursuit => tether::pursuit(a, c),
                Move::Vault => tether::vault(a, c),
                Move::Bell => bell::swing(a, c),
                Move::Toss => {}
            }
        }
        // The second toll and the verdict survive a movement cancel.
        if let Some(b) = &self.bell {
            bell::chime(a, b);
        }
        for w in self.water.iter().chain(&self.rain) {
            water::draw(&mut a.fx, w);
        }
        for &(kind, p) in &self.impacts {
            if matches!(kind, Move::Bell | Move::Whipnado) && self.impacts.len() > 5 {
                a.fx.flash(p, 18., IVORY);
            } else {
                contact(&mut a.fx, kind, p);
            }
        }
    }
}

fn gate(f: f32, a: f32, b: f32, c: f32, d: f32) -> f32 {
    smooth((f - a) / (b - a)) * smooth((d - f) / (d - c))
}

fn local(start: V, axis: V, x: f32, y: f32) -> V {
    offset(offset(start, axis, y), side(axis), x)
}

// A repeatable distribution indexed by particle, independent of how often
// a view is rendered or how many simultaneous casts are in the arena.
fn grain(i: usize) -> f32 {
    let n = (i as u32)
        .wrapping_mul(0x9e37_79b9)
        .wrapping_add(0x81d9_82df);
    let n = (n ^ (n >> 16)).wrapping_mul(0x7feb_352d);
    ((n ^ (n >> 15)) >> 8) as f32 / 16_777_216.
}

fn dust(fx: &mut Effects, pos: V, axis: V, size: f32) {
    for i in 0..8 {
        let u = (i as f32 - 3.5) * 0.39;
        let dir = local(O, axis, u.sin(), u.cos());
        let p = offset(pos, dir, 5. + grain(i) * 8.);
        let chip = i % 3 == 0;
        let color = if chip {
            [157, 145, 147]
        } else {
            [195, 176, 175]
        };
        let obj = fx.obj(
            "mote",
            pt(p, 1.),
            size * if chip { 0.66 } else { 1.2 },
            u,
            color,
            if chip { 0.62 } else { 0.28 },
        );
        let speed = size * (38. + 97. * grain(i + 8));
        let velocity = pt(mul(dir, speed), if chip { 61. } else { 21. });
        fx.fade(obj, 0.12, velocity, if chip { 410. } else { 110. }, u, 0.29);
    }
}

fn contact(fx: &mut Effects, kind: Move, p: Point) {
    let (outer, core, radius, count) = match kind {
        Move::Lash1 | Move::Lash2 => (STEEL, PEARL, 19., 7),
        Move::Lash3 => (SCARLET, IVORY, 31., 11),
        Move::Judgment => (GOLD, IVORY, 23., 6),
        Move::Stake | Move::Flip => (CRIMSON, PEARL, 33., 14),
        Move::Whipnado => (SCARLET, IVORY, 23., 9),
        Move::Pursuit => (ICE, PEARL, 16., 5),
        Move::Vault => (ICE, PEARL, 22., 7),
        Move::Bell => (GOLD, IVORY, 26., 4),
        Move::Toss => (ICE, SNOW, 10., 3),
        Move::Cut => (ICE, SNOW, 21., 6),
    };
    fx.flash(p, radius, core);
    fx.glow(p, outer, 1.45);
    for i in 0..count {
        let angle = i as f32 * 2.4 + 0.6;
        let dir = polar(angle);
        let speed = radius * (4. + grain(i) * 7.);
        let up = -0.56 + 1.47 * grain(i + 19);
        let tint = if i % 3 == 0 { core } else { outer };
        let stake = matches!(kind, Move::Stake | Move::Flip);
        let reach = if stake { 16. } else { 0. };
        let mut spark = fx.obj(
            "dart",
            pt(offset(xy(p), dir, reach), p[2] - 2. + up * reach),
            (if stake { 0.34 } else { 0.17 }) + grain(i + 24) * 0.29,
            angle,
            tint,
            1.,
        );
        spark.tilt_at = 4.;
        spark.pitch = -up.atan();
        fx.fade(
            spark,
            0.01,
            pt(mul(dir, speed), up * speed),
            187.,
            0.,
            0.13 + grain(i + 9) * 0.15,
        );
    }
}

pub(super) fn ribbon(fx: &mut Effects, a: Point, b: Point, hot: bool, alpha: f32) {
    let delta = sub(xy(b), xy(a));
    let height = b[2] - a[2];
    let scale = len(delta).hypot(height) / 100.;
    if scale < 0.02 || alpha < 0.01 {
        return;
    }
    let center = raise(mix3(a, b, 0.5), -3.5 * 1.512 * scale);
    let id = if hot { "varek-ember" } else { "varek-silver" };
    let mut blade = fx.obj(id, center, scale, facing(delta), WHITE, alpha);
    blade.pitch = -height.atan2(len(delta));
    blade.roll = 0.0001;
    blade.tilt_at = 3.5;
    fx.still.push(blade);
}

fn lash(fx: &mut Effects, c: &Cast, water: Option<&Water>) {
    let f = c.f;
    let (start, reach, end, stop, life, edge) = match c.kind {
        Move::Lash1 => (9., 18., 25.75, 31., 5.75, [160, 182, 255]),
        Move::Lash2 => (40., 48., 54., 58., 5.7, [101, 205, 248]),
        Move::Lash3 => (64., 75., 84.5, 94., 6.45, SCARLET),
        Move::Cut => (33., 39., 44., 51., 4.8, ICE),
        _ => return,
    };
    let energy = gate(f, start, reach, end, stop);
    if energy < 0.01 {
        return;
    }
    let heavy = matches!(c.kind, Move::Lash3);
    let line = if heavy { [255, 180, 119] } else { STEEL };
    let duration = (f - start).min(life * (0.62 + 0.38 * energy));
    // The authored swing spans 188 units. More samples at full extension
    // keep the ribbon slim, but a close hit still needs a visible core.
    let stretch = dist(c.start, c.goal).min(WHIP_REACH) / 188.;
    let steps = match c.kind {
        Move::Cut => 10,
        Move::Lash3 => (13. * stretch).round().max(9.) as usize,
        _ => (10. * stretch).round().max(8.) as usize,
    };
    let mut head = model::mace(c, f, water);
    let mut outer = head;
    let mut inner = head;
    fx.glow(head, edge, 0.94 * energy);
    for i in 1..=steps {
        let k = i as f32 / steps as f32;
        let p = model::mace(c, f - duration * k, water);
        let taper = smooth(1.13 - k) * energy;
        let flare = (PI * k).sin() * energy;
        // A point-blank cut can cross directly over Varek's head.
        // Offset the glints along the throw so they don't flip sides.
        let radial = if c.kind == Move::Cut {
            c.axis
        } else {
            dir(sub(xy(p), c.start))
        };
        let span = if heavy { 17. } else { 11. };
        let out = pt(offset(xy(p), radial, span * flare), p[2] + 4. * flare);
        let inside = pt(offset(xy(p), radial, -span * flare), p[2] - 3. * flare);
        ribbon(fx, p, head, heavy, taper);
        fx.streak(outer, out, 1.8, line, 0.94 * flare);
        if heavy || i < steps - 1 {
            fx.streak(inner, inside, 1.6, edge, flare * 0.82);
        }
        head = p;
        outer = out;
        inner = inside;
    }
}

fn lunge(fx: &mut Effects, c: &Cast, feet: V) {
    let f = c.f;
    if !(10. ..28.).contains(&f) {
        return;
    }
    let reach = dist(c.start, c.goal);
    let power = smooth(reach / 225.);
    if f == 10. && c.flight.dive_height == 0. {
        dust(fx, feet, mul(c.axis, -1.), 0.42 + 0.77 * power);
    }
    if f == 22. && power > 0.5 {
        dust(fx, feet, mul(c.axis, -1.), 0.65 * power);
    }
    let alpha = power * gate(f, 10., 14., 21., 28.);
    if alpha < 0.02 {
        return;
    }
    // Sample the previous six frames of the rush. Clamp each sample at
    // the actual feet so a wall cannot leave a streak through the cover.
    let travel = dist(c.start, feet);
    let path = |age: f32, lateral: f32, height: f32| {
        let d = reach * stake_phase(f - age);
        pt(
            local(c.start, c.axis, lateral, d.min(travel)),
            height + dive_height(c, f - age),
        )
    };
    const WINE: Tint = [185, 31, 65];
    let mut hem = path(0., 8., 26.);
    let mut edge = path(0., -7., 43.);
    fx.glow(edge, STEEL, 0.65 * alpha);
    for i in 1..=7 {
        let k = i as f32 / 7.;
        let curl = (k * PI).sin();
        let next = path(6. * k, 8. + 10. * curl, 26. - 10. * curl);
        let glint = path(5. * k, -7. - 5. * curl, 43. + 5. * curl);
        let fade = alpha * (1. - 0.95 * k * k);
        fx.streak(hem, next, 6., WINE, fade);
        fx.streak(raise(hem, 3.), raise(next, 3.), 2., SCARLET, fade);
        fx.streak(edge, glint, 5., STEEL, fade * 0.8);
        hem = next;
        edge = glint;
    }
    // Broken glints peel off the red hem and the silver shoulder line.
    for i in 0..7 {
        let t = (f - 10.) / 5. + grain(i + 15);
        let age = t.fract();
        let sign = if i % 2 == 0 { 1. } else { -1. };
        let side = sign * (10. + 14. * age);
        let h = 7. + 43. * grain(i) + 6. * age;
        let p = path(5. * age, side, h);
        let q = path(5. * age + 0.85, side, h - 1.);
        let color = if i % 3 == 0 { SCARLET } else { PEARL };
        fx.streak(p, q, 4., color, alpha * (age * PI).sin());
    }
}

fn stake(a: &mut Arena, c: &Cast) {
    let f = c.f;
    let fx = &mut a.fx;
    lunge(fx, c, a.p);
    let victim = c
        .target
        .and_then(|i| a.foes.get(i))
        .filter(|t| t.p != duel::ABSENT);
    let thrust = if c.hit {
        gate(f, 11., 18., 25., 30.)
    } else {
        gate(f, 11., 18., 22., 29.)
    };
    if thrust > 0. && (!c.hit || victim.is_some()) {
        let tip = model::stake(c, f, victim);
        let previous = model::stake(c, f - 4., victim);
        fx.streak(previous, tip, 6., STEEL, 0.76 * thrust);
        fx.streak(raise(previous, 3.), raise(tip, 2.), 2., PEARL, thrust);
        fx.star(tip, 5. + 7. * thrust, PEARL, thrust);
    }
    if !c.hit {
        return;
    }
    // The mark follows the stunned victim through the recoil.
    let pin = gate(f, 22., 24., 62., 70.);
    if let Some(target) = victim.filter(|t| t.stun > 0. && pin > 0.) {
        let t = (f - 22.) * 0.07;
        fx.ring(target.p, 24., CRIMSON, pin * 0.9);
        for i in 0..3 {
            let yaw = t + i as f32 * (TAU / 3.);
            let p = offset(target.p, polar(yaw), 21.);
            let q = offset(target.p, polar(yaw + 0.68), 14.);
            fx.streak(pt(p, 2.), pt(q, 16. + 14. * pin), 4., SCARLET, pin);
            fx.star(pt(p, 2.), 4., PEARL, pin);
        }
    }
    if f == 30. || f == 68. {
        dust(fx, a.p, mul(c.axis, if f == 30. { 1. } else { -1. }), 1.23);
    }
    let flow = gate(f, 30., 38., 62., 72.);
    if flow <= 0. {
        return;
    }
    let mut tip = model::stake(c, f, None);
    let mut glint = raise(tip, 3.);
    fx.glow(tip, CRIMSON, 0.81 * flow);
    for i in 1..=6 {
        // The foot is substantially slower than the mace. Longer sections
        // give its silver edge an actual pixel of width at play zoom.
        let u = i as f32 / 6.;
        let q = model::stake(c, (f - 13.5 * u).max(30.), None);
        let alpha = flow * (1. - u * u);
        let edge = raise(q, 3. + 8. * (u * PI).sin());
        ribbon(fx, q, tip, true, alpha);
        fx.streak(
            glint,
            edge,
            4.,
            if i < 3 { PEARL } else { CRIMSON },
            0.86 * alpha,
        );
        if i % 2 == 0 {
            fx.piece("mote", raise(edge, 4.), 0.67, 0., SCARLET, alpha);
        }
        tip = q;
        glint = edge;
    }
}
