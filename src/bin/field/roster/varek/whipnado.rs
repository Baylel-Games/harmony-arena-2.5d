//! One physical chain, driven by the cast clock. The mace passes the
//! original aim on the damage beat, halfway through each revolution.
use super::*;

const REEL: f32 = 10.;
const STEEL: Tint = [167, 219, 255];
const SCARLET: Tint = [255, 50, 51];

fn phase(f: f32) -> f32 {
    PI - TAU * f.rem_euclid(WHIPNADO_PERIOD) / WHIPNADO_PERIOD
}

fn extension(f: f32) -> f32 {
    smooth(f / REEL) * smooth((WHIPNADO_FRAMES - f) / REEL)
}

pub(super) fn pose(a: &mut Arena, c: &Cast) {
    if a.tumbling() {
        return;
    }
    // The Doom clip has 56 poses. Let its shoulder and trailing boot
    // carry the front half of each swing, then pivot through the back.
    // The wind-up and landing play only once, outside the repeated cut.
    let theta = phase(c.f * a.value(B) / 6.);
    let (key, turn) = if c.f < REEL {
        let u = c.f / REEL;
        (22. * u, 0.18 * smooth(u))
    } else if c.f > WHIPNADO_FRAMES - REEL {
        let u = (WHIPNADO_FRAMES - c.f) / REEL;
        (55. - 23. * u, -0.18 * smooth(u))
    } else {
        let drive = theta.sin();
        (27. - 5.5 * drive, theta - drive)
    };
    a.yaw = facing(c.axis) + turn;
    a.set("varek-doom", key / 55.);
}

struct Orbit {
    rate: f32,
    feet: Point,
    hand: Point,
    yaw: f32,
}

impl Orbit {
    fn new(a: &Arena, c: &Cast, hand: Point) -> Self {
        Self {
            feet: a.feet(),
            rate: a.value(B) / 6.,
            hand,
            yaw: facing(c.axis),
        }
    }

    fn tip(&self, f: f32) -> Point {
        let t = phase(f * self.rate);
        let radial = polar(self.yaw + t);
        let height = 37. - 16. * t.cos() + 8. * t.sin();
        // The airborne handle still sweeps the same targets on the floor.
        let end = pt(offset(xy(self.feet), radial, WHIPNADO_RADIUS), height);
        let mut rest = self.hand;
        rest[2] = (rest[2] - 18.).max(10.45);
        mix3(rest, end, extension(f))
    }
}

// The regular equipment renderer lays individual iron links along this
// curve at a fixed pitch. Pin both ends, bowing the middle into the turn.
pub(super) fn path(a: &Arena, c: &Cast, hand: Point) -> [Point; model::BALL + 1] {
    let orbit = Orbit::new(a, c, hand);
    let tip = orbit.tip(c.f);
    let t = phase(c.f * orbit.rate);
    let tangent = side(polar(orbit.yaw + t));
    let bend = extension(c.f) * (37. - 8. * t.cos());
    std::array::from_fn(|i| {
        if i == 0 {
            return hand;
        }
        if i == model::BALL {
            return tip;
        }
        let u = i as f32 / model::BALL as f32;
        let bow = (u * PI).sin() * bend;
        let p = mix3(hand, tip, u);
        pt(offset(xy(p), tangent, bow), p[2] - bow * 0.16)
    })
}

// Keep a single red sweep and let the mace carry the brightest highlight.
fn wake(fx: &mut Effects, orbit: &Orbit, f: f32, power: f32, beat: f32) {
    let mut head = orbit.tip(f);
    let mut inner = head;
    fx.glow(head, SCARLET, power * (1.32 + 0.60 * beat));
    fx.star(raise(head, 6.), 21. + 13. * beat, WHITE, power);
    fx.orb(head, 8. + 3. * beat, SCARLET, power);
    let span = f.min(WHIPNADO_PERIOD * 0.68 / orbit.rate) * (0.50 + 0.50 * power);
    for i in 1..=23 {
        let u = i as f32 / 23.;
        let age = u * (1.39 - 0.39 * u);
        let past = f - span * age;
        let p = orbit.tip(past);
        let radial = polar(orbit.yaw + phase(past * orbit.rate));
        let flare = (PI * age).sin() * power;
        let alpha = power * (1. - smooth(u));
        let inside = pt(offset(xy(p), radial, -19. * flare), p[2] - 8. * flare);
        fx::ribbon(fx, p, head, true, alpha);
        fx.streak(inner, inside, 5., SCARLET, alpha * 0.68);
        head = p;
        inner = inside;
    }
}

// Two rising gusts share the rotation of the whip. Their tails start
// just above the floor and widen as they twist past the shoulders.
fn cyclone(fx: &mut Effects, orbit: &Orbit, angle: f32, power: f32, beat: f32) {
    for (lag, height, hot) in [(0.8, 92., false), (PI + 0.8, 72., true)] {
        let mut last = orbit.feet;
        let mut last_edge = last;
        for i in 0..=17 {
            let u = i as f32 / 17.;
            let theta = angle + lag + 4.95 * (1. - u);
            let dir = polar(theta);
            let lift = (height + beat * 15.) * u * power;
            let radius = (48. + u * (137. + 15. * beat)) * power;
            let p = pt(
                offset(xy(orbit.feet), dir, radius),
                orbit.feet[2] + 4. + lift,
            );
            let roll = (u * PI).sin();
            let edge = pt(offset(xy(p), dir, 14. * roll), p[2] - 9. * roll);
            if i > 0 {
                let alpha = power * (0.6 + 0.29 * beat) * smooth(u * 3.) * smooth((1.05 - u) * 5.);
                fx::ribbon(fx, p, last, hot, alpha);
                fx.streak(
                    last_edge,
                    edge,
                    6.,
                    if hot { SCARLET } else { STEEL },
                    alpha * 0.85,
                );
                if i == 13 {
                    fx.star(p, 8. + 6. * beat, WHITE, alpha);
                }
            }
            last = p;
            last_edge = edge;
        }
    }
}

fn wind(fx: &mut Effects, orbit: &Orbit, f: f32, power: f32, beat: f32) {
    let base = xy(orbit.feet);
    let angle = orbit.yaw + phase(f * orbit.rate);
    let ground = power * (1. - smooth(orbit.feet[2] / 30.));
    // Keep the damage boundary legible without a second expanding ring.
    fx.ring(base, WHIPNADO_RADIUS, STEEL, ground * (0.16 + 0.20 * beat));
    let mut arc = fx.obj(
        "sweep",
        raise(orbit.feet, 9.),
        WHIPNADO_RADIUS * 0.89 * power / 50.,
        angle + 1.6,
        SCARLET,
        power * (0.22 + 0.16 * beat),
    );
    arc.pitch = -0.10;
    fx.still.push(arc);
    cyclone(fx, orbit, angle, power, beat);
}

pub(super) fn draw(a: &mut Arena, c: &Cast) {
    let power = extension(c.f);
    if power < 0.01 || a.tumbling() {
        return;
    }
    let orbit = Orbit::new(a, c, a.socket(6));
    let beat = smooth(1. - phase(c.f * a.value(B) / 6.).abs() / 0.93);
    wind(&mut a.fx, &orbit, c.f, power, beat);
    wake(&mut a.fx, &orbit, c.f, power, beat);
}
