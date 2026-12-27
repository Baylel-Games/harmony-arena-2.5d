use super::*;

// Use the same silhouette on the map, its legend and a recovering hero.
pub(super) fn cross(ui: &mut Ui, [x, y]: V, r: f32, tone: Colour) {
    let b = if r > 1. { 1. } else { 0. };
    ui.rect(x - r - 1., y - b - 1., 2. * r + 3., 2. * b + 3., DARK);
    ui.rect(x - b - 1., y - r - 1., 2. * b + 3., 2. * r + 3., DARK);
    ui.rect(x - r, y - b, 2. * r + 1., 2. * b + 1., tone);
    ui.rect(x - b, y - r, 2. * b + 1., 2. * r + 1., tone);
}

impl<const N: usize> Battlefield<N> {
    pub(super) fn fountain_bars(
        &self,
        ui: &mut Ui,
        local: usize,
        sight: &Vision<N>,
        heroes: &[Option<V>],
    ) {
        for well in &self.fountains {
            if !well.alive() || (well.team != local & 1 && !sight.sees(well.p)) {
                continue;
            }
            // A hero may walk directly over the bowl. Keep their bar and
            // status label in place, moving the well's HP below the rim.
            let top = above(ui, well.p, 82.);
            let mut bottom = above(ui, well.p, 0.);
            bottom[1] += 36. * ui.zoom * ui.view.squash + 3.;
            let anchor = [top, bottom].into_iter().find(|&[x, y]| {
                x >= 18.
                    && x < ui.size[0] - 18.
                    && y >= 1.
                    && y < ui.size[1] - 4.
                    && heroes
                        .iter()
                        .flatten()
                        .all(|q| (q[0] - x).abs() >= 65. || (q[1] - y).abs() >= 19.)
            });
            if let Some(p) = anchor {
                let tone = if well.flash > 2 {
                    PAPER
                } else {
                    colour(well.team, local)
                };
                pip(ui, p, 34., 3., well.hp / FOUNTAIN_HP, tone);
            }
        }
    }

    pub(super) fn fountain_hint(
        &self,
        players: [&Field; N],
        local: usize,
    ) -> Option<(String, Colour)> {
        let player = players[local];
        let hot = self.fountain_hot[local];
        let nearby = self
            .fountains
            .iter()
            .any(|well| well.in_range(local, player));
        if hot > 0 && (nearby || hot > FOUNTAIN_HOT - 90) {
            return Some((format!("FOUNTAIN  /  HEALING {}S", hot.div_ceil(60)), TEAL));
        }
        if !nearby || self.down(local) || self.winner().is_some() {
            return None;
        }
        let cd = self.fountain_cd[local].div_ceil(60);
        if cd > 0 {
            return Some((format!("FOUNTAIN READY IN {cd}S"), TEXT));
        }
        if contacts::control(&players, local, true).held() || player.roster.tumbling() {
            return None;
        }
        if player.roster.a.hp >= player.roster.hero().hp() {
            return Some(("G  FOUNTAIN  /  FULL HP".to_owned(), TEXT));
        }
        let amount = (HEAL_FRACTION * 100.).round() as u32;
        let seconds = FOUNTAIN_HOT / 60;
        Some((format!("G  FOUNTAIN  /  +{amount}% IN {seconds}S"), TEAL))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::art;

    #[test]
    fn fountain_hint_follows_personal_cooldown_and_disappears_on_loss() {
        let (mut d, _) = Contest::new(art(), [Scorch; 4]).unwrap();
        d.set_siege();
        let p = d.siege.as_ref().unwrap().fountains[0].p;
        d.stage([p; 4]);
        let players = d.players.each_ref().map(Box::as_ref);
        let map = d.siege.as_mut().unwrap();
        assert!(map.fountain_hint(players, 0).unwrap().0.contains("FULL HP"));
        assert_eq!(map.fountain_hint(players, 1), None);
        d.players[0].roster.a.hp -= 80.;
        let players = d.players.each_ref().map(Box::as_ref);
        let text = map.fountain_hint(players, 0).unwrap().0;
        assert!(text.starts_with("G ") && text.contains("40%"));
        assert!(width(&text, 1.) + 18. < 180.);
        map.fountain_cd[0] = 61;
        assert!(map.fountain_hint(players, 0).unwrap().0.ends_with("2S"));
        assert!(map.fountain_hint(players, 2).unwrap().0.contains("FULL HP"));
        map.fountains[0].hp = 0.;
        assert_eq!(map.fountain_hint(players, 0), None);
    }

    #[test]
    fn enemy_well_health_requires_sight_and_a_living_structure() {
        let (mut d, _) = Duel::new(art(), [Scorch; 2]).unwrap();
        d.set_siege();
        let players = d.players.each_ref().map(Box::as_ref);
        let map = d.siege.as_mut().unwrap();
        let id = WELLS;
        map.selected[0] = Some(Target::Fountain(id));
        let sight = Vision::new(map, players, 0);
        assert_eq!(map.inspection(players, 0, &sight), None);
        let p = map.fountains[id].p;
        d.players[0].position = p;
        let players = d.players.each_ref().map(Box::as_ref);
        let sight = Vision::new(map, players, 0);
        assert_eq!(
            map.inspection(players, 0, &sight),
            Some(("FOUNTAIN", FOUNTAIN_HP, FOUNTAIN_HP))
        );
        let mut ui = Ui::default();
        for size in [[320., 180.], [800., 450.]] {
            ui.clear(size);
            ui.view.center = p;
            ui.view.squash = 0.5;
            ui.view.rise = 0.8;
            let center = mul(size, 0.5);
            assert_eq!(map.hover(&ui, Some(center), 0), Some(p));
            let blocked = above(&ui, p, 82.);
            map.fountain_bars(&mut ui, 0, &sight, &[Some(blocked)]);
            assert!(ui.quads.last().unwrap().rect[1] > center[1]);
        }
        map.fountains[id].hp = 0.;
        assert_eq!(map.inspection(players, 0, &sight), None);
    }
}
