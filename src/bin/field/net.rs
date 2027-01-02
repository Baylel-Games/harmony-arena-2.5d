//! Private match transport. No account, discovery publication, permanent keys,
//! arbitrary URLs or port forwarding. A fresh game endpoint for each room.
//! One ordered QUIC stream in each direction keeps button edges exactly once.
pub mod lobby;
use base64::{engine::general_purpose::URL_SAFE_NO_PAD as B64, Engine};
use iroh::{
    endpoint::{presets, Connection, RecvStream, SendStream},
    Endpoint, EndpointAddr, EndpointId, RelayMode, RelayUrl,
};
use n0_future::{
    task::JoinSet,
    time::{self, timeout, Duration, Instant},
};
use std::{future::Future, sync::mpsc};
use tokio::sync::{mpsc as async_channel, oneshot};

// The desktop game keeps each room on its own thread. A browser page has one
// thread, so the same future runs on the page's own event loop instead.
#[cfg(not(target_arch = "wasm32"))]
fn launch<F: Future<Output = ()>>(
    name: &str,
    failed: impl FnOnce() + Send + 'static,
    task: impl FnOnce() -> F + Send + 'static,
) -> Result<(), &'static str> {
    std::thread::Builder::new()
        .name(name.into())
        .spawn(move || {
            match tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
            {
                Ok(runtime) => runtime.block_on(task()),
                Err(_) => failed(),
            }
        })
        .map(|_| ())
        .map_err(|_| "NETWORK UNAVAILABLE")
}
#[cfg(target_arch = "wasm32")]
fn launch<F: Future<Output = ()> + 'static>(
    _name: &str,
    _failed: impl FnOnce(),
    task: impl FnOnce() -> F,
) -> Result<(), &'static str> {
    wasm_bindgen_futures::spawn_local(task());
    Ok(())
}
// Collect finished connection tasks without waiting for the running ones.
async fn reap<T: 'static>(tasks: &mut JoinSet<T>) {
    while let Some(Some(_)) = n0_future::future::poll_once(tasks.join_next()).await {}
}

const HERO_COUNT: u8 = crate::roster::HEROES.len() as u8;
// Both platforms must agree on hero indices and simulation rules.
const ALPN: &[u8] = b"baylel/harmony-arena/duel/48";
pub(crate) const PREFIX: &str = "HA48-";
pub(crate) const TWIN_PREFIX: &str = "TG49-";
pub(crate) const INVITE_PAYLOAD_LEN: usize = 66;
pub(crate) const OLD_INVITE: &str = "OLD INVITE / UPDATE BOTH GAMES";
// Leave four bits for hero IDs.
const TWIN_FLAG: u8 = 1 << 4;
const _: () = assert!(HERO_COUNT <= TWIN_FLAG);
fn agrees(local: u8, remote: u8) -> bool {
    remote & !TWIN_FLAG < crate::net::HERO_COUNT && (remote & TWIN_FLAG) == (local & TWIN_FLAG)
}
const BAD: &str = "INVALID INVITE";
const WAIT: &str = "NO RELAY. CHECK INTERNET";
const CLOSED: &str = "PEER DISCONNECTED";
pub const BYTES: usize = 24;
pub type Packet = [u8; BYTES];

#[derive(Clone, Copy, Debug)]
pub struct Route {
    pub ms: u16,
    pub direct: bool,
    pub region: &'static str,
}

