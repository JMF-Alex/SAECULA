//! Deterministic lockstep simulation: a `bevy_ecs` world advanced at a fixed 20 Hz by a
//! single-threaded, fully chained schedule. Integer math only. The only input is [`Command`].

mod command;
mod components;
mod geometry;
mod hash;
mod map;
mod minerals;
mod progress;
mod replay;
mod resources;
mod setup;
mod sim;
mod spawn;
mod systems;
mod view;

pub use command::{Command, LoggedCommand, ObjectId, PlayerId};
pub use progress::Queued;
pub use replay::Replay;
pub use sim::Sim;
pub use view::{Activity, BuildingView, NodeView, UnitView};

pub const TICK_HZ: u32 = 20;
/// Most players in a match (free for all).
pub const MAX_PLAYERS: usize = 8;

/// Map side in tiles for a match of `players`: more room as more players join.
pub fn map_size(players: u8) -> u32 {
    match players {
        0..=2 => 128,
        3..=4 => 160,
        _ => 192,
    }
}
/// A* searches per tick. Larger orders are spread over several ticks so no tick spikes.
/// Big group moves skip the budget: they share one flow field (`systems/flow.rs`).
pub const PATH_BUDGET: usize = 16;
/// How far (in tiles) a group order looks for free destination tiles around the target.
pub const SPREAD_RADIUS: i32 = 24;
/// Units a building can have queued.
pub const MAX_QUEUE: usize = 5;
/// Ticks between path requests of a unit that is chasing or retrying.
const REPATH_TICKS: u64 = 20;
/// Ticks between enemy scans of an idle soldier.
const SCAN_TICKS: u64 = 10;

#[cfg(test)]
#[path = "../../../tests/crates/sim/src/support.rs"]
mod test_support;
