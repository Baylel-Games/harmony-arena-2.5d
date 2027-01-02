//! Repeatable input recordings. They go through the same buttons, clocks,
//! target selection and physics as live play.
use super::*;

impl Field {
    pub(crate) fn scorch_strafe_demo(&mut self, scene: &mut Scene, assets: &Assets, dt: f32) {
        let n = self.frames;
        if n == 0 {
            self.select(scene, assets, Scorch, true);
        }
        self.combat.target = Some(1);
        let mut keys = Keys {
            mv: match n {
                0..=48 => [0., -1.],
                49..=136 => [0., 1.],
                137..=188 => [-1., -1.],
                189..=240 => [1., 0.],
                241..=299 => [-1., 0.],
                _ => O,
            },
            ..Default::default()
        };
        keys.hero.attack_held = n < 307;
        self.advance(scene, assets, &keys, dt);
    }

    pub(crate) fn strafe_demo(&mut self, scene: &mut Scene, assets: &Assets, dt: f32) {
        let n = self.frames % 380;
        let h = if self.frames < 380 { Bekonto } else { StarBoy };
        if n == 0 {
            self.select(scene, assets, h, true)
        }
        self.combat.target = Some(1);
        let mut k = Keys {
            mv: match n {
                0..=45 => [0., -1.],
                46..=126 => [0., 1.],
                127..=190 => [-1., 0.],
                191..=252 => [1., 0.],
                253..=296 => [0., -1.],
                297..=360 => [-1., -0.44],
                _ => O,
            },
            ..Default::default()
        };
        k.hero.attack_held = n < 303;
        k.hero.guard_held = (315..353).contains(&n);
        k.skills[2] = n == 315;
        self.advance(scene, assets, &k, dt);
    }
    // The right lane is blocked by five ordinary pieces of cover. Use the
    // real U action on each hero to exercise manual setup and restoration.
    pub(crate) fn breach_demo(&mut self, scene: &mut Scene, assets: &Assets, dt: f32) {
        let n = self.frames % 196;
        let h = [Colossus, Scorch, StarBoy][(self.frames as usize / 196) % 3];
        if n == 0 {
            self.select(scene, assets, h, true)
        }
        let mut k = Keys::default();
        k.hero.practice_cover = n == 0;
        self.combat.target = Some(1);
        match h {
            Colossus => {
                if n < 12 {
                    k.mv = [1., -0.14444]
                }
                k.primary = n == 20;
                k.hero.attack_held = (20..145).contains(&n);
                k.skills[2] = n == 160;
            }
            Scorch => {
                k.secondary = n == 15;
                k.primary = n == 140;
            }
            StarBoy => {
                k.skills[0] = n == 18;
                k.skills[2] = n == 27;
                k.hero.guard_held = (27..120).contains(&n);
            }
            _ => unreachable!(),
        }
        self.advance(scene, assets, &k, dt);
    }
    // Fire one lethal practice shot per hero just as they leave the
    // ground. Each interval includes impact, landing and a full respawn.
    pub(crate) fn impact_demo(&mut self, scene: &mut Scene, assets: &Assets, dt: f32) {
        let n = self.frames % 320;
        let h = HEROES[(self.frames / 320) as usize % HEROES.len()];
        if n == 0 {
            self.select(scene, assets, h, true);
            self.roster.a.hp = 12.;
            self.roster.a.shooter = 1;
        }
        let mut k = Keys::default();
        k.hero.spar = n == 0 || n == 145;
        // A Pirouette would evade the hit this showcase is meant to demonstrate.
        k.hero.jump = h != WindDancer && n == if h == Kumbaba { 27 } else { 93 };
        self.combat.target = Some(1);
        self.advance(scene, assets, &k, dt);
    }
    pub(crate) fn roster_demo(&mut self, scene: &mut Scene, assets: &Assets, dt: f32) {
        if self.demo == "varek-show" {
            return self.varek_show(scene, assets, dt);
        }
        let n = self.frames;
        let mut k = Keys::default();
        let mut slot = Some(1);
        let mut goal = TARGETS[1];
        match self.roster.hero() {
            WindDancer => {
                k.hero.attack_held = matches!(n, 18..=119 | 195..=235 | 302..=383);
                k.skills[2] = n == 120;
                k.hero.guard_held = (120..180).contains(&n);
                k.hero.spar = matches!(n, 196 | 328);
                k.skills[0] = n == 263;
                if (155..=235).contains(&n) {
                    k.mv = [0., if n < 195 { 1. } else { -1. }];
                }
                if n == 329 {
                    self.toggle_cover();
                }
            }
            Saya => saya::demo(&mut k, n),
            Varek => varek::demo(&mut k, n),
            Boran => {
                // Place the second dummy beyond the fists but within one
                // lightning jump of the primary target in this recording.
                if n == 0 {
                    self.roster.a.foes[0].p = add(HOME, [307., 68.]);
                    self.roster.a.foes[1].p = add(HOME, [150., -23.]);
                }
                goal = self.roster.a.foes[1].p;
                k.secondary = n == 16;
                k.hero.attack_held = (119..193).contains(&n);
                k.hero.jump = matches!(n, 231 | 257);
                k.hero.giant = n == 338;
                k.skills[1] = matches!(n, 425 | 470);
                if (460..510).contains(&n) {
                    slot = None;
                    goal = self.roster.a.foes[0].p;
                }
                k.skills[2] = n == 532;
                k.skills[0] = n == 672;
                k.hero.dash = n == 780;
            }
            Ghoul => master::demo(&mut k, n),
            Elder => {
                // A single real-time take. Start by kiting, grow a wall
                // and spend its nine branches while backing away.
                k.hero.attack_held = (10..110).contains(&n);
                k.hero.giant = matches!(n, 123 | 162);
                k.skills[2] = n == 222;
                k.hero.guard_held = (286..=602).contains(&n);
                k.skills[0] = matches!(n, 189 | 1050);
                k.mv = match n {
                    18..=39 => [0., 1.],
                    50..=71 => [0., -1.],
                    457..=536 => [-0.81, 0.59],
                    753..=769 => [-1., 0.],
                    875..=914 => [-0.81, 0.59],
                    980..=1036 => [1., -0.42],
                    _ => O,
                };
                // Confirm a catch with a second press, then ride a miss.
                k.skills[1] = matches!(n, 609 | 691 | 1110 | 1176);
                if (609..643).contains(&n) {
                    slot = None;
                    goal = add(HOME, [50., 119.]);
                } else if (780..844).contains(&n) {
                    slot = None;
                    goal = add(HOME, [12., -20.]);
                } else if (844..917).contains(&n) {
                    slot = None;
                    goal = add(HOME, [-60., 86.]);
                } else if (917..980).contains(&n) {
                    slot = Some(0);
                    goal = TARGETS[0];
                } else if n >= 1110 {
                    slot = None;
                    // The longer rush ends farther east. Keep this escape clear of the active spring.
                    goal = add(HOME, [80., -475.]);
                }
                k.secondary = n == 783;
                k.hero.dash = n == 856;
                k.primary = n == 925;
                k.hero.jump = matches!(n, 982 | 1003);
            }
            StarBoy => {
                k.hero.attack_held = (10..84).contains(&n);
                k.skills[1] = n == 42;
                k.hero.jump = n == 90 || n == 108;
                k.hero.dash = n == 179;
                k.skills[0] = n == 230;
                if (225..275).contains(&n) {
                    slot = None;
                    goal = add(HOME, [60., 64.]);
                }
                k.skills[2] = n == 241;
                k.hero.guard_held = (241..449).contains(&n);
                k.hero.giant = n == 545;
                k.secondary = n == 728;
            }
            Colossus => {
                k.skills[0] = n == 10;
                k.primary = matches!(n, 98 | 289);
                k.hero.giant = n == 161;
                k.hero.jump = n == 202;
                k.hero.space_held = (202..252).contains(&n);
                k.skills[1] = matches!(n, 373 | 559);
                k.hero.attack_held = (440..565).contains(&n);
                k.skills[2] = n == 608;
                if n >= 600 {
                    slot = Some(0)
                }
                k.hero.dash = n == 700 || n == 761;
                if (700..761).contains(&n) {
                    k.mv = [0., 1.]
                }
                k.secondary = n == 795;
            }
            Abaraku => {
                k.hero.attack_held = matches!(n,12..=70|104..=182|334..=395|730..=968);
                if n <= 308 {
                    slot = None;
                    goal = add(TARGETS[1], [-28., 42.]);
                }
                k.skills[1] = n == 85;
                k.skills[0] = n == 207;
                k.hero.giant = n == 222;
                k.hero.dash = n == 263;
                k.skills[2] = n == 297;
                k.hero.jump = n == 399;
                k.hero.space_held = (399..453).contains(&n);
                if (410..453).contains(&n) {
                    k.mv = [-1., 0.25];
                } else if (770..827).contains(&n) {
                    k.mv = [0., -1.];
                } else if (827..896).contains(&n) {
                    k.mv = [0., 1.];
                }
                k.secondary = n == 507;
            }
            Bekonto => {
                k.hero.attack_held = matches!(n,10..=77|182..=272|422..=496);
                k.hero.number = match n {
                    62 => 2,
                    172 => 3,
                    406 => 1,
                    _ => 0,
                };
                k.skills[2] = n == 92;
                k.hero.guard_held = (92..147).contains(&n);
                k.hero.giant = n == 187;
                k.skills[0] = n == 216;
                k.skills[1] = n == 290;
                k.hero.dash = n == 340;
                k.hero.jump = n == 407 || n == 429;
                k.secondary = n == 529;
                k.primary = matches!(n, 594 | 649 | 704 | 759 | 814);
            }
            _ => unreachable!(),
        }
        self.combat.held = k.hero.attack_held;
        self.combat.target = slot;
        self.combat.aim = Some(dir(sub(goal, self.position)));
        self.combat.skills.ground = Some(goal);
        self.advance(scene, assets, &k, dt);
    }
    pub(crate) fn demo_limit(&self) -> u32 {
        if self.demo == "varek-show" {
            return varek::show::FRAMES;
        }
        match self.roster.hero() {
            WindDancer => 420,
            Abaraku => 1460,
            Elder => 1280,
            Varek => 1080,
            _ => 1000,
        }
    }
    pub(crate) fn roster_report(&self, cut: bool) -> bool {
        if self.demo == "varek-show" {
            return self.varek_show_report(cut);
        }
        let a = &self.roster.a;
        let attacks = if a.hero == WindDancer {
            a.uses[L] >= 4
                && a.uses[B] >= 1
                && a.uses[Q] >= 1
                && a.foes.iter().all(|f| f.hit_count > 0)
        } else if a.hero == Varek {
            a.hero.slots().iter().all(|&i| a.uses[i] > 0)
        } else {
            a.uses.iter().all(|&n| n > 0)
        };
        let damage = a.foes.iter().map(|f| f.hit_count).sum::<u32>();
        let ok = a.p.iter().all(|x| x.is_finite())
            && a.z.is_finite()
            && (cut || (attacks && damage > 0 && a.z == 0.));
        println!(
            "{}  casts {:?}  hits {}  height {:0.1}  ok {}",
            a.hero.name(),
            a.uses,
            damage,
            a.z,
            ok
        );
        ok
    }
}

