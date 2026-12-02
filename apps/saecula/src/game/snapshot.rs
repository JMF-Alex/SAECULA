//! The sim state the client draws and reads, captured once per tick.

use std::collections::BTreeSet;

use glam::Vec3;
use saecula_data::Cost;
use saecula_sim::{BuildingView, NodeView, ObjectId, PlayerId, Sim, UnitView};

pub struct Snapshot {
    /// Units at the previous tick, sorted by id.
    prev: Vec<UnitView>,
    pub units: Vec<UnitView>,
    pub buildings: Vec<BuildingView>,
    pub nodes: Vec<NodeView>,
    /// The local player's stockpile.
    pub stock: Cost,
    /// The local player's age and researched techs.
    pub age: u8,
    pub techs: saecula_data::TechSet,
    pub winner: Option<PlayerId>,
    /// Units facing left (they keep the way they last walked).
    pub left: BTreeSet<ObjectId>,
}

impl Snapshot {
    /// Reads the sim; `prev` and `left` are the units and facings of the previous snapshot.
    pub fn capture(sim: &mut Sim, player: PlayerId, prev: Vec<UnitView>, left: &BTreeSet<ObjectId>) -> Self {
        let units = sim.units();
        let left = (units.iter())
            .filter(|u| {
                let Ok(i) = prev.binary_search_by_key(&u.id, |p| p.id) else {
                    return false;
                };
                let (a, b) = (prev[i].pos.to_tiles(), u.pos.to_tiles());
                let dx = (b.x - b.y) - (a.x - a.y); // screen x grows with x - y
                if dx == 0.0 { left.contains(&u.id) } else { dx < 0.0 }
            })
            .map(|u| u.id)
            .collect();
        Self {
            prev,
            units,
            left,
            buildings: sim.buildings(),
            nodes: sim.nodes(),
            stock: sim.stock(player),
            age: sim.age(player),
            techs: sim.techs(player),
            winner: sim.winner(),
        }
    }

    /// Units with tile-space positions blended `alpha` of the way from the previous tick. Units
    /// that just spawned are drawn where they are.
    pub fn interpolated(&self, alpha: f32) -> impl Iterator<Item = (&UnitView, Vec3)> {
        self.units.iter().map(move |u| {
            let now = u.pos.to_tiles();
            let pos = match self.prev.binary_search_by_key(&u.id, |p| p.id) {
                Ok(i) => self.prev[i].pos.to_tiles().lerp(now, alpha),
                Err(_) => now,
            };
            // Units on one tile (gatherers at a bush, builders) stand slightly apart, per id,
            // so each can be seen and clicked. Drawing only: the sim position is unchanged.
            let nudge = |k: u32| ((u.id.0.wrapping_mul(k) % 9) as f32 - 4.0) * 0.06;
            (u, pos + Vec3::new(nudge(37), nudge(53), 0.0))
        })
    }

    pub fn node(&self, id: ObjectId) -> Option<&NodeView> {
        self.nodes.iter().find(|n| n.id == id)
    }

    pub fn building(&self, id: ObjectId) -> Option<&BuildingView> {
        self.buildings.iter().find(|b| b.id == id)
    }

    pub fn unit(&self, id: ObjectId) -> Option<&UnitView> {
        self.units
            .binary_search_by_key(&id, |u| u.id)
            .ok()
            .map(|i| &self.units[i])
    }
}
