//! The local arena and the animation viewer share one set of effects.
//! Only the arena's final model transform and camera enter the projection.
use super::*;
use susuki::render::{Globals, Stage, Views};

pub(super) struct Visual<'a> {
    pub(super) body: &'a Body,
    pub(super) storm: &'a Storm,
    pub(super) combo: &'a fists::Combo,
    pub(super) clap: &'a clap::Clap,
    pub(super) leap: &'a primal::Leap,
    // Some(0) covers the four-point takeoff and the grounded brace.
    pub(super) spring_height: Option<f32>,
    pub(super) cry: &'a cry::Cry,
    pub(super) zoom: f32,
    pub(super) time: f32,
    pub(super) low: f32,
    pub(super) volume: &'a mut Vec<depth_pass::Vertex>,
}
impl Visual<'_> {
    pub(super) fn render(&mut self, g: &mut Globals, model: &Object) {
        storm_fx::draw(
            g,
            model.pos,
            self.zoom,
            self.time,
            self.storm.form,
            self.storm.form == Form::Charged
                && self.body.pose().0 == Clip::Idle
                && !self.combo.active()
                && !self.cry.busy()
                && !self.clap.busy()
                && self.spring_height.is_none()
                && !self.leap.busy(),
        );
        g.blink[94] = [0.; 4];
        clap_fx::clear(g);
        leap_fx::clear(g);
        if let Some((origin, yaw, f, form)) = self.clap.effect() {
            let pos =
                std::array::from_fn(|i| model.pos[i] + (origin[i] - self.body.pos[i]) * self.zoom);
            clap_fx::draw(
                g,
                pos,
                self.zoom,
                yaw,
                form.scale(),
                f,
                form == Form::Charged,
            );
        } else if let Some((start, end, f, charged)) = self.leap.effect() {
            let pos = |p: V| {
                std::array::from_fn(|i| model.pos[i] + (p[i] - self.body.pos[i]) * self.zoom)
            };
            leap_fx::draw(g, pos(start), pos(end), self.zoom, f, charged);
        }
        if let Some((step, f)) = self.combo.attack() {
            let pos = self
                .combo
                .impact()
                .filter(|_| step == 2)
                .map_or(model.pos, |impact| {
                    std::array::from_fn(|i| {
                        model.pos[i] + (impact[i] - self.body.pos[i]) * self.zoom
                    })
                });
            fists_fx::draw(
                g,
                pos,
                self.zoom,
                self.body.yaw,
                self.storm.form.scale(),
                step,
                self.combo.clip_index().unwrap_or(step),
                f,
                self.storm.form == Form::Charged,
            );
            if g.blink[94][3] > 0. {
                let scale = self.storm.form.scale();
                let (s, c) = self.body.yaw.sin_cos();
                let local = |p: V| {
                    let [x, y] = std::array::from_fn(|i| (p[i] - self.body.pos[i]) / scale);
                    [c * x + s * y, -s * x + c * y]
                };
                // Slam geometry is anchored to the crater, other punches
                // to the body. Keep both orbs attached even while strafing.
                if let Some(at) = self.combo.impact() {
                    let [x, y] = local(at);
                    if step == 2 {
                        for p in g.blink[97].chunks_exact_mut(2) {
                            p[0] -= x;
                            p[1] -= y;
                        }
                    } else {
                        g.blink[98][0] += x;
                        g.blink[98][1] += y;
                    }
                }
                if let Some((hit, age)) = self.combo.contact() {
                    let [x, y] = local(hit);
                    g.blink[99] = [x, y, 42. / scale, age];
                }
            }
        }
        depth_fx::append(g, self.volume);
        depth_fx::cry_fx::draw(self, g, model.pos);
    }
}

#[derive(Default)]
pub(crate) struct Trial {
    volume: Vec<depth_pass::Vertex>,
    pass: depth_pass::Pass,
}

impl Trial {
    pub(crate) fn shader(base: String) -> String {
        [
            &base.replace("fn shade(", "fn normal_shade(")[..],
            &storm_fx::SHADE.replace("fn shade(", "fn storm_shade("),
            &fists_fx::SHADE.replace("fn shade(", "fn fist_shade("),
            &clap_fx::SHADE.replace("fn shade(", "fn clap_shade("),
            &leap_fx::SHADE.replace("fn shade(", "fn trial_shade("),
            "fn shade(p:vec2<f32>, c:vec3<f32>, info:vec2<u32>)->vec3<f32>{
                if(g.blink[93].w<0.){return trial_shade(p,c,info);}
                return normal_shade(p,c,info);
            }",
        ]
        .concat()
    }
    pub(crate) fn frame<'a>(
        &mut self,
        frame: &mut Frame,
        actors: impl Iterator<Item = (Option<&'a crate::roster::BoranKit>, f32, bool)>,
    ) {
        self.volume.clear();
        // View::paint emits visible fighters in seat order. Build a separate
        // projected mesh for each, even if the other team picked the same hero.
        let mut models = frame
            .scene
            .objects
            .iter()
            .filter(|o| o.opacity > 0. && frame.assets.defs[o.def].id.starts_with("boran-"));
        let mut priority = None;
        for (actor, time, local) in actors {
            let Some(o) = models.next() else { break };
            let Some(kit) = actor else { continue };
            // The screen-space lighting pass has one set of uniforms. Favor
            // active effects, with the local player's cast winning a tie.
            let weight = (
                kit.storm.busy()
                    || kit.clap.busy()
                    || kit.leap.busy()
                    || kit.combo.active()
                    || kit.cry.busy(),
                local,
                kit.storm.form == Form::Charged,
            );
            if priority.is_none_or(|old| weight > old) {
                priority = Some(weight);
                self.actor(frame.globals, kit, time, o, &frame.assets.defs[o.def].id);
            } else {
                let mut scratch = *frame.globals;
                self.actor(&mut scratch, kit, time, o, &frame.assets.defs[o.def].id);
            }
        }
    }

    fn actor(
        &mut self,
        g: &mut Globals,
        kit: &crate::roster::BoranKit,
        time: f32,
        o: &Object,
        clip: &str,
    ) {
        g.blink[93][3] = -1.;
        Visual {
            body: &kit.body,
            storm: &kit.storm,
            combo: &kit.combo,
            clap: &kit.clap,
            leap: &kit.leap,
            spring_height: kit.jumping().then(|| kit.jump_height()),
            cry: &kit.cry,
            time,
            zoom: g.view[3],
            low: kit.body.drop,
            volume: &mut self.volume,
        }
        .render(g, o);
        if let Some(chain) = kit.chain_effect() {
            depth_fx::chain(&mut self.volume, g, o.pos, kit.body.pos, chain);
        }
        if let Some(effect) = kit.brace_effect() {
            depth_fx::brace_fx::draw(
                &mut self.volume,
                g,
                o.pos,
                kit.body.yaw,
                kit.storm.form,
                clip,
                effect,
            );
        }
        if let Some(f) = kit.rampage_frame() {
            depth_fx::rampage_fx::draw(&mut self.volume, g, o.pos, kit.body.yaw, kit.storm.form, f);
        }
    }
    pub(crate) fn frost(&mut self, g: &Globals, hit: (V, f32, usize, f32)) {
        depth_fx::frost_wave::draw(&mut self.volume, g, hit);
    }
    pub(crate) fn active(&self) -> bool {
        !self.volume.is_empty()
    }
    pub(crate) fn draw(&mut self, stage: Stage, encoder: &mut wgpu::CommandEncoder, views: &Views) {
        if stage == Stage::Picture {
            self.pass.draw(&self.volume, encoder, views);
        }
    }
}
