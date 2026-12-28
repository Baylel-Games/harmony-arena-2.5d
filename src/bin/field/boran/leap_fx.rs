//! Both ends of the jump stay pinned to the court as the camera travels.
//! Stones use the same vertical projection as the airborne character.
use super::{
    fists_fx::project_actor,
    motion::ease,
    primal::{LAND, LAUNCH, RADIUS},
    V,
};
use susuki::render::Globals;

pub(super) const SHADE: &str = include_str!("leap.wgsl");

// The clap and the leap own this part of the light pass at different times.
// Leave the storm and the basic attacks free to overlap the cooling crater.
pub(super) fn clear(g: &mut Globals) {
    g.blink[21] = [0.; 4];
}

pub(super) fn draw(g: &mut Globals, start: V, end: V, zoom: f32, f: f32, charged: bool) {
    clear(g);
    if zoom <= 0. || f < LAUNCH - 7. || f >= LAND + 38. {
        return;
    }
    let ([x, y], view) = project_actor(g, end, 0.);
    let ([u, v], _) = project_actor(g, start, 0.);
    let age = f - LAND;
    let air = f - LAUNCH;
    let landing = age >= 0.;
    let slots = &mut g.blink;
    slots[21] = [x, y, 1. / zoom, if charged { 1. } else { 0. }];
    slots[22] = [u, v, air, age];
    slots[23] = [RADIUS, 0., 0., 0.];
    let elapsed = if landing { age } else { air };
    if elapsed < 0. || (!landing && elapsed >= 19.) || elapsed >= 34. {
        return;
    }
    let count = if landing { 40 } else { 16 };
    slots[23][1] = count as f32;
    for (i, dst) in slots[24..24 + count].iter_mut().enumerate() {
        *dst = [0.; 4];
        let n = i as f32 + 0.41;
        let scatter = (n * 0.7341).fract();
        let dust = i % 5 == 0;
        let spark = !dust && i % 2 == 0;
        let scale = if landing { 1. } else { 0.52 };
        // The nearest chips leave first. The later ones come off the lip.
        let t = (elapsed / scale - 5.2 * scatter) / 60.;
        if t <= 0. {
            continue;
        }
        let a = 2.399963 * n;
        let (s, c) = a.sin_cos();
        let kick = 114. + 231. * (n * 0.3557).fract();
        let speed = 83. + 163. * (n * 0.6914).fract();
        let z = if dust {
            7. + t * 43.
        } else {
            t * (kick - 713. * t)
        };
        if z <= 0. {
            continue;
        }
        let r = scale * (23. + scatter * 53. + speed * t);
        let [dx, dy] = view.project([c * r, s * r, scale * z]);
        let spin = if spark {
            let [vx, vy] = view.project([c * speed, s * speed, kick - 1426. * t]);
            vy.atan2(vx)
        } else {
            a + (n.sin() * 27. + 5.) * t
        };
        let size = if dust {
            (9. + 37. * t) * (1. - ease(t, 0.22, 0.45))
        } else if spark {
            2. + 1.8 * (n * 0.578).fract()
        } else {
            2.1 + 4.7 * (n * 0.531).fract()
        };
        *dst = [dx, dy, spin, size * scale];
    }
}
