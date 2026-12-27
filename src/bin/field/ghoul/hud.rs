//! Practice HUD and the move captions used by the recorded demonstration.
use susuki::scene::SLICE_THICK;
use susuki::ui::{width, Colour, Ui};

const INK: Colour = [6, 10, 23, 243];
const FROST: Colour = [134, 234, 255, 255];
const IVORY: Colour = [255, 241, 213, 255];
const GOLD: Colour = [251, 193, 104, 255];
const SLATE: Colour = [77, 104, 138, 255];
const TRACK: Colour = [36, 47, 70, 255];
const ENEMY: Colour = [249, 114, 94, 255];
const KEYS: [&str; 8] = ["LMB", "RMB", "C", "Q", "E", "SHIFT", "SPACE", "R"];
const NAMES: [&str; 8] = [
    "RAKE", "CALL", "HUNT", "GRASP", "SWARM", "SHADOW", "JUMP", "WAIL",
];
const MOVES: [&str; 8] = [
    "RAKE",
    "CALL",
    "HUNT",
    "BLACK GRASP",
    "HOMECOMING",
    "SHADOW",
    "DOUBLE JUMP",
    "DEATH WAIL",
];

// 13-pixel silhouettes. The upper facets catch the light independently of
// the backing diamond. The last glyph is the Ghoul's mask in the life bar.
#[rustfmt::skip]
const GLYPHS: [[&str; 13]; 9] = [
    [ // Rake
        ".......#.....",
        "......##..#..",
        ".....##..##..",
        "....##..##..#",
        "...##..##..##",
        "..##..##..##.",
        "..#..##..##..",
        ".#..##..##...",
        ".#..#..##....",
        "...#..##.....",
        "...#..#......",
        ".....#.......",
        ".....#.......",
    ],
    [ // Horned Behemoth
        ".....###.....",
        "...#######...",
        "..#########..",
        "#.###.#.###.#",
        "##..#####..##",
        ".###..#..###.",
        "..#########..",
        "...##.#.##...",
        "..#..###..#..",
        "...##...##...",
        "....#####....",
        ".....###.....",
        "......#......",
    ],
    [ // Hunt
        "......#......",
        "....#.#.#....",
        "...#..#..#...",
        "..#.......#..",
        ".#....#....#.",
        ".....###.....",
        "###.#####.###",
        ".....###.....",
        ".#....#....#.",
        "..#.......#..",
        "...#..#..#...",
        "....#.#.#....",
        "......#......",
    ],
    [ // Fingers rising
        "......#......",
        "....#.##.....",
        "...##.##.#...",
        "...##.##.##..",
        ".#.##.##.##..",
        ".#######.##..",
        "..########..#",
        "..########.##",
        "...#########.",
        "....#######..",
        "....######...",
        "...########..",
        "..##..##..##.",
    ],
    [ // Three imps
        "....#...#....",
        "....#####....",
        "....#.#.#....",
        ".....###.....",
        "......#......",
        "#...#...#...#",
        "#####...#####",
        "#.#.#...#.#.#",
        ".###..#..###.",
        "..#..###..#..",
        "....#####....",
        ".....###.....",
        "......#......",
    ],
    [ // Slit pupil and shadow ripples
        ".............",
        ".............",
        "....#####....",
        "..##..#..##..",
        ".##..###..##.",
        "#....###....#",
        ".##...#...##.",
        "...#######...",
        ".............",
        ".###########.",
        "...##....#...",
        ".....###.....",
        ".............",
    ],
    [ // Double jump
        "......#......",
        ".....###.....",
        "....#####....",
        "...###.###...",
        "..###...###..",
        ".##...#...##.",
        ".....###.....",
        "....#####....",
        "...###.###...",
        "..###...###..",
        ".##...#...##.",
        "......#......",
        "......#......",
    ],
    [ // Death Wail
        ".....###.....",
        "....#####....",
        "...#######...",
        ".#.###.###.#.",
        "#..#..#..#..#",
        "#..#######..#",
        "#..##...##..#",
        "#..##.#.##..#",
        ".#..#...#..#.",
        "....#...#....",
        "....#####....",
        ".....###.....",
        ".............",
    ],
    [ // Master Ghoul
        ".....###.....",
        "...#######...",
        "..#########..",
        ".###########.",
        ".##.#####.##.",
        ".#...###...#.",
        ".###..#..###.",
        "..#########..",
        "...###.###...",
        "...#..#..#...",
        "...#.#.#.#...",
        ".....###.....",
        "......#......",
    ],
];

