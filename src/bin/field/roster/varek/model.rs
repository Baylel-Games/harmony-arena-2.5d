//! The actor is a Susuki slice stack. The silver links, cuff, bottles and
//! spike remain independent stacks so their own tilt and depth survive a
//! camera rotation. Authoring time is in sixtieths, gear samples at 120 Hz.
use super::*;
use std::collections::HashMap;
use std::sync::LazyLock;
use susuki::scene::SLICE_THICK;
mod chain;
pub(in crate::roster) use chain::Chain;

const EYE: usize = 0;
const BALL: usize = 22;
const PALM: usize = 23;
const BLADE: usize = 24;
const TOE: usize = 25;
const TIP: usize = 26;
const SWING: &str = "varek-swing";
const WATER: &str = "varek-water-toss";
const PIN: &str = "varek-flip";

#[cfg(test)]
mod tests {
    use super::*;
    fn distance(p: Point, q: Point) -> f32 {
        dist(xy(p), xy(q)).hypot(p[2] - q[2])
    }
    #[test]
    fn varek_toss_and_cut_share_the_release_and_each_glass_meets_the_mace() {
        let ground = &RIGS[WATER];
        let cut = &RIGS[clip(Cut)];
        for i in 0..=78 {
            for joint in 0..=PALM {
                assert!(
                    distance(ground.parts[i][joint], cut.parts[i][joint]) < 0.01,
                    "joint {joint} pops on cut at subframe {i}"
                );
            }
        }
        for (i, t) in [40., 42., 44.].into_iter().enumerate() {
            let w = Water {
                f: t,
                start: O,
                axis: [0., 1.],
                cut: true,
                altitude: 0.,
                centres: [[-130., 332.], [0., 338.], [130., 332.]],
                tagged: 0,
            };
            let p = flask(&w, i, t);
            assert!(distance(p, cut.sample(t, BALL)) < 0.05);
            assert!(distance(p, ground.sample(t, BALL)) > 15.);
        }
    }
    #[test]
    fn varek_adjustable_combo_branches_match_the_original_weapon_path() {
        for (id, source, end) in [
            ("varek-rest1", 32., 0.),
            ("varek-rest2", 58., 0.),
            ("varek-lead2", 0., 43.),
            ("varek-lead3", 0., 69.),
        ] {
            let clip = &RIGS[id];
            for j in EYE..=PALM {
                assert!(
                    distance(clip.parts[0][j], RIGS[SWING].sample(source, j)) < 0.01,
                    "{id} start {j}"
                );
                assert!(
                    distance(clip.parts.last().unwrap()[j], RIGS[SWING].sample(end, j)) < 0.01,
                    "{id} end {j}"
                );
            }
        }
    }
}

#[derive(serde::Deserialize)]
struct Rig {
    keys: Vec<usize>,
    parts: Vec<[Point; 27]>,
}
static RIGS: LazyLock<HashMap<String, Rig>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../../../../assets/varek/gear.json"))
        .expect("Varek's grip and weapon tracks")
});

impl Rig {
    fn index(&self, f: f32) -> usize {
        let t = f * 2.;
        let hi = self.keys.partition_point(|&k| (k as f32) < t);
        if hi == 0 || hi == self.keys.len() {
            return hi.min(self.keys.len() - 1);
        }
        let lo = hi - 1;
        if t - self.keys[lo] as f32 <= self.keys[hi] as f32 - t {
            lo
        } else {
            hi
        }
    }
    fn sample(&self, f: f32, joint: usize) -> Point {
        let end = self.parts.len() - 1;
        let t = (f * 2.).clamp(0., end as f32);
        let i = t as usize;
        mix3(
            self.parts[i][joint],
            self.parts[(i + 1).min(end)][joint],
            t.fract(),
        )
    }
}
fn clip(kind: Move) -> &'static str {
    match kind {
        Lash1 | Lash2 | Lash3 => SWING,
        Judgment => "varek-judgment",
        Toss => WATER,
        Cut => "varek-water-cut",
        Stake => "varek-stake",
        Flip => PIN,
        Snare => "varek-snare",
        Pursuit => "varek-pursuit",
        Vault => "varek-vault",
        Bell => "varek-doom",
    }
}
fn performance(c: &Cast, f: f32) -> (&'static str, f32) {
    match c.kind {
        Snare if !c.hit && f > 14. => ("varek-snare-miss", f - 14.),
        Lash1 if f > 32. => ("varek-rest1", f - 32.),
        Lash2 if f > 58. => ("varek-rest2", f - 58.),
        Lash2 if c.regrip && f < 43. => ("varek-lead2", f - 32.),
        Lash3 if c.regrip && f < 69. => ("varek-lead3", f - 58.),
        _ => (clip(c.kind), f),
    }
}
fn world(p: Point, axis: V, q: Point, size: f32) -> Point {
    pt(
        offset(offset(xy(p), side(axis), q[0] * size), axis, q[1] * size),
        p[2] + q[2] * size,
    )
}

