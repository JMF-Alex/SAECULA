//! The tile map and its height queries.

use glam::Vec2;
use saecula_math::{SUB, TilePos, WorldPos};

use crate::Terrain;

/// A `width × height` tile map. Heights live on the `(width+1) × (height+1)` tile corners,
/// in whole levels (1 level = 1 tile unit = `SUB` sub-units). Water sits at level 0.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct TileMap {
    pub(crate) width: u32,
    pub(crate) height: u32,
    /// Row-major, `(width+1) × (height+1)`.
    pub(crate) corners: Vec<u8>,
    /// Row-major, `width × height`.
    pub(crate) tiles: Vec<Terrain>,
}

impl TileMap {
    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn in_bounds(&self, t: TilePos) -> bool {
        t.x >= 0 && t.y >= 0 && (t.x as u32) < self.width && (t.y as u32) < self.height
    }

    /// Terrain of an in-bounds tile.
    pub fn terrain(&self, t: TilePos) -> Terrain {
        self.tiles[(t.y as u32 * self.width + t.x as u32) as usize]
    }

    /// Whether ground units may stand on a tile. Off-map is blocked.
    pub fn walkable(&self, t: TilePos) -> bool {
        self.in_bounds(t) && self.terrain(t).walkable()
    }

    /// Height level of a corner, `0..=width` × `0..=height`.
    pub fn corner(&self, x: u32, y: u32) -> u8 {
        self.corners[(y * (self.width + 1) + x) as usize]
    }

    /// Corner heights of a tile in order a=(x,y), b=(x+1,y), c=(x+1,y+1), d=(x,y+1).
    pub fn tile_corners(&self, t: TilePos) -> [u8; 4] {
        let (x, y) = (t.x as u32, t.y as u32);
        [
            self.corner(x, y),
            self.corner(x + 1, y),
            self.corner(x + 1, y + 1),
            self.corner(x, y + 1),
        ]
    }

    pub fn max_height(&self) -> u8 {
        self.corners.iter().copied().max().unwrap_or(0)
    }

    /// Surface height at a tile-space point, matching the render mesh exactly: each tile is
    /// split into triangles (a,b,c) and (a,c,d) along its a–c diagonal. Off-map is 0.
    pub fn height_at(&self, p: Vec2) -> f32 {
        let t = TilePos::new(p.x.floor() as i32, p.y.floor() as i32);
        if !self.in_bounds(t) {
            return 0.0;
        }
        let [a, b, c, d] = self.tile_corners(t).map(f32::from);
        let (fx, fy) = (p.x - t.x as f32, p.y - t.y as f32);
        if fx >= fy {
            a + (b - a) * fx + (c - b) * fy
        } else {
            a + (c - d) * fx + (d - a) * fy
        }
    }

    /// Integer surface height (sub-units) at a fixed-point `(x, y)`, for the simulation.
    /// Same triangle split as [`Self::height_at`]; off-map is 0.
    pub fn height_fixed(&self, x: i32, y: i32) -> i32 {
        let t = WorldPos::new(x, y, 0).tile();
        if !self.in_bounds(t) {
            return 0;
        }
        let [a, b, c, d] = self.tile_corners(t).map(i32::from);
        let (fx, fy) = (x - t.x * SUB, y - t.y * SUB);
        if fx >= fy {
            a * SUB + (b - a) * fx + (c - b) * fy
        } else {
            a * SUB + (c - d) * fx + (d - a) * fy
        }
    }
}

#[cfg(test)]
#[path = "../../../tests/crates/world/src/map.rs"]
mod tests;
