//! Applies queued player commands, in `(player, sequence)` order. This is the trust boundary:
//! anything a player does not own or cannot afford is silently ignored.

use bevy_ecs::prelude::{Commands, Entity, Query, Res, ResMut};
use saecula_data::BuildingKindId;
use saecula_math::TilePos;

use super::enqueue::{Producers, enqueue};
use super::flow::{FLOW_MIN, Flows};
use super::shape_of;
use crate::components::{Building, Movement, Node, Owner, Position, Task, UnitKind};
use crate::geometry::approach;
use crate::progress::{Progresses, Queued};
use crate::resources::{GameDefs, Map, NextId, ObjectIndex, PathQueue, Pending, Players};
use crate::spawn::{building_bundle, spawn_deferred, spread};
use crate::{Command, ObjectId, PlayerId, SPREAD_RADIUS};

type Units<'w, 's> = Query<
    'w,
    's,
    (
        &'static Owner,
        &'static UnitKind,
        &'static Position,
        &'static mut Task,
        &'static mut Movement,
    ),
>;
type Objects<'w, 's> = Query<
    'w,
    's,
    (
        Option<&'static Owner>,
        Option<&'static Building>,
        Option<&'static Node>,
        Option<&'static Position>,
    ),
>;

pub(crate) fn apply(
    mut commands: Commands,
    mut pending: ResMut<Pending>,
    defs: Res<GameDefs>,
    mut map: ResMut<Map>,
    mut index: ResMut<ObjectIndex>,
    mut next: ResMut<NextId>,
    mut players: ResMut<Players>,
    progress: Res<Progresses>,
    mut queue: ResMut<PathQueue>,
    mut flows: ResMut<Flows>,
    mut units: Units,
    objects: Objects,
    mut producers: Producers,
) {
    let mut cmds = std::mem::take(&mut pending.0);
    cmds.sort_by_key(|(player, seq, _)| (*player, *seq));
    for (player, _, cmd) in cmds {
        match cmd {
            Command::Move { units: ids, target } => {
                let owned = owned(&index, &units, player, &ids);
                // Each unit gets its own destination tile so a group does not pile onto one spot,
                // all in the group's region so none of them are unreachable.
                let region = owned
                    .first()
                    .and_then(|&(_, e)| units.get(e).ok())
                    .and_then(|u| map.region_near(u.2.0.tile()));
                let goals = spread(&map, target, owned.len(), SPREAD_RADIUS, region);
                // From the nearest reachable spread tile: the clicked tile may be water.
                let field = (goals.first())
                    .filter(|_| owned.len() >= FLOW_MIN)
                    .map(|&g| flows.add(&map, g));
                for (i, (id, e)) in owned.into_iter().enumerate() {
                    let Ok((_, _, _, mut task, mut mv)) = units.get_mut(e) else {
                        continue;
                    };
                    *task = Task::Move;
                    reset(&mut mv);
                    match (field, goals.get(i).copied()) {
                        (Some(f), Some(goal)) => mv.flow = Some((f, goal)),
                        (None, Some(goal)) => {
                            mv.goal = Some(goal);
                            queue.0.push_back(id);
                        }
                        (_, None) => {}
                    }
                }
            }
            Command::Stop { units: ids } => {
                for (_, e) in owned(&index, &units, player, &ids) {
                    if let Ok((_, _, _, mut task, mut mv)) = units.get_mut(e) {
                        *task = Task::Idle;
                        reset(&mut mv);
                    }
                }
            }
            Command::Target { units: ids, target } => {
                let Some(t) = index.0.get(&target).and_then(|&e| objects.get(e).ok()) else {
                    continue;
                };
                let Some(shape) = shape_of(t.1, t.2, t.3) else { continue };
                let enemy = t.0.is_some_and(|o| o.0 != player);
                let own_site = t.0.is_some_and(|o| o.0 == player) && t.1.is_some_and(|b| !b.complete());
                for (id, e) in owned(&index, &units, player, &ids) {
                    let Ok((_, kind, pos, mut task, mut mv)) = units.get_mut(e) else {
                        continue;
                    };
                    let def = defs.0.unit(kind.0);
                    reset(&mut mv);
                    *task = match t.2 {
                        Some(n) if def.worker => Task::Gather {
                            node: target,
                            resource: n.resource,
                            at: n.tile,
                        },
                        _ if enemy && def.attack.is_some() => Task::Attack { target, resume: None },
                        _ if own_site && def.worker => Task::Build { site: target },
                        _ => {
                            mv.goal = approach(&map, pos.0, shape);
                            if mv.goal.is_some() {
                                queue.0.push_back(id);
                            }
                            Task::Move
                        }
                    };
                }
            }
            Command::Place {
                units: ids,
                building,
                origin,
            } => {
                let workers: Vec<Entity> = owned(&index, &units, player, &ids)
                    .into_iter()
                    .filter(|&(_, e)| units.get(e).is_ok_and(|u| defs.0.unit(u.1.0).worker))
                    .map(|(_, e)| e)
                    .collect();
                // The builders must be able to walk to the site.
                let home = workers
                    .first()
                    .and_then(|&e| units.get(e).ok())
                    .and_then(|u| map.region_near(u.2.0.tile()));
                if home.is_none()
                    || map.region(origin) != home
                    || !place(
                        &defs,
                        &map,
                        &mut players,
                        progress.of(player).age,
                        player,
                        building,
                        origin,
                    )
                {
                    continue;
                }
                let bundle = building_bundle(&defs.0, player, building, origin, false);
                let site = spawn_deferred(&mut commands, &mut next, &mut index, bundle);
                map.set_occupied(origin, defs.0.building(building).size, true);
                map.relabel();
                for e in workers {
                    if let Ok((_, _, _, mut task, mut mv)) = units.get_mut(e) {
                        *task = Task::Build { site };
                        reset(&mut mv);
                    }
                }
            }
            Command::Train { building, unit } => {
                let item = Queued::Unit(unit);
                enqueue(
                    &defs.0,
                    &index,
                    &mut players,
                    &progress,
                    &mut producers,
                    player,
                    building,
                    item,
                );
            }
            Command::Advance { building } => {
                let item = Queued::Age(progress.of(player).age.saturating_add(1));
                enqueue(
                    &defs.0,
                    &index,
                    &mut players,
                    &progress,
                    &mut producers,
                    player,
                    building,
                    item,
                );
            }
            Command::Research { building, tech } => {
                let item = Queued::Tech(tech);
                enqueue(
                    &defs.0,
                    &index,
                    &mut players,
                    &progress,
                    &mut producers,
                    player,
                    building,
                    item,
                );
            }
            Command::ChooseCiv { .. } => {} // applied in `Sim::tick`, before the systems
        }
    }
}

