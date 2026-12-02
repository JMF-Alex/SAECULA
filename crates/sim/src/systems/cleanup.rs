//! Removes destroyed objects and depleted nodes, then checks for a winner.

use bevy_ecs::prelude::{Commands, Entity, Query, ResMut, With};

use crate::components::{Building, Health, Node, Owner};
use crate::resources::{Map, ObjectIndex, Outcome};
use crate::{MAX_PLAYERS, ObjectId, PlayerId};

pub(crate) fn remove_dead(
    mut commands: Commands,
    mut map: ResMut<Map>,
    mut index: ResMut<ObjectIndex>,
    dead: Query<(Entity, &ObjectId, &Health, Option<&Building>)>,
    nodes: Query<(Entity, &ObjectId, &Node)>,
) {
    // Removal is a set operation, so query order does not matter.
    let mut freed = false;
    for (e, id, health, b) in &dead {
        if health.hp <= 0 {
            if let Some(b) = b {
                map.set_occupied(b.origin, b.size, false);
                freed = true;
            }
            index.0.remove(id);
            commands.entity(e).despawn();
        }
    }
    for (e, id, n) in &nodes {
        if n.remaining == 0 {
            map.set_occupied(n.tile, n.size, false);
            freed = true;
            index.0.remove(id);
            commands.entity(e).despawn();
        }
    }
    if freed {
        map.relabel();
    }
}

/// A player with no buildings left is out; the last one standing wins.
pub(crate) fn outcome(mut outcome: ResMut<Outcome>, buildings: Query<(&Owner, &Health), With<Building>>) {
    if outcome.0.is_some() {
        return;
    }
    let mut alive = [false; MAX_PLAYERS];
    for (owner, health) in &buildings {
        if health.hp > 0
            && let Some(a) = alive.get_mut(usize::from(owner.0))
        {
            *a = true;
        }
    }
    let mut standing = alive
        .iter()
        .enumerate()
        .filter(|(_, a)| **a)
        .map(|(p, _)| p as PlayerId);
    if let (Some(p), None) = (standing.next(), standing.next()) {
        outcome.0 = Some(p);
    }
}

#[cfg(test)]
#[path = "../../../../tests/crates/sim/src/systems/cleanup.rs"]
mod tests;
