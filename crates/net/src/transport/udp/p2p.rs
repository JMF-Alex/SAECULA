//! Peer-to-peer with no server of ours. A public STUN server tells each player the address
//! their router shows the internet; players swap it as a connection code; then both send to
//! each other at once, so each router sees outgoing traffic first and lets the other's in
//! (UDP hole punching). Works on most home routers, not on strict (symmetric) NATs.

use std::io;
use std::net::SocketAddr;
use std::time::Instant;

use super::{Stun, Udp, bind, direct};
use crate::Transport;
use crate::transport::stun::random_txid;

// shortcut: IPv4 only, and players behind the same router need their router to support
// hairpinning (LAN games avoid that); add IPv6 and local candidates if it bites.
impl Udp {
    /// A socket that learns its public address from the STUN server `stun`. Connect it with
    /// [`Self::expect_client`] (host) or [`Self::set_host`] (joiner) once codes are swapped.
    pub fn p2p(stun: SocketAddr) -> io::Result<Self> {
        let mut udp = Self::new(bind(0, Some(stun))?, direct(vec![None], false, Vec::new()));
        udp.stun = Some(Stun {
            server: stun,
            txid: random_txid(),
            public: None,
        });
        Ok(udp)
    }

    /// Our public address, once the STUN server has answered. Before connecting only: it
    /// reads (and drops) everything else that arrives.
    pub fn poll_public_addr(&mut self) -> Option<SocketAddr> {
        while self.recv().is_some() {}
        self.stun.as_ref()?.public
    }

    /// Host: only `client` (the address in their code) may join, as peer 1.
    pub fn expect_client(&mut self, client: SocketAddr) {
        self.route = direct(vec![None, Some(client)], false, vec![client]);
        self.next_keepalive = Instant::now();
    }

    /// Joiner: the host is at `host` (the address in their code).
    pub fn set_host(&mut self, host: SocketAddr) {
        self.route = direct(vec![Some(host)], false, vec![host]);
        self.next_keepalive = Instant::now();
    }
}

#[cfg(test)]
#[path = "../../../../../tests/crates/net/src/transport/udp/p2p.rs"]
mod tests;
