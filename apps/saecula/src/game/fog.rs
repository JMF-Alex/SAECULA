//! Fog of war, on the client only: the sim runs the whole match on every peer, so this decides
//! what the local player gets to see. Tiles near own units and buildings are visible; tiles
//! seen once stay explored. The terrain and resources always show (under a grey veil). Enemy
//! units show only on visible tiles. Enemy town centers are always known, other enemy
//! buildings once explored; out of sight they are drawn as dark silhouettes.
//
// shortcut: a silhouette still follows the live building (size, construction height). Upgrade
// with a per-building memory of what was last seen if that leaks too much.

use std::collections::BTreeSet;

use saecula_data::BuildingKindId;
use saecula_math::TilePos;
use saecula_sim::{BuildingView, ObjectId};

use super::Snapshot;
use saecula_sim::PlayerId;

/// Sight radius in tiles.
const UNIT_SIGHT: i32 = 7;
/// Sight beyond a building's footprint edge.
const BUILDING_SIGHT: i32 = 6;

pub struct Fog {
    width: i32,
    height: i32,
    visible: Vec<bool>,
    explored: Vec<bool>,
    /// Enemy buildings in the view but out of sight: drawn as silhouettes, not clickable.
    pub silhouettes: BTreeSet<ObjectId>,
}

impl Fog {
    pub fn new(width: u32, height: u32) -> Self {
        let n = (width * height) as usize;
        Self {
            width: width as i32,
            height: height as i32,
            visible: vec![false; n],
            explored: vec![false; n],
            silhouettes: BTreeSet::new(),
        }
    }

    fn index(&self, t: TilePos) -> Option<usize> {
        ((0..self.width).contains(&t.x) && (0..self.height).contains(&t.y)).then(|| (t.y * self.width + t.x) as usize)
    }

    pub fn visible(&self, t: TilePos) -> bool {
        self.index(t).is_some_and(|i| self.visible[i])
    }

    pub fn explored(&self, t: TilePos) -> bool {
        self.index(t).is_some_and(|i| self.explored[i])
    }

    /// Recomputes what `me` sees in `view`, then hides from `view` what they may not see.
    /// `town_center`: the building kind every player starts with (always known).
    pub fn apply(&mut self, view: &mut Snapshot, me: PlayerId, town_center: BuildingKindId) {
        self.visible.fill(false);
        let mut eyes: Vec<(TilePos, i32)> = (view.units.iter())
            .filter(|u| u.owner == me)
            .map(|u| (u.pos.tile(), UNIT_SIGHT))
            .collect();
        eyes.extend((view.buildings.iter()).filter(|b| b.owner == me).map(|b| {
            let c = TilePos::new(b.origin.x + b.size / 2, b.origin.y + b.size / 2);
            (c, b.size / 2 + BUILDING_SIGHT)
        }));
        for (c, r) in eyes {
            for dy in -r..=r {
                for dx in -r..=r {
                    if dx * dx + dy * dy <= r * r
                        && let Some(i) = self.index(TilePos::new(c.x + dx, c.y + dy))
                    {
                        self.visible[i] = true;
                        self.explored[i] = true;
                    }
                }
            }
        }
        view.units.retain(|u| u.owner == me || self.visible(u.pos.tile()));
        view.buildings
            .retain(|b| b.owner == me || b.kind == town_center || footprint(b).any(|t| self.explored(t)));
        self.silhouettes = (view.buildings.iter())
            .filter(|b| b.owner != me && !footprint(b).any(|t| self.visible(t)))
            .map(|b| b.id)
            .collect();
    }
}

/// The tiles under a building.
fn footprint(b: &BuildingView) -> impl Iterator<Item = TilePos> + '_ {
    (0..b.size * b.size).map(move |i| TilePos::new(b.origin.x + i % b.size, b.origin.y + i / b.size))
}

#[cfg(test)]
#[path = "../../../../tests/apps/saecula/src/game/fog.rs"]
mod tests;
