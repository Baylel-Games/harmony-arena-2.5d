//! Depth-tested, additive light for Star Boy. The arena owns all hit tests
//! and animation clocks. This pass only reads their resolved positions.
use super::*;
mod rays;
mod skills;
pub(super) use rays::Flare;
use susuki::{
    render::{SpriteInstance, SPRITE_ADDITIVE, SPRITE_GLOW},
    scene::Camera,
    sprites::SpriteSheet,
};

pub(super) const AURA: Tint = [255, 190, 65];
const GLINT: u32 = 0;
const SHARD: u32 = 1;
const ARC: u32 = 2;
const MOTE: u32 = 3;
const WAKE: u32 = 4;
const PHASES: u32 = 8;
const SUNLET: u32 = WAKE + PHASES;
const ORBIT: u32 = SUNLET + 1;
const HAZE: u32 = ORBIT + 1;
const SLASH: u32 = HAZE + 1;
const LENS: u32 = SLASH + 1;
const CORONA: u32 = LENS + 1;
const RIBBON: u32 = CORONA + 1;
const RETRACT: f32 = 0.077;
const LIFE: f32 = 0.19;

#[derive(Clone)]
pub(super) struct Afterglow {
    start: Point,
    end: Point,
    flight: f32,
    age: f32,
    contact: bool,
    pair: bool,
}

impl Afterglow {
    pub(super) fn new(shot: &Pulse, end: Point, contact: bool) -> Self {
        Self {
            start: shot.from,
            end,
            flight: shot.t,
            age: 0.,
            contact,
            pair: shot.pair,
        }
    }

    pub(super) fn tick(&mut self) -> bool {
        self.age += STEP;
        self.age < if self.pair { LIFE } else { 0.145 }
    }
}

impl Roster {
    pub(crate) fn draw_star_light(&self, frame: &mut Frame) {
        if self.hero() != StarBoy || self.picking || self.knocked_out() {
            return;
        }
        let sprites = &frame.assets.sprites;
        let Some(id) = sprites.sheet("star-pulse") else {
            return;
        };
        let mut fx = Sunlight::new(
            &sprites.sheets[id],
            frame.cam,
            frame.globals.view[3],
            frame.effects,
        );
        fx.draw(&self.light, &self.a);
    }
}

// Points and offsets stay in court units. The same projection and zoom
// are used for solo, rotated duel cameras and both teams in Twin Gates.
struct Sunlight<'a> {
    sheet: &'a SpriteSheet,
    cam: &'a Camera,
    out: &'a mut Vec<SpriteInstance>,
    zoom: f32,
    rise: f32,
    rot: (f32, f32),
}

impl<'a> Sunlight<'a> {
    fn new(
        sheet: &'a SpriteSheet,
        cam: &'a Camera,
        zoom: f32,
        out: &'a mut Vec<SpriteInstance>,
    ) -> Self {
        Self {
            sheet,
            cam,
            out,
            zoom,
            rise: (1. - cam.squash * cam.squash).max(0.).sqrt(),
            rot: cam.angle.sin_cos(),
        }
    }

    fn draw(&mut self, light: &Light, a: &Arena) {
        self.casts(light, a);
        for b in &light.beams {
            self.beam(b);
        }
        for f in &light.flares {
            self.flare(f);
        }
        for p in &light.shots {
            let at = mix3(p.from, p.to, sat(p.t / p.duration));
            self.pulse(p.from, at, p.t, 0., p.pair);
        }
        for f in &light.embers {
            self.pulse(f.start, f.end, f.flight, f.age, f.pair);
            if f.contact {
                self.impact(f.end, f.age, f.pair);
            }
        }
    }

    fn project(&self, p: Point) -> V {
        let [x, y] = sub(xy(p), self.cam.center);
        let (s, c) = self.rot;
        [
            x * c - y * s,
            (x * s + y * c) * self.cam.squash - p[2] * self.rise,
        ]
    }

    fn sprite(&mut self, kind: u32, at: Point, size: f32, spin: f32, alpha: f32) {
        self.layer(kind, at, size, spin, alpha, SPRITE_ADDITIVE | SPRITE_GLOW);
    }

