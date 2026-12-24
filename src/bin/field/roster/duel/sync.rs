//! Ordered reliable input stream. Only confirmed frames advance the
//! checkpoint. The local view can be at most a third of a second ahead.
use super::*;
use std::collections::VecDeque;

pub const WINDOW: usize = 20;
const BUFFER: usize = WINDOW * 3;
pub struct Match {
    pub confirmed: Duel,
    pub view: Duel,
    pub boards: Boards,
    pub local: usize,
    sent: u32,
    received: u32,
    own: VecDeque<Command>,
    other: VecDeque<Command>,
    last: Command,
    checks: VecDeque<(u32, u32)>,
    deferred: VecDeque<(u32, u32)>,
    predicted: usize,
}

impl Match {
    pub fn new(assets: &Assets, heroes: [Hero; 2], local: usize) -> Result<Self, String> {
        let (confirmed, boards) = Duel::new(assets, heroes)?;
        let checks = VecDeque::from([(0, confirmed.signature())]);
        Ok(Self {
            view: confirmed.clone(),
            confirmed,
            boards,
            local,
            sent: 0,
            received: 0,
            own: VecDeque::new(),
            other: VecDeque::new(),
            last: Command::default(),
            checks,
            deferred: VecDeque::new(),
            predicted: 0,
        })
    }
    pub fn waiting(&self) -> bool {
        self.own.len() >= WINDOW
    }
    pub fn backlog(&self) -> usize {
        self.other.len()
    }
    pub fn submit(&mut self, c: Command) -> Result<Packet, &'static str> {
        if self.waiting() {
            return Err("PEER NOT READY");
        }
        let (verified, digest) = self.checks.back().copied().unwrap();
        let data = c.encode(self.sent, verified, digest);
        self.own.push_back(c);
        self.sent += 1;
        Ok(data)
    }
    fn check(&self, id: u32, h: u32) -> Result<(), &'static str> {
        if self.checks.iter().any(|&(n, v)| n == id && v == h) {
            Ok(())
        } else {
            Err("STATE MISMATCH")
        }
    }
    pub fn ingest(&mut self, data: Packet) -> Result<(), &'static str> {
        if self.other.len() >= BUFFER {
            return Err("PEER TOO FAR AHEAD");
        }
        let (c, id, h) = Command::decode(data, self.received)?;
        if id > self.sent || id.saturating_add(BUFFER as u32) < self.received {
            return Err("BAD CONFIRMATION");
        }
        if id <= self.confirmed.frame {
            self.check(id, h)?
        } else {
            self.deferred.push_back((id, h));
        }
        self.other.push_back(c);
        self.received += 1;
        Ok(())
    }
    pub fn reconcile(&mut self, assets: &Assets) -> Result<(), &'static str> {
        let order = |a, b| if self.local == 0 { [a, b] } else { [b, a] };
        let mut rewind = false;
        while !self.own.is_empty() && !self.other.is_empty() {
            let own = self.own.pop_front().unwrap();
            let peer = self.other.pop_front().unwrap();
            self.confirmed
                .step(&mut self.boards, assets, order(own, peer));
            self.checks
                .push_back((self.confirmed.frame, self.confirmed.signature()));
            if self.checks.len() > BUFFER * 2 {
                self.checks.pop_front();
            }
            self.last = peer.hold();
            rewind = true;
        }
        while let Some(&(id, h)) = self.deferred.front() {
            if id > self.confirmed.frame {
                break;
            }
            self.check(id, h)?;
            self.deferred.pop_front();
        }
        if rewind {
            self.view = self.confirmed.clone();
            self.predicted = 0;
        }
        for &c in self.own.iter().skip(self.predicted) {
            self.view
                .step(&mut self.boards, assets, order(c, self.last));
        }
        self.predicted = self.own.len();
        Ok(())
    }
}

#[cfg(test)]
impl Match {
    pub(super) fn digest_at(&self, n: u32) -> Option<u32> {
        self.checks.iter().find(|(i, _)| *i == n).map(|p| p.1)
    }
}
