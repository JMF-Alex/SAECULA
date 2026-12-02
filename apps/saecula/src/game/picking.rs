//! What is under the cursor, in world-screen space: every object's on-screen rectangle this
//! frame, front-most first when they overlap.

use glam::Vec2;
use saecula_sim::{ObjectId, PlayerId};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Unit,
    Building,
    Node,
}

/// An object's screen rectangle this frame.
#[derive(Clone, Copy, Debug)]
pub struct ScreenObject {
    pub id: ObjectId,
    /// `None` for resource nodes.
    pub owner: Option<PlayerId>,
    pub kind: Kind,
    /// World-screen pixels.
    pub min: Vec2,
    pub max: Vec2,
    /// Tile-space `x + y` of the front: larger is nearer the viewer.
    pub nearness: f32,
}

impl ScreenObject {
    pub fn center(&self) -> Vec2 {
        (self.min + self.max) / 2.0
    }
}

/// Extra pixels around a rectangle that still count as a hit.
const SLOP: f32 = 2.0;

/// The front-most object accepted by `filter` whose rectangle contains `point`.
pub fn pick(objects: &[ScreenObject], point: Vec2, filter: impl Fn(&ScreenObject) -> bool) -> Option<&ScreenObject> {
    objects
        .iter()
        .filter(|o| filter(o))
        .filter(|o| point.cmpge(o.min - SLOP).all() && point.cmple(o.max + SLOP).all())
        .max_by(|a, b| a.nearness.total_cmp(&b.nearness))
}

/// Units of `owner` whose rectangle centre lies in `min..=max` (world-screen px).
pub fn units_in_rect(objects: &[ScreenObject], owner: PlayerId, min: Vec2, max: Vec2) -> Vec<ObjectId> {
    objects
        .iter()
        .filter(|o| o.kind == Kind::Unit && o.owner == Some(owner))
        .filter(|o| o.center().cmpge(min).all() && o.center().cmple(max).all())
        .map(|o| o.id)
        .collect()
}

#[cfg(test)]
#[path = "../../../../tests/apps/saecula/src/game/picking.rs"]
mod tests;
