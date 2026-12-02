//! Sprites (units, trees, bushes): an upright textured quad from the atlas standing on its
//! position, tinted with the owner's colour.

use bytemuck::{Pod, Zeroable};
use glam::{Vec2, Vec3};
use saecula_math::iso;
use saecula_world::TileMap;

use crate::atlas::{CELL, Look, uv};
use crate::vertex::{depth, srgb_to_linear};

/// Unit sprite size in world-screen pixels (scaled by zoom like everything else).
pub const SPRITE_W: f32 = CELL as f32;
pub const SPRITE_H: f32 = CELL as f32;

/// What the renderer needs to draw one upright sprite.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UnitSprite {
    /// Feet position in tile space (already interpolated between ticks).
    pub pos: Vec3,
    /// Width and height in world-screen pixels.
    pub size: Vec2,
    /// `0xRRGGBB` sRGB tint for the team-coloured pixels.
    pub color: u32,
    pub look: Look,
    /// Animation frame: 0 idle, 1-2 moving, 3 acting.
    pub frame: u8,
    /// Mirror horizontally (facing left).
    pub flip: bool,
}

impl UnitSprite {
    /// A unit-sized sprite.
    pub fn unit(pos: Vec3, color: u32, look: Look, frame: u8) -> Self {
        Self {
            pos,
            size: Vec2::new(SPRITE_W, SPRITE_H),
            color,
            look,
            frame,
            flip: false,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub(crate) struct SpriteVertex {
    /// World-screen pixel x, y, and depth.
    pub pos: [f32; 3],
    pub uv: [f32; 2],
    /// Linear RGB tint for team pixels.
    pub tint: [f32; 3],
}

impl SpriteVertex {
    pub const LAYOUT: wgpu::VertexBufferLayout<'static> = wgpu::VertexBufferLayout {
        array_stride: size_of::<SpriteVertex>() as u64,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x2, 2 => Float32x3],
    };
}

/// Two triangles per sprite, non-indexed, appended to `out`.
pub(crate) fn sprite_vertices(sprites: &[UnitSprite], map: &TileMap, out: &mut Vec<SpriteVertex>) {
    out.reserve(sprites.len() * 6);
    for u in sprites {
        let s = iso::world_to_screen(u.pos);
        // Half a tile nearer than the ground under the feet, so the sprite wins over its own tile.
        let d = depth(u.pos.x + u.pos.y + 0.5, map);
        let tint = srgb_to_linear(u.color);
        let [mut u0, v0, mut u1, v1] = uv(u.look, u.frame);
        if u.flip {
            (u0, u1) = (u1, u0);
        }
        let (l, r, t, b) = (s.x - u.size.x / 2.0, s.x + u.size.x / 2.0, s.y - u.size.y, s.y);
        let v = |x, y, uv| SpriteVertex {
            pos: [x, y, d],
            uv,
            tint,
        };
        out.extend([
            v(l, t, [u0, v0]),
            v(r, t, [u1, v0]),
            v(r, b, [u1, v1]),
            v(l, t, [u0, v0]),
            v(r, b, [u1, v1]),
            v(l, b, [u0, v1]),
        ]);
    }
}

#[cfg(test)]
#[path = "../../../tests/crates/render/src/units.rs"]
mod tests;
