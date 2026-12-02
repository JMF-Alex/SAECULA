//! What the AI knows each time it thinks: a snapshot of its own and the enemy's objects.

use std::sync::Arc;

use saecula_data::{CivId, Cost, Defs, TechSet};
use saecula_math::TilePos;
use saecula_sim::{BuildingView, NodeView, PlayerId, Sim, UnitView};

pub(crate) struct World {
    pub defs: Arc<Defs>,
    pub stock: Cost,
    pub age: u8,
    pub techs: TechSet,
    pub civ: Option<CivId>,
    pub workers: Vec<UnitView>,
    pub soldiers: Vec<UnitView>,
    pub buildings: Vec<BuildingView>,
    pub enemy_buildings: Vec<BuildingView>,
    pub nodes: Vec<NodeView>,
    /// Centre of the main drop-off (the town center).
    pub home: TilePos,
    /// A tile under the town center: its terrain region is the base's region, for reachability.
    pub home_ground: TilePos,
}

impl World {
    /// `None` once the player has no completed drop-off: the AI has nothing left to run.
    pub fn read(sim: &mut Sim, player: PlayerId) -> Option<Self> {
        let defs = sim.defs().clone();
        let (mine, theirs): (Vec<_>, Vec<_>) = sim.buildings().into_iter().partition(|b| b.owner == player);
        let tc = mine.iter().find(|b| b.complete() && defs.building(b.kind).drop_off)?;
        let home = TilePos::new(tc.origin.x + tc.size / 2, tc.origin.y + tc.size / 2);
        let home_ground = tc.origin;
        let (workers, soldiers) = sim
            .units()
            .into_iter()
            .filter(|u| u.owner == player)
            .partition(|u| defs.unit(u.kind).worker);
        Some(Self {
            stock: sim.stock(player),
            age: sim.age(player),
            techs: sim.techs(player),
            civ: sim.civ(player),
            workers,
            soldiers,
            buildings: mine,
            enemy_buildings: theirs,
            nodes: sim.nodes(),
            home,
            home_ground,
            defs,
        })
    }

    /// The completed main drop-off: where workers train and ages are researched.
    pub fn town_center(&self) -> Option<&BuildingView> {
        (self.buildings.iter()).find(|b| b.complete() && b.kind == self.defs.start.building)
    }

    pub fn dist2(a: TilePos, b: TilePos) -> i32 {
        (a.x - b.x).pow(2) + (a.y - b.y).pow(2)
    }
}
