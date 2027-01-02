use super::*;
use susuki::ui::{width, Colour};
mod fountains;
mod markers;
mod vision;
use crate::realm as r;
use crate::roster::hud::crown;
use vision::Vision;
const TEAL: Colour = [95, 241, 216, 255];
const RED: Colour = [255, 126, 100, 255];
const LINE: Colour = [55, 75, 92, 245];
const PAPER: Colour = [251, 241, 213, 255];
const YELLOW: Colour = [255, 211, 129, 255];
const TEXT: Colour = [168, 193, 217, 255];
const INK: Colour = [8, 15, 28, 234];
const DARK: Colour = [4, 9, 16, 239];
fn align(ui: &mut Ui, x: f32, y: f32, color: Colour, s: &str) {
    ui.label((x - width(s, 1.) * 0.5).round(), y.round(), 1., color, s);
}
fn diamond(ui: &mut Ui, p: V, r: i32, colour: Colour) {
    for y in -r..=r {
        let w = (r - y.abs()) as f32;
        ui.rect(p[0] - w, p[1] + y as f32, 2. * w + 1., 1., colour);
    }
}
fn pip(ui: &mut Ui, p: V, w: f32, h: f32, health: f32, c: Colour) {
    let l = (p[0] - w * 0.5).round();
    let y = p[1].round();
    ui.rect(l - 1., y - 1., w + 2., h + 2., DARK);
    // Ui::bar reserves a pixel on both sides, so a two-pixel strip
    // has no remaining fill. The outside border is already drawn.
    ui.rect(l, y, w, h, [61, 72, 87, 240]);
    ui.rect(l, y, (w * sat(health)).ceil(), h, c);
}
fn colour(t: usize, local: usize) -> Colour {
    if t & 1 == local & 1 {
        TEAL
    } else {
        RED
    }
}
fn above(ui: &Ui, p: V, z: f32) -> V {
    ui.over(p, z / susuki::scene::SLICE_THICK)
}
fn visible(ui: &Ui, p: V) -> bool {
    p[0] >= -12. && p[0] < ui.size[0] + 12. && p[1] >= 0. && p[1] < ui.size[1]
}

/// Keep player labels apart when heroes meet on the same lane.
fn bar_position(size: V, p: V, small: bool, occupied: &[Option<V>]) -> V {
    let styled = r::wide(size);
    let span = if styled {
        86.
    } else if small {
        56.
    } else {
        78.
    };
    let edge = span * 0.5;
    let x = p[0].clamp(edge, (size[0] - edge).max(edge));
    let min_y = if styled {
        // The mini-map can have an inspected target directly below it.
        if x + edge > size[0] - 140. {
            109.
        } else {
            90.
        }
    } else if small {
        16.
    } else {
        73.
    };
    let max_y = (size[1] - 14.).max(min_y);
    let y = p[1].clamp(min_y, max_y);
    for shift in [
        0., -26., 26., -52., 52., -78., 78., -104., 104., -130., 130.,
    ] {
        let t = y + shift;
        if t >= min_y
            && t <= max_y
            && occupied
                .iter()
                .flatten()
                .all(|q| (q[0] - x).abs() >= span || (q[1] - t).abs() >= 26.)
        {
            return [x, t];
        }
    }
    [x, y]
}

/// Pick a nearby portrait location that leaves the objective and its
/// health strip readable. Only visible markers are passed to this function.
fn portrait_pos(
    [x, y, w, h]: [f32; 4],
    r: f32,
    p: V,
    side: f32,
    occupied: &[V],
    posts: &[(V, bool)],
) -> V {
    let clamp = |q: V| {
        [
            q[0].clamp(x + r + 3., x + w - r - 3.).round(),
            q[1].clamp(y + r + 8., y + h - r - 3.).round(),
        ]
    };
    let step = r + 12.;
    let dx = if p[0] < x + w * 0.5 { step } else { -step };
    let dy = side * step;
    let mut best = p;
    let mut cost = f32::INFINITY;
    // Prefer a short vertical lead. Shift horizontally or extend it
    // when the character is actually standing behind a tower.
    for offset in [
        [0., dy],
        [0., -dy],
        [dx, dy],
        [-dx, dy],
        [dx, -dy],
        [-dx, -dy],
        [dx, 0.],
        [-dx, 0.],
        [0., dy * 1.6],
        [0., -dy * 1.6],
        [dx * 1.7, dy],
        [-dx * 1.7, dy],
        [dx * 1.7, -dy],
        [-dx * 1.7, -dy],
    ] {
        let q = clamp(add(p, offset));
        let near = |at: V, rx: f32, ry: f32| (q[0] - at[0]).abs() < rx && (q[1] - at[1]).abs() < ry;
        let mut penalty = 0.;
        // The large tactical map reserves its top and bottom centre for
        // lane objectives. Keep portrait badges off those words.
        if h > 168.
            && (q[0] - (x + w * 0.5)).abs() < r + 69.
            && (q[1] - y < r + 23. || y + h - q[1] < r + 20.)
        {
            penalty += 50.;
        }
        if occupied.iter().any(|&o| near(o, 2. * r + 5., 2. * r + 8.)) {
            penalty += 1000.;
        }
        if near(p, r + 4., r + 4.) {
            penalty += 100.;
        }
        for &(at, core) in posts {
            let width = if core { w * 0.042 } else { w * 0.025 };
            if near(at, r + width.max(9.) + 2., r + if core { 19. } else { 17. }) {
                penalty += 10.;
            }
        }
        if penalty < cost {
            best = q;
            cost = penalty;
        }
        if cost == 0. {
            break;
        }
    }
    best
}

impl<const N: usize> Battlefield<N> {
    pub(in crate::roster::duel) fn team_kills(&self, team: usize) -> u32 {
        self.lane_takedowns[team & 1] + self.takedowns.iter().skip(team & 1).step_by(2).sum::<u32>()
    }
    pub(in crate::roster::duel) fn team_deaths(&self, team: usize) -> u32 {
        self.deaths
            .iter()
            .skip(team & 1)
            .step_by(2)
            .map(|&n| n as u32)
            .sum()
    }

    /// Project the actual elevated silhouette. Only its resolved footpoint
    /// crosses the wire, so a change of window or tilt has no gameplay cost.
    pub(in crate::roster::duel) fn hover(
        &self,
        ui: &Ui,
        point: Option<V>,
        local: usize,
    ) -> Option<V> {
        let mouse = point?;
        let mut best = f32::INFINITY;
        let mut chosen = None;
        let mut consider = |p: V, h: f32, r: f32| {
            let floor = above(ui, p, 3.);
            let top = above(ui, p, h);
            let d = near_segment(floor, top, mouse);
            let score = d / r;
            if d < r * ui.zoom.max(0.52) && score < best {
                best = score;
                chosen = Some(p);
            }
        };
        for u in &self.units {
            if u.team != local & 1 && u.alive() {
                let large = u.kind == UnitKind::Mega || u.owner.is_some();
                consider(
                    u.p,
                    if large { 63. } else { 40. },
                    if large { 23. } else { 17. },
                );
            }
        }
        for u in &self.wild {
            if u.alive() {
                consider(u.p, if u.kind.ranged() { 49. } else { 65. }, 24.);
            }
        }
        for p in &self.posts {
            if p.team != local & 1 && p.alive() {
                consider(
                    p.p,
                    if p.core() { 144. } else { 127. },
                    if p.core() { 51. } else { 36. },
                );
            }
        }
        for well in &self.fountains {
            if well.team != local & 1 && well.alive() {
                consider(well.p, 73., 35.);
            }
        }
        chosen
    }

