//! Height-aware picking: which terrain point is under a screen pixel.

use glam::{Vec2, Vec3};
use saecula_math::{TilePos, iso};

use crate::TileMap;

impl TileMap {
    /// The terrain point seen at a world-screen pixel, or `None` off-map.
    ///
    /// Walks down the view ray from above the highest terrain and returns the first hit, so
    /// raised tiles in front correctly hide what is behind them.
    pub fn pick(&self, screen: Vec2) -> Option<Vec3> {
        const STEP: f32 = 1.0 / 32.0;
        let above = |z: f32| self.height_at(iso::screen_to_world(screen, z)) >= z;
        let mut z = f32::from(self.max_height()) + STEP;
        while z >= 0.0 && !above(z) {
            z -= STEP;
        }
        if z < 0.0 {
            return None;
        }
        // Refine between the miss at z+STEP and the hit at z.
        let (mut hit, mut miss) = (z, z + STEP);
        for _ in 0..12 {
            let mid = f32::midpoint(hit, miss);
            if above(mid) { hit = mid } else { miss = mid }
        }
        let p = iso::screen_to_world(screen, hit);
        self.in_bounds(TilePos::new(p.x.floor() as i32, p.y.floor() as i32))
            .then(|| p.extend(hit))
    }
}

#[cfg(test)]
#[path = "../../../tests/crates/world/src/pick.rs"]
mod tests;
