//! Player ids are stable in a lobby. An authoritative lineup maps them to
//! match seats, so changing a teammate never changes a network identity.
use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Member {
    pub hero: u8,
    pub ready: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct State {
    pub generation: u32,
    pub siege: bool,
    pub four: bool,
    pub playing: bool,
    pub partner: u8,
    pub players: [Option<Member>; 4],
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    Hero(u8),
    Ready(bool),
    Rules { siege: bool, four: bool },
    Partner(u8),
    Start,
    Return,
    Input(Packet),
}

impl State {
    pub fn new(hero: u8, siege: bool) -> Self {
        Self {
            generation: 1,
            siege,
            four: true,
            playing: false,
            partner: 2,
            players: [Some(Member { hero, ready: true }), None, None, None],
        }
    }
    pub fn capacity(&self) -> usize {
        if self.four {
            4
        } else {
            2
        }
    }
    pub fn count(&self) -> usize {
        self.players.iter().flatten().count()
    }
    pub fn complete(&self) -> bool {
        self.count() == self.capacity()
    }
    // A three-player FFA may start, but the fourth spot stays open until it does.
    pub fn lineup_ready(&self) -> bool {
        self.complete() || (self.four && !self.siege && self.count() == 3)
    }
    pub fn can_start(&self) -> bool {
        !self.playing
            && self.lineup_ready()
            && self.players.iter().flatten().all(|member| member.ready)
    }
    pub fn order(&self) -> [usize; 4] {
        let mut order = [0, 1, 2, 3];
        if self.siege && self.four {
            // Even seats are west, odd seats east. P1 always starts west.
            order.swap(2, self.partner as usize);
        } else {
            // Keep player numbers stable while packing any remaining guests
            // into consecutive match seats after a disconnect.
            order.sort_by_key(|&id| self.players[id].is_none());
        }
        order
    }
    pub fn seat(&self, id: usize) -> usize {
        self.order()
            .iter()
            .position(|&player| player == id)
            .unwrap()
    }
    pub fn mode(&self) -> &'static str {
        match (self.siege, self.four) {
            (false, true) => "ARENA  /  FREE FOR ALL",
            (true, true) => "TWIN GATES  /  2V2",
            (false, false) => "ARENA  /  1V1",
            (true, false) => "TWIN GATES  /  1V1",
        }
    }
    pub(super) fn add(&mut self, hero: u8) -> Result<usize, &'static str> {
        if self.playing {
            return Err(IN_GAME);
        }
        if hero >= crate::net::HERO_COUNT {
            return Err(BAD);
        }
        if self.complete() {
            return Err(FULL);
        }
        let id = self.players.iter().position(Option::is_none).ok_or(FULL)?;
        self.players[id] = Some(Member { hero, ready: false });
        Ok(id)
    }
    fn advance(&mut self, playing: bool) {
        self.generation = self.generation.wrapping_add(1);
        self.playing = playing;
        if !playing {
            for member in self.players[1..].iter_mut().flatten() {
                member.ready = false;
            }
        }
    }
    pub(super) fn remove(&mut self, id: usize) {
        if id != 0 && self.players[id].take().is_some() {
            self.advance(false);
        }
    }
    pub(super) fn apply(&mut self, id: usize, action: Action) -> bool {
        if id >= 4 || self.players[id].is_none() {
            return false;
        }
        if self.playing {
            if id == 0 && action == Action::Return {
                self.advance(false);
                return true;
            }
            return false;
        }
        let member = self.players[id].as_mut().unwrap();
        match action {
            Action::Hero(hero) if hero < crate::net::HERO_COUNT && member.hero != hero => {
                member.hero = hero;
                member.ready = id == 0;
            }
            Action::Ready(ready) if id != 0 && member.ready != ready => member.ready = ready,
            Action::Rules { siege, four }
                if id == 0
                    && (four || self.count() <= 2)
                    && (self.siege != siege || self.four != four) =>
            {
                self.siege = siege;
                self.four = four;
                self.partner = 2;
                self.advance(false);
            }
            Action::Partner(other)
                if id == 0
                    && self.siege
                    && self.four
                    && (1..=3).contains(&other)
                    && self.players[other as usize].is_some()
                    && self.partner != other =>
            {
                self.partner = other;
                self.advance(false);
            }
            Action::Start if id == 0 && self.can_start() => self.advance(true),
            _ => return false,
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn three_ready_players_can_start_ffa_or_wait_for_a_fourth() {
        let mut s = State::new(0, false);
        assert_eq!(s.add(1), Ok(1));
        assert!(s.apply(1, Action::Ready(true)));
        assert!(!s.lineup_ready() && !s.apply(0, Action::Start));
        assert_eq!(s.add(2), Ok(2));
        assert!(s.lineup_ready() && !s.complete());
        assert!(!s.apply(0, Action::Start));
        assert!(s.apply(2, Action::Ready(true)));
        assert!(s.can_start() && !s.apply(1, Action::Start));
        assert!(s.apply(0, Action::Start));
        assert_eq!(s.add(3), Err(IN_GAME));
        assert!(s.apply(0, Action::Return));
        assert!(!s.can_start());
        for id in 1..=2 {
            assert!(s.apply(id, Action::Ready(true)));
        }
        assert!(s.can_start());
        assert_eq!(s.add(3), Ok(3));
        assert!(s.complete() && !s.apply(0, Action::Start));
        assert!(s.apply(3, Action::Ready(true)));
        assert!(s.apply(0, Action::Start));
    }

    #[test]
    fn remaining_ffa_players_have_consecutive_seats_and_keep_their_ids_on_the_wire() {
        for missing in 1..4 {
            let mut s = State::new(0, false);
            for hero in 1..4 {
                s.add(hero).unwrap();
            }
            s.remove(missing);
            let ids: Vec<_> = (0..4).filter(|&id| id != missing).collect();
            for &id in &ids[1..] {
                assert!(s.apply(id, Action::Ready(true)));
            }
            assert!(s.apply(0, Action::Start));
            assert_eq!(s.order()[..3], ids);
            for (seat, &id) in ids.iter().enumerate() {
                assert_eq!(s.seat(id), seat);
                if id != 0 {
                    assert!(matches!(
                        wire::event(wire::roster(s, id)),
                        Ok(Event::Roster(value, player)) if value == s && player == id
                    ));
                }
            }
            assert!(wire::event(wire::roster(s, missing)).is_err());
            s.siege = true;
            assert!(!s.lineup_ready());
            assert!(wire::event(wire::roster(s, ids[1])).is_err());
        }
    }

    #[test]
    fn only_a_host_can_assign_teams_start_or_return_and_every_guest_must_ready_up() {
        let mut s = State::new(1, false);
        for id in 1..4 {
            assert_eq!(s.add(id).unwrap(), id as usize);
            assert!(!s.apply(0, Action::Start));
            assert!(s.apply(id as usize, Action::Ready(true)));
        }
        assert_eq!(s.add(2), Err(FULL));
        assert!(s.can_start());
        assert!(!s.apply(1, Action::Start));
        assert!(!s.apply(
            2,
            Action::Rules {
                siege: true,
                four: true
            }
        ));
        assert!(!s.apply(
            0,
            Action::Rules {
                siege: true,
                four: false
            }
        ));
        assert!(s.apply(
            0,
            Action::Rules {
                siege: true,
                four: true
            }
        ));
        assert!(!s.can_start());
        assert!(!s.apply(3, Action::Partner(3)));
        for partner in [1, 3, 2, 1] {
            assert!(s.apply(0, Action::Partner(partner)));
            assert_eq!(s.seat(partner as usize), 2);
            for id in 0..4 {
                assert_eq!(s.order()[s.seat(id)], id);
            }
        }
        for id in 1..4 {
            assert!(s.apply(id, Action::Ready(true)));
        }
        assert!(s.apply(3, Action::Hero(5)));
        assert!(!s.apply(0, Action::Start));
        assert!(s.apply(3, Action::Ready(true)));
        assert!(s.apply(0, Action::Start));
        assert_eq!(s.add(1), Err(IN_GAME));
        assert!(!s.apply(1, Action::Return));
        assert!(!s.apply(1, Action::Hero(4)));
        assert!(s.playing);
        let epoch = s.generation;
        s.remove(2);
        assert!(s.generation != epoch && !s.playing && !s.can_start());
        assert_eq!(s.add(5), Ok(2));
        for id in 1..4 {
            assert!(s.apply(id, Action::Ready(true)));
        }
        assert!(s.apply(0, Action::Start));
        assert!(s.apply(0, Action::Return));
        assert!(!s.playing && !s.can_start());
    }
    #[test]
    fn any_remaining_guest_can_play_one_on_one_without_rejoining() {
        for remaining in 1..4 {
            let mut s = State::new(0, true);
            for hero in 1..4 {
                s.add(hero).unwrap();
            }
            for id in 1..4 {
                if id != remaining {
                    s.remove(id);
                }
            }
            assert!(s.apply(
                0,
                Action::Rules {
                    siege: false,
                    four: false
                }
            ));
            assert_eq!(s.seat(remaining), 1);
            assert_eq!(s.order()[1], remaining);
            assert_eq!(s.add(4), Err(FULL));
            assert!(s.apply(remaining, Action::Ready(true)));
            assert!(s.apply(0, Action::Start));
            assert!(
                matches!(wire::event(wire::roster(s,remaining)),Ok(Event::Roster(value,id)) if value==s && id==remaining)
            );
        }
    }

    #[test]
    fn classic_duels_require_exactly_two() {
        let mut s = State::new(1, true);
        assert!(s.apply(
            0,
            Action::Rules {
                siege: true,
                four: false
            }
        ));
        assert_eq!(s.add(0), Ok(1));
        assert_eq!(s.add(3), Err(FULL));
        assert!(s.apply(1, Action::Ready(true)));
        assert!(s.apply(0, Action::Start));
    }
}
