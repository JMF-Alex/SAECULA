//! What the local player has selected: a group of own units, one own building, or a resource
//! (berries, a tree) to see how much is left. Purely local
//! UI state; only the commands it produces reach the sim.

use std::collections::BTreeSet;

use saecula_sim::ObjectId;

use super::Snapshot;

#[derive(Default)]
pub struct Selection {
    pub units: BTreeSet<ObjectId>,
    pub building: Option<ObjectId>,
    /// Inspected only: resources take no orders.
    pub node: Option<ObjectId>,
}

impl Selection {
    pub fn clear(&mut self) {
        self.units.clear();
        self.building = None;
        self.node = None;
    }

    pub fn contains(&self, id: ObjectId) -> bool {
        self.units.contains(&id) || self.building == Some(id)
    }

    /// Drops objects that died this tick.
    pub fn retain_alive(&mut self, view: &Snapshot) {
        self.units.retain(|&id| view.unit(id).is_some());
        self.building = self.building.filter(|&id| view.building(id).is_some());
        self.node = self.node.filter(|&id| view.node(id).is_some());
    }
}
