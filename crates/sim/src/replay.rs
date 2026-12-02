//! Replays: a match is fully described by its setup plus its command log (ADR-5). Saved games
//! are replays too: loading re-simulates the log.

use std::sync::Arc;

use saecula_data::CivId;
use saecula_world::{MapFile, TileMap};

use crate::{LoggedCommand, Sim};

/// Everything needed to re-run a match: the map parameters, the players and their civs, and
/// the command log. The match is set up with [`Sim::setup_match`], then [`Sim::set_civ`].
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Replay {
    pub map_size: u32,
    pub map_seed: u32,
    pub players: u8,
    /// The editor map played on; `None`: generated from `map_seed`.
    pub custom: Option<MapFile>,
    /// Per player, in player order (shorter: the rest have none).
    pub civs: Vec<CivId>,
    /// Sorted by tick, as [`Sim::log`] produces them.
    pub commands: Vec<LoggedCommand>,
    pub ticks: u64,
}

impl Replay {
    /// The replay of `sim` so far (a save): pass the setup it was started with.
    pub fn of(sim: &Sim, map_seed: u32, players: u8, custom: Option<MapFile>) -> Self {
        Self {
            map_size: sim.map().width(),
            map_seed,
            players,
            custom,
            // Civs picked in the match are in the command log; listing them here would replay
            // them at tick 0 instead of when they were picked.
            civs: Vec::new(),
            commands: sim.log().to_vec(),
            ticks: sim.tick_count(),
        }
    }

    /// Re-simulates the match up to `ticks`.
    pub fn sim(&self) -> Sim {
        let mut sim;
        if let Some(c) = &self.custom {
            sim = Sim::new(Arc::new(c.map.clone()));
            sim.setup_custom(self.map_seed, self.players, &c.nodes);
        } else {
            sim = Sim::new(Arc::new(TileMap::generate(self.map_size, self.map_size, self.map_seed)));
            sim.setup_match(self.map_seed, self.players);
        }
        for (player, &civ) in self.civs.iter().enumerate() {
            sim.set_civ(player as u8, civ);
        }
        let mut next = 0;
        for tick in 0..self.ticks {
            while let Some(c) = self.commands.get(next).filter(|c| c.tick == tick) {
                sim.submit(c.player, c.command.clone());
                next += 1;
            }
            sim.tick();
        }
        sim
    }

    /// Re-simulates the match and returns the final state hash.
    pub fn run(&self) -> u64 {
        self.sim().state_hash()
    }
}

#[cfg(test)]
#[path = "../../../tests/crates/sim/src/replay.rs"]
mod tests;
