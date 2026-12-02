//! Host-ordered lockstep (ADR-4). A turn is [`TURN_TICKS`] ticks. Commands issued during turn
//! `t` are scheduled for turn `t + delay`; the host bundles every player's commands for a turn
//! and every peer (the host too) runs a turn only once it holds that bundle. A missing bundle
//! stalls the match, which is normal for lockstep.

mod client;
mod delay;
mod host;
mod host_turns;
mod tick;

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use saecula_sim::{Command, PlayerId};

use crate::protocol::{Bundle, Msg, decode, encode};
use crate::{Loopback, PeerId, Transport};

/// Single-player only waits for itself.
const SOLO_DELAY: u64 = 1;
/// A state hash is recorded every this many turns (1 s) and compared across peers.
const CHECK_TURNS: u64 = 10;
/// Own checkpoint hashes kept for comparison.
const KEEP_HASHES: usize = 64;
/// Unacknowledged data is re-sent this often.
const RESEND: Duration = Duration::from_millis(50);
/// Most commands one player may issue per turn (trust boundary).
const MAX_COMMANDS: usize = 64;
/// A player silent this long is dropped; a client whose host is silent this long gives up.
const DROP_AFTER: Duration = Duration::from_secs(60);

/// The match parameters, known once the lobby is complete.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Start {
    /// The local player.
    pub me: PlayerId,
    pub players: u8,
    pub seed: u32,
}

/// A player the match is waiting for, and how long they have been silent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Waiting {
    pub player: PlayerId,
    pub silent: Duration,
}

enum Role {
    Host(host::Host),
    Client(client::Client),
}

pub struct Session {
    transport: Box<dyn Transport>,
    role: Role,
    start: Option<Start>,
    /// Input delay in turns.
    delay: u64,
    /// `bundles[t]` is everyone's commands for turn `t`; contiguous from turn 0.
    bundles: Vec<Bundle>,
    /// Local commands issued during the current turn.
    local: Vec<Command>,
    /// The turn our commands were last scheduled for. Scheduling never goes backwards, so a
    /// shrinking delay cannot put two batches on one turn.
    last_commit: u64,
    /// The last turn begun.
    turn: Option<u64>,
    /// Own state hash at each recent checkpoint tick.
    hashes: BTreeMap<u64, u64>,
    desync: Option<u64>,
    error: Option<String>,
    /// When to send next; `None` means at the next poll.
    next_send: Option<Instant>,
    /// Session clock: `now` is the time of the latest poll; `epoch` the creation time.
    epoch: Instant,
    now: Instant,
}

impl Session {
    fn new(transport: Box<dyn Transport>, role: Role) -> Self {
        let now = Instant::now();
        Self {
            transport,
            role,
            start: None,
            delay: delay::NET_DELAY,
            bundles: Vec::new(),
            local: Vec::new(),
            last_commit: 0,
            turn: None,
            hashes: BTreeMap::new(),
            desync: None,
            error: None,
            next_send: None,
            epoch: now,
            now,
        }
    }

    /// A one-player session: the local player against AIs, through the same lockstep path.
    pub fn single(seed: u32) -> Self {
        let mut s = Self::host(Box::new(Loopback::hub(1).remove(0)), 1, seed);
        s.delay = SOLO_DELAY;
        s.begin_match(Start {
            me: 0,
            players: 1,
            seed,
        });
        s
    }

    pub fn start(&self) -> Option<Start> {
        self.start.clone()
    }

    pub fn is_host(&self) -> bool {
        matches!(self.role, Role::Host(_))
    }

    /// Current input delay in turns.
    pub fn delay(&self) -> u64 {
        self.delay
    }

    /// The first tick whose state hashes differed between peers. The match halts there.
    pub fn desync(&self) -> Option<u64> {
        self.desync
    }

    /// Why the session failed (for example, rejected by the host).
    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }

    /// Queues a command from the local player; it runs `delay` turns later on every peer.
    pub fn issue(&mut self, command: Command) {
        if self.start.is_some() && self.local.len() < MAX_COMMANDS {
            self.local.push(command);
        }
    }

    /// Receives everything pending and (re)sends what peers still need.
    pub fn poll(&mut self, now: Instant) {
        self.now = now;
        while let Some((peer, bytes)) = self.transport.recv() {
            if let Some(msg) = decode(&bytes) {
                self.receive(peer, msg);
            }
        }
        if self.is_host() {
            self.host_maintain();
        }
        if self.next_send.is_none_or(|t| now >= t) {
            match self.role {
                Role::Host(_) => self.host_send(),
                Role::Client(_) => self.client_send(),
            }
            self.next_send = Some(now + RESEND);
        }
    }

    /// Who the match is waiting for, while stalled.
    pub fn waiting(&self) -> Vec<Waiting> {
        match &self.role {
            Role::Host(_) => self.host_waiting(),
            Role::Client(c) => {
                let silent = self.now.saturating_duration_since(c.host_heard);
                (self.start.is_some() && silent > Duration::from_secs(1))
                    .then_some(Waiting { player: 0, silent })
                    .into_iter()
                    .collect()
            }
        }
    }

    /// A client whose host has been silent for [`DROP_AFTER`]: the match is over.
    pub fn host_lost(&self) -> bool {
        matches!(&self.role, Role::Client(c) if self.start.is_some()
            && self.now.saturating_duration_since(c.host_heard) > DROP_AFTER)
    }

    fn begin_match(&mut self, start: Start) {
        self.start = Some(start.clone());
        self.bundles = vec![Bundle::new(); self.delay as usize];
        self.last_commit = self.delay - 1;
        log::info!(
            "match starting: player {} of {}, seed {:#x}",
            start.me,
            start.players,
            start.seed
        );
    }

    fn receive(&mut self, peer: PeerId, msg: Msg) {
        match self.role {
            Role::Host(_) => self.host_receive(peer, msg),
            Role::Client(_) if peer == 0 => self.client_receive(msg),
            Role::Client(_) => {}
        }
    }

    fn send(&mut self, peer: PeerId, msg: &Msg) {
        self.transport.send(peer, &encode(msg));
    }

    /// Milliseconds since the session began, for round-trip measurement.
    fn clock_ms(&self) -> u32 {
        self.now.saturating_duration_since(self.epoch).as_millis() as u32
    }

    fn flag_desync(&mut self, tick: u64) {
        if self.desync.is_none() {
            log::error!("desync at tick {tick}: peers' state hashes differ");
            self.desync = Some(tick);
        }
    }
}

#[cfg(test)]
#[path = "../../../../tests/crates/net/src/session/mod.rs"]
mod tests;
