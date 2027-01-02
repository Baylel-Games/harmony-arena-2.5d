//! Boran's storm duration and accelerated recharge timers.
use super::*;

#[derive(Default)]
pub(super) struct Timers {
    pub storm: f32,
    pub storm_fill: f32,
    pub can_vault: bool,
}

impl Timers {
    pub(super) fn read(roster: &Roster) -> Self {
        // A KO keeps the form for its animation. Dead players recharge at normal speed.
        if roster.hero() == Boran && roster.a.hp > 0. {
            let kit = &roster.boran;
            let storm = kit.storm_left();
            return Self {
                storm,
                storm_fill: sat(storm / boran_kit::STORM_DURATION),
                can_vault: kit.brace_ready() && roster.a.ready(JUMP) && !roster.a.basic_jump_only,
            };
        }
        Self::default()
    }

    // The game clock stores normal-speed recharge. Only the part of
    // the cooldown that overlaps the remaining storm is accelerated.
    pub(super) fn seconds(&self, slot: usize, left: f32) -> f32 {
        if matches!(slot, C | E) {
            let rate = boran_kit::STORM_RECHARGE as f32;
            left - self.storm.min(left / rate) * (rate - 1.)
        } else {
            left
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn storm_displays_real_seconds_only_for_accelerated_slots() {
        let timers = Timers {
            storm: 2.,
            ..Timers::default()
        };
        for slot in [C, E] {
            assert_eq!(timers.seconds(slot, 3.), 1.5);
            assert_eq!(timers.seconds(slot, 4.), 2.);
            assert_eq!(timers.seconds(slot, 7.), 5.);
            assert_eq!(Timers::default().seconds(slot, 7.), 7.);
        }
        for slot in [L, B, Q, R, SHIFT, JUMP] {
            assert_eq!(timers.seconds(slot, 6.), 6.);
        }
    }
}