    fn fleck(&mut self, kind: u32, at: Point, size: f32, spin: f32, alpha: f32) {
        self.layer(kind, at, size, spin, alpha, SPRITE_ADDITIVE);
    }

    fn layer(&mut self, kind: u32, at: Point, size: f32, spin: f32, alpha: f32, flags: i16) {
        let scale = self.zoom * size;
        if alpha < 0.01 || scale < 0.012 {
            return;
        }
        let rect = self.sheet.cell(0, 0, kind);
        let [x, y] = mul(self.project(at), self.zoom);
        let margin = rect[2] as f32 * scale * 0.72 + 8.;
        if x.abs() > self.cam.view[0] * 0.5 + margin || y.abs() > self.cam.view[1] * 0.5 + margin {
            return;
        }
        let [px, py] = self.sheet.pivot;
        self.out.push(SpriteInstance {
            anchor: mix(self.cam.center, xy(at), self.zoom),
            lss: [(at[2] * self.rise * self.zoom).max(0.), scale, spin, 6.],
            rect,
            misc: [px as i16, py as i16, 0, flags],
            tint: [255, 255, 255, (sat(alpha) * 255.).round() as u8],
            extra: [0; 4],
        });
    }

    fn pulse(&mut self, start: Point, tip: Point, flight: f32, age: f32, pair: bool) {
        let t = flight + age;
        let phase = start[2] * 0.27 + t * 38.;
        let spark = 1. - smooth(t / if pair { 0.125 } else { 0.081 });
        if pair {
            self.sprite(GLINT, start, 0.58 * spark, -0.23 + t * 4., 0.72 * spark);
        } else {
            self.fleck(ARC, start, 0.23 + 0.33 * (1. - spark), phase, 0.75 * spark);
        }

        // A short afterimage slides into the contact point. It cannot
        // travel beyond cover or snap back to the hand on the next shot.
        let fade = 1. - smooth(age / RETRACT);
        if fade <= 0. {
            return;
        }
        let length = dist(xy(start), xy(tip)).hypot(start[2] - tip[2]);
        let trail = if pair { 0.044 } else { 0.038 };
        let back = (SHOT_SPEED * trail / length.max(1.)).min(1.) * fade;
        let tail = mix3(tip, start, back);
        let axis = sub(self.project(tip), self.project(tail));
        let turn = axis[1].atan2(axis[0]);
        let frame = ((phase * PHASES as f32 / TAU).round() as u32) % PHASES;
        self.sprite(
            WAKE + frame,
            mix3(tail, tip, 0.5),
            len(axis) / 116.,
            turn,
            0.78 * fade,
        );

        // Each fleck is shed at a fixed distance behind the moving head.
        // Its own clock carries it outward as the shot flies on. None of
        // the particles steer or sample the gameplay RNG.
        let normal = side(towards(xy(start), xy(tip)));
        let gap = SHOT_SPEED * if pair { 0.011 } else { 0.016 };
        let last = (length / gap) as usize;
        for i in last.saturating_sub(8)..=last {
            let at = gap * (i as f32 + 0.39);
            let u = ((length - at) / SHOT_SPEED + age) / 0.088;
            if at > length || u >= 1. {
                continue;
            }
            let a = 2.4 * i as f32 + start[2] * 0.27 + 1.5 * u;
            let spread = (6. + 16. * u.sqrt()) * (1. - 0.21 * (a * 3.1).cos());
            let centre = mix3(start, tip, 0.72 * at / length + 0.28);
            let q = pt(
                offset(xy(centre), normal, spread * a.cos()),
                centre[2] + spread * a.sin(),
            );
            let (kind, size) = match i % 4 {
                0 => (GLINT, 0.35),
                1 | 3 => (SHARD, 0.46),
                _ => (MOTE, 0.68),
            };
            let strength = sat(0.35 + u * 12.) * (1. - smooth(u));
            self.sprite(
                kind,
                q,
                size * (1. - 0.56 * u),
                turn + 0.29 * a.sin(),
                strength,
            );
        }
        if !pair {
            // Barrage is a stream of pearl-like satellites. Keep a little
            // of each orbit on the head as it accelerates away.
            self.sprite(SUNLET, tip, 0.42 * fade, phase, 0.93 * fade);
            self.fleck(
                ORBIT,
                tip,
                0.32 * fade,
                turn + 1.2 + 0.38 * phase.sin(),
                0.92 * fade,
            );
            self.sprite(GLINT, tip, 0.63 * fade, 0.24 * phase.cos(), 0.89 * fade);
            return;
        }
        self.sprite(SHARD, tip, 0.84 * fade, turn, 0.88 * fade);
        self.sprite(
            GLINT,
            tip,
            (0.81 + 0.08 * phase.cos()) * fade,
            0.12 * phase.sin(),
            fade,
        );
    }

