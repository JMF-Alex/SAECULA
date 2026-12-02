//! Moves units along their paths in fixed point and keeps them on the terrain surface.

use bevy_ecs::prelude::{Query, Res};
use saecula_math::{SUB, WorldPos};

use crate::components::{Movement, Position, UnitKind};
use crate::resources::{GameDefs, Map};

pub(crate) fn advance(map: Res<Map>, defs: Res<GameDefs>, mut units: Query<(&UnitKind, &mut Position, &mut Movement)>) {
    // Each unit moves independently, so iteration order cannot affect the result.
    for (kind, mut pos, mut mv) in &mut units {
        let Some(&next) = mv.path.last() else { continue };
        let speed = i64::from(defs.0.unit(kind.0).speed);
        let target = (next.x * SUB + SUB / 2, next.y * SUB + SUB / 2);
        let (dx, dy) = (i64::from(target.0 - pos.0.x), i64::from(target.1 - pos.0.y));
        let dist = (dx * dx + dy * dy).isqrt();
        let (x, y) = if dist <= speed {
            mv.path.pop();
            target
        } else {
            let step = |d: i64| (d * speed / dist) as i32;
            (pos.0.x + step(dx), pos.0.y + step(dy))
        };
        pos.0 = WorldPos::new(x, y, map.tiles.height_fixed(x, y));
    }
}

#[cfg(test)]
#[path = "../../../../tests/crates/sim/src/systems/movement.rs"]
mod tests;
