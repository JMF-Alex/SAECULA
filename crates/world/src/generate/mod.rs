//! Seeded map generation. Integer-only, so the same seed gives the same map on every platform.

mod noise;

use noise::fbm;
use saecula_math::TilePos;

use crate::{Terrain, TileMap};

/// Raw noise levels below this become water (stored height 0).
const SEA: u32 = 3;

impl TileMap {
    pub fn generate(width: u32, height: u32, seed: u32) -> Self {
        let mut corners = Vec::with_capacity(((width + 1) * (height + 1)) as usize);
        for y in 0..=height {
            for x in 0..=width {
                let level = fbm(x, y, seed) * 10 / 65536; // 0..=9
                corners.push(level.saturating_sub(SEA) as u8);
            }
        }
        let mut map = Self {
            width,
            height,
            corners,
            tiles: Vec::new(),
        };
        map.tiles = (0..height)
            .flat_map(|y| (0..width).map(move |x| (x, y)))
            .map(|(x, y)| classify(&map, x, y, seed))
            .collect();
        map
    }
}

fn classify(map: &TileMap, x: u32, y: u32, seed: u32) -> Terrain {
    let h = map.tile_corners(TilePos::new(x as i32, y as i32));
    let (lo, hi) = (
        h.iter().min().copied().unwrap_or(0),
        h.iter().max().copied().unwrap_or(0),
    );
    if hi == 0 {
        Terrain::Water
    } else if hi >= 4 || hi - lo >= 2 {
        Terrain::Rock
    } else if fbm(x, y, seed ^ 0x9E37_79B9) > 36_000 {
        Terrain::Dirt
    } else {
        Terrain::Grass
    }
}

#[cfg(test)]
#[path = "../../../../tests/crates/world/src/generate/mod.rs"]
mod tests;
