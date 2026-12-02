//! Headless AI-vs-AI matches, for tests and balance runs.

use std::sync::Arc;

use saecula_data::{CivId, Defs};
use saecula_sim::{PlayerId, Sim};
use saecula_world::{MapFile, TileMap};

use crate::Ai;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MatchResult {
    /// `None` if nobody won within the tick limit.
    pub winner: Option<PlayerId>,
    pub ticks: u64,
    pub hash: u64,
}

/// A civ picked from the match seed, the same on every peer; players of one match get
/// different civs while there are enough. `None` if no civs are defined.
pub fn random_civ(defs: &Defs, seed: u32, player: PlayerId) -> Option<CivId> {
    let n = defs.civs.len() as u32;
    (n > 0).then(|| CivId(((seed % n + u32::from(player)) % n) as u8))
}

/// Plays `players` AIs against each other (free for all) on a generated `size`×`size` map,
/// each with a civ from [`random_civ`].
pub fn run_match(size: u32, seed: u32, players: u8, max_ticks: u64) -> MatchResult {
    let mut sim = Sim::new(Arc::new(TileMap::generate(size, size, seed)));
    sim.setup_match(seed, players);
    play(sim, seed, players, max_ticks)
}

/// Like [`run_match`], on a custom (editor) map.
pub fn run_custom(map: &MapFile, seed: u32, players: u8, max_ticks: u64) -> MatchResult {
    let mut sim = Sim::new(Arc::new(map.map.clone()));
    sim.setup_custom(seed, players, &map.nodes);
    play(sim, seed, players, max_ticks)
}

fn play(mut sim: Sim, seed: u32, players: u8, max_ticks: u64) -> MatchResult {
    let defs = sim.defs().clone();
    for player in 0..players {
        if let Some(civ) = random_civ(&defs, seed, player) {
            sim.set_civ(player, civ);
        }
    }
    let mut ais: Vec<Ai> = (0..players).map(Ai::new).collect();
    while sim.winner().is_none() && sim.tick_count() < max_ticks {
        for ai in &mut ais {
            ai.update(&mut sim);
        }
        sim.tick();
    }
    MatchResult {
        winner: sim.winner(),
        ticks: sim.tick_count(),
        hash: sim.state_hash(),
    }
}

#[cfg(test)]
#[path = "../../../tests/crates/ai/src/runner.rs"]
mod tests;