// Keep the handle and the authored three-dimensional arc. The loose end
// pays out extra links near contact, then reels them back on recovery.
// The FX renderer samples the very same curve between physics ticks.
fn lash_point(c: &Cast, f: f32, joint: usize, water: Option<&Water>) -> Point {
    let (id, t) = performance(c, f);
    let mut p = RIGS[id].sample(t, joint);
    if matches!(c.kind, Cut | Toss) {
        if let Some(w) = water.filter(|_| (32. ..56.).contains(&f)) {
            // Both paths share the backswing until f39, including when a
            // last-moment recast is made. Apply the same correction before
            // branching, then reach each actual parabolic glass trajectory.
            let delta = |i| {
                let contact = 40. + 2. * i as f32;
                let glass = flask(w, i, contact);
                let xy = sub(xy(glass), w.start);
                let origin = RIGS[clip(Cut)].sample(contact, BALL);
                [
                    dot(xy, side(w.axis)) - origin[0],
                    dot(xy, w.axis) - origin[1],
                    glass[2] - c.flight.feet[2] - origin[2],
                ]
            };
            let offset = if f < 42. {
                mix3(delta(0), delta(1), sat((f - 40.) / 2.))
            } else {
                mix3(delta(1), delta(2), sat((f - 42.) / 2.))
            };
            let draw = smooth((f - 32.) / 8.);
            let release = if c.kind == Cut {
                smooth((56. - f) / 12.)
            } else {
                smooth((49. - f) / 9.)
            };
            let scale = draw * release * joint as f32 / BALL as f32;
            for i in 0..3 {
                p[i] += scale * offset[i];
            }
        }
        return p;
    }
    let (start, reach, release, end) = match c.kind {
        Lash1 => (16., 24.75, 26., 32.),
        Lash2 => (42., 49.75, 51., 58.),
        Lash3 => (69., 74., 86., 95.),
        _ => return p,
    };
    let envelope = smooth((f - start) / (reach - start)) * smooth((end - f) / (end - release));
    let amount = envelope * (joint as f32 / BALL as f32) * (dist(c.start, c.goal) / 188. - 1.);
    let tip = RIGS[id].sample(t, BALL);
    p[1] += amount * tip[1];
    if c.kind == Lash3 {
        p[0] += amount * tip[0];
    }
    p
}
// The active weapon and its light trails share the 120 Hz sockets.
// The render-only pendulum never decides a hit.
pub(super) fn link(c: &Cast, f: f32, joint: usize) -> Point {
    world(pt(c.start, 0.), c.axis, lash_point(c, f, joint, None), 1.)
}

pub(super) fn strike_path(c: &Cast) -> [Point; BALL + 1] {
    std::array::from_fn(|i| link(c, c.f, i))
}

pub(super) fn link_contact(path: &[Point; BALL + 1], target: &Dummy) -> Option<Point> {
    // Test entire links, not just joints. Project the body centre onto
    // each segment, accounting for height on low and overhead strikes.
    const CONTACT_RADIUS: f32 = 26.;
    let mut best = CONTACT_RADIUS * CONTACT_RADIUS + 0.001;
    let mut contact = None;
    let top = target.z + HEIGHT[1];
    for pair in path.windows(2) {
        let [a, b] = [pair[0], pair[1]];
        let v = sub(xy(b), xy(a));
        let along = dot(sub(target.p, xy(a)), v);
        let dz = b[2] - a[2];
        let mut u = sat(along / dot(v, v).max(0.001));
        let z = a[2] + u * dz;
        if z < target.z || z > top {
            // A steep link can still graze the head or feet between
            // joints even if its projection in the arena is overhead.
            let cap = z.clamp(target.z, top);
            u = sat((along + (cap - a[2]) * dz) / (dot(v, v) + dz * dz).max(0.001));
        }
        let p = mix3(a, b, u);
        let delta = sub(xy(p), target.p);
        let h = p[2] - p[2].clamp(target.z, top);
        let d = dot(delta, delta) + h * h;
        if d < best {
            best = d;
            contact = Some(p);
        }
    }
    contact
}

pub(super) fn mace(c: &Cast, f: f32, water: Option<&Water>) -> Point {
    let base = if c.kind == Cut {
        c.flight.feet
    } else {
        pt(c.start, 0.)
    };
    world(base, c.axis, lash_point(c, f, BALL, water), 1.)
}

