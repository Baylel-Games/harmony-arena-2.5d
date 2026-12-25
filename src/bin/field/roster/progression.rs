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
impl Progress {
    pub fn level(self) -> usize {
        THRESHOLDS.partition_point(|&at| self.xp >= at)
    }
    pub fn points(self) -> usize {
        self.level() - self.learned.count_ones() as usize
    }
    pub fn has(self, key: usize) -> bool {
        // Glass Cataclysm is Kumbaba's bonus cast on Tab. It comes with
        // Sand Flurry, leaving exactly seven purchases on every character.
        let slot = if key == 8 { R } else { key };
        slot == L || (slot <= JUMP && self.learned & (1 << slot) != 0)
    }
    pub fn available(self, slot: usize) -> bool {
        (B..=JUMP).contains(&slot)
            && !self.has(slot)
            && self.points() > 0
            && (slot != R || self.level() >= ULT_LEVEL)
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
        a.basic_jump_only = !self.has(JUMP);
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
        let order = match hero {
            Kumbaba => [Q, C, SHIFT, R, JUMP, B, E],
            Scorch => [Q, E, SHIFT, R, C, B, JUMP],
            Abaraku => [B, C, Q, R, E, SHIFT, JUMP],
            Colossus => [C, SHIFT, Q, R, E, B, JUMP],
            Bekonto => [C, Q, SHIFT, R, B, E, JUMP],
            StarBoy => [E, C, SHIFT, R, B, Q, JUMP],
            Elder => [C, B, Q, R, E, SHIFT, JUMP],
        };
        order.into_iter().find(|&slot| self.available(slot))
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
