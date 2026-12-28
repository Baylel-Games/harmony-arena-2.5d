//! Ordered reliable input stream. Only confirmed frames advance the
//! checkpoint. A guest-to-guest path via the host can need two network hops.
use super::*;
use std::collections::VecDeque;

pub const WINDOW: usize = 20;
// The extra room covers two relayed legs and jitter. On a short path
// there is no added input delay: available commands are consumed at once.
const GROUP_WINDOW: usize = 32;
const BUFFER: usize = GROUP_WINDOW * 3;
pub type Match = Simulation<2>;
pub struct Simulation<const N: usize> {
    pub confirmed: Contest<N>,
    pub view: Contest<N>,
    pub boards: Stages<N>,
    pub local: usize,
    pub(super) human_mask: u8,
    received: [u32; N],
    pending: [VecDeque<Command>; N],
    last: [Command; N],
    checks: VecDeque<(u32, u32)>,
    deferred: [VecDeque<(u32, u32)>; N],
    predicted: usize,
    correction: bool,
    clock_offset: Option<f32>,
    pub stalled_for: f32,
}

impl Match {
    pub fn new(assets: &Assets, heroes: [Hero; 2], local: usize) -> Result<Self, String> {
        Self::on_map(assets, heroes, local, false)
    }
    pub fn ingest(&mut self, data: Packet) -> Result<(), &'static str> {
        self.receive(1 - self.local, data)
    }
}
impl<const N: usize> Simulation<N> {
    pub fn on_map(
        assets: &Assets,
        heroes: [Hero; N],
        local: usize,
        siege: bool,
    ) -> Result<Self, String> {
        if local >= N {
            return Err("Unknown local player".into());
        }
        if siege && !matches!(N, 2 | 4 | 6) {
            return Err("Twin Gates requires two, four or six players".into());
        }
        if !siege && !(2..=4).contains(&N) {
            return Err("Arena requires two to four players".into());
        }
        if siege && (0..N).any(|i| switch::teammate_has(&heroes, i, heroes[i])) {
            return Err("Teammates must choose different heroes".into());
        }
        let (mut confirmed, boards) = Contest::new(assets, heroes)?;
        if siege {
            confirmed.set_siege();
        }
        Ok(Self::from_contest(confirmed, boards, local))
    }
    pub(super) fn from_contest(confirmed: Contest<N>, boards: Stages<N>, local: usize) -> Self {
        let checks = VecDeque::from([(0, confirmed.signature())]);
        Self {
            view: confirmed.clone(),
            confirmed,
            boards,
            local,
            human_mask: (1 << N) - 1,
            received: [0; N],
            pending: std::array::from_fn(|_| VecDeque::new()),
            last: [Command::default(); N],
            checks,
            deferred: std::array::from_fn(|_| VecDeque::new()),
            predicted: 0,
            correction: false,
            clock_offset: None,
            stalled_for: 0.,
        }
    }
    pub fn waiting(&self) -> bool {
        self.pending[self.local].len() >= if N > 2 { GROUP_WINDOW } else { WINDOW }
    }
    // Average what each endpoint sees of the other's sequence. Opposite
    // one-way delays then cancel instead of looking like simulation lag.
    // The correction changes how often we produce a command, never its dt.
    pub fn pace(&mut self, host_lead: i16) {
        let local_lead = i64::from(self.received[self.local]) - i64::from(self.received[0]);
        let sample = ((host_lead as f32 - local_lead as f32) * 0.5).clamp(-20., 20.);
        let estimate = self.clock_offset.get_or_insert(sample);
        *estimate += (sample - *estimate) * 0.085;
    }
    pub fn speed(&self) -> f32 {
        if let Some(offset) = self.clock_offset {
            let error = offset.signum() * (offset.abs() - 0.95).max(0.);
            return 1. + (error * 0.026).clamp(-0.085, 0.18);
        }
        if self.backlog() > 2 {
            1.12
        } else {
            1.
        }
    }
    pub fn backlog(&self) -> usize {
        // A fast guest cannot force everyone else to run ahead of the slowest.
        self.pending
            .iter()
            .enumerate()
            .filter(|(i, _)| self.human_mask & (1 << *i) != 0 && *i != self.local)
            .map(|(_, q)| q.len())
            .min()
            .unwrap_or(0)
    }
    pub fn submit(&mut self, c: Command) -> Result<Packet, &'static str> {
        if self.waiting() {
            return Err("PEER NOT READY");
        }
        let (verified, digest) = self.checks.back().copied().unwrap();
        let data = c.encode(self.received[self.local], verified, digest);
        self.pending[self.local].push_back(c);
        self.received[self.local] += 1;
        Ok(data)
    }
    fn check(&self, id: u32, h: u32) -> Result<(), &'static str> {
        if self.checks.iter().any(|&(n, v)| n == id && v == h) {
            Ok(())
        } else {
            Err("STATE MISMATCH")
        }
    }
    pub fn receive(&mut self, seat: usize, data: Packet) -> Result<(), &'static str> {
        if seat >= N || self.human_mask & (1 << seat) == 0 || seat == self.local {
            return Err("INVALID PLAYER");
        }
        if self.pending[seat].len() >= BUFFER {
            return Err("PEER TOO FAR AHEAD");
        }
        let (c, id, h) = Command::decode(data, self.received[seat])?;
        if id > self.received[self.local] || id.saturating_add(BUFFER as u32) < self.received[seat]
        {
            return Err("BAD CONFIRMATION");
        }
        if id <= self.confirmed.frame {
            self.check(id, h)?
        } else {
            self.deferred[seat].push_back((id, h));
        }
        if N > 2 && self.pending[seat].len() < self.predicted {
            let previous = self.pending[seat]
                .back()
                .copied()
                .map(Command::hold)
                .unwrap_or(self.last[seat]);
            self.correction |= previous != c;
        }
        self.pending[seat].push_back(c);
        self.received[seat] += 1;
        Ok(())
    }
    pub fn reconcile(&mut self, assets: &Assets) -> Result<(), &'static str> {
        let mut rewind = std::mem::take(&mut self.correction);
        // Every peer runs the same AI on the same
        // confirmed state. A predicted decision can never enter a checkpoint.
        while self
            .pending
            .iter()
            .enumerate()
            .all(|(i, q)| self.human_mask & (1 << i) == 0 || !q.is_empty())
        {
            let frame = std::array::from_fn(|i| {
                if self.human_mask & (1 << i) != 0 {
                    self.pending[i].pop_front().unwrap()
                } else {
                    self.confirmed
                        .siege
                        .as_ref()
                        .unwrap()
                        .bot(&self.confirmed, i)
                }
            });
            self.confirmed.step(&mut self.boards, assets, frame);
            self.checks
                .push_back((self.confirmed.frame, self.confirmed.signature()));
            if self.checks.len() > BUFFER * 2 {
                self.checks.pop_front();
            }
            self.last = frame.map(Command::hold);
            rewind = true;
        }
        for i in 0..N {
            while let Some(&(id, h)) = self.deferred[i].front() {
                if id > self.confirmed.frame {
                    break;
                }
                self.check(id, h)?;
                self.deferred[i].pop_front();
            }
        }
        if rewind {
            self.view = self.confirmed.clone();
            self.predicted = 0;
        }
        // Never block a local action on a slower remote player.
        // Confirm only complete input sets. Remote button edges are not held.
        for n in self.predicted..self.pending[self.local].len() {
            // One high-latency connection must not hide a second guest's
            // already received movement or skill. Extrapolate only missing seats.
            let frame = std::array::from_fn(|i| {
                if self.human_mask & (1 << i) == 0 {
                    return self.view.siege.as_ref().unwrap().bot(&self.view, i);
                }
                self.pending[i]
                    .get(n)
                    .copied()
                    .or_else(|| self.pending[i].back().copied().map(Command::hold))
                    .unwrap_or(self.last[i])
            });
            self.view.step(&mut self.boards, assets, frame);
        }
        self.predicted = self.pending[self.local].len();
        Ok(())
    }
}

#[cfg(test)]
impl<const N: usize> Simulation<N> {
    pub(super) fn digest_at(&self, n: u32) -> Option<u32> {
        self.checks.iter().find(|(i, _)| *i == n).map(|p| p.1)
    }
}
