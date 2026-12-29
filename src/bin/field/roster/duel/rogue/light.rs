//! Uniforms shared by the arena and the additional combat telegraphs.
use super::actors::*;
use super::*;
struct Warnings<'a> {
    g: &'a mut susuki::render::Globals,
    count: usize,
}
const NORMAL: f32 = 0.;
const LIVE: f32 = 1.;
const NEXT: f32 = 2.;
const MAGIC: f32 = 3.;
const VIOLET: f32 = 4.;
impl Warnings<'_> {
    fn shape(&mut self, ab: [V; 2], params: [f32; 4]) {
        let [a, b] = ab;
        let geom = [a[0], a[1], b[0], b[1]];
        let i = self.count;
        if i < 8 {
            self.g.pushers[i * 2] = geom;
            self.g.pushers[i * 2 + 1] = params;
        } else if i < 16 {
            self.g.lights[i] = geom;
            self.g.light_col[i] = params;
        } else {
            return;
        }
        self.count += 1;
        self.g.game_fx[3] = self.count as f32;
    }
    fn strip(&mut self, a: V, b: V, r: f32, u: f32, style: f32) {
        self.shape([a, b], [1., r, u, style]);
    }
    fn zone(&mut self, p: V, r: f32, u: f32, style: f32) {
        self.shape([p, p], [2., r, u, style]);
    }
    fn cast(&mut self, c: Cast, m: &Actor) {
        let u = c.progress();
        match c.act {
            Charge => self.strip(c.from, c.to, CHARGE_RADIUS, u, NORMAL),
            Arrows if c.second => self.strip(c.from, c.to, ARROW_RADIUS, u, NORMAL),
            Arrows => {
                for (a, b) in lanes(c) {
                    self.strip(a, b, ARROW_RADIUS, u, NORMAL);
                }
            }
            Thread => self.strip(c.from, c.to, NEEDLE_RADIUS, u, NORMAL),
            Slam => self.shape([c.from, c.to], [5., WAVE_EDGE + WAVE_HALF, u, NORMAL]),
            Dive => self.zone(c.to, DIVE_RADIUS, u, VIOLET),
            Fire => self.shape([c.from, c.to], [4., 233., u, NORMAL]),
            Kindle => self.zone(c.to, 32., u, MAGIC),
            Clap => {
                self.strip(c.from, c.to, CLAP_RADIUS, u, NORMAL);
                if m.phase2 && !c.second {
                    let cross = cross_clap(c);
                    self.strip(cross.from, cross.to, CLAP_RADIUS, 0., NEXT);
                }
            }
            Palm => self.zone(c.to, PALM_RADIUS, u, NORMAL),
            Seal => {
                if c.age < 1.2 {
                    self.zone(c.from, BELL_SPAN, c.age / 1.2, NEXT);
                } else {
                    self.strip(c.from, c.to, BELL_SPAN, c.age - 1.2, NORMAL);
                    for p in [c.from, c.to] {
                        self.shape([p, p], [6., BELL_SPAN, c.age - 1.2, MAGIC]);
                    }
                }
            }
        }
    }
}
impl Run {
    pub(super) fn lighting(&mut self, frame: &mut Frame) {
        self.f.frame(frame);
        let r = &self.f.roster;
        let boran = (r.hero() == Boran && self.state != Screen::Gallery)
            .then(|| ((!r.knocked_out()).then_some(&*r.boran), r.a.time, true));
        self.trial.frame(frame, boran.into_iter());
        if r.hero() == Colossus {
            if let Some(hit) = r.ice.frost_wave {
                self.trial.frost(frame.globals, hit);
            }
        }
        let g = &mut frame.globals;
        g.ground2[2] = if self.state == Screen::Gallery {
            1090.
        } else {
            EDGE
        };
        let theme = match self.state {
            Screen::Select => -1.,
            Screen::Gallery => 0.,
            _ => self.stage as f32 + 1.,
        };
        g.game_fx = [0., self.clock, theme, 0.];
        let mut warnings = Warnings { g, count: 0 };
        for danger in &self.danger {
            match danger.what {
                Hazard::Thread { a, b, .. } => warnings.strip(a, b, NEEDLE_RADIUS, 1., LIVE),
                Hazard::Wave { r, p, wait, .. } => warnings.shape(
                    [p, p],
                    [3., r, 1. - wait, if wait > 0. { NEXT } else { LIVE }],
                ),
                _ => {}
            }
        }
        for m in self.monsters.iter().filter(|m| m.targetable()) {
            if let Some(c) = m.cast {
                warnings.cast(c, m);
            }
            if let Some(c) = m
                .last
                .filter(|c| c.act == Charge && m.strike_age < 0.7 && m.stagger <= 0.)
            {
                warnings.strip(m.p, c.to, CHARGE_RADIUS, 1., LIVE);
            }
            if m.kind == Bell && !m.broken {
                warnings.shape([m.link, m.link], [6., 27., 1., MAGIC]);
            }
        }
        for m in self.monsters.iter().filter(|m| m.alive() && m.spawn > 0.) {
            warnings.zone(m.p, m.kind.radius() + 17., 1. - m.spawn / 0.68, VIOLET);
        }
        if self.state == Screen::Spring {
            warnings.shape([WELL, WELL], [6., 108., 1., MAGIC]);
        }
    }
}
