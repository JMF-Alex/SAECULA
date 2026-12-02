//! The JSON shapes, name-based. Unknown fields are errors so typos never pass silently.

use serde::Deserialize;

use crate::{Cost, Resource};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RawDefs {
    pub gather: RawGather,
    pub income_ticks: u32,
    pub ages: Vec<RawAge>,
    pub units: Vec<RawUnit>,
    pub buildings: Vec<RawBuilding>,
    #[serde(default)]
    pub techs: Vec<RawTech>,
    #[serde(default)]
    pub civs: Vec<RawCiv>,
    pub nodes: Vec<RawNode>,
    pub start: RawStart,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RawGather {
    pub ticks_per_unit: u32,
    pub carry: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RawAge {
    pub name: String,
    #[serde(default)]
    pub cost: Cost,
    #[serde(default)]
    pub research_ticks: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RawAttack {
    pub damage: i32,
    pub range: i32,
    pub cooldown: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RawUnit {
    pub name: String,
    pub look: String,
    #[serde(default)]
    pub age: u8,
    pub hp: i32,
    pub speed: i32,
    pub sight: i32,
    pub cost: Cost,
    pub train_ticks: u32,
    #[serde(default)]
    pub worker: bool,
    pub attack: Option<RawAttack>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RawBuilding {
    pub name: String,
    #[serde(default)]
    pub age: u8,
    pub size: i32,
    pub hp: i32,
    pub height: u8,
    pub cost: Cost,
    pub build_ticks: u32,
    #[serde(default)]
    pub trains: Vec<String>,
    #[serde(default)]
    pub drop_off: bool,
    #[serde(default)]
    pub income: Cost,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RawTech {
    pub name: String,
    pub age: u8,
    pub at: String,
    pub cost: Cost,
    pub research_ticks: u32,
    #[serde(default)]
    pub units: Vec<String>,
    #[serde(default)]
    pub hp: i32,
    #[serde(default)]
    pub damage: i32,
    #[serde(default)]
    pub carry: u32,
}

fn one() -> i32 {
    1
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RawNode {
    pub name: String,
    pub resource: Resource,
    pub amount: u32,
    /// 0 or missing: no limit.
    #[serde(default)]
    pub max_workers: u8,
    /// Footprint side in tiles; missing: 1.
    #[serde(default = "one")]
    pub size: i32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RawStart {
    pub resources: Cost,
    pub building: String,
    pub unit: String,
    pub units: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RawCiv {
    pub name: String,
    pub description: String,
    #[serde(default)]
    pub start: Cost,
    #[serde(default)]
    pub bonus: RawBonus,
    #[serde(default)]
    pub units: Vec<String>,
}

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub(super) struct RawBonus {
    #[serde(default)]
    pub units: Vec<String>,
    #[serde(default)]
    pub hp: i32,
    #[serde(default)]
    pub damage: i32,
    #[serde(default)]
    pub carry: u32,
}
