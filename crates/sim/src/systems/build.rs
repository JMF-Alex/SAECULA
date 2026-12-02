//! Workers next to their foundation add one tick of work each; health grows with progress.

use bevy_ecs::prelude::{Query, Res, ResMut};

use super::{halt, seek};
use crate::components::{Building, Health, Movement, Position, Task};
use crate::geometry::{REACH, Shape};
use crate::resources::{Map, ObjectIndex, PathQueue, Tick};

pub(crate) fn work(
    tick: Res<Tick>,
    map: Res<Map>,
    index: Res<ObjectIndex>,
    mut queue: ResMut<PathQueue>,
    mut workers: Query<(&Position, &mut Task, &mut Movement)>,
    mut sites: Query<(&mut Building, &mut Health)>,
) {
    for (&id, &e) in &index.0 {
        let Ok((pos, mut task, mut mv)) = workers.get_mut(e) else {
            continue;
        };
        let Task::Build { site } = *task else { continue };
        let Some(Ok((mut b, mut health))) = index.0.get(&site).map(|&s| sites.get_mut(s)) else {
            *task = Task::Idle;
            continue;
        };
        if b.complete() {
            *task = Task::Idle;
            halt(&mut mv);
            continue;
        }
        let shape = Shape::Tiles {
            min: b.origin,
            size: b.size,
        };
        if shape.distance(pos.0) > REACH {
            seek(&map, &mut queue, tick.0, id, pos.0, &mut mv, shape);
            continue;
        }
        halt(&mut mv);
        // Add this tick's share of max hp, so damage taken while building is kept.
        let hp_at = |p: u32| i64::from(health.max) * i64::from(p) / i64::from(b.build_ticks);
        let gain = (hp_at(b.built + 1) - hp_at(b.built)) as i32;
        health.hp = (health.hp + gain).min(health.max);
        b.built += 1;
    }
}

#[cfg(test)]
#[path = "../../../../tests/crates/sim/src/systems/build.rs"]
mod tests;
