//! Code rooms for up to six players. Guests dial only the host. The host
//! assigns stable player ids, commits the roster before forwarding controls,
//! and sends an ordered, sender-tagged copy of each input to every other peer.
use super::*;
mod code;
mod host;
mod state;
mod wire;
pub use code::Code;
pub use state::{Action, Member, State};
use wire::Wire;

pub(crate) const MAX_PLAYERS: usize = 6;

const GAME: &[u8] = b"baylel/harmony-arena/lobby/48";
// Public matches have a separate admission handshake. A private room
// code alone can never grant a seat in a match made by the queue.
const QUICK: &[u8] = b"baylel/harmony-arena/quick/48";
#[derive(Clone, serde::Deserialize)]
pub(crate) struct Lineup {
    pub heroes: Vec<u8>,
    pub human_mask: u8,
    pub seat: usize,
    // UUIDs for the host, or just this client's own one-use seat pass.
    pub passes: Vec<String>,
    pub code: Option<String>,
}
impl Lineup {
    #[cfg(any(test, target_arch = "wasm32"))]
    pub fn valid(&self) -> bool {
        matches!(self.heroes.len(), 2 | 4 | 6)
            && self.human_mask & 1 == 1
            && self.human_mask.count_ones() >= 2
            && self.human_mask >> self.heroes.len() == 0
            && self.seat < self.heroes.len()
            && self.human_mask & (1 << self.seat) != 0
            && self.heroes.iter().all(|&h| h < crate::net::HERO_COUNT)
            && self.passes.len()
                == if self.seat == 0 {
                    self.heroes.len() - 1
                } else {
                    1
                }
            && self.passes.iter().enumerate().all(|(i, p)| {
                if self.seat == 0 && self.human_mask & (2 << i) == 0 {
                    p.is_empty()
                } else {
                    p.len() == 36 && p.is_ascii()
                }
            })
            && (self.seat == 0) == self.code.is_none()
            && self.state().unique_heroes()
    }
    pub fn state(&self) -> State {
        let siege = self.heroes.len() > 2;
        let mut state = State::new(self.heroes[0], siege);
        state.four = siege;
        for (i, &hero) in self.heroes.iter().enumerate() {
            state.players[i] = Some(Member { hero, ready: true });
        }
        state
    }
}
const FULL: &str = "LOBBY FULL";
const IN_GAME: &str = "MATCH IN PROGRESS";
const GONE: &str = "HOST DISCONNECTED";
const STALLED: &str = "CONNECTION STALLED";

