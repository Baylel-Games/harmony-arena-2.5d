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
    pub players: [Option<Member>; MAX_PLAYERS],
    // Indexed by match seat. Keep the two most recent teammates at 2 and 4.
    pub(super) seats: [u8; MAX_PLAYERS],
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
        let mut players = [None; MAX_PLAYERS];
        players[0] = Some(Member { hero, ready: true });
        Self {
            generation: 1,
            siege,
            four: true,
            playing: false,
            players,
            seats: std::array::from_fn(|i| i as u8),
        }
    }
    pub fn capacity(&self) -> usize {
        match (self.siege, self.four) {
            (_, false) => 2,
            (false, true) => 4,
            (true, true) => MAX_PLAYERS,
        }
    }
    pub fn count(&self) -> usize {
        self.players.iter().flatten().count()
    }
    pub fn complete(&self) -> bool {
        self.count() == self.capacity()
    }
    // An FFA can start with three and Twin Gates with four. The extra spots
    // stay open until the host starts a match.
    pub fn lineup_ready(&self) -> bool {
        self.complete()
            || (self.four && matches!((self.siege, self.count()), (true, 4) | (false, 3)))
    }
    pub fn can_start(&self) -> bool {
        !self.playing
            && self.lineup_ready()
            && self.unique_heroes()
            && self.players.iter().flatten().all(|member| member.ready)
    }
    pub fn order(&self) -> [usize; MAX_PLAYERS] {
        if self.siege && self.four {
            // Even seats are west, odd seats east. P1 always starts west.
            return self.seats.map(usize::from);
        }
        // A duel or FFA may include late joiners with high player numbers.
        let mut order = std::array::from_fn(|id| id);
        order.sort_by_key(|&id| self.players[id].is_none());
        order
    }
    pub fn seat(&self, id: usize) -> usize {
        self.order()
            .iter()
            .position(|&player| player == id)
            .unwrap()
    }
    pub fn teammate_has(&self, id: usize, hero: u8) -> bool {
        if !self.siege || !self.four {
            return false;
        }
        self.order()
            .into_iter()
            .skip(self.seat(id) & 1)
            .step_by(2)
            .any(|other| other != id && self.players[other].is_some_and(|p| p.hero == hero))
    }
    pub(super) fn unique_heroes(&self) -> bool {
        self.players
            .iter()
            .enumerate()
            .all(|(id, member)| member.is_none_or(|p| !self.teammate_has(id, p.hero)))
    }
    fn free_hero(&self, id: usize, preferred: u8) -> u8 {
        (0..crate::net::HERO_COUNT)
            .map(|offset| (preferred + offset) % crate::net::HERO_COUNT)
            .find(|&hero| !self.teammate_has(id, hero))
            .expect("there are more heroes than teammates")
    }
    // Moving players can put two previously legal mirror picks on one side.
    // Keep the earlier seat's choice and preserve every other distinct pick.
    fn resolve_heroes(&mut self) {
        if !self.siege || !self.four {
            return;
        }
        let order = self.order();
        for (seat, &id) in order.iter().enumerate() {
            let Some(p) = self.players[id] else { continue };
            if order[..seat]
                .iter()
                .skip(seat & 1)
                .step_by(2)
                .any(|&ally| self.players[ally].is_some_and(|a| a.hero == p.hero))
            {
                self.players[id] = Some(Member {
                    hero: self.free_hero(id, p.hero),
                    ready: false,
                });
            }
        }
    }
    pub fn mode(&self) -> &'static str {
        match (self.siege, self.four) {
            (false, true) => "ARENA  /  FREE FOR ALL",
            (true, true) if self.count() > 4 => "TWIN GATES  /  3V3",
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
        if self.siege && self.four {
            let seat = self.seat(id);
            let vacancy = self
                .seats
                .iter()
                .position(|&n| self.players[n as usize].is_none())
                .unwrap();
            self.seats.swap(seat, vacancy);
        }
        let hero = self.free_hero(id, hero);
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
            if self.siege && self.four && self.count() <= 4 {
                // Returning to 2v2 after a disconnect must keep active players
                // in the first four seats. Fill gaps from the same side first.
                for tail in 4..MAX_PLAYERS {
                    if self.players[self.seats[tail] as usize].is_some() {
                        let hole = (1..4)
                            .filter(|&i| self.players[self.seats[i] as usize].is_none())
                            .min_by_key(|i| (i ^ tail) & 1)
                            .unwrap();
                        self.seats.swap(hole, tail);
                    }
                }
                self.resolve_heroes();
            }
            self.advance(false);
        }
    }
    pub(super) fn apply(&mut self, id: usize, action: Action) -> bool {
        if id >= MAX_PLAYERS || self.players[id].is_none() {
            return false;
        }
        if self.playing {
            if id == 0 && action == Action::Return {
                self.advance(false);
                return true;
            }
            return false;
        }
        let member = self.players[id].unwrap();
        match action {
            Action::Hero(hero)
                if hero < crate::net::HERO_COUNT
                    && member.hero != hero
                    && !self.teammate_has(id, hero) =>
            {
                self.players[id] = Some(Member {
                    hero,
                    ready: id == 0,
                });
            }
            Action::Ready(ready) if id != 0 && member.ready != ready => {
                self.players[id] = Some(Member { ready, ..member });
            }
            Action::Rules { siege, four }
                if id == 0
                    && (four || self.count() <= 2)
                    && (siege || self.count() <= 4)
                    && (self.siege != siege || self.four != four) =>
            {
                self.siege = siege;
                self.four = four;
                self.seats = std::array::from_fn(|i| i as u8);
                self.seats
                    .sort_by_key(|&id| self.players[id as usize].is_none());
                self.resolve_heroes();
                self.advance(false);
            }
            Action::Partner(other)
                if id == 0
                    && self.siege
                    && self.four
                    && (1..MAX_PLAYERS).contains(&(other as usize))
                    && self.players[other as usize].is_some()
                    && self.seat(other as usize) & 1 != 0 =>
            {
                let seat = self.seat(other as usize);
                if self.count() > 4 {
                    self.seats.swap(2, 4);
                }
                self.seats.swap(2, seat);
                self.resolve_heroes();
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
    fn twin_gates_accepts_four_or_six_and_only_one_copy_per_team() {
        let last = crate::net::HERO_COUNT - 1;
        let mut s = State::new(last, true);
        assert_eq!(s.capacity(), 6);
        for id in 1..MAX_PLAYERS {
            assert_eq!(s.add(last), Ok(id));
            assert!(s.apply(id, Action::Ready(true)));
            assert_eq!(s.can_start(), matches!(s.count(), 4 | 6));
            assert!(s.unique_heroes());
            if id == 4 {
                assert!(!s.apply(
                    0,
                    Action::Rules {
                        siege: false,
                        four: true
                    }
                ));
                assert!(!s.apply(0, Action::Start));
            }
        }
        assert_eq!(s.players.map(|p| p.unwrap().hero), [last, last, 0, 0, 1, 1]);
        assert_eq!(s.add(2), Err(FULL));
        let stable = s;
        assert!(!s.apply(0, Action::Hero(1)));
        assert!(!s.apply(4, Action::Hero(last)));
        assert!(!s.apply(5, Action::Hero(0)));
        assert_eq!(s, stable);
        assert!(s.apply(4, Action::Hero(3)));
        assert!(s.apply(5, Action::Hero(3)));
        assert!(s.apply(4, Action::Ready(true)) && s.apply(5, Action::Ready(true)));
        assert!(s.apply(0, Action::Start));
        for id in 1..MAX_PLAYERS {
            assert!(
                matches!(wire::event(wire::roster(s, id)), Ok(Event::Roster(value, player))
                if value == s && player == id)
            );
        }
        let mut bad = s;
        bad.players[4] = bad.players[0];
        assert!(wire::event(wire::roster(bad, 5)).is_err());
        bad.playing = false;
        assert!(!bad.apply(0, Action::Start));
    }

    #[test]
    fn teammates_can_be_reassigned_and_two_disconnects_still_allow_a_balanced_match() {
        let mut s = State::new(0, false);
        for _ in 1..4 {
            s.add(0).unwrap();
        }
        assert!(s.players[..4].iter().all(|p| p.unwrap().hero == 0));
        assert!(s.apply(
            0,
            Action::Rules {
                siege: true,
                four: true
            }
        ));
        assert!(s.unique_heroes());
        s.add(0).unwrap();
        s.add(0).unwrap();
        for other in [1, 3, 5] {
            assert!(s.apply(0, Action::Partner(other)));
            assert_eq!(s.order()[2], other as usize);
            assert!(s.unique_heroes());
        }
        assert_eq!(s.order()[4], 3);
        for a in 1..MAX_PLAYERS {
            for b in 1..MAX_PLAYERS {
                if a == b {
                    continue;
                }
                let mut smaller = s;
                smaller.remove(a);
                smaller.remove(b);
                assert!(smaller.unique_heroes());
                for id in 1..MAX_PLAYERS {
                    if id != a && id != b {
                        assert!(smaller.seat(id) < 4);
                        assert!(smaller.apply(id, Action::Ready(true)));
                    }
                }
                assert!(smaller.apply(0, Action::Start));
                let guest = smaller.order()[3];
                assert!(matches!(wire::event(wire::roster(smaller, guest)),
                    Ok(Event::Roster(value, _)) if value == smaller));
                assert!(smaller.apply(0, Action::Return));
                smaller.add(0).unwrap();
                smaller.add(0).unwrap();
                assert!(smaller.complete() && smaller.unique_heroes());
            }
        }
    }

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
