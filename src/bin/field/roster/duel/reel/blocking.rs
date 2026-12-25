//! Staged, repeatable performances. Inputs use exactly the same controller
//! as an internet duel, including when a release, a hold or a recast matters.
use super::*;

pub const CUTS: [(u32, &str); 11] = [
    (0, "rush"),
    (120, "fire"),
    (420, "ice"),
    (720, "sand"),
    (1020, "hunt"),
    (1320, "void"),
    (1620, "light"),
    (1920, "parry"),
    (2020, "barrage"),
    (2120, "collision"),
    (2220, "crest"),
];
pub fn cast(index: usize) -> ([Hero; 2], f32, f32) {
    match index {
        0 => ([Kumbaba, Scorch], 498., 1.),
        1 => ([Scorch, Colossus], 393., 1.),
        2 => ([Colossus, Scorch], 342., -1.),
        3 => ([Kumbaba, Bekonto], 296., 1.),
        4 => ([Bekonto, Kumbaba], 344., -1.),
        5 => ([Abaraku, StarBoy], 372., 1.),
        6 => ([StarBoy, Abaraku], 314., -1.),
        7 => ([Kumbaba, Scorch], 200., -1.),
        8 => ([Bekonto, Abaraku], 256., 1.),
        9 => ([Scorch, Colossus], 337., 1.),
        _ => ([StarBoy, Kumbaba], 240., -1.),
    }
}
pub fn place(assets: &Assets, i: usize) -> Result<(Duel, Boards), String> {
    let (heroes, span, sign) = cast(i);
    let (mut d, b) = Duel::new(assets, heroes)?;
    // The authored edit supplies its own accents and original score.
    for f in &mut d.players {
        f.demo = "reel".into();
    }
    let delta = [span * sign / 2., 0.];
    // Leave room beyond Skyfall for the second throw, and beyond the first
    // Lightpath bounce for Divine Punishment. Both actors still collide
    // with the real court. No teleport or scripted hit during a take.
    let center = add(
        HOME,
        [
            match i {
                2 => 360.,
                6 => 170.,
                _ => 0.,
            },
            0.,
        ],
    );
    d.stage([sub(center, delta), add(center, delta)]);
    d.phase = Phase::Live(LIMIT);
    Ok((d, b))
}

