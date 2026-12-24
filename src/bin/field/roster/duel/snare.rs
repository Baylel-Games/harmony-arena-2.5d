//! Repeatable close-up from live commands. Input goes through the same
//! Duel, animation and sound paths as a match, with a neutral camera.
use super::{camera::View, *};

pub(super) const FRAMES: u32 = 300;

pub(super) fn target(args: &Args) -> Option<Hero> {
    if !args.bench {
        return None;
    }
    let scene = args.scene.as_deref()?;
    match scene {
        "snare" => Some(Abaraku),
        _ => scene.strip_prefix("snare-").map(Hero::from_scene),
    }
}

pub(super) fn controls(n: u32) -> [Command; 2] {
    let mut keys = Keys::default();
    keys.hero.giant = n == 4;
    keys.skills[0] = n == 29;
    keys.skills[2] = n == 111;
    keys.hero.guard_held = (111..166).contains(&n);
    [
        Command::from_keys(&keys, 0., None, None, true),
        Command::default(),
    ]
}

pub(super) fn frame(camera: &mut View, view: &Duel, size: V, angle: f32, tilt: f32) {
    let t = view.frame as f32;
    let [a, b] = view.players.each_ref().map(|f| f.position);
    let z = view.players[1].roster.a.z;
    let close = smooth((t - 39.) / 30.) * (1. - smooth((t - 131.) / 25.));
    let flight = smooth((t - 168.) / 18.) * (1. - smooth((t - 254.) / 46.));
    let yaw = angle + 0.07 - 0.57 * smooth((t - 45.) / 90.) + 0.44 * smooth((t - 135.) / 35.);
    let focus = mix(mix(a, b, 0.51), b, (close + flight).min(1.));
    let pivot = (45. + z * flight * 0.76) / tilt.clamp(10., 85.).to_radians().tan();
    camera.center = add(focus, screen_to_world([0., -pivot], yaw));
    camera.angle = yaw;
    camera.tilt = tilt;
    let unit = (size[0] / 960.).min(size[1] / 540.);
    let wide = (790. / (dist(a, b) + 80.)).min(2.42);
    camera.zoom = unit * (wide + (3.87 - wide) * close + (2.18 - wide) * flight);
}