    // Only the currently aimed target gets numeric HP. Keeping the readout
    // under the minimap avoids putting a number over every soldier.
    fn inspection(
        &self,
        players: [&Field; N],
        local: usize,
        sight: &Vision<N>,
    ) -> Option<(&'static str, f32, f32)> {
        if self.down(local) || self.winner().is_some() {
            return None;
        }
        let enemy = 1 - (local & 1);
        let info = match self.selected[local]? {
            Target::Hero(i) if i & 1 == enemy && sight.heroes[i] => {
                let f = players[i];
                let hero = f.roster.hero();
                (hero.name(), f.roster.a.hp, f.roster.a.max_hp())
            }
            Target::Post(id) if self.posts[id].team == enemy => {
                let p = self.posts[id];
                (POST_NAMES[p.index], p.hp, p.max)
            }
            Target::Fountain(id) => {
                let well = self.fountains[id];
                if well.team != enemy || !sight.sees(well.p) {
                    return None;
                }
                ("FOUNTAIN", well.hp, FOUNTAIN_HP)
            }
            Target::Wild(id) if sight.sees(self.wild[id].p) => {
                let u = self.wild[id];
                (u.kind.name(), u.hp, u.max())
            }
            Target::Unit(id) if self.units[id].team == enemy && sight.sees(self.units[id].p) => {
                let u = self.units[id];
                (u.kind.name(), u.hp, u.max())
            }
            _ => return None,
        };
        (info.1 > 0.).then_some(info)
    }

    fn minimap(
        &self,
        ui: &mut Ui,
        players: [&Field; N],
        local: usize,
        small: bool,
        sight: &Vision<N>,
    ) {
        let styled = crown::wide(ui);
        let size = if styled {
            // The two-pixel rim brings the outer size to 128 by 59.
            [124., 55.]
        } else if small {
            [95., 43.]
        } else if ui.size[0] < 720. {
            [126., 57.]
        } else {
            [158., 72.]
        };
        let [w, h] = size;
        let gap = if small { 6. } else { 12. };
        let x = ui.size[0] - gap - w;
        let y = gap;
        if styled {
            r::plate(ui, x - 3., y - 3., w + 6., h + 8., r::DARK);
            r::frame(ui, x - 2., y - 2., w + 4., h + 4., [182, 146, 98, 255]);
        }
        self.map_frame(ui, players, local, [x, y, w, h], false, sight);
        if !small {
            if let Some((name, hp, total)) = self.inspection(players, local, sight) {
                let at = y + h + 4.;
                ui.rect(x - 1., at - 1., w + 2., 21., DARK);
                ui.rect(x, at, w, 19., INK);
                ui.frame(x, at, w, 19., LINE);
                let read = if w > 140. {
                    format!("{} / {} HP", hp.ceil() as u32, total.ceil() as u32)
                } else {
                    format!("{}/{}", hp.ceil() as u32, total.ceil() as u32)
                };
                // Long names (SILVER STORM) get the space of the decoration.
                let room = w - width(&read, 1.) - width(name, 1.);
                let inset = if room >= 22. {
                    diamond(ui, [x + 7., at + 7.], 3, YELLOW);
                    diamond(ui, [x + 7., at + 7.], 1, DARK);
                    14.
                } else {
                    4.
                };
                ui.label(x + inset, at + 4., 1., PAPER, name);
                ui.label(x + w - width(&read, 1.) - 4., at + 4., 1., RED, &read);
                pip(ui, [x + w * 0.5, at + 14.], w - 10., 2., hp / total, RED);
            }
        }
    }

    pub(in crate::roster::duel) fn tactics(&self, ui: &mut Ui, view: TeamView<'_, N>) {
        let TeamView {
            players,
            local,
            ids,
        } = view;
        let sight = Vision::new(self, players, local);
        let [sw, sh] = ui.size;
        let small = sw < 510. || sh < 288.;
        let header = match (small, N) {
            (true, 6) => 36.,
            (false, 6) => 64.,
            (true, _) => 25.,
            (false, _) => 46.,
        };
        let footer = if small { 18. } else { 26. };
        let w = (sw - 24.)
            .min(742.)
            .min((sh - header - footer - 14.) * 2.85)
            .floor()
            .max(208.);
        let h = (w * 0.422).min(sh - header - footer - 14.).floor();
        let mid = (sw / 2.).round();
        let x = mid - (w * 0.5).floor();
        let top = ((sh - header - footer - h) * 0.5).round();
        let y = top + header;
        let bottom = y + h;
        ui.dim(0.52);
        ui.rect(x - 3., top - 2., w + 6., h + header + footer + 5., DARK);
        ui.frame(x - 2., top - 1., w + 4., h + header + footer + 3., LINE);
        let s = self.time / 60;
        align(
            ui,
            mid,
            top + if small { 2. } else { 9. },
            PAPER,
            &format!("{:02}:{:02}", s / 60, s % 60),
        );
        let next = self.next_wave().div_ceil(60);
        let wave = if small {
            format!("{next}S")
        } else {
            format!("WAVE {} IN {next}S", self.wave + 1)
        };
        align(ui, mid, top + if small { 13. } else { 25. }, YELLOW, &wave);
        for (i, p) in players.iter().enumerate() {
            let hero = p.roster.hero();
            let c = colour(i, local);
            let edge = if i & 1 == 0 { x + 6. } else { x + w - 6. };
            if N > 2 {
                let base = top
                    + if small { 2. } else { 7. }
                    + (i / 2) as f32 * if small { 11. } else { 18. };
                let detail = !small && w > 470.;
                let health = if self.down(i) {
                    format!("{}S", self.respawn[i].div_ceil(60))
                } else if !sight.heroes[i] {
                    "--".into()
                } else {
                    format!(
                        "{}{}",
                        p.roster.a.hp.ceil() as u32,
                        if detail { " HP" } else { "" }
                    )
                };
                let tag = if i == local {
                    if small {
                        "*".into()
                    } else {
                        "YOU".into()
                    }
                } else {
                    format!("P{}", ids[i] + 1)
                };
                let level = self.progress[i].level();
                let mut text = if small {
                    format!("{tag} {} L{level} {health}", hero.name())
                } else {
                    format!("{tag} {}  LV{level}  {health}", hero.name())
                };
                if detail {
                    if w > 630. {
                        text.push_str(&format!(
                            "  {}/{}  {} CS",
                            self.takedowns[i], self.deaths[i], self.kills[i]
                        ));
                    } else {
                        text.push_str(&format!("  {} CS", self.kills[i]));
                    }
                }
                let photo = if small { 0. } else { 21. };
                let left = if i & 1 == 0 { edge } else { edge - 15. };
                if !small {
                    hero.portrait(ui, [left, base - 4., 15., 15.]);
                }
                let lx = if i & 1 == 0 {
                    edge + photo
                } else {
                    edge - photo - width(&text, 1.)
                };
                ui.label(lx, base, 1., if i == local { PAPER } else { c }, &text);
                if i > 1 {
                    continue;
                }
            } else {
                let photo = if small { 0. } else { 36. };
                let left = if i == 0 { edge } else { edge - photo };
                if !small {
                    hero.portrait(ui, [left, top + 5., photo, photo]);
                    ui.frame(left, top + 5., photo, photo, c);
                }
                let hidden = !sight.heroes[i];
                let state = if self.down(i) {
                    format!("{}S", self.respawn[i].div_ceil(60))
                } else if hidden {
                    String::from("--")
                } else {
                    format!("{} HP", p.roster.a.hp.ceil() as i32)
                };
                let level = self.progress[i].level();
                let name = if i == local && !small {
                    format!("{}  LV{level}  /  YOU", hero.name())
                } else {
                    format!("{} L{level}", hero.name())
                };
                let tally = if small {
                    state
                } else {
                    format!(
                        "{state}   {}/{}   {} CS",
                        self.takedowns[i], self.deaths[i], self.kills[i]
                    )
                };
                for (j, label) in [&name, &tally].into_iter().enumerate() {
                    let lx = if i == 0 {
                        edge + photo + 6.
                    } else {
                        edge - photo - 6. - width(label, 1.)
                    };
                    ui.label(
                        lx,
                        top + if small {
                            2. + 11. * j as f32
                        } else {
                            10. + 15. * j as f32
                        },
                        1.,
                        if j == 0 { c } else { TEXT },
                        label,
                    );
                }
            }
            let core = core_id(i);
            let p = self.posts[core];
            let line = if small {
                format!("CORE {}%", p.percent())
            } else {
                format!(
                    "CORE {}%  /  {}",
                    p.percent(),
                    if !self.vulnerable(core) {
                        "LOCKED"
                    } else if !self.pushing[core] {
                        "GUARDED"
                    } else {
                        "OPEN"
                    }
                )
            };
            let lx = if i == 0 {
                edge
            } else {
                edge - width(&line, 1.)
            };
            ui.label(lx, bottom + if small { 5. } else { 9. }, 1., c, &line);
        }
        // Keep both camp names clear of the longest Core label on narrow maps.
        let compact = small || w < 600.;
        let hint = if compact { "U CLOSE" } else { "U  CLOSE MAP" };
        let baseline = bottom + if small { 5. } else { 9. };
        if w > 548. {
            let at = baseline + 3.;
            let gap = if compact { 30. } else { 54. };
            let legend = "B BRUISER  S SIEGE";
            ui.label(mid - gap - width(legend, 1.), baseline, 1., YELLOW, legend);
            let cd = self.fountain_cd[local].div_ceil(60);
            let (tone, text) = if cd > 0 {
                (TEXT, format!("FOUNTAIN {cd}S"))
            } else {
                (TEAL, "G  FOUNTAIN".to_owned())
            };
            fountains::cross(ui, [mid + gap, at], 3., tone);
            ui.label(mid + gap + 9., baseline, 1., tone, &text);
            if w > 652. {
                ui.disc(mid + 146., at, 3.4, [113, 240, 143, 255]);
                ui.label(mid + 154., at - 3., 1., [124, 247, 168, 255], "GLOBE");
            }
        }
        align(ui, mid, baseline, PAPER, hint);
        self.map_frame(ui, players, local, [x, y, w, h], true, &sight);
    }

