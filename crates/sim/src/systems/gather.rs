//! Workers harvest a node until they carry a full load, walk it to the nearest own drop-off,
//! and go back. A depleted node is replaced by the nearest one of the same resource nearby, and
//! so is a full one: past a node's `max_workers` (berries: 6), the extra workers move on.

use std::collections::{BTreeMap, BTreeSet};

use bevy_ecs::prelude::{Query, Res, ResMut};
use saecula_data::NodeKindId;

use super::{halt, seek};
use crate::components::{Building, Carry, Cooldown, Movement, Node, Owner, Position, Task};
use crate::geometry::{REACH, Shape};
use crate::progress::Progresses;
use crate::resources::{GameDefs, Map, ObjectIndex, PathQueue, Players, Tick};
use crate::{ObjectId, PlayerId};

/// How far (tiles) a worker looks for a new node when its node runs out.
const RESEEK_TILES: i32 = 10;

pub(crate) fn work(
    tick: Res<Tick>,
    defs: Res<GameDefs>,
    map: Res<Map>,
    index: Res<ObjectIndex>,
    mut queue: ResMut<PathQueue>,
    mut players: ResMut<Players>,
    progress: Res<Progresses>,
    mut workers: Query<(&Owner, &Position, &mut Task, &mut Movement, &mut Carry, &mut Cooldown)>,
    mut nodes: Query<(&ObjectId, &mut Node)>,
    buildings: Query<(&Owner, &Building)>,
) {
    let drop_offs: Vec<(PlayerId, Shape)> = buildings
        .iter()
        .filter(|(_, b)| b.complete() && defs.0.building(b.kind).drop_off)
        .map(|(o, b)| {
            (
                o.0,
                Shape::Tiles {
                    min: b.origin,
                    size: b.size,
                },
            )
        })
        .collect();
    let gather = defs.0.gather;
    let carry_max = |p: PlayerId| defs.0.carry(progress.of(p).techs);
    let limit = |kind: NodeKindId| match defs.0.node(kind).max_workers {
        0 => usize::MAX,
        n => usize::from(n),
    };
    // Workers per node, counted in id order: those past a node's limit look for another one.
    let mut crowd: BTreeMap<ObjectId, usize> = BTreeMap::new();
    let mut overflow = BTreeSet::new();
    for (&id, &e) in &index.0 {
        if let Ok((.., task, _, _, _)) = workers.get(e)
            && let Task::Gather { node, .. } = *task
            && let Some(Ok((_, n))) = index.0.get(&node).map(|&ne| nodes.get(ne))
        {
            let count = crowd.entry(node).or_default();
            if *count < limit(n.kind) {
                *count += 1;
            } else {
                overflow.insert(id);
            }
        }
    }

    // Workers share nodes, so the first in id order gets the last unit of a node.
    for (&id, &e) in &index.0 {
        let Ok((owner, pos, mut task, mut mv, mut carry, mut cd)) = workers.get_mut(e) else {
            continue;
        };
        let Task::Gather { node, resource, at } = *task else {
            continue;
        };
        if carry.resource != Some(resource) {
            *carry = Carry {
                resource: Some(resource),
                amount: 0,
            }; // switched resource: the old load is lost
        }
        let node_e = index
            .0
            .get(&node)
            .copied()
            .filter(|&ne| nodes.get(ne).is_ok_and(|(_, n)| n.remaining > 0));

        if carry.amount >= carry_max(owner.0) || (node_e.is_none() && carry.amount > 0) {
            let drop = drop_offs
                .iter()
                .filter(|d| d.0 == owner.0)
                .map(|d| d.1)
                .min_by_key(|s| (s.distance(pos.0), tie_key(*s)));
            let Some(drop) = drop else {
                *task = Task::Idle;
                continue;
            };
            if drop.distance(pos.0) <= REACH {
                halt(&mut mv);
                if let Some(stock) = players.0.get_mut(usize::from(owner.0)) {
                    stock.add(resource, carry.amount);
                }
                carry.amount = 0;
            } else {
                seek(&map, &mut queue, tick.0, id, pos.0, &mut mv, drop);
            }
            continue;
        }

        let Some(ne) = node_e.filter(|_| !overflow.contains(&id)) else {
            let near = nodes
                .iter()
                .filter(|(_, n)| n.resource == resource && n.remaining > 0)
                .filter(|(nid, n)| crowd.get(*nid).copied().unwrap_or(0) < limit(n.kind))
                .map(|(nid, n)| ((n.tile.x - at.x).pow(2) + (n.tile.y - at.y).pow(2), *nid, n.tile))
                .filter(|&(d, _, _)| d <= RESEEK_TILES * RESEEK_TILES)
                .min();
            *task = near.map_or(Task::Idle, |(_, node, at)| {
                *crowd.entry(node).or_default() += 1;
                Task::Gather { node, resource, at }
            });
            continue;
        };
        let Ok((_, mut n)) = nodes.get_mut(ne) else { continue };
        let shape = Shape::Tiles {
            min: n.tile,
            size: n.size,
        };
        if shape.distance(pos.0) <= REACH {
            halt(&mut mv);
            if cd.0 == 0 {
                n.remaining -= 1;
                carry.amount += 1;
                cd.0 = gather.ticks_per_unit;
            }
        } else {
            seek(&map, &mut queue, tick.0, id, pos.0, &mut mv, shape);
        }
    }
}

/// Tie-break between equally distant drop-offs, independent of query order.
fn tie_key(s: Shape) -> (i32, i32) {
    match s {
        Shape::Tiles { min, .. } => (min.x, min.y),
        Shape::Point(p) => (p.x, p.y),
    }
}

#[cfg(test)]
#[path = "../../../../tests/crates/sim/src/systems/gather.rs"]
mod tests;
