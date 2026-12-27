//! A short history of resolved deaths, cloned with the rollback checkpoint.
//! Capture the heroes at impact so switching kits cannot rewrite a kill.
use super::*;
use interface::{CYAN, GOLDEN, INK, ROSE};
use susuki::ui::{width, Colour};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Actor {
    Hero(usize, Hero),
    Post(usize),
    Minion(usize),
    Guard(usize),
    Wild(&'static str),
}

impl Actor {
    pub(super) fn owner(self) -> Option<usize> {
        match self {
            Self::Hero(i, _) | Self::Guard(i) => Some(i),
            _ => None,
        }
    }

    fn name(self, ids: [usize; 4]) -> String {
        match self {
            Self::Hero(i, hero) => format!("P{} {}", ids[i] + 1, hero.name()),
            Self::Guard(i) => format!("P{} GUARD", ids[i] + 1),
            Self::Post(id) => {
                let side = if id < siege::PER_SIDE { "WEST" } else { "EAST" };
                format!("{side} {}", siege::POST_NAMES[id % siege::PER_SIDE])
            }
            Self::Minion(team) => if team == 0 {
                "WEST MINION"
            } else {
                "EAST MINION"
            }
            .into(),
            Self::Wild(name) => name.into(),
        }
    }

    fn colour(self, local: usize, siege: bool) -> Colour {
        let seat = match self {
            Self::Hero(i, _) | Self::Guard(i) | Self::Minion(i) => i,
            Self::Post(id) => id / siege::PER_SIDE,
            Self::Wild(_) => return GOLDEN,
        };
        if seat == local || (siege && seat % 2 == local % 2) {
            CYAN
        } else {
            ROSE
        }
    }

    fn badge(self, ui: &mut Ui, x: f32, y: f32, size: f32, colour: Colour) {
        ui.frame(x, y, size, size, colour);
        let icon = match self {
            Self::Hero(_, hero) => {
                ui.image(
                    [x + 1., y + 1., size - 2., size - 2.],
                    [hero as u8 as f32 * 144., 232., 40., 40.],
                    [255; 4],
                );
                return;
            }
            Self::Post(id) if id % siege::PER_SIDE == siege::CORE => [
                "   #", "  ###", " ## ##", "#  #  #", " ## ##", "  ###", "   #",
            ],
            Self::Post(_) => [
                "#  #  #", "#######", " #####", "  ###", "  # #", " #####", "#######",
            ],
            _ => [
                " #####", "#######", "##   ##", "#  #  #", " ## ##", "  ###", "   #",
            ],
        };
        let inset = ((size - 7.) * 0.5).floor();
        ui.icon(x + inset, y + inset, colour, &icon);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Entry {
    frame: u32,
    killer: Actor,
    victim: Actor,
}

const LIFETIME: u32 = 5 * 60;

#[derive(Clone, Default)]
pub(super) struct KillFeed {
    recent: [Option<Entry>; 4],
}

impl KillFeed {
    pub(super) fn record(&mut self, frame: u32, killer: Actor, victim: Actor) {
        self.recent.rotate_right(1);
        self.recent[0] = Some(Entry {
            frame,
            killer,
            victim,
        });
    }

    fn draw(
        &self,
        ui: &mut Ui,
        frame: u32,
        local: usize,
        ids: [usize; 4],
        siege: bool,
        group: bool,
    ) {
        let [w, h] = ui.size;
        let small = w < 526. || h < 304.;
        let gap = if small { 6. } else { 12. };
        // Clear the minimap and inspected target in Twin Gates, or the opponent cards in Arena.
        let mut y = match (siege, group, small) {
            (true, _, true) if w < 368. => 82.,
            (true, _, true) => 56.,
            (true, _, _) if w < 720. => 98.,
            (true, _, _) => 113.,
            (false, true, _) if w < 564. || h < 303. => 64.,
            (false, true, _) => 96.,
            (false, false, _) if w < 490. || h < 295. => 46.,
            _ => 64.,
        };
        let row = if small { 17. } else { 23. };
        let alpha = ui.alpha;
        for entry in self.recent.iter().flatten() {
            let age = frame.saturating_sub(entry.frame);
            if age >= LIFETIME || y + row > h - if small { 98. } else { 120. } {
                break;
            }
            let Entry { killer, victim, .. } = *entry;
            let a = killer.name(ids);
            let b = victim.name(ids);
            let verb = if matches!(victim, Actor::Post(_)) {
                "DESTROYED"
            } else {
                "KILLED"
            };
            let left = killer.colour(local, siege);
            let right = victim.colour(local, siege);
            let span = width(&a, 1.) + width(verb, 1.) + width(&b, 1.) + 2. * row + 24.;
            let x = w - gap - span;
            let baseline = y + (row - 7.) * 0.5;
            ui.alpha = alpha * ((LIFETIME - age) as f32 / 30.).min(1.);
            ui.rect(x, y, span, row, INK);
            ui.rect(
                x,
                y + row - 1.,
                span * (1. - age as f32 / LIFETIME as f32),
                1.,
                GOLDEN,
            );
            killer.badge(ui, x + 2., y + 2., row - 4., left);
            victim.badge(ui, w - gap - row + 2., y + 2., row - 4., right);
            let mut cursor = x + row + 4.;
            cursor += ui.text(cursor, baseline, 1., left, &a) + 8.;
            cursor += ui.text(cursor, baseline, 1., GOLDEN, verb) + 8.;
            ui.text(cursor, baseline, 1., right, &b);
            y += row + 2.;
        }
        ui.alpha = alpha;
    }
}

impl Game {
    pub(super) fn kill_feed<const N: usize>(&self, ui: &mut Ui, m: &sync::Simulation<N>) {
        if !self.hud || self.tactical || !matches!(m.view.phase, Phase::Live(_) | Phase::Finish(..))
        {
            return;
        }
        // A predicted elimination may disappear when a late dodge arrives.
        let d = if self.preview || self.room.as_ref().is_some_and(|room| room.offline) {
            &m.view
        } else {
            &m.confirmed
        };
        if d.round != m.view.round {
            return;
        }
        let ids = self
            .room
            .as_ref()
            .and_then(|r| r.party.as_ref()?.roster)
            .map_or([0, 1, 2, 3], |state| state.order());
        d.feed
            .draw(ui, d.frame, m.local, ids, d.siege.is_some(), N > 2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::art;

    #[test]
    fn trades_keep_both_original_heroes_and_clear_on_reset() {
        let (mut d, mut boards) = Duel::new(art(), [Scorch, Colossus]).unwrap();
        d.phase = Phase::Live(LIMIT);
        for f in &mut d.players {
            f.roster.a.hit(0, 999., SUN);
        }
        d.step(&mut boards, art(), [Command::default(); 2]);
        let events = d.feed.recent;
        assert_eq!(events.iter().flatten().count(), 2);
        assert_eq!(events[0].unwrap().killer, Actor::Hero(0, Scorch));
        assert_eq!(events[0].unwrap().victim, Actor::Hero(1, Colossus));
        assert_eq!(events[1].unwrap().killer, Actor::Hero(1, Colossus));
        d.switch_hero(0, StarBoy);
        assert_eq!(d.feed.recent, events);
        d.reset_round();
        assert!(d.feed.recent.iter().all(Option::is_none));
    }

    #[test]
    fn tower_and_hero_kills_survive_switches_and_use_the_correct_lobby_seats() {
        let (mut d, mut boards) =
            Contest::new(art(), [Scorch, Kumbaba, Colossus, StarBoy]).unwrap();
        d.set_siege();
        d.phase = Phase::Live(LIMIT);
        let id = siege::PER_SIDE;
        let tower = d.siege.as_ref().unwrap().posts[id].p;
        let mut positions = d.players.each_ref().map(|p| p.position);
        positions[2] = add(tower, [-120., 0.]);
        d.stage(positions);
        d.players[2].roster.a.hp = 1.;
        for _ in 0..65 {
            d.step(&mut boards, art(), [Command::default(); 4]);
        }
        assert_eq!(d.feed.recent.iter().flatten().count(), 1);
        let kill = d.feed.recent[0].unwrap();
        assert_eq!(kill.killer, Actor::Post(id));
        assert_eq!(kill.victim, Actor::Hero(2, Colossus));
        assert_eq!(kill.victim.name([0, 2, 1, 3]), "P2 COLOSSUS");
        assert_eq!(kill.killer.name([0, 2, 1, 3]), "EAST N TOWER 1");
        d.players[0]
            .roster
            .a
            .hit(siege::Target::Post(id).slot(), 5000., SUN);
        d.step(&mut boards, art(), [Command::default(); 4]);
        let destroyed = d.feed.recent[0].unwrap();
        assert_eq!(destroyed.killer, Actor::Hero(0, Scorch));
        assert_eq!(destroyed.victim, Actor::Post(id));
        assert_eq!(d.feed.recent[1], Some(kill));
        assert_eq!(d.siege.as_ref().unwrap().tower_kills, [1, 0, 0, 0]);
    }

    #[test]
    fn feed_is_bounded_fades_and_restores_ui_opacity() {
        let mut feed = KillFeed::default();
        for frame in 1..=8 {
            feed.record(frame, Actor::Hero(0, Colossus), Actor::Post(10));
        }
        assert_eq!(feed.recent[3].unwrap().frame, 5);
        for size in [[320., 180.], [480., 270.], [800., 450.]] {
            let mut ui = Ui::default();
            ui.clear(size);
            ui.alpha = 0.8;
            feed.draw(&mut ui, 8, 0, [0, 1, 2, 3], true, true);
            assert!(!ui.quads.is_empty());
            assert!(ui
                .quads
                .iter()
                .all(|q| q.rect[0] >= 0. && q.rect[0] + q.rect[2] <= size[0]));
            ui.quads.clear();
            feed.draw(&mut ui, 8 + LIFETIME - 1, 0, [0, 1, 2, 3], true, true);
            assert!(ui.quads[0].colour[3] < 15);
            assert_eq!(ui.alpha, 0.8);
            ui.quads.clear();
            feed.draw(&mut ui, 8 + LIFETIME, 0, [0, 1, 2, 3], true, true);
            assert!(ui.quads.is_empty());
        }
    }
}
