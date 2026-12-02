//! Wire messages, postcard-encoded. Everything received is untrusted: size-checked, decoded
//! fallibly, and validated by the session.

use saecula_sim::{Command, PlayerId};
use serde::{Deserialize, Serialize};

use crate::MAX_PACKET;

/// Every player's commands for one turn, in player order; players with none are left out.
pub type Bundle = Vec<(PlayerId, Vec<Command>)>;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Msg {
    /// Client → host, repeated until welcomed.
    Hello {
        protocol: u16,
    },
    /// Host → client: the match is starting (or, for a rejoin, already running: the client
    /// replays every bundle from turn 0).
    Welcome {
        slot: PlayerId,
        players: u8,
        seed: u32,
        delay: u8,
    },
    Reject {
        reason: String,
    },
    /// Client → host: its commands not yet in a bundle, the next bundle it needs, its recent
    /// checkpoint hashes `(tick, hash)`, and the latest `ping` it received (for RTT).
    Commands {
        next: u64,
        turns: Vec<(u64, Vec<Command>)>,
        hashes: Vec<(u64, u64)>,
        pong: u32,
    },
    /// Host → client: bundles for turns `from..`, the first desynced tick if any, the input
    /// delay to use, and a timestamp to echo back.
    Bundles {
        from: u64,
        bundles: Vec<Bundle>,
        desync: Option<u64>,
        delay: u8,
        ping: u32,
    },
}

pub fn encode(msg: &Msg) -> Vec<u8> {
    postcard::to_stdvec(msg).expect("encoding into memory cannot fail")
}

pub fn decode(bytes: &[u8]) -> Option<Msg> {
    if bytes.len() > MAX_PACKET {
        return None;
    }
    postcard::from_bytes(bytes).ok()
}

#[cfg(test)]
#[path = "../../../tests/crates/net/src/protocol.rs"]
mod tests;