pub enum Event {
    Code(String),
    Roster(State, usize),
    Route(usize, Route),
    Input(u32, usize, Packet, i16),
    Error(&'static str),
}

type Inbox = mpsc::SyncSender<Event>;
type Controls = async_channel::Receiver<(u32, Action)>;
type ResultNet<T> = Result<T, &'static str>;

pub struct Lobby {
    pub events: mpsc::Receiver<Event>,
    outbound: async_channel::Sender<(u32, Action)>,
    stop: Option<oneshot::Sender<()>>,
}

impl Drop for Lobby {
    fn drop(&mut self) {
        if let Some(stop) = self.stop.take() {
            let _ = stop.send(());
        }
    }
}

impl Lobby {
    pub fn host(hero: u8, siege: bool, relay_only: bool) -> ResultNet<Self> {
        Self::open(hero, None, siege, relay_only, None)
    }
    pub fn join(hero: u8, code: &str, relay_only: bool) -> ResultNet<Self> {
        Self::open(hero, Some(Code::parse(code)?), false, relay_only, None)
    }
    #[cfg(target_arch = "wasm32")]
    pub fn matched(line: &Lineup) -> ResultNet<Self> {
        if !line.valid() {
            return Err(BAD);
        }
        let code = line.code.as_deref().map(Code::parse).transpose()?;
        Self::open(
            line.heroes[line.seat],
            code,
            line.heroes.len() > 2,
            true,
            Some(line.clone()),
        )
    }
    pub fn send(&self, generation: u32, action: Action) -> ResultNet<()> {
        self.outbound
            .try_send((generation, action))
            .map_err(|_| STALLED)
    }
    fn open(
        hero: u8,
        code: Option<Code>,
        siege: bool,
        relay_only: bool,
        line: Option<Lineup>,
    ) -> ResultNet<Self> {
        if hero >= crate::net::HERO_COUNT {
            return Err("CHOOSE A HERO");
        }
        #[cfg(test)]
        let relay_only = relay_only || std::env::var_os("ARENA_VIA_RELAY").is_some();
        let (tx, events) = mpsc::sync_channel(512);
        let (outbound, rx) = async_channel::channel(128);
        let (stop, mut cancel) = oneshot::channel();
        let unavailable = tx.clone();
        launch(
            "arena-lobby",
            move || {
                let _ = unavailable.try_send(Event::Error("NETWORK UNAVAILABLE"));
            },
            move || async move {
                let protocol = if line.is_some() { QUICK } else { GAME };
                let open = async {
                    let relay = match code {
                        Some(c) => c.relay(),
                        None => nearest_relay().await,
                    };
                    bind_game(relay, protocol, relay_only).await
                };
                let ep = tokio::select! {
                    _=&mut cancel=>return,
                    res=open=>match res {
                        Ok(ep)=>ep, Err(e)=>{ let _=tx.try_send(Event::Error(e));return; }
                    }
                };
                let run = async {
                    if let Some(c) = code {
                        guest(&ep, c, hero, &tx, rx, line.as_ref()).await
                    } else {
                        let state = line
                            .as_ref()
                            .map_or_else(|| State::new(hero, siege), Lineup::state);
                        host::serve(&ep, state, &tx, rx, line).await
                    }
                };
                let result = tokio::select! {_=cancel=>Ok(()),res=run=>res};
                if let Err(e) = result {
                    let _ = tx.try_send(Event::Error(e));
                }
                let _ = timeout(Duration::from_secs(2), ep.close()).await;
            },
        )?;
        Ok(Self {
            events,
            outbound,
            stop: Some(stop),
        })
    }
}

// One reader and one writer per connection. Never cancel and restart a
// partially read frame when the other direction has data ready to send.
async fn transport<T>(
    (conn, mut send, mut recv): (Connection, SendStream, RecvStream),
    mut outbound: async_channel::Receiver<T>,
    encode: impl Fn(T) -> Option<Wire>,
    mut incoming: impl FnMut(Wire) -> ResultNet<()>,
    route: impl Fn(Route),
) -> ResultNet<()> {
    let reader = async {
        loop {
            let mut data = [0; 32];
            timeout(Duration::from_secs(12), recv.read_exact(&mut data))
                .await
                .map_err(|_| "CONNECTION TIMEOUT")?
                .map_err(|_| GONE)?;
            if data != wire::PING {
                incoming(data)?;
            }
        }
        #[allow(unreachable_code)]
        Ok::<(), &'static str>(())
    };
    let relayed = std::sync::atomic::AtomicBool::new(false);
    use std::sync::atomic::Ordering::Relaxed;
    let writer = async {
        let mut next = Instant::now();
        let mut batch = Vec::with_capacity(768);
        loop {
            let data = match timeout(Duration::from_secs(2), outbound.recv()).await {
                Err(_) => wire::PING,
                Ok(None) => return Ok(()),
                Ok(Some(item)) => match encode(item) {
                    Some(data) => data,
                    None => continue,
                },
            };
            // A host has up to five independent input sources for each guest.
            // Combine short relay writes to avoid building a queue of tiny
            // QUIC packets. Direct paths and lobby controls need no timer.
            if data[0] == wire::INPUT && relayed.load(Relaxed) && next > Instant::now() {
                time::sleep_until(next).await;
            }
            batch.clear();
            batch.extend_from_slice(&data);
            while batch.len() < 768 {
                let Ok(item) = outbound.try_recv() else {
                    break;
                };
                if let Some(frame) = encode(item) {
                    batch.extend_from_slice(&frame);
                }
            }
            next = Instant::now() + Duration::from_millis(25);
            timeout(Duration::from_secs(10), send.write_all(&batch))
                .await
                .map_err(|_| STALLED)?
                .map_err(|_| GONE)?;
        }
    };
    let paths = async {
        loop {
            if let Some(p) = conn.paths().iter().find(|p| p.is_selected()) {
                relayed.store(!p.remote_addr().is_ip(), Relaxed);
                route(Route::observed(p.remote_addr(), p.rtt()));
            }
            time::sleep(Duration::from_millis(500)).await;
        }
    };
    tokio::select! {result=reader=>result,result=writer=>result,_=paths=>Ok(())}
}

async fn guest(
    ep: &Endpoint,
    code: Code,
    hero: u8,
    tx: &Inbox,
    rx: Controls,
    line: Option<&Lineup>,
) -> ResultNet<()> {
    let establish = async {
        let invite = code.lookup(ep).await?;
        let conn = ep
            .connect(invite.remote, if line.is_some() { QUICK } else { GAME })
            .await
            .map_err(|_| "LOBBY NOT FOUND")?;
        let (mut send, recv) = conn.open_bi().await.map_err(|_| GONE)?;
        let mut hello = [0; 17];
        hello[..16].copy_from_slice(&invite.secret);
        hello[16] = hero;
        send.write_all(&hello).await.map_err(|_| GONE)?;
        if let Some(line) = line {
            send.write_all(line.passes[0].as_bytes())
                .await
                .map_err(|_| GONE)?;
        }
        Ok::<_, &'static str>((conn, send, recv))
    };
    let pipe = timeout(Duration::from_secs(22), establish)
        .await
        .map_err(|_| "JOIN TIMEOUT")??;
    let forward = |data| {
        let event = wire::event(data)?;
        if let (Some(line), Event::Roster(s, id)) = (line, &event) {
            let mut expected = line.state();
            expected.apply(0, Action::Start);
            if *id != line.seat || *s != expected {
                return Err(BAD);
            }
        }
        tx.try_send(event).map_err(|_| STALLED)
    };
    let status = |route| {
        let _ = tx.try_send(Event::Route(0, route));
    };
    tokio::select! {
        result=transport(pipe,rx,|(epoch,action)|wire::request(epoch,action),forward,status)=>result,
        _=async {while let Some(incoming)=ep.accept().await {incoming.refuse();}}=>Err(GONE),
    }
}

#[cfg(test)]
mod tests;