    fn impact(&mut self, p: Point, age: f32, pair: bool) {
        let t = sat(age / if pair { LIFE } else { 0.145 });
        let spread = 1. - (1. - t).powi(3);
        let alpha = (1. - t).powi(2);
        self.sprite(
            if pair { ARC } else { CORONA },
            p,
            0.24 + 0.61 * spread,
            t * 1.1,
            0.79 * alpha,
        );
        self.sprite(GLINT, p, 0.91 * (1. - t), 0.38 - t, alpha);
        for i in 0..7 {
            let a = i as f32 * 2.39996 + 0.35;
            let r = 5. + spread * (19. + 10. * (a * 7.).sin());
            let q = pt(
                offset(xy(p), polar(a), r),
                p[2] + spread * (a * 3.1).cos() * 17.,
            );
            let v = sub(self.project(q), self.project(p));
            self.sprite(
                if i % 3 == 0 { MOTE } else { SHARD },
                q,
                0.47 * (1. - t),
                v[1].atan2(v[0]),
                1. - t,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{art, start};
    use susuki::{assets::Solid, collide::Collider};

    fn sprites(r: &Roster, angle: f32, zoom: f32) -> Vec<SpriteInstance> {
        let atlas = &art().sprites;
        let sheet = &atlas.sheets[atlas.sheet("star-pulse").unwrap()];
        assert!(sheet.additive && sheet.glow);
        assert_eq!(sheet.anims[0].frames, RIBBON + PHASES);
        let cam = Camera {
            center: O,
            angle,
            squash: 0.6,
            view: [1280., 720.],
            shake: O,
        };
        let mut out = Vec::new();
        Sunlight::new(sheet, &cam, zoom, &mut out).draw(&r.light, &r.a);
        out
    }

    fn setup_shots() -> Roster {
        let (mut scene, mut field) = start();
        field.select(&mut scene, art(), StarBoy, true);
        let a = &mut field.roster.a;
        a.p = [-220., 0.];
        a.walls = World::new(vec![]);
        a.aim = [1., 0.];
        a.foes[0].p = [220., 0.];
        a.foes[1].p = [0., 200.];
        field.roster
    }

    fn advance(r: &mut Roster, n: usize) {
        for _ in 0..n {
            r.a.fx.tick();
            r.light.step(&mut r.a);
        }
    }

    #[test]
    fn ten_waiting_photons_fit_around_the_head_on_a_small_rotated_camera() {
        let mut r = setup_shots();
        let atlas = &art().sprites;
        let sheet = &atlas.sheets[atlas.sheet("star-pulse").unwrap()];
        r.light.barrage = Some((0.33, 0));
        for angle in [0., 1.09, -1.47, 2.52] {
            let cam = Camera {
                center: r.a.p,
                angle,
                squash: 0.6,
                view: [320., 180.],
                shake: O,
            };
            for z in [0., 29., 48.] {
                r.a.z = z;
                let mut out = Vec::new();
                Sunlight::new(sheet, &cam, 1., &mut out).draw(&r.light, &r.a);
                let (s, c) = angle.sin_cos();
                let mut points = Vec::new();
                for core in out.iter().filter(|o| o.rect == sheet.cell(0, 0, SUNLET)) {
                    let delta = sub(core.anchor, cam.center);
                    let offset = [
                        dot(delta, [c, -s]),
                        dot(delta, [s, c]) * cam.squash - core.lss[0],
                    ];
                    assert!(offset[0].abs() < 150. && offset[1].abs() < 80.);
                    assert!(points.iter().all(|&p| dist(p, offset) > 13.));
                    points.push(offset);
                }
                assert_eq!(points.len(), BARRAGE_COUNT);
            }
        }
        r.light.interrupt();
        assert!(sprites(&r, 0., 1.).is_empty());
    }

    #[test]
    fn growing_ribbon_is_clipped_to_its_tip_and_keeps_a_constant_width() {
        let atlas = &art().sprites;
        let sheet = &atlas.sheets[atlas.sheet("star-pulse").unwrap()];
        let cam = Camera {
            center: O,
            angle: 0.,
            squash: 0.6,
            view: [1280., 720.],
            shake: O,
        };
        let mut scale = None;
        let start = [-420., 0., 42.];
        let end = [130., 0., 42.];
        for step in 0..=60 {
            let u = step as f32 / 60.;
            let mut out = Vec::new();
            Sunlight::new(sheet, &cam, 1., &mut out).ribbon(start, end, 8.4, 0.3, 1., u);
            assert_eq!(out.is_empty(), step == 0);
            let tip = mix3(start, end, u)[0];
            for tile in &out {
                assert_eq!(*scale.get_or_insert(tile.lss[1]), tile.lss[1]);
                let lo = tile.anchor[0] - tile.misc[0] as f32 * tile.lss[1];
                let hi = lo + tile.rect[2] as f32 * tile.lss[1];
                assert!(lo >= start[0] - 1.1 && hi <= tip + 1.1);
            }
        }
    }

    #[test]
    fn all_live_casts_render_without_mouse_fire_and_fully_clear() {
        let atlas = &art().sprites;
        let sheet = &atlas.sheets[atlas.sheet("star-pulse").unwrap()];
        let (mut scene, mut f) = start();
        for (slot, cell) in [
            (B, SUNLET),
            (C, SLASH),
            (Q, ARC),
            (E, SUNLET),
            (R, CORONA),
            (SHIFT, ORBIT),
            (JUMP, ORBIT),
        ] {
            f.select(&mut scene, art(), StarBoy, true);
            f.combat.target = Some(1);
            let mut seen = false;
            let mut light = false;
            for tick in 0..352 {
                if tick == 0 || (slot == JUMP && tick == 22) {
                    f.roster.a.buttons.tap[slot] = true;
                }
                f.roster.step(&mut f.combat, &Keys::default(), 0.);
                let items = sprites(
                    &f.roster,
                    tick as f32 * 0.017,
                    if tick % 2 == 0 { 1. } else { 0.34 },
                );
                seen |= items.iter().any(|o| o.rect == sheet.cell(0, 0, cell));
                light |= f.roster.glow().0[3] > 0.;
                assert!(items.len() < 112, "slot {slot}, tick {tick}");
                assert!(items
                    .iter()
                    .all(|o| o.lss.iter().chain(&o.anchor).all(|v| v.is_finite())
                        && o.misc[3] & SPRITE_ADDITIVE != 0
                        && o.tint[3] > 0));
            }
            assert!(seen && light, "missing skill {slot}");
            assert_eq!(f.roster.light.pulses, 0);
            assert!(
                sprites(&f.roster, 0., 1.).is_empty(),
                "lingering skill {slot}"
            );
        }
    }

    #[test]
    fn twin_pulse_and_barrage_light_their_own_tips_and_keep_separate_hits() {
        let mut r = setup_shots();
        let palm = r.a.chest();
        r.light.shoot(&mut r.a, palm, false);
        advance(&mut r, 1);
        let photon = &r.light.shots[0];
        let emitted = mix3(photon.from, photon.to, photon.t / photon.duration);
        assert_eq!(r.glow().0[..3], emitted);
        let volley = sprites(&r, 0., 1.);
        assert!(dist(volley.last().unwrap().anchor, xy(emitted)) < 0.01);
        assert!(r
            .a
            .fx
            .still
            .iter()
            .all(|o| o.def != r.a.fx.def_for("laser")));
        r.light.shoot(&mut r.a, palm, true);
        advance(&mut r, 12);
        let p = &r.light.shots[1];
        let tip = mix3(p.from, p.to, p.t / p.duration);
        let (hot, hue) = r.glow();
        assert_eq!(hue, AURA);
        assert_eq!(&hot[..3], &tip);
        for (angle, zoom) in [(0., 1.), (1.72, 0.42), (-0.88, 1.08)] {
            let path = sprites(&r, angle, zoom);
            assert!((8..=29).contains(&path.len()));
            assert!(path
                .iter()
                .all(|s| s.lss.iter().all(|v| v.is_finite()) && s.misc[3] & SPRITE_ADDITIVE != 0));
            let head = path.last().unwrap();
            assert_eq!(head.misc[3], SPRITE_ADDITIVE | SPRITE_GLOW);
            assert!(dist(head.anchor, mul(xy(tip), zoom)) < 0.01);
            assert!((head.lss[0] - tip[2] * zoom * 0.8).abs() < 0.01);
        }
        advance(&mut r, 17);
        assert_eq!(r.a.foes[0].damage, 13.);
        assert_eq!(r.a.foes[0].hit_count, 2);
        assert_eq!(r.light.chain[0], 1);
        assert_eq!(r.light.embers.iter().filter(|e| e.pair).count(), 1);
        advance(&mut r, 16);
        assert!(r.light.embers.is_empty());
    }

    #[test]
    fn twin_pulse_stops_at_new_cover_then_fully_fades() {
        let mut r = setup_shots();
        let palm = r.a.chest();
        r.light.shoot(&mut r.a, palm, true);
        advance(&mut r, 4);
        for id in ["laser", "ray"] {
            assert!(r.a.fx.still.iter().all(|o| o.def != r.a.fx.def_for(id)));
        }
        r.a.walls = World::new(vec![Collider::new(
            Solid::Round(30.),
            O,
            0.,
            1.,
            HEIGHT,
            42,
        )]);
        advance(&mut r, 9);
        let f = &r.light.embers[0];
        assert!(r.light.shots.is_empty() && f.contact);
        assert!((-36. ..=-32.).contains(&f.end[0]));
        assert!(!sprites(&r, 0., 1.).is_empty());
        advance(&mut r, 30);
        assert_eq!(r.a.foes[0].damage, 0.);
        assert!(r.light.embers.is_empty() && sprites(&r, 0., 1.).is_empty());
        assert_eq!(r.glow().0[3], 0.);
    }

    #[test]
    fn overlapping_twin_pulses_only_flinch_on_the_third_body_hit() {
        for structure in [false, true] {
            let mut r = setup_shots();
            let from = r.a.chest();
            r.a.foes[0].structure = structure;
            r.light.shoot(&mut r.a, from, true);
            advance(&mut r, 10);
            r.light.shoot(&mut r.a, from, true);
            advance(&mut r, 4);
            assert_eq!(r.light.shots.len(), 2);
            let path = sprites(&r, 0., 1.);
            assert!(path.iter().any(|s| s.anchor[0] > 145.));
            assert!(path.iter().any(|s| s.anchor[0] < -100.));
            advance(&mut r, 6);
            assert_eq!(r.a.foes[0].damage, 8.);
            r.light.shoot(&mut r.a, from, true);
            advance(&mut r, 10);
            assert_eq!(r.a.foes[0].damage, 16.);
            assert_eq!(r.a.foes[0].flinch, 0.);
            advance(&mut r, 32);
            assert_eq!(r.a.foes[0].damage, 24.);
            assert_eq!(r.a.foes[0].flinch, if structure { 0. } else { 0.24 });
            assert!(r.light.embers.is_empty());
        }
    }
}