/// The player's own units among `ids`, sorted and deduplicated.
fn owned(index: &ObjectIndex, units: &Units, player: PlayerId, ids: &[ObjectId]) -> Vec<(ObjectId, Entity)> {
    let mut v: Vec<(ObjectId, Entity)> = ids
        .iter()
        .filter_map(|id| index.0.get(id).map(|&e| (*id, e)))
        .filter(|&(_, e)| units.get(e).is_ok_and(|u| u.0.0 == player))
        .collect();
    v.sort_unstable_by_key(|&(id, _)| id);
    v.dedup_by_key(|&mut (id, _)| id);
    v
}

fn reset(mv: &mut Movement) {
    *mv = Movement::default();
}

fn pay(players: &mut Players, player: PlayerId, price: saecula_data::Cost) -> bool {
    players
        .0
        .get_mut(usize::from(player))
        .is_some_and(|stock| stock.pay(&price))
}

/// Validates a placement and pays for it.
fn place(
    defs: &GameDefs,
    map: &Map,
    players: &mut Players,
    age: u8,
    player: PlayerId,
    kind: BuildingKindId,
    at: TilePos,
) -> bool {
    let Some(def) = defs.0.buildings.get(usize::from(kind.0)) else {
        return false;
    };
    def.age <= age && map.can_place(at, def.size) && pay(players, player, def.cost)
}
