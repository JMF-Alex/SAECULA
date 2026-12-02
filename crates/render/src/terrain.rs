//! Terrain chunk meshes: 4 vertices per tile, flat colour per type, slope-shaded.

use glam::{Vec2, Vec3};
use saecula_math::TilePos;
use saecula_world::{CHUNK, Terrain, TileMap};

use crate::vertex::{Vertex, srgb_to_linear};

pub(crate) struct ChunkMesh {
    /// 4 vertices per tile, in corner order a, b, c, d (see `TileMap::tile_corners`).
    pub vertices: Vec<Vertex>,
    /// World-screen bounding box.
    pub min: Vec2,
    pub max: Vec2,
}

/// Index pattern for `tiles` quads, matching `TileMap::height_at`'s (a,b,c)+(a,c,d) split.
pub(crate) fn quad_indices(tiles: u32) -> Vec<u16> {
    (0..tiles as u16)
        .flat_map(|t| [0, 1, 2, 0, 2, 3].map(|i| t * 4 + i))
        .collect()
}

pub(crate) fn build_chunk(map: &TileMap, cx: u32, cy: u32) -> ChunkMesh {
    let mut vertices = Vec::new();
    let (mut min, mut max) = (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN));
    for y in cy * CHUNK..((cy + 1) * CHUNK).min(map.height()) {
        for x in cx * CHUNK..((cx + 1) * CHUNK).min(map.width()) {
            let t = TilePos::new(x as i32, y as i32);
            let h = map.tile_corners(t).map(f32::from);
            let color = tile_color(map.terrain(t), h, x, y);
            for (i, (dx, dy)) in [(0, 0), (1, 0), (1, 1), (0, 1)].into_iter().enumerate() {
                let v = Vertex::at(Vec3::new((x + dx) as f32, (y + dy) as f32, h[i]), map, color);
                min = min.min(Vec2::new(v.pos[0], v.pos[1]));
                max = max.max(Vec2::new(v.pos[0], v.pos[1]));
                vertices.push(v);
            }
        }
    }
    ChunkMesh { vertices, min, max }
}

/// Flat per-type colour, shaded by the tile slope (light from the upper-left of the screen).
fn tile_color(terrain: Terrain, [a, b, c, d]: [f32; 4], x: u32, y: u32) -> [f32; 3] {
    let base = match terrain {
        Terrain::Water => 0x2F4A7A, // Lapis
        Terrain::Grass => 0x5E7F3A,
        Terrain::Dirt => 0x8A6A44,
        Terrain::Rock => 0x7A746C,
    };
    // Screen upper-left is world -x, so slopes rising along +x face the light.
    let dzdx = (b + c - a - d) / 2.0;
    let checker = if (x + y).is_multiple_of(2) { 1.0 } else { 0.96 }; // makes the grid readable
    let shade = (1.0 + 0.2 * dzdx).clamp(0.55, 1.4) * checker;
    srgb_to_linear(base).map(|c| c * shade)
}

#[cfg(test)]
#[path = "../../../tests/crates/render/src/terrain.rs"]
mod tests;
