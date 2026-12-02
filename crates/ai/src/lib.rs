//! Computer players. An AI reads the same views as the UI and issues the same [`Command`]s as a
//! human, so it runs identically on every lockstep peer and shows up in replays.
//!
//! [`Command`]: saecula_sim::Command

mod economy;
mod military;
mod progress;
mod runner;
mod world;

pub use runner::{MatchResult, random_civ, run_custom, run_match};

use saecula_sim::{Command, PlayerId, Sim};

/// Ticks between decisions (1 s): plenty for a build order, and cheap.
const THINK_TICKS: u64 = 20;
/// Workers the AI aims for.
const WORKERS: usize = 16;
/// Idle soldiers needed before an attack wave goes out, plus [`WAVE_PER_AGE`] per age.
const WAVE: usize = 8;
const WAVE_PER_AGE: usize = 1;

/// A rule-based opponent: a fixed build order, then attack waves.
pub struct Ai {
    player: PlayerId,
    attacks: bool,
}

impl Ai {
    pub fn new(player: PlayerId) -> Self {
        Self { player, attacks: true }
    }

    /// An AI that builds up and climbs the ages but never sends attack waves (a sandbox
    /// opponent, and a test of the economy alone).
    pub fn peaceful(player: PlayerId) -> Self {
        Self { player, attacks: false }
    }

    /// Call once before every [`Sim::tick`]; it thinks every [`THINK_TICKS`] ticks.
    pub fn update(&mut self, sim: &mut Sim) {
        for o in self.decide(sim) {
            sim.submit(self.player, o);
        }
    }

    /// This tick's orders without submitting them, for an AI whose commands travel through a
    /// lockstep session like a human's.
    pub fn decide(&mut self, sim: &mut Sim) -> Vec<Command> {
        let mut orders = Vec::new();
        // Offset by player so both AIs do not think on the same tick.
        if !(sim.tick_count() + u64::from(self.player) * 7).is_multiple_of(THINK_TICKS) || sim.winner().is_some() {
            return orders;
        }
        if let Some(w) = world::World::read(sim, self.player) {
            economy::plan(&w, sim, &mut orders);
            progress::plan(&w, &mut orders);
            military::plan(&w, self.attacks, &mut orders);
        }
        orders
    }
}

#[cfg(test)]
#[path = "../../../tests/crates/ai/src/lib.rs"]
mod tests;
