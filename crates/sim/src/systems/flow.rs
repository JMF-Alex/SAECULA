//! Group movement on flow fields. A move order for a big group builds one field toward the
//! target; every unit then steps downhill tile by tile, with no per-unit search and no wait
//! for the path budget. Near the target each unit hands over to A* for its own spread tile.

use std::collections::BTreeMap;

use bevy_ecs::prelude::{Query, Res, ResMut, Resource};
use saecula_math::TilePos;
use saecula_pathfinding::FlowField;

use crate::components::{Movement, Position};
use crate::resources::{Map, ObjectIndex, PathQueue};

/// Groups at least this big get a flow field; smaller ones just use A*.
pub const FLOW_MIN: usize = 16;
/// Within this many tiles (Chebyshev) of its own goal a unit switches to A*.
const HANDOFF: i32 = 4;

/// Live fields by id. A field is dropped once no unit follows it.
#[derive(Resource, Default)]
pub(crate) struct Flows {
    fields: BTreeMap<u32, FlowField>,
    next: u32,
}

impl Flows {
    /// Builds a field toward `target` and returns its id.
    pub fn add(&mut self, map: &Map, target: TilePos) -> u32 {
        let (w, h) = (map.tiles.width(), map.tiles.height());
        let id = self.next;
        self.next += 1;
        self.fields
            .insert(id, FlowField::new(w, h, |t| map.walkable(t), target));
        id
    }

    #[cfg(test)]
    pub fn len(&self) -> usize {
        self.fields.len()
    }
}

/// Gives every flow follower with nothing left to walk its next tile, or hands it to A*.
pub(crate) fn follow(
    mut flows: ResMut<Flows>,
    mut queue: ResMut<PathQueue>,
    index: Res<ObjectIndex>,
    map: Res<Map>,
    mut units: Query<(&Position, &mut Movement)>,
) {
    let mut used = Vec::new();
    // Id order: units handed to A* join the path queue in a fixed order.
    for (&id, &e) in &index.0 {
        let Ok((pos, mut mv)) = units.get_mut(e) else { continue };
        let Some((field, goal)) = mv.flow else { continue };
        used.push(field);
        if !mv.path.is_empty() {
            continue;
        }
        let here = pos.0.tile();
        let near = (here.x - goal.x).abs().max((here.y - goal.y).abs()) <= HANDOFF;
        let next = (flows.fields.get(&field))
            .filter(|_| !near)
            .and_then(|f| f.step(|t| map.walkable(t), here));
        if let Some(t) = next {
            mv.path.push(t);
        } else {
            // Close, stuck (the map changed), or the field is gone: finish with A*.
            mv.flow = None;
            mv.goal = Some(goal);
            queue.0.push_back(id);
        }
    }
    used.sort_unstable();
    used.dedup();
    flows.fields.retain(|id, _| used.binary_search(id).is_ok());
}

#[cfg(test)]
#[path = "../../../../tests/crates/sim/src/systems/flow.rs"]
mod tests;
