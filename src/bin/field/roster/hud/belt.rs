//! Combat belt for the wide HUD. Compact layouts retain their original glyphs.
use super::*;
use crate::realm as r;

pub(super) const PITCH: f32 = 40.5;
pub(super) const WIDTH: f32 = 37.;
pub(super) const HEIGHT: f32 = 47.;
pub(super) const PLUS_RADIUS: f32 = 11.;
pub(super) const PLUS_OFFSET: f32 = 15.;
const ICON_SIZE: f32 = WIDTH - 4.;
const KEY_HEIGHT: f32 = 12.;

pub(super) fn base(ui: &mut Ui, siege: bool, duel: bool, bar: BarLayout) {
    let [w, h] = ui.size;
    ui.fade([0., h - 61., w, 61.], r::DARK, 0., 0.53, true);
    let at = bar.row + (HEIGHT * 0.67).round();
    let left = bar.x0 - 8.;
    let right = bar.x0 + bar.span * bar.slots.len() as f32 + 8.;
    let len = (left - 152.).clamp(0., 43.);
    let clear = [201, 147, 75, 0];
    let amber = [230, 176, 102, 255];
    if len >= 8. {
        r::fade(ui, left - len, at, len, 1., clear, amber);
        r::fade(ui, right, at, len, 1., amber, clear);
        r::diamond(ui, left, at, 3., r::GOLD);
        r::diamond(ui, right, at, 3., r::GOLD);
    }

    let cy = h - 21.;
    let hint = |ui: &mut Ui, x: f32, key: &str, action: &str| {
        let kw = r::measure(key, 7., false) + 8.;
        r::key(ui, x, cy, kw, key, r::PAPER);
        r::body(ui, x + kw + 6., cy, 7., r::BLUE, action, -1);
    };
    hint(ui, 12., "ESC", "MENU");
    if duel && !cfg!(target_arch = "wasm32") {
        hint(ui, 80., "TAB", "SCORES");
    }
    if duel {
        hint(ui, if siege { w - 140. } else { w - 78. }, "F", "CAMERA");
        if siege {
            hint(ui, w - 56., "U", "MAP");
        }
    } else {
        hint(ui, w - 94., "BKSP", "RESET");
    }
}

pub(super) fn practice(ui: &mut Ui, arena: bool, spar: bool, masonry: usize) {
    let x = ui.size[0] - 166.;
    let h = if arena { 64. } else { 46. };
    r::plate(ui, x - 2., 10., 156., h + 4., r::DARK);
    r::plate(ui, x, 12., 152., h, [11, 14, 34, 237]);
    r::frame(ui, x, 12., 152., h, r::SLATE);
    r::key(
        ui,
        x + 7.,
        25.,
        21.,
        if arena { "F9" } else { "H" },
        r::PAPER,
    );
    r::body(
        ui,
        x + 34.,
        25.,
        8.,
        r::BLUE,
        if arena { "MENU" } else { "NEXT" },
        -1,
    );
    r::key(ui, x + 78., 25., 16., "0", r::PAPER);
    r::body(ui, x + 100., 25., 8., r::BLUE, "HEROES", -1);
    ui.rect(x + 8., 35., 136., 1., [47, 59, 86, 255]);
    r::key(ui, x + 8., 46., 16., "Y", r::PAPER);
    r::body(ui, x + 31., 46., 8., r::PAPER, "SPARRING", -1);
    r::body(
        ui,
        x + 143.,
        46.,
        8.,
        if spar { r::SEA } else { r::GREY },
        if spar { "ON" } else { "OFF" },
        1,
    );
    if arena {
        r::key(ui, x + 8., 64., 16., "U", r::PAPER);
        r::body(ui, x + 31., 64., 8., r::PAPER, "COVER", -1);
        let text = if masonry == 0 {
            "OFF"
        } else if masonry == cover::FULL as usize {
            "ON"
        } else {
            "REPAIR"
        };
        r::body(
            ui,
            x + 143.,
            64.,
            8.,
            if masonry == 0 { r::GREY } else { r::GOLD },
            text,
            1,
        );
    }
}

