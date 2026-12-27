use super::*;

struct Peer {
    serial: u64,
    out: async_channel::Sender<Wire>,
}

enum Mail {
    Join {
        hero: u8,
        out: async_channel::Sender<Wire>,
        answer: oneshot::Sender<ResultNet<(usize, u64)>>,
    },
    Action(usize, u64, u32, Action),
    Gone(usize, u64),
}

// Serial numbers distinguish an old stream draining its last notifications
// from a new friend who has just been assigned the very same player number.
struct Host<'a> {
    state: State,
    tx: &'a Inbox,
    peers: [Option<Peer>; MAX_PLAYERS],
    serial: u64,
    frames: [u32; MAX_PLAYERS],
    activity: Instant,
}

impl Host<'_> {
    fn current(&self, id: usize, serial: u64) -> bool {
        self.peers[id].as_ref().is_some_and(|p| p.serial == serial)
    }
    fn remove(&mut self, id: usize) {
        self.peers[id] = None;
        self.state.remove(id);
    }
    fn publish(&mut self) -> ResultNet<()> {
        self.activity = Instant::now();
        self.frames.fill(0);
        // Never block the entire lobby on one stalled receiver.
        loop {
            let mut stalled = None;
            for (id, p) in self.peers.iter().enumerate() {
                if let Some(p) = p {
                    if p.out.try_send(wire::roster(self.state, id)).is_err() {
                        stalled = Some(id);
                        break;
                    }
                }
            }
            if let Some(id) = stalled {
                self.remove(id);
            } else {
                break;
            }
        }
        self.tx
            .try_send(Event::Roster(self.state, 0))
            .map_err(|_| STALLED)
    }
    fn handle(&mut self, id: usize, epoch: u32, action: Action) -> ResultNet<()> {
        if epoch != self.state.generation {
            return Ok(());
        }
        if let Action::Input(packet) = action {
            if !self.state.playing {
                return Ok(());
            }
            let frame = u32::from_le_bytes(packet[..4].try_into().unwrap());
            if frame != self.frames[id] {
                if id == 0 {
                    return Err("FRAME ORDER ERROR");
                }
                self.remove(id);
                return self.publish();
            }
            self.frames[id] += 1;
            self.activity = Instant::now();
            let seat = self.state.seat(id);
            if id != 0 {
                self.tx
                    .try_send(Event::Input(epoch, seat, packet, 0))
                    .map_err(|_| STALLED)?;
            }
            let mut data = wire::input(seat, epoch, packet);
            for dest in 1..self.peers.len() {
                if dest == id {
                    continue;
                }
                let Some(peer) = &self.peers[dest] else {
                    continue;
                };
                // Two unused header bytes give each guest the host's view of
                // their clock offset. Echoing a sequence needs no wall clocks.
                if id == 0 {
                    let lead = (i64::from(self.frames[0]) - i64::from(self.frames[dest]))
                        .clamp(-100, 100) as i16;
                    data[2..4].copy_from_slice(&lead.to_le_bytes());
                }
                if peer.out.try_send(data).is_err() {
                    self.remove(dest);
                    return self.publish();
                }
            }
        } else if self.state.apply(id, action) {
            self.publish()?;
        }
        Ok(())
    }
    fn mail(&mut self, msg: Mail) -> ResultNet<()> {
        match msg {
            Mail::Join { hero, out, answer } => match self.state.add(hero) {
                Ok(id) => {
                    self.serial += 1;
                    if answer.send(Ok((id, self.serial))).is_ok() {
                        self.peers[id] = Some(Peer {
                            serial: self.serial,
                            out,
                        });
                        self.publish()?;
                    } else {
                        self.state.players[id] = None;
                    }
                }
                Err(reason) => {
                    let _ = answer.send(Err(reason));
                }
            },
            Mail::Action(id, serial, epoch, act) if self.current(id, serial) => {
                self.handle(id, epoch, act)?
            }
            Mail::Gone(id, serial) if self.current(id, serial) => {
                self.remove(id);
                self.publish()?;
            }
            _ => {}
        }
        Ok(())
    }
}

#[test]
fn host_relays_inputs_by_match_seat_after_a_guest_leaves() {
    let mut state = State::new(0, false);
    for hero in 1..4 {
        state.add(hero).unwrap();
    }
    state.remove(1);
    for id in [2, 3] {
        assert!(state.apply(id, Action::Ready(true)));
    }
    assert!(state.apply(0, Action::Start));
    let (tx, events) = mpsc::sync_channel(4);
    let (out, mut listener) = async_channel::channel(4);
    let (source, mut sender) = async_channel::channel(4);
    let mut host = Host {
        state,
        tx: &tx,
        peers: [
            None,
            None,
            Some(Peer { serial: 2, out }),
            Some(Peer {
                serial: 3,
                out: source,
            }),
            None,
            None,
        ],
        serial: 3,
        frames: [0; MAX_PLAYERS],
        activity: Instant::now(),
    };
    let epoch = state.generation;
    host.mail(Mail::Action(3, 3, epoch, Action::Input([0; 24])))
        .unwrap();
    assert!(sender.try_recv().is_err());
    let forwarded = wire::event(listener.try_recv().unwrap()).unwrap();
    for event in [events.try_recv().unwrap(), forwarded] {
        assert!(matches!(event, Event::Input(g, 2, _, _) if g == epoch));
    }
}

