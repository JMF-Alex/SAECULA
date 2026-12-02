//! Player input to the simulation. Commands are the only thing peers exchange in lockstep.

use bevy_ecs::prelude::Component;
use saecula_data::{BuildingKindId, CivId, TechId, UnitKindId};
use saecula_math::TilePos;

pub type PlayerId = u8;

/// Sim-assigned stable identity of a unit, building or resource node. Ordering by `ObjectId`
/// (never `Entity`) keeps iteration deterministic.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
pub struct ObjectId(pub u32);

/// Player orders. Objects the issuing player does not own are ignored.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Command {
    /// Walk to a tile; a group spreads over nearby free tiles.
    Move {
        units: Vec<ObjectId>,
        target: TilePos,
    },
    Stop {
        units: Vec<ObjectId>,
    },
    /// Context action (right-click): workers gather from nodes and build own foundations,
    /// armed units attack enemies; anything else walks next to the target.
    Target {
        units: Vec<ObjectId>,
        target: ObjectId,
    },
    /// Pay for a foundation with its top corner at `origin`; the workers among `units` build it.
    Place {
        units: Vec<ObjectId>,
        building: BuildingKindId,
        origin: TilePos,
    },
    /// Pay for and queue a unit at a completed building.
    Train {
        building: ObjectId,
        unit: UnitKindId,
    },
    /// Pay for and start advancing to the next age, at the town center.
    Advance {
        building: ObjectId,
    },
    /// Pay for and queue a tech at the building that researches it.
    Research {
        building: ObjectId,
        tech: TechId,
    },
    /// Pick this player's civilisation, once per match (see [`crate::Sim::set_civ`]).
    ChooseCiv {
        civ: CivId,
    },
}

/// A command as recorded for replays: submitted while the sim was at `tick`, so it is applied
/// by the next call to [`crate::Sim::tick`].
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct LoggedCommand {
    pub tick: u64,
    pub player: PlayerId,
    pub command: Command,
}
