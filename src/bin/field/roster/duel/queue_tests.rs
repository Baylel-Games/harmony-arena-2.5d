use super::*;
use crate::{net::lobby::Lineup, tests::art};

fn paired<const N: usize>(heroes: [Hero; N], human_mask: u8) {
    let second = (1..N).find(|i| human_mask & (1 << i) != 0).unwrap();
    let mut line = Lineup {
        heroes: heroes.map(|h| h as u8).to_vec(),
        human_mask,
        seat: 0,
        code: None,
        passes: (1..N)
            .map(|i| {
                if human_mask & (1 << i) != 0 {
                    "12345678-1234-1234-1234-123456789012".to_owned()
                } else {
                    String::new()
                }
            })
            .collect(),
    };
    assert!(line.valid());
    line.seat = N;
    assert!(!line.valid());
    let mut peers: Vec<_> = (0..N)
        .filter(|i| human_mask & (1 << i) != 0)
        .map(|seat| {
            let mut peer = sync::Simulation::on_map(art(), heroes, seat, N > 2).unwrap();
            peer.human_mask = human_mask;
            peer
        })
        .collect();
    assert_eq!(peers[1].local, second);
    for tick in 0..440 {
        let packets: Vec<_> = peers
            .iter_mut()
            .map(|p| {
                let input = p
                    .confirmed
                    .siege
                    .as_ref()
                    .map_or_else(Command::default, |map| map.bot(&p.confirmed, p.local));
                (p.local, p.submit(input).unwrap())
            })
            .collect();
        for peer in &mut peers {
            peer.reconcile(art()).unwrap();
            for &(id, packet) in packets.iter().rev() {
                if id != peer.local {
                    peer.receive(id, packet).unwrap();
                }
            }
            peer.reconcile(art()).unwrap();
            assert_eq!(peer.confirmed.frame, tick + 1);
        }
        let digest = peers[0].confirmed.signature();
        assert!(peers.iter().all(|p| p.confirmed.signature() == digest));
    }
    if let Some(bot) = (0..N).find(|i| human_mask & (1 << i) == 0) {
        assert_eq!(peers[0].receive(bot, [0; 24]), Err("INVALID PLAYER"));
    }
}

#[test]
fn public_teams_confirm_with_partial_or_full_bot_fill() {
    paired([Boran, WindDancer], 3);
    for humans in [3, 5, 7, 15] {
        paired([Boran, WindDancer, Ghoul, Elder], humans);
    }
    for humans in [3, 7, 15, 21, 31, 63] {
        paired([Boran, WindDancer, Ghoul, Elder, Saya, Varek], humans);
    }
}
