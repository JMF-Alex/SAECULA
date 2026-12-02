//! Custom maps made in the editor: painted terrain plus hand-placed resources. Start positions
//! are not stored; a match places the bases the same way as on generated maps.

use saecula_math::TilePos;

use crate::{Terrain, TileMap};

/// Smallest and largest map side a custom map may have.
pub const SIDES: std::ops::RangeInclusive<u32> = 32..=512;

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct MapFile {
    pub map: TileMap,
    /// Resource nodes by kind name (`"tree"`, `"berries"`), one per tile.
    pub nodes: Vec<(TilePos, String)>,
}

impl MapFile {
    /// A file read from disk is untrusted: sizes must match and everything must be on the map.
    pub fn validate(&self) -> Result<(), String> {
        let m = &self.map;
        let (w, h) = (m.width as usize, m.height as usize);
        if !SIDES.contains(&m.width) || !SIDES.contains(&m.height) {
            return Err(format!("map size {w}×{h} is outside {SIDES:?}"));
        }
        if m.tiles.len() != w * h || m.corners.len() != (w + 1) * (h + 1) {
            return Err("map data does not match its size".to_owned());
        }
        if self.nodes.iter().any(|(t, _)| !m.in_bounds(*t)) {
            return Err("a resource lies outside the map".to_owned());
        }
        Ok(())
    }
}

impl TileMap {
    /// Paints one tile. Water sinks its corners to sea level; land on a sea-level corner
    /// lifts it one level, so shores slope naturally.
    pub fn paint(&mut self, t: TilePos, terrain: Terrain) {
        if !self.in_bounds(t) {
            return;
        }
        let (x, y, w) = (t.x as usize, t.y as usize, self.width as usize);
        self.tiles[y * w + x] = terrain;
        for (cx, cy) in [(x, y), (x + 1, y), (x, y + 1), (x + 1, y + 1)] {
            let c = &mut self.corners[cy * (w + 1) + cx];
            *c = if terrain == Terrain::Water { 0 } else { (*c).max(1) };
        }
    }
}

#[cfg(test)]
#[path = "../../../tests/crates/world/src/custom.rs"]
mod tests;
