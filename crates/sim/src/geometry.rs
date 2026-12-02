//! Distances between units and objects, and where to stand to reach an object. Integer only.

use saecula_math::{SUB, TilePos, WorldPos};

use crate::resources::Map;

/// How close (sub-units, to the object's edge) a worker must be to gather, build or deposit.
pub(crate) const REACH: i64 = SUB as i64;

/// The area an object covers: a unit's point, or a building's/node's square of tiles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Shape {
    Point(WorldPos),
    Tiles { min: TilePos, size: i32 },
}

impl Shape {
    /// Straight-line distance in sub-units from `from` to the nearest point of the shape.
    pub fn distance(self, from: WorldPos) -> i64 {
        let (x0, y0, x1, y1) = match self {
            Shape::Point(p) => (p.x, p.y, p.x, p.y),
            Shape::Tiles { min, size } => (min.x * SUB, min.y * SUB, (min.x + size) * SUB, (min.y + size) * SUB),
        };
        let dx = i64::from((x0 - from.x).max(0).max(from.x - x1));
        let dy = i64::from((y0 - from.y).max(0).max(from.y - y1));
        (dx * dx + dy * dy).isqrt()
    }

    fn tiles(self) -> (TilePos, i32) {
        match self {
            Shape::Point(p) => (p.tile(), 1),
            Shape::Tiles { min, size } => (min, size),
        }
    }
}

pub(crate) fn tile_center(t: TilePos) -> WorldPos {
    WorldPos::new(t.x * SUB + SUB / 2, t.y * SUB + SUB / 2, 0)
}

/// The walkable tile on or around `shape` nearest to `from`, searching up to 3 rings out.
/// Ties keep the first tile in row order, so the choice is deterministic.
pub(crate) fn approach(map: &Map, from: WorldPos, shape: Shape) -> Option<TilePos> {
    let (min, size) = shape.tiles();
    for r in 1..=3 {
        let mut best: Option<(i64, TilePos)> = None;
        for y in min.y - r..min.y + size + r {
            for x in min.x - r..min.x + size + r {
                let t = TilePos::new(x, y);
                if !map.walkable(t) {
                    continue;
                }
                let c = tile_center(t);
                let (dx, dy) = (i64::from(c.x - from.x), i64::from(c.y - from.y));
                let d = dx * dx + dy * dy;
                if best.is_none_or(|(bd, _)| d < bd) {
                    best = Some((d, t));
                }
            }
        }
        if let Some((_, t)) = best {
            return Some(t);
        }
    }
    None
}

#[cfg(test)]
#[path = "../../../tests/crates/sim/src/geometry.rs"]
mod tests;
