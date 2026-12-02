//! Resolved, validated definitions. Cross-references are indices, not names.

use crate::progress::{AgeDef, CivDef, TechDef};
use crate::{BUILTIN_JSON, Cost, Resource};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
pub struct UnitKindId(pub u8);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
pub struct BuildingKindId(pub u8);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NodeKindId(pub u8);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Attack {
    pub damage: i32,
    /// Sub-units from the attacker to the target's edge.
    pub range: i32,
    /// Ticks between hits.
    pub cooldown: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnitDef {
    pub name: String,
    /// The age it unlocks in.
    pub age: u8,
    pub hp: i32,
    /// Sub-units per tick.
    pub speed: i32,
    /// Tiles within which idle soldiers notice enemies.
    pub sight: i32,
    pub cost: Cost,
    pub train_ticks: u32,
    /// Can gather and build.
    pub worker: bool,
    /// Sprite name for the renderer (e.g. `"cavalry"`); purely visual.
    pub look: String,
    pub attack: Option<Attack>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BuildingDef {
    pub name: String,
    /// The age it unlocks in.
    pub age: u8,
    /// Footprint side in tiles.
    pub size: i32,
    pub hp: i32,
    /// Drawn height in levels.
    pub height: u8,
    pub cost: Cost,
    pub build_ticks: u32,
    pub trains: Vec<UnitKindId>,
    /// Workers may drop resources here.
    pub drop_off: bool,
    /// Resources the owner gets every `income_ticks` while it stands complete.
    pub income: Cost,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NodeDef {
    pub name: String,
    pub resource: Resource,
    pub amount: u32,
    /// Most workers gathering it at once; 0: no limit.
    pub max_workers: u8,
    /// Footprint side in tiles (a berry bush covers 2×2).
    pub size: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Gather {
    pub ticks_per_unit: u32,
    pub carry: u32,
}

/// What each player starts a match with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Start {
    pub resources: Cost,
    pub building: BuildingKindId,
    pub unit: UnitKindId,
    pub units: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Defs {
    pub units: Vec<UnitDef>,
    pub buildings: Vec<BuildingDef>,
    pub nodes: Vec<NodeDef>,
    pub gather: Gather,
    pub income_ticks: u32,
    pub ages: Vec<AgeDef>,
    pub techs: Vec<TechDef>,
    pub civs: Vec<CivDef>,
    pub start: Start,
}

impl Defs {
    /// The shipped definitions. They are validated by a test, so this cannot fail at runtime.
    pub fn builtin() -> Self {
        Self::from_json(BUILTIN_JSON).expect("builtin defs are valid (see tests)")
    }

    pub fn unit(&self, id: UnitKindId) -> &UnitDef {
        &self.units[usize::from(id.0)]
    }

    pub fn building(&self, id: BuildingKindId) -> &BuildingDef {
        &self.buildings[usize::from(id.0)]
    }

    pub fn node(&self, id: NodeKindId) -> &NodeDef {
        &self.nodes[usize::from(id.0)]
    }

    pub fn unit_named(&self, name: &str) -> Option<UnitKindId> {
        self.units
            .iter()
            .position(|u| u.name == name)
            .map(|i| UnitKindId(i as u8))
    }

    pub fn building_named(&self, name: &str) -> Option<BuildingKindId> {
        self.buildings
            .iter()
            .position(|b| b.name == name)
            .map(|i| BuildingKindId(i as u8))
    }

    pub fn node_named(&self, name: &str) -> Option<NodeKindId> {
        self.nodes
            .iter()
            .position(|n| n.name == name)
            .map(|i| NodeKindId(i as u8))
    }

    /// Indices of every building kind, in definition order.
    pub fn building_ids(&self) -> impl Iterator<Item = BuildingKindId> {
        (0..self.buildings.len()).map(|i| BuildingKindId(i as u8))
    }
}
