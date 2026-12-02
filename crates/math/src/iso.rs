//! 2:1 isometric projection between tile space and world-screen pixels (y down, zoom 1).
//! Floats are fine here: this is for rendering and input, never for the simulation.

use glam::{Vec2, Vec3};

pub const TILE_W: f32 = 64.0;
pub const TILE_H: f32 = 32.0;
pub const HEIGHT_PX: f32 = 16.0;

/// Tile-space `(x, y, z)` to world-screen pixels.
pub fn world_to_screen(p: Vec3) -> Vec2 {
    Vec2::new(
        (p.x - p.y) * (TILE_W / 2.0),
        (p.x + p.y) * (TILE_H / 2.0) - p.z * HEIGHT_PX,
    )
}

/// World-screen pixels to the tile-space `(x, y)` that projects there at height `z`.
pub fn screen_to_world(s: Vec2, z: f32) -> Vec2 {
    let diff = s.x / (TILE_W / 2.0); // x - y
    let sum = (s.y + z * HEIGHT_PX) / (TILE_H / 2.0); // x + y
    Vec2::new(f32::midpoint(sum, diff), f32::midpoint(sum, -diff))
}

#[cfg(test)]
#[path = "../../../tests/crates/math/src/iso.rs"]
mod tests;
