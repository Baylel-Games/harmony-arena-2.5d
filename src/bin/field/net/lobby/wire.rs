//! Fixed-length frames, no variable-length allocation on network input.
//! The host assigns sender seats from the authenticated connection. Epochs
//! prevent in-flight controls leaking into another match after a disconnect.
use super::*;

pub(super) type Wire = [u8; 32];
const STATE: u8 = 1;
pub(super) const INPUT: u8 = 2;
const PICK: u8 = 3;
const READY: u8 = 4;
const REJECT: u8 = 5;
#[cfg(not(all(feature = "playgama", target_arch = "wasm32")))]
pub(super) const PING: Wire = [0; 32];

fn message(kind: u8, id: usize, generation: u32) -> Wire {
    let mut b = [0; 32];
    b[0] = kind;
    b[1] = id as u8;
    b[4..8].copy_from_slice(&generation.to_le_bytes());
    b
}
fn epoch(data: &Wire) -> u32 {
    u32::from_le_bytes(data[4..8].try_into().unwrap())
}
pub(super) fn roster(state: State, id: usize) -> Wire {
    let mut data = message(STATE, id, state.generation);
    data[2] = state.siege as u8 | (state.four as u8) << 1 | (state.playing as u8) << 2;
    data[3] = state.partner;
    for (i, p) in state.players.iter().enumerate() {
        data[i + 8] = p.map_or(255, |m| m.hero | ((m.ready as u8) << 7));
    }
    data
}
pub(super) fn reject(reason: &str) -> Wire {
    message(
        REJECT,
        if reason == FULL {
            1
        } else if reason == IN_GAME {
            2
        } else {
            0
        },
        0,
    )
}
pub(super) fn input(seat: usize, generation: u32, packet: Packet) -> Wire {
    let mut data = message(INPUT, seat, generation);
    data[8..].copy_from_slice(&packet);
    data
}
pub(super) fn request(generation: u32, act: Action) -> Option<Wire> {
    match act {
        Action::Hero(hero) if hero < crate::net::HERO_COUNT => {
            Some(message(PICK, hero as usize, generation))
        }
        Action::Ready(v) => Some(message(READY, v as usize, generation)),
        Action::Input(p) => Some(input(0, generation, p)),
        _ => None,
    }
}
pub(super) fn decode_action(data: Wire) -> Result<(u32, Action), &'static str> {
    let action = match data[0] {
        PICK if data[1] < crate::net::HERO_COUNT => Action::Hero(data[1]),
        READY if data[1] <= 1 => Action::Ready(data[1] != 0),
        INPUT if data[1] == 0 => Action::Input(data[8..].try_into().unwrap()),
        _ => return Err(BAD),
    };
    Ok((epoch(&data), action))
}
pub(super) fn event(data: Wire) -> Result<Event, &'static str> {
    let id = data[1] as usize;
    match data[0] {
        STATE if (1..=3).contains(&id) && data[2] < 8 && (1..=3).contains(&data[3]) => {
            let mut s = State::new(0, data[2] & 1 != 0);
            s.four = data[2] & 2 != 0;
            s.playing = data[2] & 4 != 0;
            s.partner = data[3];
            s.generation = epoch(&data);
            for (i, &n) in data[8..12].iter().enumerate() {
                if n == 255 {
                    s.players[i] = None;
                } else if n & 127 < crate::net::HERO_COUNT {
                    s.players[i] = Some(Member {
                        hero: n & 127,
                        ready: n >= 128,
                    });
                } else {
                    return Err(BAD);
                }
            }
            if s.count() > s.capacity()
                || s.players[id].is_none()
                || !s.players[0].is_some_and(|p| p.ready)
                || (s.playing
                    && (!s.lineup_ready() || s.players.iter().flatten().any(|m| !m.ready)))
            {
                return Err(BAD);
            }
            Ok(Event::Roster(s, id))
        }
        INPUT if id < 4 => Ok(Event::Input(
            epoch(&data),
            id,
            data[8..].try_into().unwrap(),
            i16::from_le_bytes([data[2], data[3]]),
        )),
        REJECT => Err(match id {
            1 => FULL,
            2 => IN_GAME,
            _ => BAD,
        }),
        _ => Err(BAD),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wire_rejects_bad_rosters_and_forged_inputs() {
        let mut state = State::new(2, true);
        for hero in 1..4 {
            state.add(hero).unwrap();
        }
        let mut frame = roster(state, 3);
        assert!(matches!(event(frame),Ok(Event::Roster(s,3)) if s==state));
        assert!(decode_action(frame).is_err());
        frame[2] |= 4;
        assert!(event(frame).is_err());
        for (i, n) in [
            (1, 0),
            (1, 4),
            (2, 0),
            (3, 0),
            (3, 4),
            (8, 255),
            (9, crate::net::HERO_COUNT),
            (11, 255),
        ] {
            let mut b = roster(state, 3);
            b[i] = n;
            assert!(event(b).is_err());
        }
        assert!(decode_action(input(1, 1, [3; 24])).is_err());
        for a in [
            Action::Hero(5),
            Action::Ready(true),
            Action::Input([41; 24]),
        ] {
            assert_eq!(decode_action(request(719, a).unwrap()), Ok((719, a)));
        }
        for a in [
            Action::Start,
            Action::Return,
            Action::Rules {
                siege: true,
                four: true,
            },
            Action::Partner(3),
        ] {
            assert!(request(1, a).is_none());
        }
    }
}