pub(super) struct Tile {
    pub slot: usize,
    pub active: bool,
    pub locked: bool,
    pub can_learn: bool,
    pub rank_locked: bool,
    pub cold: bool,
    pub timer: Option<String>,
    pub badge: Option<String>,
    pub fill: f32,
    pub refills: Option<[f32; 2]>,
    pub warning: bool,
    pub tint: Colour,
}
impl Tile {
    pub fn draw(self, ui: &mut Ui, hero: Hero, cx: f32, y: f32, over_plus: bool) {
        let x = cx - (WIDTH * 0.5).floor();
        let base = y + HEIGHT - KEY_HEIGHT;
        let ultimate = self.slot == R;
        let edge = if self.warning {
            r::CORAL
        } else if self.active || ultimate && !self.rank_locked {
            r::GOLD
        } else if self.locked || self.cold {
            r::SLATE
        } else {
            [118, 136, 168, 255]
        };
        r::plate(ui, x - 1., y - 1., WIDTH + 2., HEIGHT + 3., r::DARK);
        r::plate(ui, x, y, WIDTH, HEIGHT, r::INK);
        r::ability(ui, hero as usize, self.slot, x + 2., y + 2., ICON_SIZE);
        if self.locked || self.cold {
            let shade = if self.can_learn && ultimate {
                [55, 21, 11, 125]
            } else if self.can_learn {
                [5, 9, 27, 153]
            } else {
                [6, 9, 36, 191]
            };
            ui.rect(x + 2., y + 2., ICON_SIZE, ICON_SIZE, shade);
        }
        if let Some(text) = &self.timer {
            let size = (ICON_SIZE / r::measure(text, 10., false) * 10.)
                .floor()
                .min(14.);
            let ty = y + if self.badge.is_some() { 21. } else { 18. };
            r::body(ui, cx, ty, size, self.tint, text, 0);
        }

        ui.rect(x + 1., base - 1., WIDTH - 2., KEY_HEIGHT, r::INK);
        r::frame(ui, x, y, WIDTH, HEIGHT, edge);
        if ultimate && !self.locked {
            r::gem(ui, cx, y, 4., r::GOLD);
        }
        ui.rect(x + 2., base - 1., ICON_SIZE, 1., edge);
        if let Some(fills) = self.refills {
            let segment = ((ICON_SIZE - 2.) * 0.5).floor();
            for (j, fill) in fills.into_iter().enumerate() {
                let left = x + 2. + j as f32 * (ICON_SIZE - segment);
                ui.rect(left, base - 3., segment, 2., r::SLATE);
                ui.rect(
                    left,
                    base - 3.,
                    (segment * fill).round(),
                    2.,
                    if fill < 1. { r::BLUE } else { r::GOLD },
                );
            }
        } else if !self.locked && (self.cold || self.fill < 1.) {
            ui.rect(
                x + 2.,
                base - 1.,
                (ICON_SIZE * self.fill).round(),
                2.,
                if self.cold { r::BLUE } else { r::GOLD },
            );
        }

        if let Some(text) = self.badge.as_deref().or(self.rank_locked.then_some("L4")) {
            let ww = (r::measure(text, 7., false) + 6.).max(12.);
            let left = x + WIDTH - ww;
            r::plate(ui, left - 1., y - 2., ww + 2., 14., r::DARK);
            r::plate(
                ui,
                left,
                y - 1.,
                ww,
                12.,
                if self.rank_locked { r::SLATE } else { r::GOLD },
            );
            r::body(
                ui,
                left + ww * 0.5,
                y + 5.,
                7.,
                if self.rank_locked { r::PAPER } else { r::INK },
                text,
                0,
            );
        } else if self.locked && !self.can_learn {
            let at = x + WIDTH - 11.;
            r::plate(ui, at - 2., y, 12., 13., r::INK);
            ui.frame(at + 1., y + 2., 6., 6., r::GREY);
            ui.rect(at, y + 6., 8., 5., r::GREY);
            ui.rect(at + 3., y + 7., 2., 3., r::INK);
        }
        let color = if self.active {
            ui.rect(x + 2., base + 1., ICON_SIZE, KEY_HEIGHT - 2., r::GOLD);
            r::gem(ui, cx, y + HEIGHT, 3., r::GOLD);
            r::INK
        } else if self.cold {
            r::BLUE
        } else {
            r::PAPER
        };
        r::body(
            ui,
            cx,
            base + KEY_HEIGHT * 0.5,
            7.,
            color,
            KEYS[self.slot],
            0,
        );

        if self.can_learn {
            let at = y - PLUS_OFFSET;
            let hot = over_plus || ultimate;
            r::diamond(ui, cx, at, PLUS_RADIUS, r::DARK);
            r::diamond(ui, cx, at, PLUS_RADIUS - 2., r::GOLD);
            if !hot {
                r::diamond(ui, cx, at, PLUS_RADIUS - 3., [36, 22, 37, 255]);
            }
            let c = if hot { r::INK } else { r::GOLD };
            ui.rect(cx - 4., at - 1., 8., 2., c);
            ui.rect(cx - 1., at - 4., 2., 9., c);
        }
    }
}

