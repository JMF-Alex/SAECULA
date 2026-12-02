//! Relay room bookkeeping (pure, testable) and the blocking UDP loop around it.

use std::collections::BTreeMap;
use std::io;
use std::net::{SocketAddr, UdpSocket};
use std::time::{Duration, Instant};

use super::{JOIN, PUNCH, members_packet};
use crate::MAX_PACKET;

const MAX_MEMBERS: usize = 8;
/// Rooms with no traffic for this long are forgotten.
const ROOM_TTL: Duration = Duration::from_secs(600);

struct Room {
    members: Vec<SocketAddr>,
    last: Instant,
}

// shortcut: anyone who knows a room code can join it or take over as its host; add per-room
// secrets (or Steam identities) before public servers.
#[derive(Default)]
pub struct Relay {
    rooms: BTreeMap<u32, Room>,
    /// Address → (room, member index).
    members: BTreeMap<SocketAddr, (u32, u8)>,
}

impl Relay {
    /// Handles one datagram; returns the datagrams to send in response.
    pub fn handle(&mut self, from: SocketAddr, data: &[u8], now: Instant) -> Vec<(SocketAddr, Vec<u8>)> {
        if data.len() > MAX_PACKET + 1 {
            return Vec::new();
        }
        match *data {
            [JOIN, a, b, c, d, host] => {
                self.join(from, u32::from_le_bytes([a, b, c, d]), host == 1, now);
                self.members_reply(from).into_iter().collect()
            }
            [to, ref payload @ ..] if to < PUNCH => self.forward(from, to, payload, now).into_iter().collect(),
            _ => Vec::new(),
        }
    }

    fn forward(&mut self, from: SocketAddr, to: u8, payload: &[u8], now: Instant) -> Option<(SocketAddr, Vec<u8>)> {
        let &(room, index) = self.members.get(&from)?;
        let room = self.rooms.get_mut(&room)?;
        room.last = now;
        let dest = *room.members.get(usize::from(to))?;
        let mut out = Vec::with_capacity(payload.len() + 1);
        out.push(index);
        out.extend_from_slice(payload);
        Some((dest, out))
    }

    /// Tells a member its index and everyone's public address.
    fn members_reply(&self, to: SocketAddr) -> Option<(SocketAddr, Vec<u8>)> {
        let &(code, index) = self.members.get(&to)?;
        let list: Vec<(u8, SocketAddr)> = (self.rooms.get(&code)?.members.iter().enumerate())
            .map(|(i, a)| (i as u8, *a))
            .collect();
        Some((to, members_packet(index, &list)))
    }

    fn join(&mut self, from: SocketAddr, code: u32, host: bool, now: Instant) {
        if let Some(room) = self.rooms.get_mut(&code)
            && (room.members.first() == Some(&from) || (!host && room.members.contains(&from)))
        {
            room.last = now;
            return;
        }
        if host {
            // A (re)started host opens a fresh room under its code.
            if let Some(old) = self.rooms.remove(&code) {
                for m in old.members {
                    self.members.remove(&m);
                }
            }
            self.rooms.insert(
                code,
                Room {
                    members: vec![from],
                    last: now,
                },
            );
            self.members.insert(from, (code, 0));
        } else if let Some(room) = self.rooms.get_mut(&code)
            && room.members.len() < MAX_MEMBERS
        {
            room.members.push(from);
            room.last = now;
            self.members.insert(from, (code, (room.members.len() - 1) as u8));
        }
    }

    /// Forgets idle rooms.
    pub fn expire(&mut self, now: Instant) {
        self.rooms.retain(|_, r| now.duration_since(r.last) < ROOM_TTL);
        let rooms = &self.rooms;
        self.members.retain(|_, (code, _)| rooms.contains_key(code));
    }

    /// Serves forever on `socket` (blocking).
    pub fn serve(socket: &UdpSocket) -> io::Result<()> {
        let mut relay = Self::default();
        let mut buf = vec![0; 64 * 1024];
        let mut next_expiry = Instant::now();
        socket.set_read_timeout(Some(Duration::from_secs(1)))?;
        loop {
            match socket.recv_from(&mut buf) {
                Ok((n, from)) => {
                    for (to, out) in relay.handle(from, &buf[..n], Instant::now()) {
                        let _ = socket.send_to(&out, to); // best effort, like UDP itself
                    }
                }
                Err(e) if matches!(e.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut) => {}
                Err(e) if e.kind() == io::ErrorKind::ConnectionReset => {}
                Err(e) => return Err(e),
            }
            if Instant::now() >= next_expiry {
                relay.expire(Instant::now());
                next_expiry = Instant::now() + Duration::from_secs(60);
            }
        }
    }
}

#[cfg(test)]
#[path = "../../../../tests/crates/net/src/relay/server.rs"]
mod tests;