fn badge(ui: &mut Ui, x: f32, y: f32, slot: usize, edge: Colour, face: Colour, lit: bool) {
    let mid = if lit { [56, 49, 39, 250] } else { INK };
    for row in -14_i32..=14 {
        let r = (14 - row.abs()) as f32;
        let yy = y + row as f32;
        ui.rect(x - r, yy, 2. * r + 1., 1., edge);
        if r > 0. {
            ui.rect(x - r + 1., yy, 2. * r - 1., 1., mid);
        }
    }
    for (j, &row) in GLYPHS[slot].iter().enumerate() {
        let ink = if j < 4 && face != SLATE { IVORY } else { face };
        ui.icon(x - 6., y - 6. + j as f32, ink, &[row]);
    }
}

fn middle(ui: &mut Ui, x: f32, y: f32, c: Colour, name: &str) {
    ui.label((x - width(name, 1.) / 2.).round(), y, 1., c, name);
}

fn caption(ui: &mut Ui, slot: usize) {
    let [w, h] = ui.size;
    let x = (w * 0.035).round();
    let y = h - (h * 0.078).round() - 8.;
    let key = if slot == 6 { "SPACE X2" } else { KEYS[slot] };
    let name = MOVES[slot];
    let scale = if w >= 490. { 2. } else { 1. };
    let key_w = width(key, 1.) + 10.;
    let dx = x + key_w + 10.;
    ui.fade(
        [0., y - 16., dx + width(name, scale) + 68., 33.],
        INK,
        0.84,
        0.,
        false,
    );
    ui.rect(x, y - 7., key_w, 15., GOLD);
    ui.text(x + 5., y - 3., 1., INK, key);
    ui.label(dx, y - (3.5 * scale).floor(), scale, IVORY, name);
}

fn title(ui: &mut Ui, hp: f32, pet: Option<f32>, spar: bool) {
    let [w, _] = ui.size;
    ui.fade([0., 0., w, 61.], INK, 0.94, 0., true);
    badge(ui, 23., 23., 8, FROST, FROST, false);
    ui.label(44., 11., 1., IVORY, "MASTER GHOUL");
    let health = format!("{:.0}/235", hp.clamp(0., 235.).ceil());
    ui.label(190. - width(&health, 1.), 11., 1., FROST, &health);
    let fill = if hp < 59. { ENEMY } else { FROST };
    ui.slant_bar(43., 21., 146., 8., 3., hp / 235., fill, TRACK);
    for n in 1..5 {
        ui.rect(
            45. + (n as f32 * 28.8).round(),
            22.,
            1.,
            6.,
            [10, 24, 44, 138],
        );
    }
    if let Some(life) = pet {
        ui.label(44., 33., 1., IVORY, "FROSTBONE");
        ui.slant_bar(
            102.,
            33.,
            86.,
            6.,
            2.,
            life / crate::ghoul_kit::GUARD_HP,
            [105, 167, 248, 255],
            TRACK,
        );
    }
    if w >= 490. {
        let mut x = w - 10.;
        let spar_label = if spar { "SPAR ON" } else { "SPAR OFF" };
        for (key, label) in [("BACKSPACE", "RESET"), ("Y", spar_label), ("V", "CLOSE-UP")] {
            x -= width(label, 1.);
            ui.label(
                x,
                13.,
                1.,
                if key == "Y" && spar { FROST } else { IVORY },
                label,
            );
            let n = width(key, 1.) + 8.;
            x -= n + 4.;
            ui.rect(x, 10., n, 13., INK);
            ui.text(x + 4., 13., 1., GOLD, key);
            x -= 13.;
        }
    }
}

