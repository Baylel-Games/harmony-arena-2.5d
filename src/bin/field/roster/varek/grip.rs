//! Hunter's Pursuit shares the 60 Hz clip clock with the lash.
use super::*;

impl Hunter {
    pub(super) fn charges(&self) -> usize {
        self.refills.iter().filter(|&&t| t <= 0.).count()
    }

    pub(super) fn begin_pursuit(&mut self, a: &mut Arena) {
        let axis = a.steer();
        let i = self.refills.iter().position(|&t| t <= 0.).unwrap();
        // Both clocks count down, but the second deadline stays one refill
        // after the first. Spending a charge cannot restart the first.
        let other = self.refills[1 - i];
        self.refills[i] = other + a.value(SHIFT);
        if a.special(SHIFT) {
            self.knot = 2. + 17. / 60.;
        }
        a.start(SHIFT, other.max(0.20), "HUNTER'S PURSUIT");
        a.total[SHIFT] = a.value(SHIFT);

        // A pre-contact swing resumes once, with its remaining startup.
        // After contact the combo index already carries the next swing.
        self.paused = self.cast.filter(|c| c.f < Self::lash_contact(c.kind));
        self.cast = Some(Cast {
            kind: Pursuit,
            f: 0.,
            start: a.p,
            axis,
            goal: a.reach(a.p, axis, PURSUIT_REACH, RADIUS),
            hit: false,
            target: None,
            regrip: false,
            flight: Default::default(),
        });
        a.vel = O;
    }

    pub(super) fn advance_pursuit(&self, a: &mut Arena, c: &mut Cast) -> f32 {
        if c.f <= 17. {
            if self.paused.is_some() {
                a.cd[L] = (a.cd[L] + STEP).min(a.total[L]);
            }
            if c.f > 6. {
                // Step through an enemy's body, never through terrain. The
                // opponent remains targetable and Varek can still be hit.
                a.crossing = c.f < 17.;
                let step = pursuit_phase(c.f) - pursuit_phase(c.f - DF);
                a.move_by(mul(sub(c.goal, c.start), step));
                if c.f == 17. {
                    c.goal = a.p;
                }
            }
        }
        26.
    }
}
