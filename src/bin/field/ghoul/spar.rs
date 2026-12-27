//! Stationary training partners. A swing commits to the marked patch of ground
//! so stepping out, shadowing through it, or stunning the attacker all work.
use super::*;
use susuki::scene::{Motion, Object, SLICE_THICK};

const HEALTH: f32 = 250.;
const RESPAWN: f32 = 3.;
const PERIOD: f32 = 2.8;
const RANGE: f32 = 165.;
const ATTACK_RADIUS: f32 = 38.;
// Colossus and Elder share small movement blockers but have different silhouettes.
pub(super) const BODY_RADIUS: [f32; 2] = [33., 24.];
const RELEASE: [f32; 2] = [0.46, 0.55];
const RECOVERY: [f32; 2] = [0.55, 0.68];

#[derive(Clone, Copy)]
struct Attack {
    at: V,
    pet: bool,
    age: f32,
}

#[derive(Clone, Copy)]
pub(super) struct Foe {
    pub pos: V,
    pub hp: f32,
    pub root: f32,
    pub stun: f32,
    turn: f32,
    recoil: f32,
    down: f32,
    cooldown: f32,
    attack: Option<Attack>,
}

impl Foe {
    pub(super) fn new(pos: V) -> Self {
        Self {
            pos,
            hp: HEALTH,
            root: 0.,
            stun: 0.,
            turn: 0.,
            recoil: 0.,
            down: 0.,
            // First update knows this target's place in the stagger.
            cooldown: -1.,
            attack: None,
        }
    }

    fn tick(&mut self, i: usize, dt: f32, spar: bool, hero: V, pet: Option<V>) -> Option<bool> {
        let delay = 0.65 + i as f32 * PERIOD * 0.5;
        if self.hp <= 0. {
            self.root = 0.;
            self.stun = 0.;
            self.down += dt;
            if self.down >= RESPAWN {
                *self = Self::new(self.pos);
                self.turn = facing(sub(hero, self.pos));
                self.cooldown = delay;
            }
            return None;
        }

        self.recoil = (self.recoil - dt).max(0.);
        self.root = (self.root - dt).max(0.);
        self.cooldown = if self.cooldown < 0. {
            delay
        } else {
            (self.cooldown - dt).max(0.)
        };
        if !spar {
            self.attack = None;
            self.cooldown = delay;
        }
        if self.stun > 0. {
            self.stun = (self.stun - dt).max(0.);
            self.attack = None;
            return None;
        }
        // Root takes away movement, never an attack or its windup.
        if let Some(attack) = &mut self.attack {
            let before = attack.age;
            attack.age += dt;
            let strike = before < RELEASE[i] && attack.age >= RELEASE[i];
            let victim = if attack.pet { pet } else { Some(hero) };
            let hit = strike
                && victim.is_some_and(|p| {
                    len(sub(p, attack.at)) <= ATTACK_RADIUS && len(sub(p, self.pos)) <= RANGE
                });
            let target = attack.pet;
            if attack.age >= RELEASE[i] + RECOVERY[i] {
                self.attack = None;
            }
            return hit.then_some(target);
        }

        let closer = pet.filter(|p| spar && len(sub(*p, self.pos)) < len(sub(hero, self.pos)));
        let at = closer.unwrap_or(hero);
        let offset = sub(at, self.pos);
        let range = len(offset);
        if range > 0.01 {
            self.turn = facing(offset);
        }
        if spar && self.cooldown <= 0. && range <= RANGE {
            self.attack = Some(Attack {
                at,
                pet: closer.is_some(),
                age: 0.,
            });
            self.cooldown = PERIOD;
        }
        None
    }

