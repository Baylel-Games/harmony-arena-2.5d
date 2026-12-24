#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use std::f32::consts::TAU;
use susuki::{
    app::{self, Args, Frame, Keys, Play, Setup},
    assets::{Assets, ATLAS_W},
    files,
    scene::{Scene, SLICE_THICK},
};

const HELP: &str = "Scorch • Harmony Arena / Susuki
A,D: rotate   W,S: tilt   Space: spin   C: angle preset   J: freeze   Q,E: 45 degrees   F: clean backdrop
--scene spin|still|clean --turn DEG --tilt DEG --bench --frames N --shot FILE --shot-scale N\n";
const PACK: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/scorch.pack"));
const SIZE: (u32, u32) = (320, 180);
const FRONT: f32 = 14.0;
const TURN_FRAMES: u32 = 600;

// Every painted voxel sweeps out a circle on the turntable. Measure the
// largest circle per slice over the whole animation. This keeps both staff
// tips in the frame without causing a camera bob as the hero moves.
fn profile(assets: &Assets, def: usize) -> Vec<(f32, f32)> {
    let model = &assets.defs[def];
    let mut radii = vec![0.0_f32; model.count as usize];
    for sheet in &model.paints[0].frames {
        for (k, sl) in sheet.slices.iter().enumerate() {
            for y in 0..sl.h {
                let row = (sl.y + y) as usize * ATLAS_W as usize + sl.x as usize;
                for x in 0..sl.w {
                    if assets.atlas[4 * (row + x as usize) + 3] == 0 {
                        continue;
                    }
                    let dx = x as f32 + sl.ox as f32;
                    let dy = y as f32 + sl.oy as f32;
                    let rr = (dx.abs().max((dx + 1.0).abs())).powi(2)
                        + (dy.abs().max((dy + 1.0).abs())).powi(2);
                    radii[k] = radii[k].max(rr);
                }
            }
        }
    }
    radii
        .iter()
        .enumerate()
        .filter(|(_, r)| **r > 0.0)
        .map(|(k, r)| (k as f32 * SLICE_THICK, r.sqrt()))
        .collect()
}

struct Studio {
    yaw: f32,
    incline: f32,
    spin: bool,
    frozen: bool,
    clean: bool,
    frames: u32,
    looks: [f32; 2],
    profile: Vec<(f32, f32)>,
}

impl Studio {
    fn framing(&self) -> (f32, f32) {
        let (sin, cos) = self.incline.to_radians().sin_cos();
        let (mut top, mut bottom) = (0.0_f32, 0.0_f32);
        for &(z, r) in &self.profile {
            top = top.max((z + SLICE_THICK) * cos + r * sin);
            bottom = bottom.min(z * cos - r * sin);
        }
        // Include the engraved outer rim when the camera is low.
        bottom = bottom.min(-82.0 * sin);
        let zoom = ((SIZE.1 as f32 - 10.0) / (top - bottom)).min(1.0);
        (zoom, (top + bottom) * 0.5 * zoom / sin)
    }

    fn pose(&mut self, scene: &mut Scene, dt: f32) {
        if self.spin {
            self.yaw = (self.yaw + dt * TAU / 10.0).rem_euclid(TAU);
        }
        let hero = &mut scene.objects[0];
        hero.turn = self.yaw;
        hero.scale = self.framing().0;
        let rate = if self.frozen { 0.0 } else { 1.0 };
        if hero.speed != rate {
            hero.set_speed(rate, scene.time);
        }
        self.frames += 1;
    }
}

impl Play for Studio {
    fn fixed_camera(&self) -> bool {
        true
    }

    fn update(&mut self, scene: &mut Scene, _: &Assets, keys: &Keys, _: f32, dt: f32) {
        if keys.secondary {
            self.spin = !self.spin;
        }
        if keys.primary {
            self.frozen = !self.frozen;
        }
        if keys.skills[2] {
            self.clean = !self.clean;
        }
        if keys.mv[0].abs() > 0.01 || keys.skills[0] || keys.skills[1] {
            self.spin = false;
            self.yaw += keys.mv[0] * dt * 1.65;
            self.yaw += (keys.skills[1] as i32 - keys.skills[0] as i32) as f32 * TAU / 8.0;
        }
        self.incline = (self.incline - keys.mv[1] * dt * 26.0).clamp(10.0, 65.0);
        self.pose(scene, dt);
    }

    fn auto(&mut self, scene: &mut Scene, _: &Assets, angle: f32, dt: f32) {
        // The recorded spin holds briefly at the start and end of the loop.
        if self.spin {
            let time = (self.frames % TURN_FRAMES) as f32 / TURN_FRAMES as f32;
            let u = ((time - 0.08) / 0.84).clamp(0.0, 1.0);
            let ramp = 0.1;
            let travel = if u < ramp {
                u * u / (2.0 * ramp)
            } else if u > 1.0 - ramp {
                1.0 - ramp - (1.0 - u).powi(2) / (2.0 * ramp)
            } else {
                u - ramp * 0.5
            };
            self.yaw = angle + TAU * travel / (1.0 - ramp);
        }
        self.pose(scene, 0.0);
        // Keep the 12 fps animation exactly aligned with the 60 fps recording.
        scene.time = self.frames as f32 * dt;
    }

