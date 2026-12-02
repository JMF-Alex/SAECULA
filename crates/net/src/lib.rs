//! Lockstep multiplayer (ADR-4): peers exchange commands, never world state.
//!
//! - [`Transport`]: unreliable datagrams to numbered peers ([`Loopback`] in-process, [`Udp`]
//!   direct or through a [`relay`]).
//! - [`Session`]: host-ordered lockstep. Every player's commands for a turn are bundled by the
//!   host and run on every peer at the same tick. Single-player uses it too.
//! - Checkpoint hashes are compared every second; a mismatch halts the match (desync).

pub mod code;
mod protocol;
pub mod relay;
mod session;
mod transport;

pub use session::{Session, Start, Waiting};
pub use transport::{Loopback, PeerId, Transport, Udp};

/// Bumped whenever the wire format or the simulation rules change.
pub const PROTOCOL: u16 = 6;
/// Ticks per lockstep turn (100 ms).
pub const TURN_TICKS: u64 = 2;
/// Largest datagram we send or accept.
pub const MAX_PACKET: usize = 16 * 1024;

#[cfg(test)]
#[path = "../../../tests/crates/net/src/support.rs"]
mod support;
