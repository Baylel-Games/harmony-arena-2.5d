use super::*;

// Opt-in, talks to the same built-in relays as a live game. Up to six independent
// endpoints, no invite data in stdout or on disk.
fn next(l: &Lobby, until: Instant) -> Event {
    loop {
        match l
            .events
            .recv_timeout(until.saturating_duration_since(Instant::now()))
            .expect("timed out waiting for lobby")
        {
            Event::Route(..) => continue,
            e => return e,
        }
    }
}
fn wait() -> Instant {
    Instant::now() + Duration::from_secs(40)
}
fn roster(l: &Lobby, cond: impl Fn(State) -> bool) -> (State, usize) {
    let end = wait();
    loop {
        match next(l, end) {
            Event::Roster(s, id) if cond(s) => return (s, id),
            Event::Error(e) => panic!("unexpected lobby error {e}"),
            Event::Input(..) => panic!("unexpected game packet"),
            _ => {}
        }
    }
}
fn room(relay_only: bool) {
    let h = Lobby::host(0, false, relay_only).unwrap();
    let code = match next(&h, wait()) {
        Event::Code(code) => code,
        Event::Error(e) => panic!("could not open {e}"),
        _ => panic!("expected a code"),
    };
    let mut group = vec![h];
    for hero in 1..=3 {
        group.push(Lobby::join(hero, &code.to_ascii_lowercase(), relay_only).unwrap());
    }
    let mut ids = Vec::new();
    for (hero, l) in group.iter().enumerate() {
        let (s, id) = roster(l, |s| s.complete());
        assert_eq!(s.players[id].unwrap().hero, hero as u8);
        ids.push(id);
    }
    let mut sorted = ids.clone();
    sorted.sort();
    assert_eq!(sorted, [0, 1, 2, 3]);
    eprintln!("4 clients admitted");
    let extra = Lobby::join(3, &code, relay_only).unwrap();
    match next(&extra, wait()) {
        Event::Error(e) => assert_eq!(e, FULL),
        _ => panic!("admitted extra peer"),
    };
    drop(extra);
    let mut gen = 1;
    for (siege, count) in [(false, 4), (true, 4), (true, 6)] {
        if count == 6 {
            // Let both late joiners pick Ghoul. They are on opposite teams.
            let ghoul = crate::roster::Hero::Ghoul as u8;
            for expected in [5, 6] {
                let guest = Lobby::join(ghoul, &code, relay_only).unwrap();
                let (s, id) = roster(&guest, |s| s.count() == expected);
                assert_eq!(s.players[id].unwrap().hero, ghoul);
                assert_eq!(s.lineup_ready(), expected == 6);
                ids.push(id);
                group.push(guest);
            }
            // A request for a teammate's hero must leave the pick intact.
            let (s, _) = roster(&group[0], |s| s.complete());
            let ally = s.order()[s.seat(ids[4]) & 1];
            group[4]
                .send(gen, Action::Hero(s.players[ally].unwrap().hero))
                .unwrap();
        } else if siege {
            group[0]
                .send(
                    gen,
                    Action::Rules {
                        siege: true,
                        four: true,
                    },
                )
                .unwrap();
            let (s, _) = roster(&group[0], |s| s.siege);
            group[0].send(s.generation, Action::Partner(1)).unwrap();
            for c in &group {
                gen = roster(c, |s| s.order()[2] == 1).0.generation;
            }
        }
        for (i, c) in group.iter().enumerate().skip(1) {
            if count == 4 {
                c.send(gen, Action::Hero(5 - i as u8)).unwrap();
            }
            c.send(gen, Action::Ready(true)).unwrap();
        }
        roster(&group[0], |s| s.can_start());
        group[0].send(gen, Action::Start).unwrap();
        let mut seats = Vec::new();
        for (i, c) in group.iter().enumerate() {
            let (s, id) = roster(c, |s| s.playing);
            assert_eq!(id, ids[i]);
            assert_eq!(s.siege, siege);
            assert_eq!(s.count(), count);
            assert!(s.unique_heroes());
            if i >= 4 {
                assert_eq!(
                    s.players[id].unwrap().hero,
                    crate::roster::Hero::Ghoul as u8
                );
            }
            gen = s.generation;
            seats.push(s.seat(id));
        }
        const FRAMES: u32 = 45;
        for n in 0..FRAMES {
            for (i, c) in group.iter().enumerate() {
                let mut packet = [i as u8; 24];
                packet[..4].copy_from_slice(&n.to_le_bytes());
                c.send(gen, Action::Input(packet)).unwrap();
            }
            std::thread::sleep(Duration::from_millis(12));
        }
        for (i, c) in group.iter().enumerate() {
            let mut received = vec![0u32; count];
            let end = wait();
            for _ in 0..(count as u32 - 1) * FRAMES {
                match next(c, end) {
                    Event::Input(g, source, packet, _) => {
                        assert_eq!(g, gen);
                        assert_ne!(source, seats[i]);
                        assert_eq!(seats[packet[4] as usize], source);
                        assert_eq!(
                            u32::from_le_bytes(packet[..4].try_into().unwrap()),
                            received[source]
                        );
                        received[source] += 1;
                    }
                    Event::Error(e) => panic!("transport failed {e}"),
                    _ => panic!("unexpected state during play"),
                }
            }
            for (seat, n) in received.iter().enumerate() {
                assert_eq!(*n, if seat == seats[i] { 0 } else { FRAMES });
            }
        }
        eprintln!("{count} playable seats, siege={siege}, both directions in order");
        if count == 4 {
            group[0].send(gen, Action::Return).unwrap();
            for c in &group {
                gen = roster(c, |s| !s.playing).0.generation;
            }
        }
    }
    let slot = *ids.last().unwrap();
    drop(group.pop().unwrap());
    for c in &group {
        let (s, _) = roster(c, |s| !s.playing);
        assert!(s.players[slot].is_none() && !s.can_start());
    }
    let replacement = Lobby::join(3, &code, relay_only).unwrap();
    assert_eq!(roster(&replacement, |s| s.complete()).1, slot);
    for c in &group {
        roster(c, |s| s.complete());
    }
    drop(group.remove(0));
    for c in group.iter().chain([&replacement]) {
        assert!(matches!(next(c, wait()), Event::Error(_)));
    }
}
#[test]
#[ignore = "uses the public iroh relay network"]
fn private_lobby_with_direct_paths() {
    room(false)
}
#[test]
#[ignore = "uses the public iroh relay network"]
fn private_lobby_relay_only() {
    room(true)
}
