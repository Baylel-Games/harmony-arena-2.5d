//! AFOR's input wire format and lobby are shared by both transports.
pub mod lobby;

#[cfg(not(all(feature = "playgama", target_arch = "wasm32")))]
include!("net/iroh_transport.rs");

#[cfg(all(feature = "playgama", target_arch = "wasm32"))]
use n0_future::time::{Duration, Instant};
#[cfg(all(feature = "playgama", target_arch = "wasm32"))]
use std::sync::mpsc;
#[cfg(all(feature = "playgama", target_arch = "wasm32"))]
use tokio::sync::{mpsc as async_channel, oneshot};

const HERO_COUNT: u8 = crate::roster::HEROES.len() as u8;
const BAD: &str = "INVALID INVITE";
pub const BYTES: usize = 24;
pub type Packet = [u8; BYTES];

#[derive(Clone, Copy, Debug)]
pub struct Route {
    pub ms: u16,
    pub direct: bool,
    pub region: &'static str,
}
