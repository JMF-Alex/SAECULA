//! Data-driven game definitions (units, buildings, resource nodes, match start), loaded from
//! JSON and validated once. All numbers are integers so the sim stays deterministic.
//!
//! Units: speeds are sub-units per tick and ranges are sub-units (1 tile = 1024); durations
//! are ticks (20 per second).

mod defs;
mod error;
mod load;
mod progress;
mod resource;

pub use defs::{Attack, BuildingDef, BuildingKindId, Defs, Gather, NodeDef, NodeKindId, Start, UnitDef, UnitKindId};
pub use error::DataError;
pub use progress::{AgeDef, Bonus, CivDef, CivId, TechDef, TechId, TechSet, has};
pub use resource::{Cost, Resource};

/// The definitions shipped with the game, compiled in so every peer has identical data.
pub const BUILTIN_JSON: &str = include_str!("../../../assets/data/defs.json");