    fn done(&self) -> bool {
        self.frames >= TURN_FRAMES
    }
    fn report(&self, _: bool) -> bool {
        self.yaw.is_finite() && self.frames > 0
    }
    fn focus(&self) -> [f32; 2] {
        [self.looks[0], self.looks[1] - self.framing().1]
    }
    fn camera(&self) -> Option<([f32; 2], f32)> {
        Some((self.focus(), 0.0))
    }
    fn tilt(&self) -> Option<f32> {
        Some(self.incline)
    }

    fn toggle_view(&mut self) {
        self.incline = if self.incline < 31.0 { 42.0 } else { FRONT };
    }

    fn frame(&mut self, frame: &mut Frame) {
        let g = &mut frame.globals;
        g.ground2[3] = self.framing().0;
        g.view[3] = if self.clean { 1.0 } else { 0.0 };
        // Baked cel shading plus a frontal key on the gold trim.
        g.light[0] = -0.19;
        g.light[1] = 0.58;
    }

    fn status(&self) -> String {
        String::from("A/D döndür   W/S eğim   Space tur   C açı   J duraklat   F zemin")
    }
}

fn make(args: &Args, assets: &Assets) -> Result<Setup, String> {
    let def = assets.def("scorch-idle").ok_or("Missing scorch-idle")?;
    let mode = args.scene.as_deref().unwrap_or("still");
    let yaw = if args.bench || args.turn != 0.0 {
        args.turn
    } else {
        FRONT
    }
    .to_radians();
    let studio = Studio {
        yaw,
        incline: args.tilt.unwrap_or(FRONT),
        spin: mode == "spin",
        frozen: false,
        clean: mode == "clean",
        frames: 0,
        looks: args.look,
        profile: profile(assets, def),
    };
    let mut scene = Scene::single(def, [0.0, 0.0], yaw, 0.0);
    // Keep Susuki's continuous slab path active even at low camera angles.
    // Flat horizontal quads can undersample thin features like the eyes.
    scene.objects[0].roll = 0.0001;
    scene.objects[0].scale = studio.framing().0;
    Ok(Setup {
        tilt: studio.incline,
        play: Some(Box::new(studio)),
        lighting: Some(include_str!("kiln.wgsl").to_owned()),
        size: Some(SIZE),
        ..Setup::new(scene)
    })
}

fn main() {
    if !std::env::args().any(|a| a == "--assets") {
        files::mount(PACK).unwrap();
    }
    app::main_in(
        "assets/scorch",
        "Harmony Arena  /  Scorch    •    Susuki",
        HELP,
        &|_| false,
        &make,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn embedded_idle_and_controls() {
        files::mount(PACK).unwrap();
        let art = susuki::assets::load(Path::new("assets/scorch"), None).unwrap();
        let hero = &art.defs[art.def("scorch-idle").unwrap()];
        assert_eq!(hero.paints[0].frames.len(), 24);
        assert_eq!(hero.fps, 12.0);
        assert!(art.atlas_h <= 4096);
        for sheet in &hero.paints[0].frames {
            assert_eq!(sheet.slices.len(), 110);
            assert!(sheet.slices.iter().filter(|s| s.w > 0).count() >= 95);
        }
        let args = app::parse(
            ["--scene".to_string(), "spin".to_string()].into_iter(),
            HELP,
        )
        .unwrap();
        let mut setup = make(&args, &art).unwrap();
        let studio = setup.play.as_mut().unwrap();
        let scene = &mut setup.scene;
        for _ in 0..TURN_FRAMES {
            studio.auto(scene, &art, 0.0, 1.0 / 60.0);
        }
        assert!(studio.done() && studio.report(false));
        assert!((scene.objects[0].turn.cos() - 1.0).abs() < 0.001);
        let start = scene.objects[0].turn;
        let freeze = Keys {
            primary: true,
            secondary: true,
            ..Default::default()
        };
        studio.update(scene, &art, &freeze, 0.0, 0.016);
        let clock = scene.objects[0].anim_time(scene.time);
        scene.update(0.4);
        assert_eq!(scene.objects[0].anim_time(scene.time), clock);
        let rotate = Keys {
            mv: [1.0, 0.0],
            ..Default::default()
        };
        studio.update(scene, &art, &rotate, 0.0, 0.2);
        assert!(scene.objects[0].turn > start + 0.25);
        studio.toggle_view();
        assert_eq!(studio.tilt(), Some(42.0));
    }
}