    fn map_frame(
        &self,
        ui: &mut Ui,
        players: [&Field; N],
        local: usize,
        [x, y, w, h]: [f32; 4],
        large: bool,
        sight: &Vision<N>,
    ) {
        let loc = |p: V| {
            let d = sub(p, HOME);
            [
                (x + w * 0.5 + (w - 10.) * d[0] / (2. * HALF[0])).round(),
                (y + h * 0.5 + (h - 6.) * d[1] / (2. * HALF[1])).round(),
            ]
        };
        ui.rect(x - 1., y - 1., w + 2., h + 2., DARK);
        let styled = !large && crown::wide(ui);
        ui.rect(
            x,
            y,
            w,
            h,
            if styled {
                [9, 15, 35, 250]
            } else {
                [15, 35, 42, 241]
            },
        );
        if large {
            // Light survey grid and shielded home pads, behind the lane art.
            let step = HALF[0] / 9.;
            for i in -8..=8 {
                ui.line(
                    loc(at(i as f32 * step, -HALF[1])),
                    loc(at(i as f32 * step, HALF[1])),
                    1.,
                    [61, 129, 130, 38],
                );
            }
            for i in -3..=3 {
                ui.line(
                    loc(at(-HALF[0], i as f32 * step)),
                    loc(at(HALF[0], i as f32 * step)),
                    1.,
                    [61, 129, 130, 38],
                );
            }
            for side in 0..2 {
                for rail in [-1., 1.] {
                    ui.line(
                        loc(at(sign(side) * (CORNER - HALF[1]), rail * HALF[1])),
                        loc(at(sign(side) * HALF[0], rail * (CORNER - HALF[0]))),
                        1.,
                        [96, 143, 152, 108],
                    );
                }
                let [cx, cy] = loc(self.posts[core_id(side)].p);
                let mut team = colour(side, local);
                team[3] = 37;
                ui.disc(cx, cy, h * 0.14, team);
                team[3] = 115;
                ui.ring(cx, cy, h * 0.14, 1., team);
            }
        }
        let k = (w - 10.) / (2. * HALF[0]);
        for (c, r) in groves() {
            let [x, y] = loc(c);
            ui.disc(x, y, (r * k).max(1.), [34, 72, 59, 252]);
        }
        for (c, r) in islands() {
            let [x, y] = loc(c);
            ui.disc(x, y, (r * k + 1.).max(1.), [34, 102, 111, 250]);
        }
        for (c, r) in islands() {
            let [x, y] = loc(c);
            ui.disc(x, y, (r * k).max(1.), [15, 55, 77, 255]);
        }
        let road = if large { (h * 0.075).round() } else { 3. };
        for a in [-CROSS, 0., CROSS] {
            let path = lane_y(a);
            ui.line(
                loc(at(a, -path)),
                loc(at(a, path)),
                (road * 0.53).max(1.),
                [98, 106, 92, 245],
            );
        }
        for side in [-1., 1.] {
            for rail in [-1., 1.] {
                let [x, y] = OUTER_CAMP;
                ui.line(
                    loc(at(x * side, lane_y(x) * rail)),
                    loc(at(x * side, y * rail)),
                    (road * 0.34).max(1.),
                    [133, 103, 79, 212],
                );
            }
        }
        for lane in 0..2 {
            let n = if large { 56 } else { 28 };
            for pass in if large { 0..3 } else { 2..3 } {
                let (size, c) = [
                    (road + 4., [11, 22, 32, 220]),
                    (road + 2., [174, 146, 101, 220]),
                    (road, [88, 94, 97, 255]),
                ][pass];
                let mut from = loc(lane_at(lane, -END, 0.));
                for j in 1..=n {
                    let p = loc(lane_at(lane, END * (2. * j as f32 / n as f32 - 1.), 0.));
                    ui.line(from, p, size, c);
                    if large {
                        ui.disc(p[0], p[1], size * 0.5, c);
                    }
                    from = p;
                }
            }
        }
        sight.shade(ui, [x, y, w, h]);
        for camp in 0..CAMPS {
            let p = loc(camp_center(camp));
            // Camp type is public. Fog of war hides the timer and aggro.
            let known = sight.sees(camp_center(camp));
            let timer = if known { self.camp_timer[camp] } else { 0 };
            if timer == 0 {
                let tone = if !known {
                    TEXT
                } else if self.alert[camp] > 0 {
                    RED
                } else {
                    YELLOW
                };
                let siege = CampKind::of(camp) == CampKind::Siege;
                if large {
                    diamond(ui, p, 10, DARK);
                    diamond(ui, p, 9, tone);
                    diamond(ui, p, 8, INK);
                    align(ui, p[0], p[1] - 3., tone, if siege { "S" } else { "B" });
                } else if siege {
                    ui.rect(p[0] - 2., p[1] - 2., 5., 5., DARK);
                    ui.frame(p[0] - 2., p[1] - 2., 5., 5., tone);
                } else {
                    diamond(ui, p, 3, DARK);
                    diamond(ui, p, 2, tone);
                    diamond(ui, p, 1, INK);
                }
            } else if large {
                let label = format!("{}s", timer.div_ceil(60));
                let span = width(&label, 1.) + 4.;
                ui.rect(p[0] - span * 0.5, p[1] - 5., span, 11., DARK);
                align(ui, p[0], p[1] - 3., TEXT, &label);
            } else {
                diamond(ui, p, 1, LINE);
            }
        }
        if large {
            for g in self.globes.iter().filter(|g| sight.sees(g.p)) {
                let [x, y] = loc(g.p);
                ui.disc(x, y, 3.5, DARK);
                ui.disc(x, y, 2.4, [113, 240, 143, 255]);
            }
        }
        if large {
            for lane in 0..2 {
                let side = sign(lane);
                for i in -12..=12 {
                    let p = loc(lane_at(lane, i as f32 * FORK / 13., 0.));
                    ui.rect(p[0] - 1., p[1], 3., 1., [142, 170, 192, 132]);
                }
                let goal = self.lane_objective(1 - (local & 1), lane);
                let obj = (!self.posts[goal].core()).then_some(goal);
                let name = if lane == 0 { "NORTH" } else { "SOUTH" };
                let objective = if self.posts[goal].index >= BASTION {
                    "BASTION".to_string()
                } else if let Some(id) = obj {
                    format!("TOWER {}", 1 + self.posts[id].index % 3)
                } else {
                    "CORE OPEN".to_string()
                };
                let label = if w > 618. {
                    format!(
                        "{name}  /  {objective}  /  {} MINIONS",
                        self.wave_size(local & 1, lane)
                    )
                } else {
                    format!("{name} / {objective}")
                };
                if h > 168. {
                    align(
                        ui,
                        x + w / 2.,
                        y + h / 2. + side * (h / 2. - 12.) - 3.,
                        if obj.is_some() { TEXT } else { YELLOW },
                        &label,
                    );
                }
                if let Some(id) = obj {
                    let p = loc(self.posts[id].p);
                    let d = sign(local & 1);
                    let r = (road * 0.28).round().clamp(3., 7.) + 5.;
                    let tip = [p[0] + d * r, p[1]];
                    for a in [-4., 4.] {
                        ui.line(tip, add(tip, [5. * d, a]), 2., YELLOW);
                    }
                }
            }
        }
        // Thin boundary of the local camera, including a rotated view.
        let mut corners = [O; 4];
        for (i, c) in corners.iter_mut().enumerate() {
            let dx = if i == 0 || i == 3 { -0.5 } else { 0.5 };
            let dy = if i < 2 { -0.5 } else { 0.5 };
            let world = add(
                ui.view.center,
                screen_to_world(
                    [
                        ui.size[0] * dx / ui.zoom,
                        ui.size[1] * dy / (ui.view.squash * ui.zoom),
                    ],
                    ui.view.angle,
                ),
            );
            let v = loc(world);
            *c = [v[0].clamp(x, x + w), v[1].clamp(y, y + h)];
        }
        for i in 0..4 {
            ui.line(corners[i], corners[(i + 1) % 4], 1., [219, 227, 233, 126]);
        }
        for (idx, p) in self.posts.iter().enumerate() {
            let pt = loc(p.p);
            if p.under_attack(self.time) {
                let col = if p.team == local & 1 { RED } else { YELLOW };
                let beat = (self.time / 8) % 4;
                if p.core() {
                    let r = if large { 12 } else { 5 } + beat as i32;
                    diamond(ui, pt, r, col);
                    diamond(ui, pt, r - 1, DARK);
                } else {
                    let radius = if large {
                        (road * 0.28).round().clamp(3., 7.) + 3.
                    } else {
                        3.
                    } + beat as f32;
                    ui.frame(
                        pt[0] - radius,
                        pt[1] - radius,
                        radius * 2. + 1.,
                        radius * 2. + 1.,
                        col,
                    );
                }
            }
            if large {
                let [x, y] = pt;
                let c = colour(p.team, local);
                if !p.alive() {
                    for dy in [-4., 4.] {
                        ui.line([x - 4., y - dy], [x + 4., y + dy], 2., [20, 27, 42, 255]);
                    }
                    continue;
                }
                let active = self.vulnerable(idx);
                if p.core() {
                    diamond(ui, pt, 10, DARK);
                    diamond(ui, pt, 8, c);
                    diamond(ui, pt, 5, if active { PAPER } else { DARK });
                    diamond(ui, pt, 2, c);
                    // Offset the core strip away from the northern bastion.
                    if w > 450. {
                        pip(
                            ui,
                            [x + sign(p.team) * w * 0.032, y - 13.],
                            (w * 0.052).round(),
                            4.,
                            p.hp / p.max,
                            c,
                        );
                    }
                } else {
                    let s = (road * 0.28).round().clamp(3., 7.);
                    ui.rect(x - s - 1., y - s - 1., s * 2. + 3., s * 2. + 3., DARK);
                    ui.rect(x - s, y - s, s * 2. + 1., s * 2. + 1., c);
                    if !active {
                        ui.rect(x - s + 2., y - s + 2., s * 2. - 3., s * 2. - 3., DARK);
                    } else if p.flash > 0 {
                        ui.rect(x - s + 1., y - s + 1., s * 2. - 1., s * 2. - 1., PAPER);
                    }
                    let h = sign(p.lane().unwrap());
                    pip(
                        ui,
                        [x, y + h * (s + 7.)],
                        (w * 0.049).round(),
                        3.,
                        p.hp / p.max,
                        c,
                    );
                }
                continue;
            }
            let hue = if p.alive() {
                colour(p.team, local)
            } else {
                [63, 70, 83, 234]
            };
            if p.core() {
                diamond(ui, pt, 4, DARK);
                diamond(ui, pt, 3, hue);
                diamond(ui, pt, 1, PAPER);
            } else {
                ui.rect(pt[0] - 2., pt[1] - 2., 5., 5., DARK);
                ui.rect(pt[0] - 1., pt[1] - 1., 3., 3., hue);
            }
        }
        let well_markers = self.fountains.map(|well| {
            let known = well.team == local & 1 || sight.sees(well.p);
            if known && !well.alive() {
                return None;
            }
            let mut p = loc(well.p);
            // Offset the cross from the adjacent tower and its HP strip.
            p[0] += sign(well.team) * if large { 7. } else { 2. };
            let tone = if !known {
                LINE
            } else if well.team == local & 1 && self.fountain_cd[local] != 0 {
                TEXT
            } else {
                colour(well.team, local)
            };
            fountains::cross(ui, p, if large { 3. } else { 1. }, tone);
            Some((p, false))
        });
        for u in &self.units {
            if u.alive() && (u.team == local & 1 || sight.sees(u.p)) {
                let [x, y] = loc(u.p);
                if u.owner.is_some() {
                    diamond(ui, [x, y], if large { 5 } else { 2 }, YELLOW);
                    diamond(ui, [x, y], if large { 3 } else { 1 }, colour(u.team, local));
                } else if large {
                    diamond(
                        ui,
                        [x, y],
                        if u.kind.heavy() { 5 } else { 3 },
                        if u.kind.heavy() { YELLOW } else { DARK },
                    );
                    diamond(ui, [x, y], 2, colour(u.team, local));
                } else if u.kind.heavy() {
                    diamond(ui, [x, y], 2, YELLOW);
                }
                ui.rect(x - 1., y, 2., 2., colour(u.team, local));
            }
        }
        if !large {
            markers::draw(ui, [x, y, w, h], players, local, &sight.heroes, loc);
            ui.frame(x, y, w, h, LINE);
            return;
        }
        let shown = |i: usize| sight.heroes[i];
        let posts = self
            .posts
            .iter()
            .filter(|o| o.alive())
            .map(|o| (loc(o.p), o.core()))
            .chain(well_markers.into_iter().flatten())
            .collect::<Vec<_>>();
        let mut occupied = [O; N];
        let mut count = 0;
        for (i, f) in players.iter().enumerate() {
            if !shown(i) {
                continue;
            }
            let p = loc(f.position);
            let c = markers::outline(i, local);
            let r = (w / 61.).round().clamp(6., 12.);
            // Small stems keep the actual world footprints visible.
            // Separate both heads while brawling, but never leak a
            // hidden enemy's presence through the local offset.
            let crowded =
                (0..N).any(|j| j != i && shown(j) && dist(p, loc(players[j].position)) < r * 3.4);
            let side = if crowded {
                sign(i & 1)
            } else if p[1] < y + h / 2. {
                1.
            } else {
                -1.
            };
            let q = portrait_pos([x, y, w, h], r, p, side, &occupied[..count], &posts);
            occupied[count] = q;
            count += 1;
            ui.line(p, q, 2., DARK);
            ui.line(p, q, 1., c);
            diamond(ui, p, 3, DARK);
            diamond(ui, p, 2, c);
            let x = q[0] - r;
            let y = q[1] - r;
            ui.rect(x - 2., y - 2., 2. * r + 4., 2. * r + 4., DARK);
            f.roster.hero().portrait(ui, [x, y, r * 2., r * 2.]);
            ui.frame(x - 1., y - 1., 2. * r + 2., 2. * r + 2., c);
            if i == local {
                diamond(ui, [q[0], y - 5.], 2, r::GOLD);
            }
        }
        ui.frame(x, y, w, h, LINE);
    }
    fn match_clock(&self, ui: &mut Ui, local: usize, net: &str) {
        let x = (ui.size[0] * 0.5).round();
        // Keep the score, wave and structures within one strip.
        r::plate(ui, x - 111., -3., 223., 44., r::DARK);
        r::plate(ui, x - 110., -4., 221., 44., [8, 12, 32, 245]);
        let line = [202, 150, 90, 255];
        let clear = [202, 150, 90, 0];
        r::fade(ui, x - 106., 39., 106., 1., clear, line);
        r::fade(ui, x, 39., 107., 1., line, clear);
        r::gem(ui, x, 40., 3., r::GOLD);

        let s = self.time / 60;
        let next = self.next_wave().div_ceil(60);
        let stamp = format!("{:02}:{:02}", s / 60, s % 60);
        let size = (53. / (stamp.len() as f32 * 0.854)).floor().min(11.);
        r::title(ui, x, 12., size, r::PAPER, &stamp, 0);
        r::body(ui, x, 29., 7., r::GOLD, &format!("WAVE {next}s"), 0);
        for col in 0..2 {
            let team = (local & 1) ^ col;
            let side = sign(col);
            let px = x + side * 77.;
            let c = if col == 0 { r::SEA } else { r::CORAL };
            let score = self.team_kills(team).to_string();
            let cap = match score.len() {
                1 => 11.,
                2 => 9.,
                _ => 7.,
            };
            let sx = x + side * 38.;
            ui.rect(x + side * 28., 6., 1., 13., [57, 57, 81, 255]);
            r::title(ui, sx, 12., cap, c, &score, 0);
            r::diamond(ui, sx, 29., 3., c);
            r::diamond(ui, sx, 29., 2., r::INK);

            let core = self.posts[core_id(team)];
            r::body(ui, px, 10., 7., c, &format!("CORE {}%", core.percent()), 0);
            crown::bar(
                ui,
                [px - 27., 19., 55., 4.],
                core.hp / core.max,
                col == 1,
                col == 1,
                false,
            );
            // Two groups of four, with the bastion at the end of each lane.
            for idx in 0..8 {
                let left = px - 25. + idx as f32 * 6. + if idx >= 4 { 3. } else { 0. };
                let tower = self.posts[if idx % 4 == 3 {
                    bastion_id(team, idx / 4)
                } else {
                    post_id(team, idx / 4, idx % 4)
                }];
                ui.rect(left, 31., 5., 2., [61, 58, 81, 255]);
                if tower.alive() {
                    let flash = tower.under_attack(self.time) && self.time % 42 < 17;
                    let fill = (5. * tower.hp / tower.max).ceil().clamp(1., 5.);
                    ui.rect(left, 31., fill, 2., if flash { r::GOLD } else { c });
                }
            }
        }
        // Keep the connection readout available online without adding a score row.
        if !matches!(net, "" | "PREVIEW" | "VS BOT") {
            let left = x + 117.;
            let available = ui.size[0] - 144. - left;
            let shown = if r::measure(net, 7., false) + 10. > available {
                // Keep the latency when the relay region would run into the map.
                let path = net.strip_suffix(" MS").unwrap_or(net);
                &net[path.rfind(' ').map_or(0, |i| i + 1)..]
            } else {
                net
            };
            let width = r::measure(shown, 7., false) + 10.;
            r::plate(ui, left, 10., width, 15., r::INK);
            r::body(ui, left + 5., 17., 7., r::BLUE, shown, -1);
        }
    }