fn actions(ui: &mut Ui, cds: [f32; 8], active: Option<usize>, companion: bool) {
    let [w, h] = ui.size;
    let names = w >= 380. && h >= 324.;
    let gap = ((w - 12.) / 8.).floor().min(53.);
    let y = h - if names { 34. } else { 23. };
    ui.fade([0., y - 34., w, h - y + 34.], INK, 0., 0.94, true);
    for (slot, cd) in cds.into_iter().enumerate() {
        let x = (w * 0.5 + (slot as f32 - 3.5) * gap).round();
        let on = active == Some(slot);
        let cold = cd > 0. && !on;
        let accent = if slot == 7 || on { GOLD } else { FROST };
        let edge = if cold {
            TRACK
        } else if on || slot == 7 {
            GOLD
        } else {
            SLATE
        };
        badge(ui, x, y, slot, edge, if cold { SLATE } else { accent }, on);
        if cold {
            let text = if cd >= 1. {
                format!("{:.0}", cd.ceil())
            } else {
                format!("{:.1}", cd.max(0.1))
            };
            ui.rect(x - 10., y - 5., 21., 11., [5, 9, 21, 211]);
            middle(ui, x, y - 3., IVORY, &text);
        }
        middle(ui, x, y - 24., if on { GOLD } else { IVORY }, KEYS[slot]);
        if names {
            let name = if slot == 1 && companion {
                "RECALL"
            } else {
                NAMES[slot]
            };
            middle(
                ui,
                x,
                y + 18.,
                if cold { [165, 179, 198, 255] } else { accent },
                name,
            );
        }
    }
}

type Target = ([f32; 2], f32, f32, f32);

fn targets(
    ui: &mut Ui,
    hero: [f32; 2],
    pet: Option<([f32; 2], f32)>,
    foes: [Target; 2],
    action: usize,
) {
    let [w, h] = ui.size;
    let zoom = if ui.zoom > 0. { ui.zoom } else { 1. };
    let mut previous: Option<[f32; 2]> = None;
    let height = if matches!(action, 6 | 8) { 172. } else { 83. };
    for (p, hp, root, stun) in foes {
        let [cx, top] = ui.over(p, 108. / SLICE_THICK);
        let foot = ui.over(p, 0.)[1];
        if hp <= 0. || cx < 0. || cx > w || foot < 0. || top > h {
            continue;
        }
        let x = cx.clamp(32., (w - 32.).max(32.));
        let status = if stun > 0. {
            Some(("STUN", stun, GOLD))
        } else if root > 0. {
            Some(("ROOT", root, FROST))
        } else {
            None
        };
        let label = if status.is_some() { 14. } else { 0. };
        let low = if x < 226. { 48. } else { 31. };
        // Prefer a clear spot just above the target. During close combat
        // look above both fighters, then below their feet if the top is busy.
        let mut y = top - 8.;
        let mut below = foot + 13. + label;
        for (pt, tall, r) in
            std::iter::once((hero, height, 34.)).chain(pet.map(|(at, _)| (at, 120., 44.)))
        {
            let [px, head] = ui.over(pt, tall / SLICE_THICK);
            let ground = ui.over(pt, 0.)[1];
            if (px - x).abs() < 32. + r * zoom && y >= head - 7. && y - label <= ground + 7. {
                y = head - 9.;
                below = below.max(ground + 13. + label);
            }
        }
        if y - label < low {
            y = below;
        }
        if let Some([px, py]) = previous {
            if (x - px).abs() < 64. && (y - py).abs() < 23. {
                y = if py - 23. - label >= low && py - 23. < top {
                    py - 23.
                } else {
                    below.max(py + 23.)
                };
            }
        }
        if y > h - 65. {
            continue;
        }
        ui.bar(x - 22., y, 45., 5., hp / 250., ENEMY, TRACK);
        if let Some((name, time, color)) = status {
            let s = format!("{} {:.1}", name, time.max(0.1));
            let d = width(&s, 1.) + 6.;
            ui.rect(x - d * 0.5, y - 13., d, 12., INK);
            middle(ui, x, y - 11., color, &s);
        }
        previous = Some([x, y]);
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn draw(
    ui: &mut Ui,
    hero: [f32; 2],
    hp: f32,
    pet: Option<([f32; 2], f32)>,
    targets_data: [Target; 2],
    cooldowns: [f32; 8],
    action: usize,
    spar: bool,
    demo: bool,
) {
    let active = match action {
        1 | 2 => Some(0),
        3..=9 => Some(action - 2),
        _ => None,
    };
    if demo {
        if let Some(slot) = active {
            caption(ui, slot);
        }
        return;
    }
    title(ui, hp, pet.map(|(_, life)| life), spar);
    targets(ui, hero, pet, targets_data, action);
    actions(ui, cooldowns, active, pet.is_some());
}
