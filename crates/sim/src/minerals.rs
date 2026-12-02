//! Stone, gold and iron: a few deposits of each by every town center (more on bigger maps),
//! plus a rare wild deposit or berry bush here and there across the map.

use saecula_math::TilePos;

use crate::Sim;
use crate::resources::{GameDefs, Map};
use crate::setup::mix;
use crate::spawn::spread;

const MINERALS: [&str; 3] = ["stone", "gold", "iron"];
const WILD: [&str; 4] = ["berries", "stone", "gold", "iron"];
/// Tiles from the hall center to each mineral spot (past the berries, around the wood).
const RING: i32 = 11;
/// Map tiles per wild node: a 128² map gets 2, a 192² one 6.
const WILD_EVERY: i32 = 6000;

/// Deposits of each mineral per base: 2 on the smallest maps, up to 4 on large ones.
pub(crate) fn per_base(map_side: i32) -> usize {
    ((map_side - 64) / 32).clamp(2, 4) as usize
}

impl Sim {
    /// Each mineral in its own spot on a ring around the hall at `center`, as far as possible
    /// from the spots in `taken` (the home berries and wood) and from each other.
    pub(crate) fn place_minerals(&mut self, center: TilePos, region: Option<u32>, mut taken: Vec<TilePos>) {
        let defs = self.world.resource::<GameDefs>().0.clone();
        let count = per_base(self.map().width().min(self.map().height()) as i32);
        let side = (2 * RING + 1) as usize;
        let ring: Vec<TilePos> = spread(self.world.resource::<Map>(), center, side * side, RING, region)
            .into_iter()
            .filter(|t| (t.x - center.x).abs().max((t.y - center.y).abs()) == RING)
            .collect();
        for kind in MINERALS.iter().filter_map(|n| defs.node_named(n)) {
            let gap = |t: &TilePos| taken.iter().map(|o| (t.x - o.x).pow(2) + (t.y - o.y).pow(2)).min();
            let Some(at) = ring.iter().copied().max_by_key(|t| gap(t).unwrap_or(0)) else {
                return;
            };
            taken.push(at);
            for _ in 0..count {
                self.place_bush(kind, at, region);
            }
        }
    }

    /// A rare node of a random kind here and there, never within 20 tiles of a base, only in
    /// the main region so every one can be reached.
    pub(crate) fn place_wild(&mut self, seed: u32, bases: &[TilePos]) {
        let defs = self.world.resource::<GameDefs>().0.clone();
        let (w, h) = (self.map().width() as i32, self.map().height() as i32);
        let region = self.world.resource::<Map>().largest_region();
        for i in 0..(w * h / WILD_EVERY) as u32 {
            let r = mix((seed ^ 0x51ED_0000).wrapping_add(i).wrapping_mul(0x85eb_ca6b));
            let at = TilePos::new((r % w as u32) as i32, ((r >> 16) % h as u32) as i32);
            if bases.iter().any(|b| (b.x - at.x).abs().max((b.y - at.y).abs()) <= 20) {
                continue;
            }
            if let Some(kind) = defs.node_named(WILD[(r >> 8) as usize % WILD.len()]) {
                self.place_bush(kind, at, region);
            }
        }
    }
}

#[cfg(test)]
#[path = "../../../tests/crates/sim/src/minerals.rs"]
mod tests;
