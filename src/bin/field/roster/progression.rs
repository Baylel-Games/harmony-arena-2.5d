//! Personal Twin Gates progression. Only XP and a set of learned slots
//! are authoritative. Banking points cannot lose a level or mint new points.
use super::*;

pub(super) const THRESHOLDS: [u32; 7] = [0, 90, 215, 380, 590, 860, 1190];
pub(super) const MAX_LEVEL: usize = THRESHOLDS.len();
pub(super) const ULT_LEVEL: usize = 4;
pub(super) const MINION_XP: u32 = 12;
pub(super) const NEARBY_MINION_XP: u32 = 8;
pub(super) const HERO_XP: u32 = 75;
pub(super) const TOWER_XP: u32 = 90;
pub(super) const GUARD_XP: u32 = 25;
pub(super) const ELDER_XP: u32 = 40;

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub(super) struct Progress {
    pub xp: u32,
    pub learned: u8,
    pub recent: Option<(u32, u32)>,
    pub leveled: Option<u32>,
}
impl Hero {
    // One source of truth for the HUD, sound previews, bots and purchases.
    // The first jump is always free. JUMP buys the airborne technique.
    pub(super) fn slots(self) -> &'static [usize] {
        match self {
            Kumbaba => &[L, B, C, Q, E, R, SHIFT, JUMP, 8],
            _ => &[L, B, C, Q, E, R, SHIFT, JUMP],
        }
    }
    pub(super) fn supports_slot(self, slot: usize) -> bool {
        self.slots().contains(&slot)
    }
}

impl Progress {
    pub fn level(self) -> usize {
        THRESHOLDS.partition_point(|&at| self.xp >= at)
    }
    pub fn points(self) -> usize {
        self.level() - self.learned.count_ones() as usize
    }
    pub fn has(self, key: usize) -> bool {
        // Glass Cataclysm is Kumbaba's bonus cast on Tab. It comes with
        // Sand Flurry and never costs an extra point.
        let slot = if key == 8 { R } else { key };
        slot == L || (slot <= JUMP && self.learned & (1 << slot) != 0)
    }
    pub fn available(self, slot: usize) -> bool {
        (B..=JUMP).contains(&slot)
            && !self.has(slot)
            && self.points() > 0
            && (slot != R || self.level() >= ULT_LEVEL)
    }
    pub fn available_for(self, hero: Hero, slot: usize) -> bool {
        hero.supports_slot(slot) && self.available(slot)
    }
    pub fn learn_for(&mut self, hero: Hero, slot: usize) -> bool {
        hero.supports_slot(slot) && self.learn(slot)
    }
    pub fn learn(&mut self, slot: usize) -> bool {
        if !self.available(slot) {
            return false;
        }
        self.learned |= 1 << slot;
        true
    }
    pub fn gain(&mut self, now: u32, amount: u32) {
        let before = self.level();
        if before == MAX_LEVEL {
            return;
        }
        let next = (self.xp + amount).min(THRESHOLDS[MAX_LEVEL - 1]);
        if amount > 1 {
            let recent = self
                .recent
                .filter(|(t, _)| now.saturating_sub(*t) < 14)
                .map_or(0, |(_, xp)| xp);
            self.recent = Some((now, recent + next - self.xp));
        }
        self.xp = next;
        if self.level() > before {
            self.leveled = Some(now);
        }
    }

    pub fn restrict(self, k: &mut Keys, a: &mut Arena) {
        a.basic_jump_only = !a.hero.supports_slot(JUMP) || !self.has(JUMP);
        self.filter(k, a.z);
    }
    pub fn filter(self, k: &mut Keys, z: f32) {
        k.skills[2] &= self.has(B);
        k.hero.guard_held &= self.has(B);
        k.hero.giant &= self.has(C);
        k.skills[0] &= self.has(Q);
        k.skills[1] &= self.has(E);
        k.secondary &= self.has(R);
        k.hero.harmony &= self.has(R);
        k.hero.dash &= self.has(SHIFT);
        if !self.has(JUMP) {
            k.hero.space_held = false;
            k.hero.jump &= z <= 0.;
        }
    }