    fn scoreboard(&self, ui: &mut Ui, local: usize, small: bool, net: &str) {
        if crown::wide(ui) {
            self.match_clock(ui, local, net);
            return;
        }
        let [w, _] = ui.size;
        let elbow = if small {
            [168., 107.]
        } else if w < 720. {
            [177., 148.]
        } else {
            [179., 179.]
        };
        let x = ((elbow[0] + w - elbow[1]) * 0.5).round();
        let top = if small { 6. } else { 12. };
        let bw = (w - elbow[0] - elbow[1]).clamp(92., 273.).floor();
        let wide = bw > 206.;
        let mid = if wide { 56. } else { 43. };
        let side = ((bw - mid) * 0.5).floor();
        let h = if small { 24. } else { 32. };
        let top = if w < 368. { 54. } else { top };
        ui.rect(x - bw * 0.5, top, bw, h, INK);
        ui.frame(x - bw * 0.5, top, bw, h, LINE);
        let s = self.time / 60;
        align(
            ui,
            x,
            top + 5.,
            PAPER,
            &format!("{:02}:{:02}", s / 60, s % 60),
        );
        let next = self.next_wave().div_ceil(60);
        let msg = if wide {
            format!("WAVE {next}S")
        } else {
            format!("{next}S")
        };
        align(ui, x, top + h - 11., YELLOW, &msg);
        for col in 0..2 {
            let team = (local & 1) ^ col;
            let px = x + sign(col) * (mid + side) * 0.5;
            let c = colour(team, local);
            let core = self.posts[core_id(team)];
            let f = core.hp / core.max;
            let tag = if wide {
                format!("CORE {}%", core.percent())
            } else if side >= 32. {
                format!("{}%", core.percent())
            } else {
                core.percent().to_string()
            };
            align(ui, px, top + 5., c, &tag);
            pip(ui, [px, top + 15.], side - 8., 3., f, c);
            if !small {
                for idx in 0..8 {
                    let span = (side - 14.) / 8.;
                    let left =
                        px - side * 0.5 + 5. + idx as f32 * span + if idx >= 4 { 4. } else { 0. };
                    let tower = self.posts[if idx % 4 == 3 {
                        bastion_id(team, idx / 4)
                    } else {
                        post_id(team, idx / 4, idx % 4)
                    }];
                    let width = (span - 2.).max(1.).floor();
                    let left = left.round();
                    ui.rect(left, top + 23., width, 3., [61, 73, 91, 255]);
                    if tower.alive() {
                        let alert = tower.under_attack(self.time) && self.time % 42 < 17;
                        let fill = (width * tower.hp / tower.max).ceil().clamp(1., width);
                        ui.rect(left, top + 23., fill, 3., if alert { YELLOW } else { c });
                    }
                }
            }
        }
        if !small {
            let kills = self.team_kills(local);
            let deaths = self.team_deaths(local);
            let mode = match N {
                6 => "3V3",
                4 => "2V2",
                _ => "TWIN GATES",
            };
            let mut stats = if wide {
                format!("{mode}   /   {kills} K  {deaths} D")
            } else {
                format!("{kills}K {deaths}D")
            };
            if !net.is_empty() {
                stats.push_str("   /   ");
                stats.push_str(net);
            }
            if width(&stats, 1.) < bw + 15. {
                let sw = width(&stats, 1.) + 12.;
                ui.rect(x - sw / 2., top + h + 1., sw, 13., INK);
                align(ui, x, top + h + 4., TEXT, &stats);
            }
        }
    }

