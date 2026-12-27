//! Lane wells have combat slots but never participate in tower progression,
//! terrain, body separation or minion orders. A drink belongs to the player.
use super::*;

pub(super) const WELLS: usize = 4;
pub(super) const WELL_SLOT: usize = 1 + PER_SIDE + TROOPS + WILD;
pub(super) const FOUNTAIN_HP: f32 = 250.;
pub(super) const DRINK_RANGE: f32 = 96.;
pub(super) const FOUNTAIN_CD: u16 = 90 * 60;
pub(super) const FOUNTAIN_HOT: u16 = 10 * 60;
pub(super) const HEAL_FRACTION: f32 = 0.40;

#[derive(Clone, Copy)]
pub(super) struct Fountain {
    pub p: V,
    pub team: usize,
    pub hp: f32,
    pub flash: u8,
}

impl Fountain {
    pub(super) fn new(id: usize) -> Self {
        let team = id / WELLS;
        let lane = (id % WELLS) / 2;
        let tier = if id.is_multiple_of(2) { 0 } else { 2 };
        Self {
            p: lane_at(lane, sign(team) * (ROWS[tier] + 155.), 150.),
            team,
            hp: FOUNTAIN_HP,
            flash: 0,
        }
    }

    pub fn alive(self) -> bool {
        self.hp > 0.
    }

    pub fn in_range(&self, seat: usize, f: &Field) -> bool {
        let a = &f.roster.a;
        self.team == seat & 1
            && self.alive()
            && a.hp > 0.
            && a.z <= 20.
            && dist(f.position, self.p) <= DRINK_RANGE
            && a.clear(f.position, self.p)
    }
}

impl<const N: usize> Battlefield<N> {
    pub(in crate::roster::duel) fn drink(&mut self, seat: usize, player: &Field) {
        if self.down(seat)
            || self.fountain_cd[seat] != 0
            || player.roster.a.hp >= player.roster.hero().hp()
        {
            return;
        }
        let Some(well) = self.fountains.iter().find(|f| f.in_range(seat, player)) else {
            return;
        };
        self.fountain_cd[seat] = FOUNTAIN_CD;
        self.fountain_hot[seat] = FOUNTAIN_HOT;
        self.event(well.p, EventKind::Drink, seat, 0.);
    }

    pub(super) fn tick_fountains(&mut self, players: &mut [Box<Field>; N]) {
        for well in &mut self.fountains {
            well.flash = well.flash.saturating_sub(1);
        }
        for (seat, f) in players.iter_mut().enumerate() {
            self.fountain_cd[seat] = self.fountain_cd[seat].saturating_sub(1);
            let a = &mut f.roster.a;
            if self.down(seat) || a.hp <= 0. {
                self.fountain_hot[seat] = 0;
            } else if self.fountain_hot[seat] > 0 {
                self.fountain_hot[seat] -= 1;
                let per_tick = a.hero.hp() * HEAL_FRACTION / f32::from(FOUNTAIN_HOT);
                a.hp = (a.hp + per_tick).min(a.hero.hp());
            }
        }
    }

    pub(super) fn damage_fountain(
        &mut self,
        id: usize,
        seat: usize,
        hero: Hero,
        damage: f32,
        sound: HitSound,
    ) {
        let well = &mut self.fountains[id];
        if !well.alive() || well.team == seat & 1 || damage <= 0. {
            return;
        }
        let dealt = damage.min(well.hp);
        well.hp -= dealt;
        well.flash = 8;
        let p = well.p;
        let team = well.team;
        if well.alive() {
            self.event(
                p,
                EventKind::Impact(hero, sound.with_damage(dealt)),
                seat,
                dealt,
            );
        } else {
            self.event(p, EventKind::Dry, team, dealt);
            for selection in &mut self.selected {
                if *selection == Some(Target::Fountain(id)) {
                    *selection = None;
                }
            }
        }
    }
}