pub(super) fn vault_tip(c: &Cast, f: f32) -> Point {
    let contact = pt(c.goal, c.flight.strike_z);
    if f <= 8. {
        // Cock the wrist to the outside of the shoulder before committing.
        // Most of the horizontal snap is in the last four frames.
        let t = sat(f / 8.);
        let bend = (PI * t).sin();
        let p = mix3(c.flight.from, contact, smooth(t * t));
        return world(p, c.axis, [-47., -37. * (1. - t), 98.], bend);
    }
    let rig = &RIGS[clip(Vault)];
    let hand = world(c.flight.feet, c.axis, rig.sample(f, EYE), 1.);
    let span = smooth((f - 8.) / 15.);
    let target = chain::hanging(hand, c.axis);
    let bend = (span * PI).sin();
    let p = mix3(contact, target, span);
    world(p, c.axis, [42., 26., 11.], bend)
}

// The tip crosses the target's near shoulder, makes one turn, then
// maintains the same contact as the snared fighter is reeled in.
pub(super) fn tether(a: &Arena, c: &Cast, f: f32) -> Point {
    let rush = c.kind == Pursuit;
    let base = if rush {
        mix(c.start, c.goal, pursuit_phase(f))
    } else {
        c.start
    };
    let elapsed = (c.f - f).max(0.) / 60.;
    let z = if rush {
        (a.z - a.vz * elapsed - 0.5 * G * elapsed * elapsed).max(0.)
    } else {
        0.
    };
    let rest = chain::hanging(
        world(pt(base, z), c.axis, RIGS["varek-idle"].sample(0., EYE), 1.),
        c.axis,
    );
    let from = a.whip.as_ref().map_or(rest, |chain| chain.takeoff(c, rest));
    let launch = if rush { 6. } else { 14. };
    let u = smooth(f / launch);
    let t = smooth((f - 14.) / 4.) * TAU;
    let height = c.target.and_then(|i| a.foes.get(i)).map_or(0., |b| b.z);
    let hook = if rush {
        pt(c.goal, z + 49.)
    } else {
        let turn = if c.hit { t } else { 0. };
        let radius = 20_f32.min(dist(c.goal, c.start) * 0.45);
        world(
            pt(c.goal, height),
            c.axis,
            [
                radius * turn.sin(),
                -radius * turn.cos(),
                42. + 4. * turn.sin(),
            ],
            1.,
        )
    };
    let arc = (PI * u).sin();
    let mut p = mix3(from, hook, u);
    p = pt(
        offset(xy(p), side(c.axis), -arc * if rush { 21. } else { 57. }),
        p[2] + arc * if rush { 32. } else { 53. },
    );
    let (release, finish) = if rush {
        (11.5, 26.)
    } else if c.hit {
        (34., 54.)
    } else {
        (14., 34.)
    };
    let back = smooth((f - release) / (finish - release));
    let swing = (back * PI).sin();
    let q = mix3(p, rest, back);
    let drift = if rush { [-32., -82.] } else { [-63., -21.] };
    let offset = world(
        q,
        c.axis,
        [drift[0], drift[1], if rush { 10. } else { 29. }],
        swing,
    );
    [offset[0], offset[1], offset[2].max(10.3)]
}
pub(super) fn hand(c: &Cast, f: f32) -> Point {
    world(
        pt(c.start, 0.),
        c.axis,
        RIGS[clip(c.kind)].sample(f, if c.kind == Bell { EYE } else { PALM }),
        1.,
    )
}
// Seat the hilt relative to the body at impact. Only the small adjustment
// from the wrist to the chest eases in. The shove itself has no visual lag.
fn lodged(c: &Cast, target: &Dummy, f: f32) -> Point {
    let origin = xy(c.flight.from);
    let wrist = world(pt(c.goal, 0.), c.axis, RIGS[PIN].sample(22., PALM), 1.);
    let depth = (dist(origin, c.goal) * 0.32).clamp(10., 19.5);
    let seat = pt(offset(origin, c.axis, -depth), target.z + 47.);
    let grip = mix3(wrist, seat, smooth((f - 22.) / 2.5));
    let mut travel = sub(target.p, origin);
    if f < c.f {
        // Historical glints must stop at a wall along with the victim.
        let past = STAKE_PUSH * stake_push_phase(f);
        let rewind = (dot(travel, c.axis).min(STAKE_PUSH) - past).max(0.);
        travel = offset(travel, c.axis, -rewind);
    }
    pt(add(xy(grip), travel), grip[2])
}

