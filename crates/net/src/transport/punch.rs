//! Direct paths between relayed peers (UDP hole punching). Both sides send punch packets to
//! each other's public address as learned from the relay; NATs then let replies through. A
//! path counts as alive while direct packets keep arriving; otherwise traffic falls back to the
//! relay, which always works.

use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::time::{Duration, Instant};

use crate::relay::{PUNCH, punch_packet};

/// A direct path with no packets for this long is abandoned for the relay.
const ALIVE: Duration = Duration::from_secs(3);

struct Path {
    addr: SocketAddr,
    last_heard: Option<Instant>,
}

pub(super) enum Incoming {
    /// A punch; `reply` when this opened the path, so the other side learns it too.
    Punch {
        reply: bool,
    },
    Data(u8, Vec<u8>),
    Ignore,
}

// shortcut: punches are authenticated only by the room code, and a peer's IP is visible to the
// others; add a relay-only option (and per-room secrets) when public servers exist.
pub(super) struct Paths {
    room: u32,
    pub(super) me: Option<u8>,
    peers: BTreeMap<u8, Path>,
}

impl Paths {
    pub(super) fn new(room: u32) -> Self {
        Self {
            room,
            me: None,
            peers: BTreeMap::new(),
        }
    }

    /// Learns our index and the others' public addresses from a relay join reply; returns the
    /// addresses that are new, to punch right away.
    pub(super) fn on_members(&mut self, me: u8, members: Vec<(u8, SocketAddr)>) -> Vec<SocketAddr> {
        self.me = Some(me);
        let mut new = Vec::new();
        for (i, addr) in members.into_iter().filter(|(i, _)| *i != me) {
            if self
                .peers
                .get(&i)
                .is_none_or(|p| p.addr != addr && p.last_heard.is_none())
            {
                self.peers.insert(i, Path { addr, last_heard: None });
                new.push(addr);
            }
        }
        new
    }

    pub(super) fn punch(&self) -> Option<Vec<u8>> {
        self.me.map(|me| punch_packet(self.room, me))
    }

    /// Every address worth punching (paths not confirmed yet).
    pub(super) fn unconfirmed(&self, now: Instant) -> Vec<SocketAddr> {
        let dead = |p: &&Path| p.last_heard.is_none_or(|t| now.duration_since(t) >= ALIVE);
        self.peers.values().filter(dead).map(|p| p.addr).collect()
    }

    /// The live direct address of `peer`, if any.
    pub(super) fn direct(&self, peer: u8, now: Instant) -> Option<SocketAddr> {
        let p = self.peers.get(&peer)?;
        p.last_heard.filter(|t| now.duration_since(*t) < ALIVE).map(|_| p.addr)
    }

    pub(super) fn live(&self, now: Instant) -> usize {
        self.peers.keys().filter(|&&i| self.direct(i, now).is_some()).count()
    }

    /// Classifies a datagram that did not come from the relay.
    pub(super) fn on_direct(&mut self, from: SocketAddr, data: &[u8], now: Instant) -> Incoming {
        match *data {
            [PUNCH, a, b, c, d, idx] if u32::from_le_bytes([a, b, c, d]) == self.room && Some(idx) != self.me => {
                let path = self.peers.entry(idx).or_insert(Path {
                    addr: from,
                    last_heard: None,
                });
                let was_alive = path.addr == from && path.last_heard.is_some_and(|t| now.duration_since(t) < ALIVE);
                path.addr = from; // the address the punch really came from wins
                path.last_heard = Some(now);
                Incoming::Punch { reply: !was_alive }
            }
            [idx, ref payload @ ..] if idx < PUNCH => match self.peers.get_mut(&idx) {
                Some(p) if p.addr == from => {
                    p.last_heard = Some(now);
                    Incoming::Data(idx, payload.to_vec())
                }
                _ => Incoming::Ignore,
            },
            _ => Incoming::Ignore,
        }
    }
}
