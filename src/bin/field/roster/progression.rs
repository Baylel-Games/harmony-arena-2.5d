//! Personal Twin Gates progression. Only XP and a set of learned slots
//! are authoritative. Banking points cannot lose a level or mint new points.
use super::*;

pub(super) const THRESHOLDS: [u32; 7] = [0, 90, 215, 380, 590, 860, 1190];
const SKILL_LEVELS: usize = THRESHOLDS.len();
const LAST_SKILL_XP: u32 = THRESHOLDS[SKILL_LEVELS - 1];
const LEVEL_XP: u32 = 330;
// Tenths of a percentage point keep both rates exact, including half percents.
const EARLY_BONUS: u32 = 50;
const LATE_BONUS: u32 = 125;
pub(super) const ULT_LEVEL: usize = 4;
pub(super) const MINION_XP: u32 = 12;
pub(super) const NEARBY_MINION_XP: u32 = 8;
pub(super) const HERO_XP: u32 = 75;
pub(super) const TOWER_XP: u32 = 90;
pub(super) const GUARD_XP: u32 = 25;
pub(super) const ELDER_XP: u32 = 40;

/// Additive bonus in tenths of a percent. Level one, Arena and practice
/// use the zero default. Always calculate from base, never compound.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub(super) struct LevelBonus(u32);
impl LevelBonus {
    pub fn percent(self) -> f32 {
        self.0 as f32 / 10.
    }
    pub fn apply(self, base: f32) -> f32 {
        base + base * self.percent() / 100.
    }
}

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
        &[L, B, C, Q, E, R, SHIFT, JUMP]
    }
    pub(super) fn supports_slot(self, slot: usize) -> bool {
        self.slots().contains(&slot)
    }
}

impl Progress {
    pub fn level(self) -> usize {
        if self.xp < LAST_SKILL_XP {
            THRESHOLDS.partition_point(|&at| self.xp >= at)
        } else {
            SKILL_LEVELS + self.extra_levels() as usize
        }
    }
    fn extra_levels(self) -> u32 {
        self.xp.saturating_sub(LAST_SKILL_XP) / LEVEL_XP
    }
    pub fn bonus(self) -> LevelBonus {
        let level = self.level();
        let early = level.min(SKILL_LEVELS) - 1;
        let late = level.saturating_sub(SKILL_LEVELS);
        LevelBonus(early as u32 * EARLY_BONUS + late as u32 * LATE_BONUS)
    }
    /// Progress within the current level and XP cost of that level.
    pub fn xp_bar(self) -> (u32, u32) {
        if self.xp >= LAST_SKILL_XP {
            ((self.xp - LAST_SKILL_XP) % LEVEL_XP, LEVEL_XP)
        } else {
            let level = self.level();
            let floor = THRESHOLDS[level - 1];
            (self.xp - floor, THRESHOLDS[level] - floor)
        }
    }
    pub fn points(self) -> usize {
        self.level().min(SKILL_LEVELS).saturating_sub(self.learned.count_ones() as usize)
    }
    pub fn has(self, slot: usize) -> bool {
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
        let next = self.xp.saturating_add(amount);
        if amount > 1 && next > self.xp {
            let recent = self
                .recent
                .filter(|(t, _)| now.saturating_sub(*t) < 14)
                .map_or(0, |(_, xp)| xp);
            self.recent = Some((now, recent.saturating_add(next - self.xp)));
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
    pub fn base_kit() -> Self {
        // Compare the same abilities in Arena and Twin Gates at base stats.
        // Progression tests use complete() for the actual level-seven bonus.
        Self { xp: 0, ..Self::complete() }
    }

    #[cfg(test)]
    pub fn complete() -> Self {
        Self {
            xp: LAST_SKILL_XP,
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
        assert!(!p.has(R));
        assert!(p.learn(R) && p.has(R));
        assert!(!p.has(8));
        assert!(!p.learn(R));
        p.gain(3, 5000);
        for key in [C, B, JUMP, Q, E] {
            assert!(p.learn(key));
        }
        assert_eq!(p.xp, THRESHOLDS[3] + 5000);
        assert_eq!((p.level(), p.points()), (19, 0));
        assert_eq!(p.learned, Progress::complete().learned);
    }

    #[test]
    fn skill_levels_add_five_percent_from_base_even_if_points_are_banked() {
        let mut p = Progress::default();
        for (i, xp) in THRESHOLDS.into_iter().enumerate() {
            p.xp = xp;
            assert_eq!(p.points(), i + 1);
            assert_eq!(p.bonus().apply(200.), 200. + 10. * i as f32);
        }
    }

    #[test]
    fn levels_continue_with_linear_stats_but_no_eighth_skill_point() {
        let mut p = Progress::default();
        p.gain(1, LAST_SKILL_XP - 1);
        assert_eq!((p.level(), p.xp_bar()), (6, (329, 330)));
        p.gain(2, 1);
        assert_eq!((p.level(), p.points(), p.xp_bar()), (7, 7, (0, 330)));
        assert_eq!(p.bonus().apply(200.), 260.);
        p.gain(3, 329);
        assert_eq!((p.level(), p.xp_bar()), (7, (329, 330)));
        p.gain(4, 1);
        assert_eq!((p.level(), p.xp_bar()), (8, (0, 330)));
        assert_eq!(p.leveled, Some(4));
        assert_eq!(p.bonus().apply(200.), 285.);
        p.gain(5, 2 * 330 + 7);
        assert_eq!((p.level(), p.points(), p.xp_bar()), (10, 7, (7, 330)));
        assert_eq!(p.bonus().apply(200.), 335.);
        for key in B..=JUMP {
            assert!(p.learn(key));
        }
        assert_eq!(p.points(), 0);
        assert_eq!(p.bot_pick(Scorch), None);
        p.gain(6, u32::MAX);
        p.gain(7, 12);
        assert_eq!(p.xp, u32::MAX);
        assert!(p.xp_bar().0 < LEVEL_XP && p.bonus().apply(200.).is_finite());
    }
}
