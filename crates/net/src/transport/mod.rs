//! Datagram transports. They deliver at most once, in any order; the session makes the stream
//! reliable by resending until acknowledged.

mod loopback;
mod punch;
mod stun;
mod udp;

pub use loopback::Loopback;
pub use udp::Udp;

/// A peer on a transport. The host is always peer 0.
pub type PeerId = u8;

pub trait Transport {
    /// Best effort: a failed or dropped send is recovered by the session's resends.
    fn send(&mut self, to: PeerId, bytes: &[u8]);
    /// The next received datagram, without blocking.
    fn recv(&mut self) -> Option<(PeerId, Vec<u8>)>;
}
