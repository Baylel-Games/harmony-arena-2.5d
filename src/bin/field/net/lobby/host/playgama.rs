//! Bridge owns discovery and delivery. Keep the same host, roster, seat
//! assignment, frame checks and clock correction as the QUIC transport.
use super::*;
use std::cell::RefCell;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = aforPG)]
    fn open(code: &str, hero: u8) -> u32;
    #[wasm_bindgen(js_namespace = aforPG)]
    fn leave(handle: u32);
    #[wasm_bindgen(js_namespace = aforPG)]
    fn poll(handle: u32) -> String;
    #[wasm_bindgen(js_namespace = aforPG)]
    fn send(handle: u32, player: &str, data: &[u8]) -> bool;
    #[wasm_bindgen(js_namespace = aforPG)]
    fn available() -> bool;
}

pub struct Code(String);
impl Code {
    pub fn parse(text: &str) -> ResultNet<Self> {
        let s = text.trim().replace('-', "").to_ascii_uppercase();
        if s.len() != CODE_LEN || !s.bytes().all(|c| c.is_ascii_alphanumeric()) {
            return Err("CHECK YOUR CODE");
        }
        Ok(Self(s))
    }
    pub fn display(&self) -> String {
        self.0.clone()
    }
}

#[derive(serde::Deserialize)]
enum Message {
    Created(String),
    Join(String, u8),
    Gone(String),
    Data(String, Wire),
    Error(String),
}

struct Guest {
    player: String,
    serial: u64,
    rx: async_channel::Receiver<Wire>,
}

struct Channel {
    handle: u32,
    tx: Inbox,
    host: Option<Host>,
    guests: [Option<Guest>; 4],
}

impl Channel {
    fn send(&self, player: &str, data: Wire) -> ResultNet<()> {
        send(self.handle, player, &data)
            .then_some(())
            .ok_or(STALLED)
    }

    fn flush(&mut self) -> ResultNet<()> {
        for guest in self.guests.iter_mut().flatten() {
            while let Ok(bytes) = guest.rx.try_recv() {
                if !send(self.handle, &guest.player, &bytes) {
                    return Err(STALLED);
                }
            }
        }
        Ok(())
    }

    fn connected(&self, id: usize) -> ResultNet<()> {
        // Bridge does not expose a measured round trip time.
        self.tx
            .try_send(Event::Route(
                id,
                Route {
                    ms: 0,
                    direct: false,
                    region: "PLAYGAMA",
                },
            ))
            .map_err(|_| STALLED)
    }

    fn receive(&mut self, msg: Message) -> ResultNet<()> {
        if let Message::Error(reason) = &msg {
            return Err(match reason.as_str() {
                "host" => GONE,
                "full" => FULL,
                "closed" => IN_GAME,
                "missing" => "LOBBY NOT FOUND",
                "timeout" => "JOIN TIMEOUT",
                _ => "PLAYGAMA CONNECTION LOST",
            });
        }
        let Some(host) = &mut self.host else {
            // The JS adapter accepts packets only from the original room host.
            if let Message::Data(_, bytes) = msg {
                let event = wire::event(bytes)?;
                if matches!(event, Event::Roster(_, _)) {
                    self.connected(0)?;
                }
                self.tx.try_send(event).map_err(|_| STALLED)?;
            }
            return Ok(());
        };
        let find = |player: &str| {
            self.guests
                .iter()
                .position(|g| g.as_ref().is_some_and(|g| g.player == player))
        };
        match msg {
            Message::Created(code) => {
                self.tx
                    .try_send(Event::Code(Code::parse(&code)?.display()))
                    .map_err(|_| STALLED)?;
                host.publish()?;
            }
            Message::Join(player, hero) if find(&player).is_none() => {
                let (out, rx) = async_channel::channel(256);
                let (answer, mut result) = oneshot::channel();
                host.mail(Mail::Join { hero, out, answer })?;
                match result.try_recv().map_err(|_| STALLED)? {
                    Ok((id, serial)) => {
                        self.guests[id] = Some(Guest { player, serial, rx });
                        self.connected(id)?;
                    }
                    Err(reason) => return self.send(&player, wire::reject(reason)),
                }
            }
            Message::Gone(player) => {
                if let Some(id) = find(&player) {
                    let guest = self.guests[id].take().unwrap();
                    host.mail(Mail::Gone(id, guest.serial))?;
                }
            }
            Message::Data(player, bytes) => {
                if let Some(id) = find(&player) {
                    let serial = self.guests[id].as_ref().unwrap().serial;
                    if let Ok((epoch, action)) = wire::decode_action(bytes) {
                        host.mail(Mail::Action(id, serial, epoch, action))?;
                    }
                }
            }
            _ => {}
        }
        self.flush()
    }

    fn pump(&mut self) -> ResultNet<()> {
        // Do bounded work even if a background tab wakes up with a backlog.
        for _ in 0..256 {
            let item = poll(self.handle);
            if item.is_empty() {
                break;
            }
            self.receive(serde_json::from_str(&item).map_err(|_| BAD)?)?;
        }
        if let Some(host) = &mut self.host {
            if host.state.playing && host.activity.elapsed() >= Duration::from_secs(15) {
                host.handle(0, host.state.generation, Action::Return)?;
                self.flush()?;
            }
        }
        Ok(())
    }
}

pub struct Events {
    channel: RefCell<Channel>,
    rx: mpsc::Receiver<Event>,
}
impl Events {
    pub fn try_recv(&self) -> Result<Event, mpsc::TryRecvError> {
        if let Ok(event) = self.rx.try_recv() {
            return Ok(event);
        }
        if let Err(reason) = self.channel.borrow_mut().pump() {
            return Ok(Event::Error(reason));
        }
        self.rx.try_recv()
    }
}

pub struct Lobby {
    pub events: Events,
}
impl Drop for Lobby {
    fn drop(&mut self) {
        leave(self.events.channel.get_mut().handle);
    }
}
impl Lobby {
    pub fn host(hero: u8, siege: bool, _: bool) -> ResultNet<Self> {
        Self::connect(hero, siege, "")
    }
    pub fn join(hero: u8, code: &str, _: bool) -> ResultNet<Self> {
        Self::connect(hero, false, &Code::parse(code)?.display())
    }
    fn connect(hero: u8, siege: bool, code: &str) -> ResultNet<Self> {
        if !available() || hero >= HERO_COUNT {
            return Err("ROOMS UNAVAILABLE");
        }
        let (tx, rx) = mpsc::sync_channel(512);
        let host = code.is_empty().then(|| Host {
            state: State::new(hero, siege),
            tx: tx.clone(),
            peers: Default::default(),
            serial: 0,
            frames: [0; 4],
            activity: Instant::now(),
        });
        let channel = RefCell::new(Channel {
            handle: open(code, hero),
            tx,
            host,
            guests: Default::default(),
        });
        Ok(Self {
            events: Events { channel, rx },
        })
    }
    pub fn send(&self, epoch: u32, action: Action) -> ResultNet<()> {
        let mut channel = self.events.channel.borrow_mut();
        if let Some(host) = &mut channel.host {
            host.handle(0, epoch, action)?;
            channel.flush()
        } else if let Some(bytes) = wire::request(epoch, action) {
            channel.send("", bytes)
        } else {
            Ok(())
        }
    }
}
