//! The sim's view of the map: terrain plus tiles occupied by buildings and resource nodes, with
//! connected-region labels so reachability is an O(1) lookup.

use std::sync::Arc;

use bevy_ecs::prelude::Resource;
use saecula_math::TilePos;
use saecula_world::TileMap;

/// Region label of blocked tiles.
const BLOCKED: u32 = u32::MAX;
const NEIGHBOURS: [(i32, i32); 8] = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)];

#[derive(Resource)]
pub(crate) struct Map {
    pub tiles: Arc<TileMap>,
    /// Tiles covered by buildings and resource nodes.
    occupied: Vec<bool>,
    /// Row-major connected-region label per tile (8-connected, same corner rule as A*), or
    /// [`BLOCKED`]. Occupied tiles are blocked, so forests and buildings split regions. Lets
    /// pathing skip searches that could only flood the map and fail.
    regions: Vec<u32>,
    /// Tile count per region label.
    sizes: Vec<u32>,
}

impl Map {
    pub fn new(tiles: Arc<TileMap>) -> Self {
        let n = (tiles.width() * tiles.height()) as usize;
        let mut map = Self {
            tiles,
            occupied: vec![false; n],
            regions: vec![BLOCKED; n],
            sizes: Vec::new(),
        };
        map.relabel();
        map
    }

    fn index(&self, t: TilePos) -> Option<usize> {
        self.tiles
            .in_bounds(t)
            .then(|| (t.y as u32 * self.tiles.width() + t.x as u32) as usize)
    }

    fn open(&self, t: TilePos) -> bool {
        self.tiles.walkable(t) && self.index(t).is_some_and(|i| !self.occupied[i])
    }

    /// Recomputes the region labels. Call after occupancy changes (~0.2 ms on 128×128).
    pub fn relabel(&mut self) {
        self.regions.fill(BLOCKED);
        self.sizes.clear();
        let (w, h) = (self.tiles.width() as i32, self.tiles.height() as i32);
        let mut next = 0;
        let mut stack = Vec::new();
        for y in 0..h {
            for x in 0..w {
                let start = TilePos::new(x, y);
                let i = (y * w + x) as usize;
                if self.regions[i] != BLOCKED || !self.open(start) {
                    continue;
                }
                self.regions[i] = next;
                let mut size = 0;
                stack.push(start);
                while let Some(t) = stack.pop() {
                    size += 1;
                    for (dx, dy) in NEIGHBOURS {
                        let n = TilePos::new(t.x + dx, t.y + dy);
                        let corner_ok = dx == 0
                            || dy == 0
                            || (self.open(TilePos::new(t.x + dx, t.y)) && self.open(TilePos::new(t.x, t.y + dy)));
                        if corner_ok && self.open(n) && self.regions[(n.y * w + n.x) as usize] == BLOCKED {
                            self.regions[(n.y * w + n.x) as usize] = next;
                            stack.push(n);
                        }
                    }
                }
                self.sizes.push(size);
                next += 1;
            }
        }
    }

    /// Connected region of a free walkable tile; `None` when blocked, occupied or off-map.
    pub fn region(&self, t: TilePos) -> Option<u32> {
        let r = self.regions[self.index(t)?];
        (r != BLOCKED).then_some(r)
    }

    /// The tile's region, or for a blocked tile (a unit caught under a new building, a tree, a
    /// building corner) the largest neighbouring region: where you end up stepping out of it.
    pub fn region_near(&self, t: TilePos) -> Option<u32> {
        self.region(t).or_else(|| {
            NEIGHBOURS
                .iter()
                .filter_map(|&(dx, dy)| self.region(TilePos::new(t.x + dx, t.y + dy)))
                .max_by_key(|&r| (self.sizes[r as usize], std::cmp::Reverse(r)))
        })
    }

    /// The region with the most tiles (lowest label on ties).
    pub fn largest_region(&self) -> Option<u32> {
        (0..self.sizes.len() as u32).max_by_key(|&r| (self.sizes[r as usize], std::cmp::Reverse(r)))
    }

    /// Walkable terrain and not covered by an object. Two array reads, so A* stays cheap.
    pub fn walkable(&self, t: TilePos) -> bool {
        self.index(t)
            .is_some_and(|i| self.regions[i] != BLOCKED && !self.occupied[i])
    }

    /// Marks tiles; regions are stale until [`Map::relabel`].
    pub fn set_occupied(&mut self, min: TilePos, size: i32, value: bool) {
        for t in footprint(min, size) {
            if let Some(i) = self.index(t) {
                self.occupied[i] = value;
            }
        }
    }

    /// A `size`×`size` footprint at `min` is free, walkable, and in one connected region.
    pub fn can_place(&self, min: TilePos, size: i32) -> bool {
        let region = self.region(min);
        region.is_some() && footprint(min, size).all(|t| self.walkable(t) && self.region(t) == region)
    }
}

pub(crate) fn footprint(min: TilePos, size: i32) -> impl Iterator<Item = TilePos> {
    (0..size).flat_map(move |dy| (0..size).map(move |dx| TilePos::new(min.x + dx, min.y + dy)))
}

#[cfg(test)]
#[path = "../../../tests/crates/sim/src/map.rs"]
mod tests;