    fn pose(&self, i: usize, time: f32) -> (&'static str, f32) {
        if self.hp <= 0. {
            return (["ice-knock", "elder-knock"][i], (self.down / 1.274).min(1.));
        }
        if let Some(attack) = self.attack {
            // Match the native Colossus hook and Elder's first cast at contact.
            let hit = [0.30 / 0.85, 0.36923 / 1.116667][i];
            let u = if attack.age < RELEASE[i] {
                hit * attack.age / RELEASE[i]
            } else {
                hit + (1. - hit) * (attack.age - RELEASE[i]) / RECOVERY[i]
            };
            return (["ice-hook", "elder-cast1"][i], u);
        }
        (
            ["ice-idle", "elder-idle"][i],
            (time / [3.316667, 2.421333][i] + 0.37 * i as f32).fract(),
        )
    }
}

impl Practice {
    fn refresh_targets(&mut self) {
        let living = self.foes.iter().filter(|f| f.hp > 0.).map(|f| f.pos);
        self.world = meadow::court_bounds(Vec::new(), living);
    }

    pub(super) fn damage(&mut self, i: usize, amount: f32) {
        let foe = &mut self.foes[i];
        if foe.hp <= 0. || amount <= 0. {
            return;
        }
        foe.hp = (foe.hp - amount).max(0.);
        foe.recoil = 0.21;
        if foe.hp == 0. {
            foe.attack = None;
            foe.stun = 0.;
            foe.root = 0.;
            foe.down = 0.;
            if self.pending_mark == Some(i) {
                self.pending_mark = None;
            }
            if self.mark == Some(i) {
                self.clear_hunt();
            }
            self.refresh_targets();
        }
    }

    pub(super) fn sparring(&mut self, dt: f32) {
        for i in 0..self.foes.len() {
            let pet = self.pet.as_ref().filter(|p| p.hp > 0.).map(|p| p.pos);
            let down = self.foes[i].hp == 0.;
            if let Some(target_pet) = self.foes[i].tick(i, dt, self.spar, self.pos, pet) {
                self.struck(target_pet);
            }
            if down && self.foes[i].hp > 0. {
                self.refresh_targets();
                // A stationary actor may now be standing on the restored pad.
                self.pos = self.world.push_out(self.pos, RADIUS, HEIGHT);
                if let Some(pet) = &mut self.pet {
                    pet.pos = self.world.push_out(pet.pos, minions::PET_RADIUS, [0., 92.]);
                }
            }
        }
    }