    fn world_bars(&self, ui: &mut Ui, view: TeamView<'_, N>, small: bool, sight: &Vision<N>) {
        let TeamView {
            players,
            local,
            ids,
        } = view;
        let player = players[local].position;
        for (i, p) in self.posts.iter().enumerate() {
            if !p.alive() {
                continue;
            }
            let c = colour(p.team, local);
            let d = dist(p.p, player);
            if p.team != local & 1 && d < p.reach() + 114. && !self.down(local) {
                let danger = p.targets_hero(local);
                let col = if danger {
                    [255, 79, 63, 224]
                } else {
                    [248, 155, 88, 119]
                };
                for j in 0..72 {
                    let a = j as f32 * TAU / 72.;
                    let x = above(ui, offset(p.p, polar(a), p.reach()), 1.);
                    let y = above(ui, offset(p.p, polar(a + 0.060), p.reach()), 1.);
                    if visible(ui, x) {
                        ui.line(x, y, if danger { 2. } else { 1. }, col);
                    }
                }
            }
            let at = above(ui, p.p, if p.core() { 187. } else { 155. });
            if !visible(ui, at) {
                continue;
            }
            let w = if crown::wide(ui) {
                if p.core() {
                    65.
                } else {
                    47.
                }
            } else if p.core() {
                76.
            } else {
                51.
            };
            pip(ui, at, w, 4., p.hp / p.max, c);
            for j in 1..4 {
                ui.rect(
                    at[0] - w * 0.5 + j as f32 * w * 0.25,
                    at[1],
                    1.,
                    4.,
                    [0, 0, 0, 144],
                );
            }
            let word = if !self.vulnerable(i) {
                "LOCKED"
            } else if p.core() {
                "CORE"
            } else if p.targets_hero(local) {
                "DANGER"
            } else if p.team != local & 1 && !self.pushing[i] && d < 441. {
                "GUARDED"
            } else {
                ""
            };
            if crown::wide(ui) && !word.is_empty() {
                let ww = r::measure(word, 7., false) + 11.;
                if at[0] >= ww * 0.5
                    && at[0] + ww * 0.5 < ui.size[0]
                    && at[1] >= 15.
                    && !(at[1] < 105. && at[0] + ww * 0.5 > ui.size[0] - 140.)
                {
                    r::plate(ui, at[0] - ww * 0.5, at[1] - 14., ww, 13., [6, 9, 25, 230]);
                    r::body(
                        ui,
                        at[0],
                        at[1] - 8.,
                        7.,
                        if word == "DANGER" { r::CORAL } else { r::PAPER },
                        word,
                        0,
                    );
                }
            } else if !word.is_empty() && (!small || p.core() || word == "DANGER") {
                let ww = width(word, 1.) + 8.;
                ui.rect(at[0] - ww * 0.5, at[1] - 13., ww, 12., INK);
                align(
                    ui,
                    at[0],
                    at[1] - 11.,
                    if word == "DANGER" { RED } else { PAPER },
                    word,
                );
            }
        }
        // The camp label is attached to its lantern, away from creature
        // health bars and the passage between the two combatants.
        if !small {
            for (id, &timer) in self.camp_timer.iter().enumerate() {
                let center = camp_center(id);
                let dist_to_camp = dist(center, player);
                if dist_to_camp > 475. {
                    continue;
                }
                let totem = add(center, [134. * sign(camp_side(id)), 39. * sign(id % 2)]);
                let [x, y] = above(ui, totem, 74.);
                if x < 50. || x > ui.size[0] - 50. || y < 89. || y > ui.size[1] - 77. {
                    continue;
                }
                let camp = CampKind::of(id).name();
                let label = if timer == 0 {
                    format!("{camp} CAMP")
                } else {
                    format!("{camp}  {}S", timer.div_ceil(60))
                };
                let w = width(&label, 1.) + 10.;
                ui.rect(x - w * 0.5, y - 10., w, 13., INK);
                align(
                    ui,
                    x,
                    y - 7.,
                    if timer == 0 { YELLOW } else { TEXT },
                    &label,
                );
            }
        }
        for g in &self.globes {
            let p = above(ui, g.p, 48.);
            if !visible(ui, p) {
                continue;
            }
            let tint = if self.time - g.born >= globes::RESERVED || local & 1 == g.team {
                [114, 249, 159, 255]
            } else {
                RED
            };
            ui.disc(p[0], p[1], 5.4, DARK);
            ui.rect(p[0] - 1., p[1] - 3., 2., 6., tint);
            ui.rect(p[0] - 3., p[1] - 1., 6., 2., tint);
        }
        for u in self.units.iter().chain(&self.wild) {
            if !u.alive() {
                continue;
            }
            let jungle = u.team == NEUTRAL || u.owner.is_some();
            let p = above(
                ui,
                u.p,
                if jungle {
                    if u.kind.ranged() {
                        65.
                    } else {
                        85.
                    }
                } else if u.kind == UnitKind::Mega {
                    85.
                } else if u.kind == UnitKind::Captain {
                    64.
                } else if u.kind.ranged() {
                    48.
                } else {
                    53.
                },
            );
            if visible(ui, p) {
                let tone = if u.flash > 2 {
                    PAPER
                } else if u.team == NEUTRAL {
                    YELLOW
                } else {
                    colour(u.team, local)
                };
                pip(
                    ui,
                    p,
                    if jungle {
                        32.
                    } else if u.kind.heavy() {
                        25.
                    } else if small {
                        13.
                    } else {
                        18.
                    },
                    2.,
                    u.hp / u.max(),
                    tone,
                );
            }
        }
        let styled = crown::wide(ui);
        let mut occupied = [None; N];
        for offset in 0..N {
            // Reserve the local bar first so a crowded lane cannot move
            // the bar down across the player's own character.
            let i = if N > 2 { (local + offset) % N } else { offset };
            let f = players[i];
            if self.down(i) || f.ward.phasing() || (i & 1 != local & 1 && f.ward.concealed()) {
                continue;
            }
            let a = &f.roster.a;
            let mut p = above(ui, f.position, a.z + 100. * a.scale);
            if !visible(ui, p) {
                continue;
            }
            let cc = contacts::control(&players, i, true);
            if styled {
                p[1] -= 10.;
            }
            if styled || N > 2 || cc.stun > 0. {
                p = bar_position(ui.size, p, small, &occupied);
            }
            occupied[i] = Some(p);
            let tone = colour(i, local);
            let w = if styled {
                54.
            } else if small {
                38.
            } else {
                58.
            };
            let level = self.progress[i].level().to_string();
            let bar_left = if styled {
                let badge_width = (r::measure(&level, 7., false) + 5.).max(13.);
                // Centre the badge and bar together over their fighter.
                let left = (p[0] + (badge_width - w) * 0.5).round();
                let top = p[1].round();
                let foe = i & 1 != local & 1;
                crown::bar(
                    ui,
                    [left, top, w, 5.],
                    a.hp / a.max_hp(),
                    foe,
                    false,
                    a.hurt > 0.05,
                );
                let lx = left - badge_width - 1.;
                let c = if i == local { r::GOLD } else { tone };
                r::plate(ui, lx - 1., top - 5., badge_width + 2., 15., r::DARK);
                r::plate(ui, lx, top - 4., badge_width, 13., r::INK);
                r::frame(ui, lx, top - 4., badge_width, 13., c);
                r::body(ui, lx + badge_width * 0.5, top + 2., 7., c, &level, 0);
                left
            } else {
                pip(ui, p, w, 4., a.hp / a.max_hp(), tone);
                let badge_width = (width(&level, 1.) + 5.).max(12.);
                let lx = p[0] - w * 0.5 - 2. - badge_width;
                ui.rect(lx, p[1] - 4., badge_width, 12., INK);
                ui.frame(lx, p[1] - 4., badge_width, 12., tone);
                align(ui, lx + badge_width * 0.5, p[1] - 2., PAPER, &level);
                p[0] - w * 0.5
            };
            let at_base = a.hp < a.max_hp() && dist(f.position, base(i & 1)) <= HEAL_ZONE;
            if self.regen[i] > 0 || self.fountain_hot[i] > 0 || at_base {
                let x = bar_left + w + 7.;
                fountains::cross(ui, [x, p[1] + 2.], 3., [109, 250, 156, 255]);
            }
            if a.total_shield() > 0. {
                ui.rect(
                    bar_left,
                    p[1] - 2.,
                    w * f.roster.shield_fraction(),
                    2.,
                    [197, 162, 251, 255],
                );
            }
            if styled && i == local {
                r::diamond(ui, p[0], p[1] + 8., 3., r::DARK);
                r::diamond(ui, p[0], p[1] + 8., 2., r::GOLD);
            } else if i == local {
                for j in 0..4 {
                    let j = j as f32;
                    ui.rect(p[0] - 4. + j, p[1] + 7. + j, 9. - 2. * j, 1., tone);
                }
            }
            let name = if self.safe[i] > 0 {
                "SAFE"
            } else if cc.freeze > 0. {
                "FROZEN"
            } else if cc.stun > 0. {
                "STUNNED"
            } else if cc.net > 0. {
                "ROOTED"
            } else if i != local {
                a.hero.name()
            } else {
                ""
            };
            if !name.is_empty() {
                let tag;
                // Compact lanes reserve 56 px per bar. Omit the player
                // number only when the full status would exceed that width.
                let crowded = small && width(name, 1.) + width("P1 ", 1.) + 8. > 56.;
                let name = if N > 2 && i != local && !(crowded && cc.held()) {
                    tag = if small && !cc.held() && self.safe[i] == 0 {
                        format!("P{}", ids[i] + 1)
                    } else {
                        format!("P{} {name}", ids[i] + 1)
                    };
                    &tag
                } else {
                    name
                };
                if styled {
                    let span = r::measure(name, 7., false) + 7.;
                    r::plate(ui, p[0] - span * 0.5, p[1] - 16., span, 11., INK);
                    r::body(
                        ui,
                        p[0],
                        p[1] - 10.,
                        7.,
                        if cc.held() { r::GOLD } else { tone },
                        name,
                        0,
                    );
                    continue;
                }
                let span = width(name, 1.) + 7.;
                ui.rect(p[0] - span / 2., p[1] - 14., span, 12., INK);
                align(
                    ui,
                    p[0],
                    p[1] - 11.,
                    if cc.held() { YELLOW } else { tone },
                    name,
                );
            }
        }
        self.fountain_bars(ui, local, sight, &occupied);
    }

