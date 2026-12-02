//! Resource nodes as sprites: a tree per tree tile, and one clump (bush or ore pile) per tile
//! of a bigger node, so a 2×2 node visibly fills its four tiles.

use glam::{Vec2, Vec3};
use saecula_data::Resource;
use saecula_math::TilePos;
use saecula_render::{Look, UnitSprite};

const TREE: Vec2 = Vec2::new(36.0, 36.0);
/// A clump fills most of its tile (64 px wide) without spilling onto the next.
const CLUMP: Vec2 = Vec2::new(44.0, 44.0);

/// How a resource looks on the map and in the HUD.
pub fn resource_look(r: Resource) -> Look {
    match r {
        Resource::Food => Look::Bush,
        Resource::Wood => Look::Tree,
        Resource::Stone => Look::Stone,
        Resource::Gold => Look::Gold,
        Resource::Iron => Look::Iron,
    }
}

/// The sprites of a node of `resource` covering `tiles`×`tiles` from `tile`, at height 0 (set
/// each `pos.z` from the map). Each tile gets its own variant frame.
pub fn resource_sprites(tile: TilePos, resource: Resource, tiles: i32) -> impl Iterator<Item = UnitSprite> {
    let size = if resource == Resource::Wood { TREE } else { CLUMP };
    (0..tiles * tiles).map(move |i| UnitSprite {
        pos: Vec3::new(
            (tile.x + i % tiles) as f32 + 0.5,
            (tile.y + i / tiles) as f32 + 0.5,
            0.0,
        ),
        size,
        color: 0xFFFFFF,
        look: resource_look(resource),
        frame: (i % 4) as u8,
        flip: false,
    })
}

#[cfg(test)]
#[path = "../../../../tests/apps/saecula/src/game/nodes.rs"]
mod tests;
