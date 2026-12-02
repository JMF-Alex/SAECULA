//! UDP transport, three ways to reach the other players:
//! - direct: LAN, or a forwarded port;
//! - peer-to-peer (`p2p.rs`): no server of ours, players swap connection codes and punch
//!   through their routers;
//! - relay (`relay.rs`): through a relay server by room code, punching a direct path when it can.

mod p2p;
mod relay;

use std::io;
use std::net::{SocketAddr, UdpSocket};
use std::time::{Duration, Instant};

use super::punch::Paths;
use super::stun::{self, TxId};
use super::{PeerId, Transport};
use crate::MAX_PACKET;
use crate::relay::PUNCH;

/// Most peers a direct host accepts (8 players).
const MAX_PEERS: usize = 8;
/// How often we re-send what keeps a path open: the relay join, punches, STUN requests.
const KEEPALIVE: Duration = Duration::from_secs(1);

enum Route {
    /// Index = peer id. On the host, entry 0 is itself and (if `accept`) new senders get the
    /// next id; on a client, entry 0 is the host. `punch` lists addresses we poke until they
    /// answer, so our router lets their packets in.
    Direct {
        peers: Vec<Option<SocketAddr>>,
        accept: bool,
        punch: Vec<SocketAddr>,
    },
    /// Through the relay, prefixed by the destination peer, or straight to a peer once a
    /// punched path is up.
    Relay {
        server: SocketAddr,
        join: Vec<u8>,
        paths: Paths,
    },
}

/// Asking a STUN server for our public address.
struct Stun {
    server: SocketAddr,
    txid: TxId,
    public: Option<SocketAddr>,
}

pub struct Udp {
    socket: UdpSocket,
    route: Route,
    buf: Vec<u8>,
    next_keepalive: Instant,
    stun: Option<Stun>,
}

fn bind(port: u16, like: Option<SocketAddr>) -> io::Result<UdpSocket> {
    let any = if like.is_some_and(|a| a.is_ipv6()) {
        "[::]"
    } else {
        "0.0.0.0"
    };
    let socket = UdpSocket::bind(format!("{any}:{port}"))?;
    socket.set_nonblocking(true)?;
    Ok(socket)
}

fn direct(peers: Vec<Option<SocketAddr>>, accept: bool, punch: Vec<SocketAddr>) -> Route {
    Route::Direct { peers, accept, punch }
}

impl Udp {
    /// Host a direct game on `port` (0 = any free port).
    pub fn host(port: u16) -> io::Result<Self> {
        Ok(Self::new(bind(port, None)?, direct(vec![None], true, Vec::new())))
    }

    /// Join a direct game hosted at `host`.
    pub fn connect(host: SocketAddr) -> io::Result<Self> {
        Ok(Self::new(
            bind(0, Some(host))?,
            direct(vec![Some(host)], false, Vec::new()),
        ))
    }

    fn new(socket: UdpSocket, route: Route) -> Self {
        Self {
            socket,
            route,
            buf: vec![0; 64 * 1024],
            next_keepalive: Instant::now(),
            stun: None,
        }
    }

    pub fn local_addr(&self) -> io::Result<SocketAddr> {
        self.socket.local_addr()
    }

    fn send_to(&self, bytes: &[u8], addr: SocketAddr) {
        if let Err(e) = self.socket.send_to(bytes, addr) {
            log::debug!("udp send to {addr} failed: {e}");
        }
    }

    /// Once per [`KEEPALIVE`]: ask STUN until answered, punch, re-join the relay.
    fn keep_alive(&mut self) {
        let now = Instant::now();
        if now < self.next_keepalive {
            return;
        }
        self.next_keepalive = now + KEEPALIVE;
        let mut out = Vec::new();
        if let Some(s) = self.stun.as_ref().filter(|s| s.public.is_none()) {
            out.push((stun::request(s.txid), s.server));
        }
        match &self.route {
            Route::Direct { punch, .. } => out.extend(punch.iter().map(|&a| (vec![PUNCH], a))),
            Route::Relay { server, join, paths } => {
                out.push((join.clone(), *server));
                if let Some(p) = paths.punch() {
                    out.extend(paths.unconfirmed(now).into_iter().map(|a| (p.clone(), a)));
                }
            }
        }
        for (bytes, addr) in out {
            self.send_to(&bytes, addr);
        }
    }
}

impl Transport for Udp {
    fn send(&mut self, to: PeerId, bytes: &[u8]) {
        if bytes.len() > MAX_PACKET {
            log::warn!("dropping oversized packet ({} bytes)", bytes.len());
            return;
        }
        match &self.route {
            Route::Direct { peers, .. } => {
                if let Some(&Some(addr)) = peers.get(usize::from(to)) {
                    self.send_to(bytes, addr);
                }
            }
            Route::Relay { .. } => self.send_relayed(to, bytes),
        }
    }

    fn recv(&mut self) -> Option<(PeerId, Vec<u8>)> {
        self.keep_alive();
        loop {
            let (n, from) = match self.socket.recv_from(&mut self.buf) {
                Ok(r) => r,
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => return None,
                // Windows reports an earlier send to a closed port here; it is not fatal.
                Err(e) if e.kind() == io::ErrorKind::ConnectionReset => continue,
                Err(e) => {
                    log::warn!("udp receive failed: {e}");
                    return None;
                }
            };
            if let Some(s) = self.stun.as_mut().filter(|s| s.server == from) {
                if let (None, Some(addr)) = (s.public, stun::parse(&self.buf[..n], s.txid)) {
                    log::info!("public address: {addr}");
                    s.public = Some(addr);
                }
                continue;
            }
            match &mut self.route {
                Route::Direct { peers, accept, punch } => {
                    let peer = match peers.iter().position(|p| *p == Some(from)) {
                        Some(i) => i,
                        None if *accept && peers.len() <= MAX_PEERS => {
                            peers.push(Some(from));
                            peers.len() - 1
                        }
                        None => continue,
                    };
                    if punch.contains(&from) {
                        log::info!("direct path to {from} is up");
                        punch.retain(|a| *a != from);
                    }
                    if self.buf[..n] == [PUNCH] {
                        continue;
                    }
                    return Some((peer as PeerId, self.buf[..n].to_vec()));
                }
                Route::Relay { .. } => {
                    if let Some(msg) = self.relayed(from, n) {
                        return Some(msg);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "../../../../../tests/crates/net/src/transport/udp/mod.rs"]
mod tests;