    fn feedback(
        &self,
        ui: &mut Ui,
        players: [&Field; N],
        local: usize,
        labels: [ImpactLabel; N],
        frame: u32,
        small: bool,
    ) {
        let [w, h] = ui.size;
        let x = (w / 2.).round();
        let mut signs = Vec::new();
        for e in self.events.iter().rev() {
            if self.time - e.frame >= 30
                || e.team != local
                || !matches!(
                    e.kind,
                    EventKind::Impact(_, _) | EventKind::Guard | EventKind::Parry
                )
            {
                continue;
            }
            if signs.len() >= 7 {
                break;
            }
            let age = (self.time - e.frame) as f32;
            let p = above(ui, e.p, 75. + age * 1.6);
            if !visible(ui, p) || signs.iter().any(|q| dist(*q, p) < 22.) {
                continue;
            }
            signs.push(p);
            let msg = if e.kind == EventKind::Parry {
                "BLOCK".to_string()
            } else if e.kind == EventKind::Guard {
                "LOCK".to_string()
            } else {
                format!("{}", e.amount.ceil() as u32)
            };
            let color = if e.kind == EventKind::Guard {
                TEXT
            } else if e.amount > 32. {
                YELLOW
            } else {
                PAPER
            };
            if crown::wide(ui) {
                crown::impact(
                    ui,
                    p[0] + 12.,
                    p[1],
                    if e.amount > 32. { 10. } else { 8. },
                    color,
                    &msg,
                );
            } else {
                align(ui, p[0] + 12., p[1] + 1., DARK, &msg);
                align(ui, p[0] + 12., p[1], color, &msg);
            }
        }
        for (i, f) in players.iter().enumerate() {
            let hit = labels[i];
            let age = frame.saturating_sub(hit.at);
            if age >= 31
                || hit.at == 0
                || self.down(i)
                || (i & 1 != local & 1 && f.ward.concealed())
            {
                continue;
            }
            let mut p = above(ui, f.position, f.roster.a.z + 103. * f.roster.a.scale);
            if !visible(ui, p) {
                continue;
            }
            p[1] -= 27. + age as f32 * 0.49;
            let value = if !hit.hint.is_empty() {
                hit.hint.to_owned()
            } else if hit.hp > 0. {
                format!("-{:.0}", hit.hp.ceil())
            } else {
                "BLOCK".to_string()
            };
            let c = if i == local { RED } else { PAPER };
            if crown::wide(ui) {
                crown::impact(
                    ui,
                    p[0],
                    p[1] - 13.,
                    if value.len() > 5 { 9. } else { 13. },
                    c,
                    &value,
                );
            } else {
                align(ui, p[0], p[1] + 1., DARK, &value);
                align(ui, p[0], p[1], c, &value);
            }
        }
        let danger = self
            .posts
            .iter()
            .any(|p| p.alive() && p.targets_hero(local));
        let msg = if self.down(local) {
            self.respawn_timer(ui, local);
            None
        } else if self.posts[core_id(local & 1)].under_attack(self.time) {
            Some(("YOUR CORE IS UNDER ATTACK".to_owned(), RED))
        } else if danger {
            let from_core = self.posts[core_id(1 - (local & 1))].targets_hero(local);
            Some((
                if from_core {
                    "CORE TARGETING YOU"
                } else {
                    "TOWER TARGETING YOU"
                }
                .to_owned(),
                RED,
            ))
        } else if self.backdoor[local] > 0 {
            Some(("BREAK THE PREVIOUS TOWER".to_owned(), YELLOW))
        } else if let Some(hint) = self.fountain_hint(players, local) {
            Some(hint)
        } else if let Some((_, team, index)) = self.notice.filter(|(t, _, _)| self.time - t < 152) {
            let tone = colour(1 - team, local);
            if self.first_breach(team, index) {
                let text = if team == local & 1 {
                    "YOUR CORE IS EXPOSED"
                } else {
                    "ENEMY CORE EXPOSED"
                };
                Some((text.to_owned(), tone))
            } else {
                let what = if index == CORE {
                    "CORE"
                } else if index >= BASTION {
                    POST_NAMES[index]
                } else if index < 3 {
                    "NORTH TOWER"
                } else {
                    "SOUTH TOWER"
                };
                Some((
                    format!(
                        "{} {what} DOWN",
                        if team == local & 1 { "ALLY" } else { "ENEMY" }
                    ),
                    tone,
                ))
            }
        } else if let Some((e, id)) = self.events.iter().rev().find_map(|e| match e.kind {
            EventKind::Capture(id) => Some((e, id)),
            _ => None,
        }) {
            let lane = if e.p[1] < HOME[1] { "NORTH" } else { "SOUTH" };
            let camp = CampKind::of(id).name();
            let ally = (e.team ^ local) & 1 == 0;
            let name = if ally { "ALLIES" } else { "ENEMIES" };
            Some((
                format!("{name} CLAIMED {lane} {camp}"),
                colour(e.team, local),
            ))
        } else if self.regen[local] > globes::REGEN - 74 {
            Some(("GLOBE  /  HEALING".to_owned(), [125, 248, 161, 255]))
        } else if let Some(rival) = (0..N).find(|&j| j & 1 != local & 1 && self.down(j)) {
            Some((
                format!("RIVAL DOWN  /  {}S", self.respawn[rival].div_ceil(60)),
                TEAL,
            ))
        } else if self.time > FIRST_WAVE && self.time - self.last_wave < 92 {
            if self.wave.is_multiple_of(3) {
                Some((format!("WAVE {}   /   CAPTAINS", self.wave), YELLOW))
            } else {
                Some((format!("WAVE {} DEPLOYED", self.wave), TEAL))
            }
        } else {
            None
        };
        if let Some((message, c)) = msg.as_ref().filter(|_| crown::wide(ui)) {
            let bw = r::measure(message, 7., false) + 14.;
            r::plate(ui, x - bw / 2., 46., bw, 14., r::INK);
            r::body(ui, x, 53., 7., *c, message, 0);
        } else if let Some((message, c)) = msg {
            let bw = width(&message, 1.) + 18.;
            let y = if w < 429. {
                h - 92.
            } else if small {
                37.
            } else {
                64.
            };
            ui.rect(x - bw / 2., y, bw, 15., INK);
            align(ui, x, y + 4., c, &message);
        }
        if !crown::wide(ui) && w > 610. {
            if w > 705. {
                ui.label(w - 132., h - 20., 1., PAPER, "U  MAP");
            }
            ui.label(w - 78., h - 20., 1., TEXT, "F9  LEAVE");
        }
    }
    fn respawn_timer(&self, ui: &mut Ui, local: usize) {
        let ticks = self.respawn[local];
        let [w, h] = ui.size;
        let mid = (w * 0.5).round();
        let top = h - if h < 295. || w < 490. { 96. } else { 118. };
        let x = mid - 84.;
        ui.rect(x, top, 168., 34., INK);
        ui.frame(x, top, 168., 34., LINE);
        ui.text(x + 9., top + 6., 1., PAPER, "RESPAWN IN");
        ui.text(x + 9., top + 17., 1., TEXT, "ESC  SWITCH HERO");
        let time = format!("{}S", ticks.div_ceil(60));
        ui.text(x + 158. - width(&time, 2.), top + 8., 2., YELLOW, &time);
        ui.rect(
            x + 1.,
            top + 30.,
            (166. * ticks as f32 / self.respawn_total[local] as f32)
                .round()
                .max(1.),
            3.,
            TEAL,
        );
    }