impl Route {
    fn observed(addr: &iroh::TransportAddr, rtt: Duration) -> Self {
        let region = match addr {
            iroh::TransportAddr::Relay(url) => match url.host_str().unwrap_or("").split('-').next()
            {
                Some("euc1") => "EU",
                Some("use1" | "usw1") => "US",
                Some("aps1") => "AP",
                _ => "",
            },
            _ => "",
        };
        let ms = if rtt.as_millis() == 0 {
            0
        } else {
            (rtt.as_secs_f64() * 1000.).round().min(9999.) as u16
        };
        Self {
            ms,
            direct: addr.is_ip(),
            region,
        }
    }
}
pub enum Notice {
    Invite(String),
    Ready(u8),
    Route(Route),
    Frame(Packet),
    Error(&'static str),
}
pub struct Link {
    pub siege: bool,
    pub from_net: mpsc::Receiver<Notice>,
    to_net: async_channel::Sender<Packet>,
    stop: Option<oneshot::Sender<()>>,
}
impl Drop for Link {
    fn drop(&mut self) {
        if let Some(stop) = self.stop.take() {
            let _ = stop.send(());
        }
    }
}
enum Role {
    Host,
    Guest(Invite),
}
struct Invite {
    siege: bool,
    remote: EndpointAddr,
    secret: [u8; 16],
}

// Only allow the configured public relays. A pasted invitation must not be
// able to choose a URL, a local service, or a file on the guest's machine.
fn relays() -> Vec<RelayUrl> {
    let mut list = RelayMode::Default.relay_map().urls::<Vec<_>>();
    list.sort();
    list
}
// Compare the TCP handshakes *after* DNS resolution so a cached answer
// cannot make a distant relay win. Only use the four built-in endpoints.
#[cfg(not(target_arch = "wasm32"))]
async fn nearest_relay() -> Option<RelayUrl> {
    let mut tasks = JoinSet::new();
    for url in relays() {
        tasks.spawn(async move {
            let host = url.host_str()?;
            let addresses: Vec<_> = tokio::net::lookup_host((host, 443)).await.ok()?.collect();
            let start = Instant::now();
            let _stream = tokio::net::TcpStream::connect(&addresses[..]).await.ok()?;
            Some((start.elapsed(), url))
        });
    }
    let until = Instant::now() + Duration::from_millis(950);
    let mut samples = Vec::new();
    while let Ok(Some(outcome)) = tokio::time::timeout_at(until, tasks.join_next()).await {
        if let Ok(Some(sample)) = outcome {
            samples.push(sample);
        }
    }
    samples.into_iter().min().map(|(_, url)| url)
}
// A page cannot open raw TCP connections. iroh measures the relays itself.
#[cfg(target_arch = "wasm32")]
async fn nearest_relay() -> Option<RelayUrl> {
    None
}

async fn connect_endpoint(role: &Role, relay_only: bool) -> Result<Endpoint, &'static str> {
    // Both clients use the same rendezvous. Direct IP transports stay
    // enabled throughout a normal match, including during relay fallback.
    let preferred = match role {
        Role::Host => nearest_relay().await,
        Role::Guest(invite) => invite.remote.relay_urls().next().cloned(),
    };
    bind_game(preferred, ALPN, relay_only).await
}
async fn bind_game(
    preferred: Option<RelayUrl>,
    alpn: &[u8],
    relay_only: bool,
) -> Result<Endpoint, &'static str> {
    let mode = preferred
        .clone()
        .map(|url| RelayMode::custom([url]))
        .unwrap_or(RelayMode::Default);
    let builder = Endpoint::builder(presets::Minimal)
        .relay_mode(mode)
        .alpns(vec![alpn.to_vec()]);
    #[cfg(not(target_arch = "wasm32"))]
    let builder = if relay_only {
        builder.clear_ip_transports()
    } else {
        builder
    };
    // A browser has no IP transports to clear: every path is a relay.
    #[cfg(target_arch = "wasm32")]
    let _ = relay_only;
    let ep = builder.bind().await.map_err(|_| "NETWORK UNAVAILABLE")?;
    // A reachable TCP port need not have a working relay service. Keep
    // iroh's original set as fallback, with the original 18s time budget.
    let remaining = if let Some(first) = preferred {
        if timeout(Duration::from_secs(6), ep.online()).await.is_ok() {
            return Ok(ep);
        }
        for url in relays().into_iter().filter(|url| *url != first) {
            ep.insert_relay(url.clone(), std::sync::Arc::new(url.into()))
                .await;
        }
        12
    } else {
        18
    };
    timeout(Duration::from_secs(remaining), ep.online())
        .await
        .map_err(|_| WAIT)?;
    Ok(ep)
}
// Older builds use different simulation rules. Catch stale long invites
// both in the join dialog and in the short-code directory's response.
pub(crate) fn old_invite(text: &str) -> bool {
    [
        "HA1-", "HA2-", "HA3-", "HA4-", "HA5-", "HA6-", "HA7-", "HA8-", "HA9-", "HA10-",
        "HA11-", "HA12-", "HA13-", "HA14-", "HA15-", "HA16-", "TG1-", "TG2-", "TG3-", "TG4-",
        "TG5-", "TG6-", "TG7-", "TG8-", "TG9-", "TG10-", "TG11-", "TG12-", "TG13-", "TG14-",
        "TG15-", "HA17-", "TG16-", "HA18-", "TG17-", "HA19-", "TG18-", "TG19-", "TG20-",
        "HA20-", "TG21-", "HA21-", "TG22-", "HA22-", "TG23-", "HA23-", "TG24-", "HA24-",
        "TG25-", "HA25-", "TG26-", "HA26-", "TG27-", "HA27-", "TG28-", "HA28-", "TG29-",
        "HA29-", "TG30-", "HA30-", "TG31-", "HA31-", "TG32-", "HA32-", "TG33-", "HA33-",
        "TG34-", "HA34-", "TG35-", "HA35-", "TG36-", "HA36-", "TG37-", "HA37-", "TG38-",
        "HA38-", "TG39-", "HA39-", "TG40-", "HA40-", "TG41-", "HA41-", "TG42-", "HA42-", "TG43-",
        "HA43-", "TG44-", "HA44-", "TG45-", "HA45-", "TG46-", "HA46-", "TG47-", "HA47-", "TG48-",
    ]
    .iter()
    .any(|old| text.starts_with(old))
}
impl Invite {
    fn parse(text: &str) -> Result<Self, &'static str> {
        let text = text.trim();
        if old_invite(text) {
            return Err(OLD_INVITE);
        }
        let siege = text.starts_with(TWIN_PREFIX);
        let b = text
            .strip_prefix(if siege { TWIN_PREFIX } else { PREFIX })
            .ok_or(BAD)?;
        if b.len() != INVITE_PAYLOAD_LEN {
            return Err(BAD);
        }
        let raw = B64.decode(b).map_err(|_| BAD)?;
        if raw.len() != 49 {
            return Err(BAD);
        }
        let relay = relays().get(raw[0] as usize).cloned().ok_or(BAD)?;
        let key = EndpointId::from_bytes(raw[1..33].try_into().unwrap()).map_err(|_| BAD)?;
        Ok(Self {
            siege,
            remote: EndpointAddr::new(key).with_relay_url(relay),
            secret: raw[33..].try_into().unwrap(),
        })
    }
    fn issue(addr: &EndpointAddr, secret: [u8; 16]) -> Result<String, &'static str> {
        let urls = relays();
        let n = addr
            .relay_urls()
            .find_map(|url| urls.iter().position(|u| u == url))
            .ok_or(WAIT)?;
        let mut bytes = [0; 49];
        bytes[0] = n.try_into().map_err(|_| WAIT)?;
        bytes[1..33].copy_from_slice(addr.id.as_bytes());
        bytes[33..].copy_from_slice(&secret);
        Ok(format!("{PREFIX}{}", B64.encode(bytes)))
    }
}
impl Link {
    pub fn host(hero: u8, relay_only: bool) -> Result<Self, &'static str> {
        Self::start(Role::Host, hero, relay_only, false)
    }
    pub fn host_siege(hero: u8, relay_only: bool) -> Result<Self, &'static str> {
        Self::start(Role::Host, hero, relay_only, true)
    }
    pub fn join(code: &str, hero: u8, relay_only: bool) -> Result<Self, &'static str> {
        let invite = Invite::parse(code)?;
        let siege = invite.siege;
        Self::start(Role::Guest(invite), hero, relay_only, siege)
    }
    pub fn send(&self, packet: Packet) -> Result<(), &'static str> {
        self.to_net
            .try_send(packet)
            .map_err(|_| "CONNECTION STALLED")
    }
    fn start(role: Role, hero: u8, relay_only: bool, siege: bool) -> Result<Self, &'static str> {
        if hero >= crate::net::HERO_COUNT {
            return Err("CHOOSE A HERO");
        }
        let hero = hero | if siege { TWIN_FLAG } else { 0 };
        let (tx, from_net) = mpsc::sync_channel(128);
        let (to_net, rx) = async_channel::channel(64);
        let (stop, cancel) = oneshot::channel();
        let unavailable = tx.clone();
        launch(
            "arena-link",
            move || {
                let _ = unavailable.try_send(Notice::Error("NETWORK UNAVAILABLE"));
            },
            move || async move {
                let mut cancel = cancel;
                let ep = tokio::select! {
                    _=&mut cancel=>return,
                    res=connect_endpoint(&role,relay_only)=>match res {
                        Ok(ep)=>ep,
                        Err(e)=>{let _=tx.try_send(Notice::Error(e));return}
                    }
                };
                let result = tokio::select! {
                    _=cancel=>Ok(()),
                    v=run(&ep,role,hero,&tx,rx)=>v
                };
                if let Err(e) = result {
                    let _ = tx.try_send(Notice::Error(e));
                }
                let _ = timeout(Duration::from_secs(2), ep.close()).await;
            },
        )?;
        Ok(Self {
            siege,
            from_net,
            to_net,
            stop: Some(stop),
        })
    }
}
type Pipe = (Connection, SendStream, RecvStream, u8);
async fn admit(ep: &Endpoint, secret: [u8; 16], hero: u8) -> Result<Pipe, &'static str> {
    loop {
        let incoming = ep.accept().await.ok_or(CLOSED)?;
        let attempt = async {
            let conn = incoming.await.ok()?;
            let (mut send, mut recv) = conn.accept_bi().await.ok()?;
            let mut hello = [0; 17];
            recv.read_exact(&mut hello).await.ok()?;
            if hello[..16] != secret || !agrees(hero, hello[16]) {
                conn.close(0u32.into(), b"invalid invite");
                return None;
            }
            send.write_all(&[hero]).await.ok()?;
            Some((conn, send, recv, hello[16]))
        };
        if let Ok(Some(peer)) = timeout(Duration::from_secs(6), attempt).await {
            return Ok(peer);
        }
    }
}
async fn dial(ep: &Endpoint, invite: Invite, hero: u8) -> Result<Pipe, &'static str> {
    let conn = ep
        .connect(invite.remote, ALPN)
        .await
        .map_err(|_| "ROOM UNAVAILABLE")?;
    let (mut send, mut recv) = conn.open_bi().await.map_err(|_| CLOSED)?;
    let mut hello = [0; 17];
    hello[..16].copy_from_slice(&invite.secret);
    hello[16] = hero;
    send.write_all(&hello).await.map_err(|_| CLOSED)?;
    let mut remote = [0; 1];
    recv.read_exact(&mut remote)
        .await
        .map_err(|_| "ROOM CLOSED OR FULL")?;
    if !agrees(hero, remote[0]) {
        return Err(BAD);
    }
    Ok((conn, send, recv, remote[0]))
}
async fn run(
    ep: &Endpoint,
    role: Role,
    hero: u8,
    tx: &mpsc::SyncSender<Notice>,
    mut rx: async_channel::Receiver<Packet>,
) -> Result<(), &'static str> {
    let (conn, mut send, mut recv, remote) = match role {
        Role::Host => {
            let mut secret = [0; 16];
            getrandom::fill(&mut secret).map_err(|_| "CANNOT CREATE ROOM")?;
            let mut code = Invite::issue(&ep.addr(), secret)?;
            if hero & TWIN_FLAG != 0 {
                code = code.replacen(PREFIX, TWIN_PREFIX, 1);
            }
            tx.try_send(Notice::Invite(code)).map_err(|_| CLOSED)?;
            timeout(Duration::from_secs(600), admit(ep, secret, hero))
                .await
                .map_err(|_| "ROOM EXPIRED")??
        }
        Role::Guest(invite) => timeout(Duration::from_secs(22), dial(ep, invite, hero))
            .await
            .map_err(|_| "JOIN TIMEOUT")??,
    };
    tx.try_send(Notice::Ready(remote & !TWIN_FLAG))
        .map_err(|_| CLOSED)?;
    // The receive future is kept alive even while we send. Dropping
    // read_exact on a partial frame would shift every subsequent input.
    let reader = async {
        loop {
            let mut data = [0; BYTES];
            timeout(Duration::from_secs(10), recv.read_exact(&mut data))
                .await
                .map_err(|_| "CONNECTION TIMEOUT")?
                .map_err(|_| CLOSED)?;
            tx.try_send(Notice::Frame(data))
                .map_err(|_| "PEER TOO FAR AHEAD")?;
        }
        #[allow(unreachable_code)]
        Ok::<(), &'static str>(())
    };
    let writer = async {
        while let Some(data) = rx.recv().await {
            send.write_all(&data).await.map_err(|_| CLOSED)?;
        }
        Ok(())
    };
    let status = async {
        loop {
            if let Some(path) = conn.paths().iter().find(|p| p.is_selected()) {
                let info = Route::observed(path.remote_addr(), path.rtt());
                let _ = tx.try_send(Notice::Route(info));
            }
            time::sleep(Duration::from_millis(500)).await;
        }
    };
    tokio::select! {
        result=reader=>result,
        result=writer=>result,
        _=status=>Ok(()),
        _=conn.closed()=>Err(CLOSED),
        _=async{while let Some(incoming)=ep.accept().await{incoming.refuse();}}=>Err(CLOSED),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn both_ends_must_select_the_same_rules_and_a_known_hero() {
        for h in 0..HERO_COUNT {
            for other in 0..=u8::MAX {
                assert_eq!(agrees(h, other), other < HERO_COUNT);
                assert_eq!(
                    agrees(h | TWIN_FLAG, other),
                    (TWIN_FLAG..TWIN_FLAG + HERO_COUNT).contains(&other)
                );
            }
        }
        assert_eq!(BYTES, 24);
    }

    #[test]
    fn old_room_codes_require_the_updated_game_on_both_sides() {
        for prefix in [
            "HA1-", "HA2-", "HA3-", "HA4-", "HA5-", "HA6-", "HA7-", "HA8-", "HA9-", "HA10-",
            "HA11-", "HA12-", "HA13-", "HA14-", "HA15-", "HA16-", "TG1-", "TG2-", "TG3-", "TG4-",
            "TG5-", "TG6-", "TG7-", "TG8-", "TG9-", "TG10-", "TG11-", "TG12-", "TG13-", "TG14-",
            "TG15-", "HA17-", "TG16-", "HA18-", "TG17-", "HA19-", "TG18-", "TG19-", "TG20-",
            "HA20-", "TG21-", "HA21-", "TG22-", "HA22-", "TG23-", "HA23-", "TG24-", "HA24-",
            "TG25-", "HA25-", "TG26-", "HA26-", "TG27-", "HA27-", "TG28-", "HA28-", "TG29-",
            "HA29-", "TG30-", "HA30-", "TG31-", "HA31-", "TG32-", "HA32-", "TG33-", "HA33-",
            "TG34-", "HA34-", "TG35-", "HA35-", "TG36-", "HA36-", "TG37-", "HA37-", "TG38-",
            "HA38-", "TG39-", "HA39-", "TG40-", "HA40-", "TG41-", "HA41-", "TG42-", "HA42-", "TG43-",
            "HA43-", "TG44-", "HA44-", "TG45-", "HA45-", "TG46-", "HA46-", "TG47-", "HA47-", "TG48-",
        ] {
            let code = format!(" {prefix}{} ", "A".repeat(66));
            assert_eq!(
                Invite::parse(&code).err(),
                Some("OLD INVITE / UPDATE BOTH GAMES")
            );
        }
    }

    #[test]
    fn both_platforms_use_the_same_invites_and_hero_ids() {
        assert_eq!(HERO_COUNT, 12);
        assert_eq!(crate::roster::Hero::Boran as u8, 10);
        let id = iroh::SecretKey::from_bytes(&[41; 32]).public();
        let addr = EndpointAddr::new(id).with_relay_url(relays().remove(0));
        let code = Invite::issue(&addr, [42; 16]).unwrap();
        assert!(code.starts_with("HA48-"));
        for (prefix, siege) in [("HA48-", false), ("TG49-", true)] {
            let ticket = code.replacen("HA48-", prefix, 1);
            assert_eq!(ticket.len(), 5 + INVITE_PAYLOAD_LEN);
            let invite = Invite::parse(&ticket).unwrap();
            assert_eq!(invite.siege, siege);
            assert_eq!(invite.remote.id, id);
            assert_eq!(invite.secret, [42; 16]);
        }
    }

    #[test]
    fn untrusted_clipboard_is_never_an_address() {
        for value in [
            "",
            PREFIX,
            TWIN_PREFIX,
            &format!("{TWIN_PREFIX}0123456789"),
            "http://localhost/",
            &format!("{PREFIX}0123456789"),
            "T",
            &"!".repeat(5000),
            &format!("{PREFIX}{}", B64.encode([255u8; 49])),
        ] {
            assert!(Invite::parse(value).is_err());
        }
    }
    fn take(p: &Link) -> Notice {
        loop {
            match p
                .from_net
                .recv_timeout(Duration::from_secs(40))
                .expect("network timeout")
            {
                Notice::Route(route) => println!("{route:?}"),
                Notice::Error(s) => panic!("{s}"),
                event => return event,
            }
        }
    }
    #[test]
    #[ignore = "Uses internet relay"]
    fn private_room_only_accepts_one_invited_guest() {
        // All three clients belong to this test. Only the matching invitation
        // may claim the slot and the active match must survive another join.
        fn refused(p: Link) {
            let next = p.from_net.recv_timeout(Duration::from_secs(45)).unwrap();
            assert!(matches!(next, Notice::Error(_)));
        }
        let host = Link::host(3, true).unwrap();
        let Notice::Invite(code) = take(&host) else {
            panic!("no invite")
        };
        let invite = Invite::parse(&code).unwrap();
        for old in [
            "HA1-", "HA2-", "HA3-", "HA4-", "HA5-", "HA6-", "HA7-", "HA8-", "HA9-", "HA10-",
            "HA11-", "HA12-", "HA13-", "HA14-", "HA15-", "HA16-", "TG1-", "TG2-", "TG3-", "TG4-",
            "TG5-", "TG6-", "TG7-", "TG8-", "TG9-", "TG10-", "TG11-", "TG12-", "TG13-", "TG14-",
            "TG15-", "HA17-", "TG16-", "HA18-", "TG17-", "HA19-", "TG18-", "TG19-", "TG20-",
            "HA20-", "TG21-", "HA21-", "TG22-", "HA22-", "TG23-", "HA23-", "TG24-", "HA24-",
            "TG25-", "HA25-", "TG26-", "HA26-", "TG27-", "HA27-", "TG28-", "HA28-", "TG29-",
            "HA29-", "TG30-", "HA30-", "TG31-", "HA31-", "TG32-", "HA32-", "TG33-", "HA33-",
            "TG34-", "HA34-", "TG35-", "HA35-", "TG36-", "HA36-", "TG37-", "HA37-", "TG38-",
            "HA38-", "TG39-", "HA39-", "TG40-", "HA40-", "TG41-", "HA41-", "TG42-", "HA42-", "TG43-",
            "HA43-", "TG44-", "HA44-", "TG45-", "HA45-", "TG46-", "HA46-", "TG47-", "HA47-", "TG48-",
        ] {
            assert!(Invite::parse(&code.replacen(PREFIX, old, 1)).is_err());
        }
        let wrong = Invite::issue(&invite.remote, [0; 16]).unwrap();
        refused(Link::join(&wrong, 1, true).unwrap());
        let peer = Link::join(&format!("  {code}\r\n"), 5, true).unwrap();
        assert!(matches!(take(&host), Notice::Ready(5)));
        assert!(matches!(take(&peer), Notice::Ready(3)));
        host.send([1; BYTES]).unwrap();
        peer.send([2; BYTES]).unwrap();
        assert!(matches!(take(&host),Notice::Frame(p) if p==[2;BYTES]));
        assert!(matches!(take(&peer),Notice::Frame(p) if p==[1;BYTES]));
        refused(Link::join(&code, 4, true).unwrap());
        host.send([3; BYTES]).unwrap();
        peer.send([4; BYTES]).unwrap();
        assert!(matches!(take(&host),Notice::Frame(p) if p==[4;BYTES]));
        assert!(matches!(take(&peer),Notice::Frame(p) if p==[3;BYTES]));
    }
    #[test]
    #[ignore = "Uses internet relay"]
    fn internet_transport() {
        let a = Link::host(3, true).unwrap();
        let Notice::Invite(code) = take(&a) else {
            panic!("no invite")
        };
        let b = Link::join(&code, 1, true).unwrap();
        assert!(matches!(take(&a), Notice::Ready(1)));
        assert!(matches!(take(&b), Notice::Ready(3)));
        for i in 0..60 {
            a.send([i; BYTES]).unwrap();
            b.send([i + 1; BYTES]).unwrap();
            assert!(matches!(take(&a),Notice::Frame(x) if x==[i+1;BYTES]));
            assert!(matches!(take(&b),Notice::Frame(x) if x==[i;BYTES]));
        }
        drop(b);
        loop {
            if let Notice::Error(e) = a.from_net.recv_timeout(Duration::from_secs(15)).unwrap() {
                assert_eq!(e, CLOSED);
                break;
            }
        }
    }

    // Measure the journey of actual gameplay-sized messages, not just QUIC
    // acknowledgements. Never print an invitation, peer key or IP address.
    #[test]
    #[ignore = "Times a live automatic connection and a forced relay on one machine"]
    fn measure_input_round_trips() {
        use std::time::Instant;

        fn receive(p: &Link, expect: Packet, route: &mut Option<(u16, bool)>) {
            loop {
                match p.from_net.recv_timeout(Duration::from_secs(12)).unwrap() {
                    Notice::Route(info) => *route = Some((info.ms, info.direct)),
                    Notice::Frame(data) => {
                        assert_eq!(expect, data);
                        return;
                    }
                    Notice::Error(s) => panic!("input echo failed: {s}"),
                    _ => panic!("unexpected room event"),
                }
            }
        }

        for relay in [false, true] {
            let host = Link::host(0, relay).unwrap();
            let Notice::Invite(code) = take(&host) else {
                panic!("no invitation")
            };
            let ticket = Invite::parse(&code).unwrap();
            let server = ticket.remote.relay_urls().next().unwrap();
            let peer = Link::join(&code, 1, relay).unwrap();
            assert!(matches!(take(&host), Notice::Ready(1)));
            assert!(matches!(take(&peer), Notice::Ready(0)));
            let start = Instant::now();
            let mut routes = [None; 2];
            let mut direct_at = None;
            let mut samples = Vec::new();
            for id in 0..96 {
                let packet = [id; BYTES];
                let sent = Instant::now();
                host.send(packet).unwrap();
                receive(&peer, packet, &mut routes[1]);
                peer.send(packet).unwrap();
                receive(&host, packet, &mut routes[0]);
                let elapsed = sent.elapsed();
                if routes.iter().all(|r| matches!(r, Some((_, true)))) {
                    direct_at.get_or_insert(start.elapsed());
                }
                if sent.duration_since(start) >= Duration::from_secs(3) {
                    samples.push(elapsed.as_secs_f64() * 1000.);
                    if samples.len() == 21 {
                        break;
                    }
                }
                std::thread::sleep(Duration::from_millis(50).saturating_sub(elapsed));
            }
            assert_eq!(samples.len(), 21);
            assert!(routes.iter().all(Option::is_some));
            if relay {
                assert!(routes.iter().all(|r| matches!(r, Some((_, false)))));
            }
            samples.sort_by(f64::total_cmp);
            println!(
                "forced={relay} rendezvous={server} paths={routes:?} first_direct={direct_at:?} echo_ms min={:.2} median={:.2} p95={:.2}",
                samples[0], samples[10], samples[19]
            );
        }
    }
}
