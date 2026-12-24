//! Camera-only debris and light. The shot owns every additional instance.
//! A spray originates at a resolved strike, never at the scripted crosshair.
use super::*;
pub(super) struct Contact {
    pub start: u32,
    point: Point,
    attacker: Hero,
    strength: f32,
    amount: f32,
}
impl Reel {
    pub(super) fn contact(&mut self, victim: usize, damage: f32) {
        let target = &self.fight.players[victim].roster.a;
        let attack = &self.fight.players[1 - victim].roster.a;
        if damage < 7.
            && self
                .hits
                .iter()
                .rev()
                .any(|h| self.frame - h.start < 9 && attack.hero == h.attacker)
        {
            return;
        }
        self.hits.push(Contact {
            start: self.frame,
            point: pt(target.p, target.z + 39. * target.scale),
            attacker: attack.hero,
            strength: (damage / 46.).clamp(0.20, 1.),
            amount: damage,
        });
    }
    pub(super) fn motes(&self, shot: &mut Shot) {
        let zoom = self.camera.zoom;
        let rise = self.camera.tilt.to_radians().cos();
        let base = app::whole(self.camera.center);
        let fx = &self.fight.players[0].roster.a.fx;
        for hit in &self.hits {
            let age = (self.frame - hit.start) as f32 / 60.;
            let n = (11. + hit.strength * 29.) as usize;
            let col = match hit.attacker {
                Kumbaba => BRONZE,
                Scorch => [255, 118, 22],
                Bekonto => [255, 187, 57],
                _ => hit.attacker.color(),
            };
            for i in 0..n {
                let seed = (i as u32 * 149 + hit.start * 23) % 787;
                let u = seed as f32 / 787.;
                let life = 0.16 + u * 0.34;
                if age >= life {
                    continue;
                }
                let a = age / life;
                let angle = i as f32 * 2.39996 + hit.start as f32;
                let speed = (83. + u * 239.) * (0.6 + hit.strength);
                let d = polar(angle);
                let q = offset(xy(hit.point), d, age * speed);
                let z = hit.point[2] + age * (speed * (1.21 * u - 0.18) - 301. * age);
                if z <= 0. {
                    continue;
                }
                let shard = i % 5 == 1 && matches!(hit.attacker, Colossus | Abaraku);
                let body = if shard {
                    "shard"
                } else if i % 7 == 6 {
                    "nova"
                } else {
                    "mote"
                };
                let size = if shard {
                    0.25
                } else if body == "nova" {
                    0.24
                } else {
                    0.99
                };
                let mut o = fx.obj(
                    body,
                    pt(mix(base, q, zoom), z * rise * zoom),
                    size * zoom * (1.19 - a) * (0.64 + u),
                    angle + age * 7.,
                    if i % 3 == 0 { WHITE } else { col },
                    1. - a * a,
                );
                o.roll = 0.0001;
                if shard {
                    o.pitch = age * 9. + angle;
                }
                shot.spawn(o).shadow = false;
            }
        }
    }
    pub(super) fn glow(&self, frame: &mut Frame) {
        let zoom = self.camera.zoom;
        let (s, c) = self.camera.angle.sin_cos();
        let (squash, rise) = self.camera.tilt.to_radians().sin_cos();
        let g = &mut frame.globals;
        let project = |p: Point| {
            let [x, y] = sub(xy(p), app::whole(self.camera.center));
            [
                g.view[0] * 0.5 + (x * c - y * s) * zoom,
                g.view[1] * 0.5 + ((x * s + y * c) * squash - p[2] * rise) * zoom,
            ]
        };
        // This court has no wind pushers. Use those unused uniforms only
        // while the cinematic pass is active, leaving the engine layout intact.
        for slot in &mut g.pushers[..7] {
            *slot = [0.; 4]
        }
        if let Some(h) = self
            .hits
            .iter()
            .filter(|h| self.frame - h.start < 17)
            .max_by_key(|h| {
                ((h.amount + 13.) / (1. + (self.frame - h.start) as f32 * 0.36) * 100.) as u32
            })
        {
            let t = (self.frame - h.start) as f32 / 17.;
            let [x, y] = project(h.point);
            let hue = match h.attacker {
                Kumbaba => BRONZE,
                Bekonto => [253, 159, 61],
                _ => h.attacker.color(),
            };
            g.pushers[0] = [x, y, zoom * (32. + h.strength * 37.), t];
            g.pushers[1] = [hue[0] as f32, hue[1] as f32, hue[2] as f32, h.strength];
        }
        let p = &self.fight.players[0];
        let a = &p.roster.a;
        let beam = match a.hero {
            Abaraku if a.scale > 2.95 && a.buttons.fire && a.z < 1. => {
                let hands = mix3(a.socket(0), a.socket(1), 0.5);
                Some((hands, a.foes[0].body(41.), 14., [184, 72, 255], 1.))
            }
            StarBoy => p
                .roster
                .light
                .bright_beam()
                .map(|(from, to, r)| (from, to, r, [255, 201, 57], 2.)),
            Bekonto => p
                .roster
                .hunter
                .sky_trail()
                .map(|(from, to)| (from, to, 6.6, [255, 121, 34], 3.)),
            _ => None,
        };
        if let Some((from, to, r, hue, kind)) = beam {
            let [ax, ay] = project(from);
            let [bx, by] = project(to);
            g.pushers[2] = [ax, ay, bx, by];
            g.pushers[3] = [hue[0] as f32, hue[1] as f32, hue[2] as f32, r * zoom];
            g.pushers[4] = [kind, 0., 0., 0.];
        }
    }
}
const BRONZE: Tint = [255, 196, 86];
