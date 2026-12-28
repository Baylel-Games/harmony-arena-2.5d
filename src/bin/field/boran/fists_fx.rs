//! Boran's knuckle impacts. The pose marks and all contact
//! distances share the unscaled local frame of the body, facing +Y.
use super::{fists, motion::ease};
use std::{collections::HashMap, sync::LazyLock};
use susuki::render::Globals;

pub(super) const SHADE: &str = include_str!("fists.wgsl");

pub(super) type Point = [f32; 3];
pub(super) type Hands = [Point; 2];
type Slot = [f32; 4];

pub(super) static MARKS: LazyLock<HashMap<String, Vec<Hands>>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../../../assets/boran_fists/marks.json"))
        .expect("Boran fist positions")
});

static TRACKS: LazyLock<[[&[Hands]; fists::NAMES.len()]; 2]> = LazyLock::new(|| {
    ["boran-", "boran-storm-"]
        .map(|prefix| fists::NAMES.map(|name| MARKS[&format!("{prefix}{name}")].as_slice()))
});

pub(super) struct Projection {
    pub(super) cos: f32,
    pub(super) sin: f32,
    pub(super) squash: f32,
    pub(super) rise: f32,
}

impl Projection {
    pub(super) fn project(&self, [x, y, z]: Point) -> [f32; 2] {
        [
            x * self.cos - y * self.sin,
            (x * self.sin + y * self.cos) * self.squash - z * self.rise,
        ]
    }
}

pub(super) fn project_actor(g: &Globals, pos: [f32; 2], yaw: f32) -> ([f32; 2], Projection) {
    let dx = pos[0] - g.cam[0].round();
    let dy = pos[1] - g.cam[1].round();
    let x = g.view[0] * 0.5 + g.shake[0] + dx * g.cam[2] - dy * g.cam[3];
    let y = g.view[1] * 0.5 + g.shake[1] + (dy * g.cam[2] + dx * g.cam[3]) * g.view[2];
    let (s, c) = yaw.sin_cos();
    let view = Projection {
        cos: c * g.cam[2] - s * g.cam[3],
        sin: s * g.cam[2] + c * g.cam[3],
        squash: g.view[2],
        rise: (1. - g.view[2].powi(2)).max(0.).sqrt(),
    };
    ([x, y], view)
}

pub(super) fn sample(track: &[Hands], side: usize, f: f32) -> Point {
    let f = f.clamp(0., (track.len() - 1) as f32);
    let a = track[f.floor() as usize][side];
    let b = track[f.ceil() as usize][side];
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * f.fract())
}

fn swing(slots: &mut [Slot], track: &[Hands], side: usize) {
    let contact = track[9][side];
    slots[96] = [
        fists::REACH[side],
        0.5 * fists::ARC[side].to_radians(),
        0.,
        0.,
    ];
    slots[98] = [contact[0], contact[1], contact[2], 0.];
    slots[99] = [0., 0., 0., -1.];
}

fn slam(slots: &mut [Slot], view: &Projection, track: &[Hands], f: f32) {
    slots[96] = [fists::RADIUS, fists::OFFSET, 0., 0.];
    // Pieces launch from the planted knuckles and fall under gravity.
    // XY is projected, ZW carries the tumbling angle and apparent size.
    for (i, slot) in slots[98..128].iter_mut().enumerate() {
        let n = i as f32 + 0.37;
        let t = (f - 15. - 2.2 * (n * 0.384).fract()) / 60.;
        let lift = 102. + 111. * (n * 0.631).fract();
        let z = (lift - 790. * t) * t;
        if t <= 0. || z <= 0. {
            *slot = [0.; 4];
            continue;
        }
        let angle = n * 2.399963;
        let (s, c) = angle.sin_cos();
        let r = (9. + (157. + 142. * (n * 0.237).fract()) * t) * fists::AREA_SCALE;
        let knuckle = track[15][usize::from(s > 0.)];
        let [x, y] = view.project([
            knuckle[0] + s * r,
            knuckle[1] + c * r,
            z * fists::AREA_SCALE,
        ]);
        let size = (1.5 + 2.9 * (n * 0.773).fract()) * ease(z, 0., 3.) * fists::AREA_SCALE;
        *slot = [x, y, angle + 13. * t * c.signum(), size];
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn draw(
    g: &mut Globals,
    pos: [f32; 2],
    zoom: f32,
    yaw: f32,
    scale: f32,
    step: usize,
    clip: usize,
    f: f32,
    charged: bool,
) {
    g.blink[94] = [0.; 4];
    // A defender entering at frame 16 still gets a short contact pulse.
    let active = if step == 2 { 4.0..31.0 } else { 1.0..23.0 };
    if step > 2 || zoom <= 0. || scale <= 0. || !active.contains(&f) {
        return;
    }
    let track = TRACKS[charged as usize][step];
    let ([x, y], view) = project_actor(g, pos, yaw);
    // Both passes scale around the actual knuckles and hit positions.
    g.blink[93][2] = fists::AREA_SCALE;
    g.blink[94] = [x, y, 1. / (zoom * scale), (step + 1) as f32];
    g.blink[95] = [view.cos, view.sin, f, if charged { 1. } else { 0. }];
    if step == 2 {
        slam(&mut g.blink, &view, track, f);
    } else {
        swing(&mut g.blink, track, step);
    }
    // Alternate wind-ups end at frame eight. Match the displayed pose
    // while continuing to read debris origins from the full clip.
    let track = TRACKS[charged as usize][clip];
    let hands = track[(f.round() as usize).min(track.len() - 1)];
    let [x, y, z] = hands[usize::from(step == 1)];
    let [u, v, w] = hands[1];
    g.blink[96][2] = z;
    g.blink[96][3] = w;
    g.blink[97] = [x, y, u, v];
}

#[test]
fn charge_matches_the_visible_knuckles_on_every_windup() {
    use bytemuck::Zeroable;
    let mut g = Globals::zeroed();
    for (charged, prefix) in [(false, "boran-"), (true, "boran-storm-")] {
        for (clip, name) in fists::NAMES.iter().enumerate() {
            let step = match clip {
                0 | 5..=8 => 0,
                1 | 9 => 1,
                2 | 10 => 2,
                _ => continue,
            };
            let track = &MARKS[&format!("{prefix}{name}")];
            for f in [5, 6, 7, 8] {
                draw(&mut g, [0.; 2], 1., 0., 1., step, clip, f as f32, charged);
                let [x, y, u, v] = g.blink[97];
                assert_eq!([x, y, g.blink[96][2]], track[f][usize::from(step == 1)]);
                if step == 2 {
                    assert_eq!([u, v, g.blink[96][3]], track[f][1]);
                }
            }
        }
    }
}

#[test]
fn pressure_starts_at_contact_and_does_not_follow_the_retracting_hand() {
    let view = Projection {
        cos: 1.,
        sin: 0.,
        squash: 1.,
        rise: 0.,
    };
    let mut slots = [[0.; 4]; 128];
    for form in ["boran-", "boran-storm-"] {
        for (side, attack) in ["right", "backhand"].iter().enumerate() {
            let track = &MARKS[&format!("{form}{attack}")];
            swing(&mut slots, track, side);
            assert_eq!(&slots[98][..3], &track[9][side]);
            assert_eq!(slots[96][0], fists::REACH[side]);
            assert_eq!(slots[96][1], fists::ARC[side].to_radians() * 0.5);
        }
        slam(&mut slots, &view, &MARKS[&format!("{form}slam")], 15.);
        assert_eq!(slots[96], [fists::RADIUS, fists::OFFSET, 0., 0.]);
    }
}