// A continuous 500-frame input take per fighter. Only a hero change
// resets practice. There are no teleports or montage jumps in a take.
pub(crate) const FLOW_TAKE: u32 = 500;
pub(crate) const FLOW_HEROES: [Hero; HEROES.len()] = [
    Colossus, Scorch, Kumbaba, Abaraku, Bekonto, StarBoy, Elder, Saya, Varek, Ghoul,
    Boran, WindDancer,
];

impl Field {
    pub(crate) fn flow_demo(&mut self, scene: &mut Scene, assets: &Assets, dt: f32) {
        let n = self.frames % FLOW_TAKE;
        let h = FLOW_HEROES[(self.frames / FLOW_TAKE) as usize % FLOW_HEROES.len()];
        if n == 0 {
            self.select(scene, assets, h, true);
        }
        let mut k = Keys::default();
        let mut lock = Some(1);
        let mut goal = TARGETS[1];
        match h {
            WindDancer => {
                k.mv = match n {
                    1..=54 => [0., 1.],
                    55..=108 => [0., -1.],
                    _ => O,
                };
                k.hero.attack_held = (8..108).contains(&n);
                k.hero.giant = n == 60;
                k.skills[2] = n == 111;
                k.skills[1] = n == 166;
                k.secondary = n == 181;
                k.skills[0] = n == 224;
                k.hero.jump = n == 395;
                k.hero.dash = n == 421;
                if n >= 421 {
                    lock = None;
                    goal = HOME;
                }
            }
            Colossus => {
                k.mv = match n {
                    0..=32 => [-1., 0.],
                    118..=155 => [-1., 0.15],
                    260..=302 => [-1., 0.],
                    385..=446 => [1., 0.],
                    _ => O,
                };
                k.skills[2] = n == 32;
                // Stop the faster Boulder Roll at the original combo position.
                k.hero.dash = matches!(n, 118 | 156);
                if (115..390).contains(&n) {
                    lock = Some(0);
                }
                k.secondary = n == 173;
                k.hero.jump = n == 257;
                k.hero.space_held = (257..305).contains(&n);
                k.primary = n == 339;
                k.skills[1] = n == 388;
                k.hero.attack_held = (440..499).contains(&n);
            }
            Scorch => {
                k.mv = match n {
                    0..=59 => [-1., 0.],
                    156..=181 => [-0.22, -1.],
                    242..=320 => [1., 0.18],
                    321..=349 => [-1., 0.3],
                    425..=453 => [0., 1.],
                    454..=497 => [0., -1.],
                    _ => O,
                };
                k.skills[2] = n == 8;
                k.hero.dash = n == 47;
                k.secondary = n == 86;
                if (163..231).contains(&n) || n >= 422 {
                    lock = Some(0);
                }
                k.skills[1] = n == 182;
                k.hero.jump = matches!(n, 241 | 257);
                k.hero.space_held = matches!(n,241..=248|257..=331);
                k.primary = matches!(n, 266 | 311);
                k.skills[0] = n == 385;
                k.hero.giant = n == 443;
            }
            Kumbaba => {
                k.mv = match n {
                    0..=23 => [1., -0.15],
                    172..=224 => [-1., 0.],
                    356..=397 => [1., 0.],
                    413..=433 => [-1., 0.],
                    _ => O,
                };
                k.hero.dash = n == 6;
                k.primary = n == 23;
                k.hero.attack_held = (23..81).contains(&n);
                if (94..420).contains(&n) {
                    lock = Some(0);
                }
                k.skills[0] = n == 112;
                k.skills[1] = n == 155;
                k.secondary = n == 230;
                k.hero.jump = matches!(n, 356 | 373);
                k.hero.giant = n == 438;
            }
            Abaraku => {
                if n < 128 {
                    lock = None;
                    goal = add(TARGETS[1], [-28., 42.]);
                }
                k.mv = match n {
                    12..=52 => [0., 1.],
                    137..=171 => [-1., 0.18],
                    394..=437 => [0., -1.],
                    438..=494 => [0., 1.],
                    _ => O,
                };
                k.skills[1] = n == 4;
                k.hero.attack_held = matches!(n,8..=76|388..=497);
                k.skills[0] = n == 52;
                k.hero.giant = n == 77;
                k.hero.dash = n == 99;
                k.skills[2] = n == 119;
                k.hero.jump = n == 131;
                k.hero.space_held = (131..172).contains(&n);
                k.secondary = n == 183;
            }
            Bekonto => {
                k.mv = match n {
                    2..=43 => [0., -1.],
                    44..=70 => [0., 1.],
                    73..=109 => [-0.67, 1.],
                    136..=173 => [1., 0.],
                    233..=283 => [0., -1.],
                    _ => O,
                };
                k.hero.attack_held = matches!(n,6..=72|131..=172|238..=284);
                k.hero.number = match n {
                    7 => 2,
                    129 => 3,
                    _ => 0,
                };
                k.skills[1] = n == 34;
                k.hero.dash = n == 75;
                k.hero.giant = n == 128;
                k.skills[0] = n == 146;
                k.skills[2] = n == 181;
                k.hero.guard_held = (181..218).contains(&n);
                k.hero.jump = matches!(n, 235 | 257);
                k.secondary = n == 295;
                k.primary = matches!(n, 336 | 361 | 389 | 417 | 443);
            }
            Saya => saya::demo(&mut k, n),
            Varek => varek::demo(&mut k, n),
            Boran => {
                k.hero.giant = n == 7;
                k.hero.attack_held = (94..166).contains(&n);
                k.skills[2] = n == 185;
                k.secondary = n == 245;
                k.hero.jump = matches!(n, 362 | 382);
                if n >= 362 {
                    lock = None;
                    goal = TARGETS[0];
                }
                k.skills[0] = n == 435;
            }
            Ghoul => master::demo(&mut k, n),
            Elder => {
                k.hero.giant = n == 4;
                k.skills[0] = n == 31;
                k.hero.attack_held = (44..148).contains(&n);
                k.skills[1] = matches!(n, 157 | 211);
                k.secondary = n == 279;
                k.mv = match n {
                    31..=70 => [0., 1.],
                    78..=132 => [0., -1.],
                    342..=398 => [-1., 0.],
                    _ => O,
                };
            }
            StarBoy => {
                k.mv = match n {
                    2..=22 => [0., 1.],
                    23..=39 => [0., -1.],
                    40..=48 => [-1., 0.1],
                    56..=93 => [1., 0.],
                    _ => O,
                };
                k.hero.attack_held = (3..39).contains(&n);
                k.skills[1] = n == 18;
                k.hero.dash = n == 40;
                k.hero.jump = matches!(n, 66 | 85);
                if (96..135).contains(&n) {
                    lock = None;
                    goal = add(HOME, [62., 54.]);
                }
                k.skills[0] = n == 102;
                k.skills[2] = n == 113;
                k.hero.guard_held = (113..273).contains(&n);
                k.hero.giant = n == 304;
                k.secondary = n == 365;
            }
        }
        let target = lock.map(|i| TARGETS[i]).unwrap_or(goal);
        self.combat.held = k.hero.attack_held;
        self.combat.target = lock;
        self.combat.aim = Some(dir(sub(target, self.position)));
        self.combat.skills.ground = Some(target);
        self.advance(scene, assets, &k, dt);
        if n == FLOW_TAKE - 1 {
            println!(
                "{} position={:?} hits={:?}",
                h.name(),
                self.position,
                self.combat.hits
            );
            if h.new_kit() {
                println!("actions {:?}", self.roster.a.uses);
            }
            if h == Scorch {
                println!("spells {:?}", self.combat.skills.casts);
            }
        }
    }
}