#[test]
fn six_seats_receive_five_inputs_each_after_teams_are_reassigned() {
    let mut state = State::new(0, true);
    for id in 1..MAX_PLAYERS {
        assert_eq!(state.add(id as u8), Ok(id));
    }
    assert!(state.apply(0, Action::Partner(5)));
    assert!(state.apply(0, Action::Partner(3)));
    for id in 1..MAX_PLAYERS {
        assert!(state.apply(id, Action::Ready(true)));
    }
    assert!(state.apply(0, Action::Start));
    let (tx, events) = mpsc::sync_channel(MAX_PLAYERS);
    let mut listeners = Vec::new();
    let mut host = Host {
        state,
        tx: &tx,
        peers: std::array::from_fn(|id| {
            if id == 0 {
                return None;
            }
            let (out, listener) = async_channel::channel(MAX_PLAYERS);
            listeners.push(listener);
            Some(Peer {
                serial: id as u64,
                out,
            })
        }),
        serial: 5,
        frames: [0; MAX_PLAYERS],
        activity: Instant::now(),
    };
    for frame in 0..3u32 {
        for id in 0..MAX_PLAYERS {
            let mut packet = [id as u8; 24];
            packet[..4].copy_from_slice(&frame.to_le_bytes());
            host.handle(id, state.generation, Action::Input(packet))
                .unwrap();
        }
        for dest in 0..MAX_PLAYERS {
            for sender in (0..MAX_PLAYERS).filter(|&id| id != dest) {
                let e = if dest == 0 {
                    events.try_recv().unwrap()
                } else {
                    wire::event(listeners[dest - 1].try_recv().unwrap()).unwrap()
                };
                let Event::Input(generation, seat, packet, _) = e else {
                    panic!("expected input")
                };
                assert_eq!(generation, state.generation);
                assert_eq!(seat, state.seat(sender));
                assert_eq!(packet[4], sender as u8);
                assert_eq!(packet[..4], frame.to_le_bytes());
            }
        }
    }
}

async fn peer(
    incoming: iroh::endpoint::Incoming,
    secret: [u8; 16],
    hub: async_channel::Sender<Mail>,
    ui: Inbox,
) -> ResultNet<()> {
    let welcome = async {
        let conn = incoming.await.map_err(|_| CLOSED)?;
        let (send, mut recv) = conn.accept_bi().await.map_err(|_| CLOSED)?;
        let mut hello = [0; 17];
        recv.read_exact(&mut hello).await.map_err(|_| CLOSED)?;
        if hello[..16] != secret || hello[16] >= crate::net::HERO_COUNT {
            return Err(BAD);
        }
        Ok((conn, send, recv, hello[16]))
    };
    let (conn, mut send, recv, hero) = timeout(Duration::from_secs(8), welcome)
        .await
        .map_err(|_| CLOSED)??;
    let (out, rx) = async_channel::channel(512);
    let (answer, result) = oneshot::channel();
    hub.send(Mail::Join { hero, out, answer })
        .await
        .map_err(|_| CLOSED)?;
    let (id, serial) = match result.await.map_err(|_| CLOSED)? {
        Ok(info) => info,
        Err(reason) => {
            let _ = timeout(Duration::from_secs(3), async {
                send.write_all(&wire::reject(reason)).await.ok()?;
                send.finish().ok()?;
                let _ = send.stopped().await;
                Some(())
            })
            .await;
            return Ok(());
        }
    };
    let forward = |data| {
        let (epoch, action) = wire::decode_action(data)?;
        hub.try_send(Mail::Action(id, serial, epoch, action))
            .map_err(|_| STALLED)
    };
    let status = |route| {
        let _ = ui.try_send(Event::Route(id, route));
    };
    let res = transport((conn, send, recv), rx, Some, forward, status).await;
    let _ = hub.send(Mail::Gone(id, serial)).await;
    res
}

pub(super) async fn serve(
    ep: &Endpoint,
    state: State,
    tx: &Inbox,
    mut local: Controls,
) -> ResultNet<()> {
    let mut secret = [0; 16];
    getrandom::fill(&mut secret).map_err(|_| "CANNOT CREATE ROOM")?;
    let directory = code::Directory::open(ep, secret).await?;
    let serve = directory.serve();
    tokio::pin!(serve);
    let mut host = Host {
        state,
        tx,
        peers: Default::default(),
        serial: 0,
        frames: [0; MAX_PLAYERS],
        activity: Instant::now(),
    };
    let (hub, mut inbox) = async_channel::channel(512);
    let mut tasks = JoinSet::new();
    tx.try_send(Event::Code(directory.code.display()))
        .map_err(|_| CLOSED)?;
    host.publish()?;
    let mut tick = time::interval(Duration::from_secs(1));
    loop {
        tokio::select! {
            result=&mut serve=>return result,
            Some((epoch,action))=local.recv()=>host.handle(0,epoch,action)?,
            Some(msg)=inbox.recv()=>host.mail(msg)?,
            incoming=ep.accept()=>{
                let incoming=incoming.ok_or(CLOSED)?;
                reap(&mut tasks).await;
                if tasks.len()<12 { tasks.spawn(peer(incoming,secret,hub.clone(),tx.clone())); }
                else {incoming.refuse();}
            }
            _=tick.tick()=>{
                // A suspended client can stop producing controls while its
                // transport still responds to heartbeats. Keep the room usable.
                if host.state.playing && host.activity.elapsed()>=Duration::from_secs(15) {
                    host.handle(0,host.state.generation,Action::Return)?;
                }
                if host.state.count()==1 && host.activity.elapsed()>=Duration::from_secs(30*60) {
                    return Err("LOBBY EXPIRED");
                }
            }
        }
    }
}
