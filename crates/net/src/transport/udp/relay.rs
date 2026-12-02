//! Relay mode: packets go through a relay server by room code, or straight to a peer once a
//! punched path is up.

use std::io;
use std::net::SocketAddr;
use std::time::Instant;

use super::{Route, Udp, bind};
use crate::PeerId;
use crate::relay::{JOIN, PUNCH, join_packet, parse_members};
use crate::transport::punch::{Incoming, Paths};

impl Udp {
    /// Host (`host = true`) or join room `room` on the relay at `server`.
    pub fn relay(server: SocketAddr, room: u32, host: bool) -> io::Result<Self> {
        let route = Route::Relay {
            server,
            join: join_packet(room, host),
            paths: Paths::new(room),
        };
        Ok(Self::new(bind(0, Some(server))?, route))
    }

    /// How many peers are reached over a punched direct path right now (relay mode).
    pub fn direct_paths(&self) -> usize {
        match &self.route {
            Route::Relay { paths, .. } => paths.live(Instant::now()),
            Route::Direct { .. } => 0,
        }
    }

    pub(super) fn send_relayed(&self, to: PeerId, bytes: &[u8]) {
        let Route::Relay { server, paths, .. } = &self.route else {
            return;
        };
        // Direct packets carry our index, relayed ones the destination's.
        let (prefix, addr) = match (paths.me, paths.direct(to, Instant::now())) {
            (Some(me), Some(addr)) => (me, addr),
            _ => (to, *server),
        };
        let mut packet = Vec::with_capacity(bytes.len() + 1);
        packet.push(prefix);
        packet.extend_from_slice(bytes);
        self.send_to(&packet, addr);
    }

    /// Handles a datagram in relay mode; returns it if it is game data.
    pub(super) fn relayed(&mut self, from: SocketAddr, n: usize) -> Option<(PeerId, Vec<u8>)> {
        let Route::Relay { server, paths, .. } = &mut self.route else {
            return None;
        };
        let data = &self.buf[..n];
        let now = Instant::now();
        let mut punch_to = Vec::new();
        let result = if from == *server {
            match data {
                [JOIN, ..] => {
                    if let Some((me, members)) = parse_members(data) {
                        punch_to = paths.on_members(me, members);
                    }
                    None
                }
                [peer, payload @ ..] if *peer < PUNCH => Some((*peer, payload.to_vec())),
                _ => None,
            }
        } else {
            match paths.on_direct(from, data, now) {
                Incoming::Punch { reply: true } => {
                    log::info!("direct path to {from} is up");
                    punch_to.push(from);
                    None
                }
                Incoming::Data(peer, payload) => Some((peer, payload)),
                Incoming::Punch { reply: false } | Incoming::Ignore => None,
            }
        };
        if let Some(punch) = paths.punch() {
            for addr in punch_to {
                self.send_to(&punch, addr);
            }
        }
        result
    }
}