// Follow the released blade through the shove. The rebound ribbon still
// samples the leading boot, independently of the pinned target.
pub(super) fn stake(c: &Cast, f: f32, victim: Option<&Dummy>) -> Point {
    if f >= 30. && c.hit {
        let u = sat((f - 30.) / 38.);
        let at = pt(offset(c.goal, c.axis, -160. * u), 296. * u * (1. - u));
        return world(at, c.axis, RIGS[PIN].sample(f, TOE), 1.);
    }
    if let Some(t) = victim.filter(|_| c.hit && f >= 22.) {
        let tip = RIGS[PIN].sample(22., TIP);
        let palm = RIGS[PIN].sample(22., PALM);
        let blade = std::array::from_fn(|i| tip[i] - palm[i]);
        return world(lodged(c, t, f), c.axis, blade, 1.);
    }
    let at = mix(c.start, c.goal, stake_phase(f));
    world(pt(at, 0.), c.axis, RIGS[clip(c.kind)].sample(f, TIP), 1.)
}
pub(super) fn flask(w: &Water, i: usize, f: f32) -> Point {
    let v = i as f32 - 1.;
    let open = smooth(sat((f - 7.) / 15.));
    let [x, y, z] = RIGS[WATER].sample(f.min(22.), PALM);
    let at = world(
        pt(w.start, w.altitude),
        w.axis,
        [
            x + v * (3.25 + 3.15 * open),
            y + 0.3 + 4.7 * open - 1.5 * v.abs(),
            z + 1. + 2. * open + 1.15 * v.abs(),
        ],
        1.,
    );
    let u = sat((f - 22.) / (LAND - 22.));
    let h = (0.151 - 0.004 * v.abs()) * (LAND - 22.).powi(2) * u * (1. - u);
    raise(mix3(at, pt(w.centres[i], 10.5), u), h)
}

fn piece(fx: &Effects, id: &str, at: Point, pivot: f32, size: f32, turn: f32, tilt: V) -> Object {
    let mut o = fx.obj(
        id,
        raise(at, -SLICE_THICK * pivot * size),
        size,
        turn,
        WHITE,
        1.,
    );
    o.pitch = tilt[0];
    o.roll = tilt[1];
    o.tilt_at = pivot;
    o.speed = 0.;
    o
}

impl Hunter {
    pub(super) fn pose(&self, a: &mut Arena) {
        if let Some(c) = &self.cast {
            let (id, t) = performance(c, c.f);
            let rig = &RIGS[id];
            let j = rig.index(t);
            if !a.tumbling() {
                a.set(id, j as f32 / (rig.keys.len() - 1) as f32);
                if matches!(c.kind, Stake | Flip) {
                    let [az, tilt, scale] = rig.sample(c.f, BLADE);
                    let at = if c.hit && c.f >= 22. {
                        c.target
                            .and_then(|i| a.foes.get(i))
                            .filter(|t| t.p != duel::ABSENT)
                            .map(|t| lodged(c, t, c.f))
                    } else {
                        Some(world(a.feet(), c.axis, rig.sample(c.f, PALM), a.scale))
                    };
                    if let Some(at) = at.filter(|_| scale > 0.005) {
                        let mut spike = piece(
                            &a.fx,
                            "silver-stake",
                            at,
                            5.5,
                            scale * a.scale,
                            a.yaw - az,
                            [tilt, 0.0001],
                        );
                        spike.flash =
                            0.28 * smooth(sat((c.f - 14.) / 5.)) * smooth(sat((26. - c.f) / 3.));
                        a.fx.still.push(spike);
                    }
                }
            }
        }
        if let Some(w) = &self.water {
            for i in 0..3 {
                let f = w.f;
                let end = if w.cut { 40. + 2. * i as f32 } else { LAND };
                if !(7. ..end).contains(&f) {
                    continue;
                }
                let s = i as f32 - 1.;
                let g = smooth(sat((f - 7.) / 15.));
                let k = sat((f - 22.) / 44.);
                let size = 0.225 + 0.2 * g + 0.575 * smooth(sat((f - 21.5) / 6.5));
                let tilt =
                    s * 0.28 + 0.21 * (0.33 * f).sin() * (1. - g) + 0.31 * g + k * (TAU + s * 0.24);
                let roll = s * 0.17 + 0.16 * (0.23 * f + 0.91 * s).sin();
                let yaw = facing(w.axis) - PI * 0.5 - 0.065 * (0.14 * f + i as f32).sin();
                let glass = piece(
                    &a.fx,
                    "holy-flask",
                    flask(w, i, f),
                    6.5,
                    size,
                    yaw,
                    [tilt, roll],
                );
                a.fx.still.push(glass);
            }
        }
    }
}
