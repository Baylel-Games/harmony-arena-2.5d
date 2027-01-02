//! Wrath of the Storm: a single, non-recursive jump per fist. Schedule
//! only after the arena accepts the primary hit, then resolve the arc
//! through the normal defenses on the following physics step.
use super::*;

const REACH: f32 = 200.;
pub(in crate::roster) const DAMAGE: f32 = 6.;

#[derive(Clone, Default)]
pub(super) struct Lightning {
    first: Option<usize>,
    pending: Option<usize>,
    pub(super) arc: Option<(Point, Point, f32)>,
}

impl Lightning {
    pub(super) fn prime(&mut self, i: usize, dueling: bool) {
        self.first = Some(i);
        if !dueling {
            self.confirm(i);
        }
    }

    pub(super) fn confirm(&mut self, i: usize) {
        if self.first == Some(i) {
            self.pending = self.first.take();
        }
    }

    pub(super) fn tick(&mut self, a: &mut Arena) {
        self.first = None;
        if let Some((_, _, age)) = &mut self.arc {
            *age += STEP;
            if *age >= 0.18 {
                self.arc = None;
            }
        }
        let Some(i) = self.pending.take() else { return };
        if !a.hero_target(i) {
            return;
        }
        let start = a.foes[i].body(41.);
        let from = xy(start);
        let target = a
            .foes
            .iter()
            .enumerate()
            .filter(|(j, t)| {
                *j != i
                    && a.hero_target(*j)
                    && !t.structure
                    && !t.lane_unit
                    && !t.hidden
                    && dist(from, t.p) <= REACH
                    && a.clear(from, t.p)
            })
            .min_by(|(_, x), (_, y)| dist(from, x.p).total_cmp(&dist(from, y.p)))
            .map(|(j, t)| (j, t.body(38.)));
        if let Some((j, end)) = target {
            a.strike(
                j,
                DAMAGE,
                LILAC,
                Strike::touch(towards(from, xy(end))).from(from),
            );
            a.fx.glow(start, LILAC, 0.65);
            a.fx.flash(end, 13., LILAC);
            self.arc = Some((start, end, 0.));
        }
    }
}
