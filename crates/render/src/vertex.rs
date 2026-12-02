//! The one vertex format shared by every world draw, plus colour helpers.

use bytemuck::{Pod, Zeroable};
use glam::Vec3;
use saecula_math::iso;
use saecula_world::TileMap;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub(crate) struct Vertex {
    /// World-screen pixel x, y, and depth in `[0, 1]` (smaller = nearer).
    pub pos: [f32; 3],
    /// Linear RGB.
    pub color: [f32; 3],
}

impl Vertex {
    pub const LAYOUT: wgpu::VertexBufferLayout<'static> = wgpu::VertexBufferLayout {
        array_stride: size_of::<Vertex>() as u64,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3],
    };

    /// A vertex at tile-space point `p`.
    pub fn at(p: Vec3, map: &TileMap, color: [f32; 3]) -> Self {
        let s = iso::world_to_screen(p);
        Self {
            pos: [s.x, s.y, depth(p.x + p.y, map)],
            color,
        }
    }
}

/// Depth for a tile-space `x + y`. That sum grows toward the viewer along every view ray, so
/// the depth test resolves terrain and sprite overlap.
pub(crate) fn depth(x_plus_y: f32, map: &TileMap) -> f32 {
    1.0 - x_plus_y / (map.width() + map.height() + 2) as f32
}

/// `0xRRGGBB` sRGB to linear RGB.
pub(crate) fn srgb_to_linear(hex: u32) -> [f32; 3] {
    [hex >> 16, hex >> 8, hex].map(|c| {
        let c = (c & 0xFF) as f32 / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    })
}

#[cfg(test)]
#[path = "../../../tests/crates/render/src/vertex.rs"]
mod tests;