    pub(super) fn draw_foes(&self, sc: &mut Scene, a: &Assets) {
        for (i, foe) in self.foes.iter().enumerate() {
            let (clip, u) = foe.pose(i, self.time);
            let def = a.def(clip).expect("sparring pose in the roster pack");
            let shape = &a.defs[def];
            let frame = sample(
                shape.paints[0].frames.len(),
                u,
                foe.hp > 0. && foe.attack.is_none(),
            );
            let mut body = Object {
                def,
                pos: foe.pos,
                turn: if foe.cooldown < 0. {
                    facing(sub(self.pos, foe.pos))
                } else {
                    foe.turn
                },
                phase: frame as f32 / shape.fps,
                speed: 0.,
                opacity: self.visibility(foe.pos, [91., 81.][i], BODY_RADIUS[i]),
                roll: 0.0001,
                motion: Motion::Free,
                ..Object::default()
            };
            if foe.hp <= 0. {
                body.flash = 0.75 * (1. - foe.down / 0.16).max(0.);
                body.opacity = ((RESPAWN - foe.down) / 0.38).clamp(0., 1.);
                sc.objects.push(body);
                continue;
            }

            if let Some(attack) = foe.attack {
                let t = attack.age - RELEASE[i];
                let cue = if t < 0. {
                    Some(("fx-sight", [255, 116, 77], 0.92, ATTACK_RADIUS))
                } else if t < 0.24 {
                    Some((
                        "fx-ring",
                        [[143, 231, 255], [188, 245, 101]][i],
                        1. - t / 0.24,
                        10. + t * 130.,
                    ))
                } else {
                    None
                };
                if let Some((id, tint, opacity, radius)) = cue {
                    sc.objects.push(Object {
                        def: a
                            .def(id)
                            .expect("sparring telegraph in the techniques pack"),
                        pos: attack.at,
                        turn: attack.age * 3.,
                        alt: 1.4,
                        scale: radius / 50.,
                        tint,
                        opacity,
                        motion: Motion::Free,
                        ..Object::default()
                    });
                }
            }

            if foe.recoil > 0. || foe.stun > 0. || foe.root > 0. {
                // Split at the same hip heights as roster::impact::recoil,
                // so a rooted or staggering opponent keeps both feet planted.
                body.flash = ((foe.recoil - 0.085) * 5.).max(0.);
                let hip = ([45., 33.][i] / SLICE_THICK).round() as u16;
                let mut legs = body.clone();
                legs.layer_range[1] = hip + 2;
                sc.objects.push(legs);
                body.layer_range[0] = hip - 1;
                body.tilt_at = hip as f32;
                let t = 1. - foe.recoil / 0.21;
                body.pitch = -0.20 * (t * 5.7).sin() * (1. - t);
                if foe.stun > 0. {
                    body.pitch += 0.14;
                    body.roll += (self.time * 6.2).sin() * 0.10;
                } else if foe.root > 0. {
                    body.roll += (self.time * 17.).sin() * 0.032;
                }
            }
            sc.objects.push(body);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn root_allows_a_single_impact_but_stun_cancels_the_swing() {
        let hero = [80., 0.];
        for i in 0..2 {
            let mut foe = Foe::new([0., 0.]);
            foe.cooldown = 0.;
            foe.root = 1.1;
            foe.tick(i, 0.01, true, hero, None);
            let mut stunned = foe;
            stunned.stun = 0.1;
            assert_eq!(foe.tick(i, 0.56, true, hero, None), Some(false));
            assert_eq!(foe.tick(i, 0.02, true, hero, None), None);
            stunned.tick(i, 0.01, true, hero, None);
            assert_eq!(stunned.tick(i, 0.56, true, hero, None), None);
            assert!(stunned.attack.is_none());
        }
    }

    #[test]
    fn a_recalled_companion_can_dodge_without_retargeting_the_hero() {
        let mut foe = Foe::new([0., 0.]);
        let hero = [107., 0.];
        let pet = Some([80., 0.]);
        foe.cooldown = 0.;
        foe.tick(0, 0.01, true, hero, pet);
        let mut stayed = foe;
        assert_eq!(stayed.tick(0, 0.48, true, hero, pet), Some(true));
        assert_eq!(foe.tick(0, 0.48, true, hero, Some([25., 0.])), None);
    }

    #[test]
    fn respawning_restores_the_blocker_without_trapping_a_stationary_actor() {
        let mut game = Practice::new(false);
        game.damage(0, HEALTH);
        assert_eq!(game.world.depth(PADS[0], RADIUS, HEIGHT), 0.);
        game.pos = PADS[0];
        game.pet = Some(Pet::new(PADS[0], 0.));
        game.sparring(RESPAWN);
        assert_eq!(game.foes[0].hp, HEALTH);
        assert!(game.world.depth(PADS[0], 2., HEIGHT) > 0.);
        assert_eq!(game.world.depth(game.pos, RADIUS, HEIGHT), 0.);
        assert_eq!(
            game.world
                .depth(game.pet.unwrap().pos, minions::PET_RADIUS, HEIGHT),
            0.
        );
    }

    #[test]
    fn passive_targets_recover_without_sparring() {
        let mut foe = Foe::new([0., 0.]);
        foe.stun = 0.1;
        foe.root = 0.4;
        foe.tick(0, 0.5, false, [50., 0.], None);
        assert_eq!((foe.root, foe.stun), (0., 0.));
        foe.hp = 0.;
        foe.tick(0, RESPAWN, false, [50., 0.], None);
        assert_eq!(foe.hp, HEALTH);
        assert!(foe.attack.is_none());
    }
}