    pub(in crate::roster::duel) fn hud(
        &self,
        ui: &mut Ui,
        view: TeamView<'_, N>,
        frame: u32,
        labels: [ImpactLabel; N],
        net: &str,
    ) {
        let TeamView { players, local, .. } = view;
        let small = ui.size[0] < 526. || ui.size[1] < 304.;
        let sight = Vision::new(self, players, local);
        self.world_bars(ui, view, small, &sight);
        self.feedback(ui, players, local, labels, frame, small);
        self.minimap(ui, players, local, small, &sight);
        self.scoreboard(ui, local, small, net);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn respawn_bar_tracks_the_local_clock_on_compact_and_large_screens() {
        let mut map = Siege::default();
        let mut ui = Ui::default();
        for size in [[320., 180.], [480., 270.], [800., 450.]] {
            for total in [BASE_RESPAWN, 22 * 60, 52 * 60] {
                map.respawn_total[1] = total;
                for (ticks, pixels) in [(total, 166.), (total / 2, 83.), (1, 1.)] {
                    ui.clear(size);
                    map.respawn[1] = ticks;
                    map.respawn_timer(&mut ui, 1);
                    let bar = ui.quads.last().unwrap().rect;
                    assert_eq!(bar[2], pixels);
                    assert!(ui.quads.iter().all(|q| {
                        let [x, y, w, h] = q.rect;
                        x >= 0. && y >= 0. && x + w <= size[0] && y + h <= size[1]
                    }));
                }
            }
        }
    }

    #[test]
    fn target_health_tracks_only_live_enemies_and_respects_mirage() {
        use crate::tests::art;
        for local in 0..2 {
            let enemy = 1 - local;
            let (mut d, mut boards) = Duel::new(art(), [Kumbaba; 2]).unwrap();
            d.set_siege();
            d.siege
                .as_mut()
                .unwrap()
                .progress
                .fill(Progress::complete());
            d.phase = Phase::Live(LIMIT);
            d.stage([at(-170., -ROAD), at(170., -ROAD)]);
            let players = d.players.each_ref().map(Box::as_ref);
            let m = d.siege.as_mut().unwrap();
            let sight = Vision::new(m, players, local);
            m.selected[local] = Some(Target::Hero(enemy));
            assert_eq!(
                m.inspection(players, local, &sight),
                Some(("KUMBABA", 250., 250.))
            );
            m.selected[local] = Some(Target::Post(post_id(local, 0, 1)));
            assert_eq!(m.inspection(players, local, &sight), None);
            m.selected[local] = Some(Target::Post(post_id(enemy, 1, 1)));
            assert_eq!(
                m.inspection(players, local, &sight),
                Some(("S TOWER 2", TOWER_HP[1], TOWER_HP[1]))
            );
            m.spawn(0);
            let id = enemy * TROOPS + 3;
            m.selected[local] = Some(Target::Unit(id));
            assert_eq!(m.inspection(players, local, &sight), None);
            m.units[id].p = at(0., -ROAD);
            assert_eq!(
                m.inspection(players, local, &sight),
                Some(("ARCHER", 46., 46.))
            );
            m.units[id].hurt(15.);
            assert_eq!(
                m.inspection(players, local, &sight),
                Some(("ARCHER", 31., 46.))
            );
            m.units[id].hurt(35.);
            assert_eq!(m.inspection(players, local, &sight), None);
            // Even a stale pointer from an earlier visible frame cannot
            // expose the health of the real actor under a decoy.
            for tick in 0..38 {
                let mut inputs = [Command::default(); 2];
                if tick == 0 {
                    inputs[enemy].buttons = 1 << E;
                }
                d.step(&mut boards, art(), inputs);
            }
            assert!(d.players[enemy].ward.concealed());
            let m = d.siege.as_mut().unwrap();
            m.selected[local] = Some(Target::Hero(enemy));
            let players = d.players.each_ref().map(Box::as_ref);
            let sight = Vision::new(m, players, local);
            assert!(!sight.heroes[enemy]);
            assert_eq!(m.inspection(players, local, &sight), None);
        }
    }

    #[test]
    fn portraits_can_share_a_tower_without_covering_its_health_or_each_other() {
        for (w, h, r) in [(742., 313., 12.), (481., 199., 8.), (296., 124., 6.)] {
            let bounds = [0., 0., w, h];
            let t = [(w * 0.32_f32).round(), (h * 0.20_f32).round()];
            let p = [t[0], t[1] - 12.];
            let posts = [(t, false)];
            let a = portrait_pos(bounds, r, p, -1., &[], &posts);
            let b = portrait_pos(bounds, r, p, 1., &[a], &posts);
            assert!((a[0] - b[0]).abs() >= r * 2. + 4. || (a[1] - b[1]).abs() >= r * 2. + 4.);
            for q in [a, b] {
                assert!(q[0] >= r && q[0] <= w - r && q[1] >= r && q[1] <= h - r);
                assert!((q[0] - t[0]).abs() >= r + 9. || (q[1] - t[1]).abs() >= r + 16.);
            }
        }
    }
}
