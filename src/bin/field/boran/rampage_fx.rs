//! Close the discharge around the leading shoulder, then let it fork
//! along the flanks. Susuki's depth buffer hides the far side of the arc.
use super::super::{
    fists_fx::{project_actor, sample, MARKS},
    Form,
};
use super::*;

pub(in super::super) fn draw(
    out: &mut Vec<Vertex>,
    g: &Globals,
    pos: [f32; 2],
    yaw: f32,
    form: Form,
    f: f32,
) {
    let power = ease(f, 4., 10.) * (1. - ease(f, 49., 56.));
    if power <= 0. {
        return;
    }
    let ([x, y], view) = project_actor(g, pos, yaw);
    let storm = form == Form::Charged;
    let mut mesh = Mesh::new(
        g,
        out,
        [x, y, 1. / (g.view[3] * form.scale()), 0.],
        [view.cos, view.sin, 0., 0.],
        storm as u8 as f32,
    );
    let track = &MARKS[if storm {
        "boran-storm-rampage"
    } else {
        "boran-rampage"
    }];
    let hand = sample(track, 0, f);
    let cycle = (f - 10.) * TAU / 13.;
    let high = 33. + 4. * (cycle - 1.8).cos();
    let shoulder = [-17., 31., high];
    let drive = ease(f, 8., 14.) * (1. - ease(f, 48., 54.));
    let flicker = (f * 0.5).floor();
    let half_width = crate::roster::BoranKit::RAMPAGE_HALF_WIDTH;
    // A compact corona, brightest where the forearm takes the weight.
    let plant = 1. - ease(hand[2], 7., 21.);
    mesh.strand(13, |u| {
        let arc = (u * PI).sin();
        let jitter = (u * 27.1 + flicker * 1.9).sin();
        let [x, y, z] = mix(shoulder, hand, u);
        (
            [
                x - arc * (14. + 4. * jitter),
                y + arc * (10. - jitter * 3.),
                z + arc * jitter * 5.,
            ],
            1.4 + arc * 0.6,
            power * (0.65 + 0.46 * plant),
        )
    });
    for flank in [-1., 1.] {
        let lead = flank < 0.;
        let root = if lead {
            shoulder
        } else {
            [16., 21., high + 5.]
        };
        let reach = if lead { 121. } else { 96. };
        mesh.strand(18, |u| {
            let path = ease(u, 0., 0.32);
            let pulse = u * 32. + flank * 3.2;
            let jitter = (pulse + flicker * 1.8).sin() + 0.53 * (pulse * 2.8 - flicker).sin();
            let rim = half_width - 8. + jitter * 3.5 + 5. * (cycle - u * 9.).sin();
            let x = root[0] + flank * path * (rim - root[0].abs());
            let y = root[1] + 9. * (u * 6.).sin() - reach * u * drive;
            let z = root[2] + path * (jitter * 5. + 6. * (u * 8. - cycle).cos() - u * 18.);
            (
                [x, y, z],
                2.05 - u * 1.6,
                power * drive * (1. - u) * if lead { 1.28 } else { 0.91 },
            )
        });
        // Fast chips lift at alternating supports, spread and fall behind.
        for n in 0..9 {
            let seed = n as f32 * 2.39 + flank * 0.61;
            let t = (f * 0.085 + seed).rem_euclid(1.);
            let p = |t: f32| {
                [
                    flank * (22. + t * (half_width - 26. + 14. * seed.cos())),
                    15. - t * (108. + 24. * seed.sin()),
                    3. + (t * PI).sin() * (16. + 13. * seed.sin()),
                ]
            };
            mesh.spark(
                p(t + 0.11),
                p(t),
                1.1 + 0.5 * seed.sin(),
                power * drive * (1. - t) * 1.4,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bytemuck::Zeroable;

    #[test]
    fn rampage_volume_tracks_both_forms_and_dies_before_recovery() {
        let mut g = Globals::zeroed();
        g.view = [1280., 720., 0.62, 1.2];
        g.cam[2] = 1.;
        let mut out = vec![];
        for form in [Form::Base, Form::Charged] {
            for frame in 0..=61 {
                out.clear();
                draw(&mut out, &g, [0.; 2], -0.75, form, frame as f32);
                assert_eq!(!out.is_empty(), (5..56).contains(&frame));
                assert_eq!(out.len() % 3, 0);
                assert!(out.iter().flatten().all(|v| v.is_finite()));
            }
        }
    }
}
