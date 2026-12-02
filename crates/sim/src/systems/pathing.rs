//! Budgeted path planning: at most [`PATH_BUDGET`] A* searches per tick.

use bevy_ecs::prelude::{Query, Res, ResMut};

use crate::PATH_BUDGET;
use crate::components::{Movement, Position};
use crate::resources::{Map, ObjectIndex, PathQueue};

pub(crate) fn plan(
    mut queue: ResMut<PathQueue>,
    index: Res<ObjectIndex>,
    map: Res<Map>,
    mut units: Query<(&Position, &mut Movement)>,
) {
    let (w, h) = (map.tiles.width(), map.tiles.height());
    let mut searches = 0;
    while searches < PATH_BUDGET {
        let Some(id) = queue.0.pop_front() else { break };
        let Some(Ok((pos, mut mv))) = index.0.get(&id).map(|&e| units.get_mut(e)) else {
            continue;
        };
        // A unit re-ordered before planning is queued twice; only the first entry has a goal.
        let Some(goal) = mv.goal.take() else { continue };
        if map.region_near(pos.0.tile()) != map.region(goal) {
            mv.path.clear(); // unreachable: stay put instead of flooding the whole region
            continue;
        }
        let mut path = saecula_pathfinding::find_path(w, h, |t| map.walkable(t), pos.0.tile(), goal);
        path.reverse();
        mv.path = path;
        searches += 1;
    }
}

#[cfg(test)]
#[path = "../../../../tests/crates/sim/src/systems/pathing.rs"]
mod tests;
