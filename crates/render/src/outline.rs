//! Ground outlines (hovered tile, selection, placement ghost), drawn on top without depth test.

use glam::Vec3;
use saecula_world::TileMap;

use crate::vertex::{Vertex, srgb_to_linear};

/// A closed quadrilateral in tile space.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Outline {
    pub corners: [Vec3; 4],
    /// `0xRRGGBB` sRGB.
    pub color: u32,
}

impl Outline {
    /// The ground outline of a `size`×`size` square at `min`, following the terrain corners.
    pub fn footprint(map: &TileMap, min: (i32, i32), size: i32, color: u32) -> Self {
        let corner = |x: i32, y: i32| {
            let h = f32::from(map.corner(
                x.clamp(0, map.width() as i32) as u32,
                y.clamp(0, map.height() as i32) as u32,
            ));
            Vec3::new(x as f32, y as f32, h)
        };
        let (x0, y0, x1, y1) = (min.0, min.1, min.0 + size, min.1 + size);
        Self {
            corners: [corner(x0, y0), corner(x1, y0), corner(x1, y1), corner(x0, y1)],
            color,
        }
    }
}

/// Four line segments (8 vertices) per outline, for a line-list pipeline.
pub(crate) fn outline_vertices(outlines: &[Outline], map: &TileMap) -> Vec<Vertex> {
    let mut out = Vec::with_capacity(outlines.len() * 8);
    for o in outlines {
        let color = srgb_to_linear(o.color);
        for i in 0..4 {
            out.push(Vertex::at(o.corners[i], map, color));
            out.push(Vertex::at(o.corners[(i + 1) % 4], map, color));
        }
    }
    out
}
