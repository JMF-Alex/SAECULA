//! Fixed-point positions (ADR-1): integers only, so they are bit-identical on every platform.

use glam::Vec3;

/// Sub-units per tile (and per height level).
pub const SUB: i32 = 1024;

/// A tile coordinate on the map grid.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default, serde::Serialize, serde::Deserialize)]
pub struct TilePos {
    pub x: i32,
    pub y: i32,
}

impl TilePos {
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}

/// A fixed-point world position: 1 tile = [`SUB`] units, heights use the same unit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct WorldPos {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

impl WorldPos {
    pub const fn new(x: i32, y: i32, z: i32) -> Self {
        Self { x, y, z }
    }

    /// The tile containing this position (floors toward negative infinity).
    pub const fn tile(self) -> TilePos {
        TilePos::new(self.x.div_euclid(SUB), self.y.div_euclid(SUB))
    }

    /// Position in tile units as floats, for rendering only.
    pub fn to_tiles(self) -> Vec3 {
        Vec3::new(self.x as f32, self.y as f32, self.z as f32) / SUB as f32
    }
}

#[cfg(test)]
#[path = "../../../tests/crates/math/src/pos.rs"]
mod tests;