pub(super) fn level(
    ui: &mut Ui,
    p: Progress,
    now: u32,
    bar: BarLayout,
    hover: Option<usize>,
) -> f32 {
    let points = p.points();
    let has_points = points > 0 && bar.slots.iter().any(|&i| p.available(i));
    let up = p.leveled.is_some_and(|at| now.saturating_sub(at) < 100);
    let at = bar.row - if has_points { 32. } else { 6. };
    if hover.is_some() || !has_points && !up {
        return at;
    }
    let x = (ui.size[0] * 0.5).round();
    let top = at - 26.;
    let clear = [7, 9, 32, 0];
    let deep = [7, 9, 26, 234];
    let mid = [9, 11, 27, 249];
    r::fade(ui, x - 105., top, 53., 26., clear, deep);
    r::fade(ui, x - 52., top, 52., 26., deep, mid);
    r::fade(ui, x, top, 52., 26., mid, deep);
    r::fade(ui, x + 52., top, 53., 26., deep, clear);
    let level = format!("LEVEL {}", p.level());
    let note = if has_points {
        format!("+{points} SKILL{}", if points == 1 { "" } else { "S" })
    } else {
        format!("+{}% POWER", p.bonus().percent())
    };
    let fs = (8. * 82. / r::measure(&note, 8., false)).min(8.);
    r::title(ui, x - 6., at - 13., 10., r::PAPER, &level, 1);
    r::gem(ui, x + 3., at - 13., 4., r::GOLD);
    r::body(ui, x + 12., at - 13., fs, r::GOLD, &note, -1);
    let dim = [192, 137, 72, 0];
    let warm = [192, 137, 72, 255];
    r::fade(ui, x - 93., at - 1., 93., 1., dim, warm);
    r::fade(ui, x, at - 1., 93., 1., warm, dim);
    top
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn balanced_slots_match_drawn_cells_and_exclude_gutters() {
        for hero in HEROES {
            let bar = BarLayout::new(hero, [800., 450.]);
            assert_eq!(bar.x0, 238.);
            assert_eq!(bar.span * bar.slots.len() as f32, 324.);
            assert_eq!((bar.row, bar.h0), (394., 47.));
            for (i, cx) in [258., 299., 339., 380., 420., 461., 501., 542.]
                .into_iter()
                .enumerate()
            {
                let slot = bar.slots[i];
                assert_eq!(bar.center(i), cx);
                assert_eq!(bar.slot([cx - 18., 394.]), Some(slot));
                assert_eq!(bar.slot([cx + 18., 440.]), Some(slot));
                assert_eq!(bar.slot([cx - 19., 400.]), None);
                assert_eq!(bar.slot([cx + 19., 400.]), None);
                assert_eq!(bar.slot([cx, 393.]), None);
                assert_eq!(bar.slot([cx, 441.]), None);
            }
        }
        let laptop = BarLayout::new(Varek, [640., 360.]);
        assert_eq!((laptop.x0, laptop.row), (158., 304.));
        assert_eq!(laptop.slot([178., 321.]), Some(L));
        assert_eq!(laptop.slot([462., 321.]), Some(JUMP));
        let compact = BarLayout::new(Varek, [638., 360.]);
        assert_eq!(compact.h0, 47.);
        assert_eq!(
            compact.upgrade([compact.center(Q), compact.row - 15.], Progress::default()),
            None
        );
    }

    #[test]
    fn only_learnable_diamonds_accept_clicks() {
        let bar = BarLayout::new(Varek, [800., 450.]);
        let mut p = Progress::default();
        for (i, &slot) in bar.slots.iter().enumerate() {
            let point = [bar.center(i), 379.];
            assert_eq!(bar.slot(point), None);
            assert_eq!(bar.upgrade(point, p), p.available(slot).then_some(slot));
        }
        assert_eq!(bar.upgrade([380., 379.], p), Some(Q));
        assert_eq!(bar.upgrade([380., 369.], p), Some(Q));
        assert_eq!(bar.upgrade([380., 368.], p), None);
        assert_eq!(bar.upgrade([389., 370.], p), None);
        assert_eq!(bar.upgrade([461., 379.], p), None);
        assert!(p.learn(Q));
        assert_eq!(bar.upgrade([380., 379.], p), None);
        assert_eq!(bar.slot([380., 403.]), Some(Q));
        p.xp = 380;
        assert_eq!(bar.upgrade([461., 379.], p), Some(R));
    }

    #[test]
    fn level_banner_clears_the_purchase_row_and_yields_to_the_card() {
        let bar = BarLayout::new(Varek, [800., 450.]);
        let mut ui = Ui::default();
        ui.clear([800., 450.]);
        let mut p = Progress::default();
        p.xp = 380;
        assert_eq!(level(&mut ui, p, 0, bar, None), 336.);
        assert!(!ui.quads.is_empty());
        assert!(ui.quads.iter().all(|q| q.rect[1] + q.rect[3] < 369.));
        ui.clear([800., 450.]);
        assert_eq!(level(&mut ui, p, 0, bar, Some(C)), 362.);
        assert!(ui.quads.is_empty());
        p.xp = 1520;
        for &slot in &bar.slots[1..] {
            assert!(p.learn(slot));
        }
        assert_eq!(level(&mut ui, p, 0, bar, Some(C)), 388.);
    }
}