    pub fn bot_pick(self, hero: Hero) -> Option<usize> {
        if self.points() == 0 {
            return None;
        }
        let order: &[usize] = match hero {
            WindDancer => &[B, E, Q, R, SHIFT, C, JUMP],
            Kumbaba => &[Q, C, SHIFT, R, JUMP, B, E],
            Scorch => &[Q, E, SHIFT, R, C, B, JUMP],
            Abaraku => &[B, C, Q, R, E, SHIFT, JUMP],
            Colossus => &[C, JUMP, E, R, SHIFT, Q, B],
            Bekonto => &[C, Q, SHIFT, R, B, E, JUMP],
            StarBoy => &[E, C, SHIFT, R, B, Q, JUMP],
            Elder => &[C, B, Q, R, E, SHIFT, JUMP],
            // Sweep a formation before chasing a champion down the lane.
            Saya => &[Q, C, SHIFT, R, B, E, JUMP],
            Varek => &[Q, E, B, R, SHIFT, C, JUMP],
            Ghoul => &[B, Q, E, R, SHIFT, C, JUMP],
            Boran => &[C, Q, B, R, E, SHIFT, JUMP],
        };
        order
            .iter()
            .copied()
            .find(|&slot| self.available_for(hero, slot))
    }

    #[cfg(test)]
    pub fn complete() -> Self {
        Self {
            xp: THRESHOLDS[MAX_LEVEL - 1],
            learned: 0xfe,
            ..Default::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn varek_unlocks_doom_bell_at_four_and_keeps_vault() {
        let mut p = Progress::default();
        for (xp, skill) in THRESHOLDS.into_iter().zip([Q, E, B, R, SHIFT, C, JUMP]) {
            p.xp = xp;
            if p.level() < ULT_LEVEL {
                assert!(!p.learn_for(Varek, R));
                assert_eq!(p.points(), 1);
            }
            assert_eq!(p.bot_pick(Varek), Some(skill));
            assert!(p.learn_for(Varek, skill));
            assert_eq!(p.points(), 0);
        }
        assert!(p.has(JUMP) && p.has(R));
        assert_eq!(p.bot_pick(Varek), None);
        assert!(!Varek.supports_slot(8));
    }

    #[test]
    fn saya_bot_learns_all_seven_skills_in_order() {
        let mut p = Progress::default();
        for (xp, skill) in THRESHOLDS.into_iter().zip([Q, C, SHIFT, R, B, E, JUMP]) {
            p.xp = xp;
            assert_eq!(p.bot_pick(Saya), Some(skill));
            assert!(p.learn(skill));
            assert_eq!(p.bot_pick(Saya), None);
        }
    }

    #[test]
    fn colossus_bot_unlocks_skyfall_and_winter_before_fault_line() {
        let mut p = Progress::default();
        for (xp, skill) in THRESHOLDS.into_iter().zip([C, JUMP, E, R, SHIFT, Q, B]) {
            p.xp = xp;
            assert_eq!(p.bot_pick(Colossus), Some(skill));
            assert!(p.learn(skill));
            assert_eq!(p.bot_pick(Colossus), None);
        }
    }

    #[test]
    fn points_can_be_banked_and_ultimate_is_never_automatic() {
        let mut p = Progress::default();
        assert_eq!((p.level(), p.points()), (1, 1));
        assert!(p.has(L));
        for key in [R, L, 8, 255] {
            assert!(!p.learn(key));
        }
        assert!(p.learn(SHIFT));
        assert!(!p.learn(C));
        p.gain(1, THRESHOLDS[3] - 1);
        assert_eq!((p.level(), p.points()), (3, 2));
        assert!(!p.learn(R));
        p.gain(2, 1);
        assert_eq!((p.level(), p.points()), (4, 3));
        assert!(!p.has(R) && !p.has(8));
        assert!(p.learn(R) && p.has(8));
        assert!(!p.learn(R));
        p.gain(3, 5000);
        for key in [C, B, JUMP, Q, E] {
            assert!(p.learn(key));
        }
        assert_eq!(p.xp, THRESHOLDS[6]);
        assert_eq!((p.level(), p.points()), (7, 0));
        assert_eq!(p.learned, Progress::complete().learned);
    }
}
