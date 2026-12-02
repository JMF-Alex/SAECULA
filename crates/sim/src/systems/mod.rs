//! The tick schedule. Systems run single-threaded in a fixed chain (ADR-2); deferred spawns and
//! despawns are applied between them. Systems whose result depends on order walk
//! [`ObjectIndex`] (sorted by id) instead of the query's storage order.

mod build;
mod cleanup;
mod combat;
mod commands;
mod enqueue;
pub(crate) mod flow;
mod gather;
mod income;
mod movement;
mod pathing;
mod production;
mod targeting;

use bevy_ecs::prelude::{IntoScheduleConfigs, Query, ResMut, Schedule};
use bevy_ecs::schedule::SingleThreadedExecutor;
use saecula_math::WorldPos;

use crate::components::{Building, Cooldown, Movement, Node, Position};
use crate::geometry::{REACH, Shape, approach, tile_center};
use crate::resources::{Map, PathQueue, Tick};
use crate::{ObjectId, REPATH_TICKS};

pub(crate) fn schedule() -> Schedule {
    let mut schedule = Schedule::default();
    schedule.set_executor(SingleThreadedExecutor::new());
    schedule.add_systems(
        (
            commands::apply,
            cool_down,
            targeting::acquire,
            gather::work,
            build::work,
            combat::fight,
            production::train,
            income::pay,
            flow::follow,
            pathing::plan,
            movement::advance,
            cleanup::remove_dead,
            cleanup::outcome,
            advance_tick,
        )
            .chain(),
    );
    schedule
}

fn advance_tick(mut tick: ResMut<Tick>) {
    tick.0 += 1;
}

fn cool_down(mut q: Query<&mut Cooldown>) {
    for mut c in &mut q {
        c.0 = c.0.saturating_sub(1);
    }
}

/// The area an object covers: its footprint, its node tile, or its position.
fn shape_of(building: Option<&Building>, node: Option<&Node>, pos: Option<&Position>) -> Option<Shape> {
    match (building, node, pos) {
        (Some(b), _, _) => Some(Shape::Tiles {
            min: b.origin,
            size: b.size,
        }),
        (_, Some(n), _) => Some(Shape::Tiles {
            min: n.tile,
            size: n.size,
        }),
        (_, _, Some(p)) => Some(Shape::Point(p.0)),
        _ => None,
    }
}

/// Stops walking: the unit has arrived and is working.
fn halt(mv: &mut Movement) {
    *mv = Movement::default();
}

/// Asks pathing for a route next to `shape`, unless a search is pending, the current path
/// already ends near it, or the unit asked less than [`REPATH_TICKS`] ago.
fn seek(map: &Map, queue: &mut PathQueue, tick: u64, id: ObjectId, pos: WorldPos, mv: &mut Movement, shape: Shape) {
    if mv.goal.is_some() || tick < mv.retry_at {
        return;
    }
    if mv
        .path
        .first()
        .is_some_and(|&dest| shape.distance(tile_center(dest)) <= REACH * 2)
    {
        return;
    }
    mv.retry_at = tick + REPATH_TICKS;
    mv.flow = None;
    mv.goal = approach(map, pos, shape);
    if mv.goal.is_some() {
        queue.0.push_back(id);
    }
}