pub fn inputs(i: usize, n: u32) -> [Command; 2] {
    let mut a = Keys::default();
    let mut b = Keys::default();
    match i {
        0 => {
            if n < 44 {
                a.mv = [1., -0.09];
                b.mv = [-1., 0.07];
            }
            a.hero.dash = n == 7;
            a.primary = n == 42;
            a.hero.attack_held = (42..106).contains(&n);
            b.hero.giant = n == 11;
        }
        1 => {
            if n < 24 {
                a.mv = [1., -0.2];
            }
            a.skills[2] = n == 11;
            a.secondary = n == 80;
            if (150..217).contains(&n) {
                a.mv = [1., 0.08];
            }
            a.hero.dash = n == 166;
            a.skills[1] = n == 184;
            a.hero.giant = n == 244;
            if n < 19 {
                b.mv = [-1., 0.22]
            }
            b.hero.giant = n == 38;
            if (205..254).contains(&n) {
                b.mv = [-1., -0.07]
            }
            b.skills[1] = n == 224;
        }
        2 => {
            a.hero.jump = n == 9;
            a.hero.space_held = (9..60).contains(&n);
            a.primary = n == 89;
            a.secondary = n == 152;
            a.skills[1] = n == 242;
            b.primary = n == 36;
            if (80..125).contains(&n) {
                b.mv = [-1., 0.2]
            } else if (170..202).contains(&n) {
                b.mv = [1., -0.15]
            }
            b.skills[0] = n == 180;
        }
        3 => {
            a.skills[0] = n == 5;
            if (62..96).contains(&n) {
                a.mv = [1., 0.05]
            }
            a.hero.dash = n == 63;
            a.primary = n == 90;
            a.hero.attack_held = (90..128).contains(&n);
            if (123..150).contains(&n) {
                a.mv = [-0.63, 1.]
            }
            a.secondary = n == 157;
            if (28..59).contains(&n) {
                b.mv = [-0.5, -0.15]
            }
            b.hero.attack_held = (39..85).contains(&n);
            b.hero.dash = n == 123;
            if (122..145).contains(&n) {
                b.mv = [1., 0.2]
            }
            b.skills[0] = n == 188;
        }
        4 => {
            if n < 28 {
                a.mv = [-0.68, 0.65]
            }
            a.hero.attack_held = n < 68;
            a.hero.number = if n == 2 { 3 } else { 0 };
            a.hero.giant = n == 9;
            a.hero.dash = n == 69;
            if (65..91).contains(&n) {
                a.mv = [1., -0.25]
            }
            a.secondary = n == 105;
            a.primary = matches!(n, 149 | 175 | 203 | 232 | 261);
            if (15..52).contains(&n) {
                b.mv = [1., 0.15]
            }
            b.skills[0] = n == 34;
            if (120..212).contains(&n) {
                b.mv = [0.49, if n < 165 { 1. } else { -1. }]
            }
            b.hero.jump = n == 133;
        }
        5 => {
            // Absorb the countershot with Void Shield while Eclipse rises.
            a.skills[0] = n == 0;
            a.secondary = n == 3;
            a.hero.attack_held = n >= 198;
            if n > 241 {
                a.mv = [0., -1.]
            }
            if (31..63).contains(&n) {
                b.mv = [-0.45, 0.7]
            }
            b.hero.attack_held = (49..84).contains(&n);
            b.skills[1] = n == 67;
            b.skills[2] = n == 100;
            b.hero.guard_held = (100..196).contains(&n);
            if n >= 200 {
                b.mv = [0., -1.]
            }
        }
        6 => {
            a.skills[1] = n == 3;
            a.skills[0] = n == 35;
            a.skills[2] = n == 48;
            a.hero.guard_held = (48..128).contains(&n);
            a.secondary = n == 177;
            b.skills[1] = n == 29;
            b.hero.attack_held = (44..103).contains(&n);
            if (90..145).contains(&n) {
                b.mv = [-1., -0.15]
            }
        }
        7 => {
            a.skills[2] = n == 5;
            a.hero.guard_held = (5..59).contains(&n);
            a.hero.giant = n == 68;
            b.hero.giant = n == 2;
        }
        8 => {
            a.hero.attack_held = true;
            a.hero.giant = n == 1;
            a.skills[0] = n == 42;
            b.skills[1] = n == 2;
            b.hero.attack_held = true;
            b.hero.giant = n == 56;
            a.mv = if n < 39 { [0., -1.] } else { [0., 1.] }
        }
        9 => {
            a.secondary = n == 7;
            b.secondary = n == 4;
        }
        _ => {}
    }
    [a, b].map(|k| Command::from_keys(&k, 0., None, None, true))
}
/// Source time in frames, destination time in seconds.
pub fn speed(index: usize) -> Track<f32> {
    let keys: &[(u32, u32)] = match index {
        0 => &[(80, 62), (120, 72)],
        1 => &[
            (63, 34),
            (134, 128),
            (155, 137),
            (183, 157),
            (216, 217),
            (300, 312),
        ],
        2 => &[
            (60, 55),
            (93, 92),
            (129, 118),
            (178, 194),
            (213, 218),
            (300, 286),
        ],
        3 => &[(63, 34), (142, 134), (175, 178), (244, 225), (300, 272)],
        4 => &[(63, 56), (119, 123), (300, 298)],
        5 => &[(63, 59), (161, 196), (197, 218), (300, 320)],
        6 => &[(63, 46), (143, 143), (176, 182), (267, 291), (300, 311)],
        7 => &[(65, 60), (100, 105)],
        8 => &[(100, 122)],
        9 => &[(53, 54), (83, 71), (100, 75)],
        _ => &[(180, 180)],
    };
    let mut t = Track::new(0.);
    for &(to, from) in keys {
        t = t.at(to as f32 / 60., from as f32, Ease::Linear);
    }
    t
}
