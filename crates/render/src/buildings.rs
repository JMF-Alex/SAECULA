//! Buildings: walls with a team-coloured trim band, a door, and a flat or pitched roof. The
//! app picks the materials (per age). Depth comes per vertex from `x + y`, like the terrain.

use glam::Vec3;
use saecula_world::TileMap;

use crate::vertex::{Vertex, srgb_to_linear};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BuildingSprite {
    /// Top corner of the footprint, tile space; `z` is the ground level it stands on.
    pub origin: Vec3,
    /// Footprint side in tiles.
    pub size: f32,
    /// Wall height in height levels (to the eaves).
    pub height: f32,
    /// `0xRRGGBB` sRGB colours.
    pub wall: u32,
    pub roof: u32,
    /// The owner's colour, a band under the eaves.
    pub trim: u32,
    /// A gabled roof (ridge along x) instead of a flat one, plus a door.
    pub pitched: bool,
    pub door: bool,
}

/// Fraction of the wall height taken by the trim band (at most a third of a level).
const TRIM: f32 = 0.3;
const DOOR: u32 = 0x2B2119;

/// Quads (and the gable triangle) per building, appended to `out`.
pub(crate) fn building_vertices(buildings: &[BuildingSprite], map: &TileMap, out: &mut Vec<Vertex>) {
    out.reserve(buildings.len() * 48);
    for b in buildings {
        let (wall, roof, trim) = (b.wall, b.roof, b.trim);
        let shade = |hex: u32, f: f32| srgb_to_linear(hex).map(|c| (c * f).min(1.0));
        let (x0, y0, z0) = (b.origin.x, b.origin.y, b.origin.z);
        let (x1, y1, z1) = (x0 + b.size, y0 + b.size, z0 + b.height);
        let zt = z1 - (b.height * TRIM).min(0.33);
        let p = Vec3::new;
        let mut quad = |q: [Vec3; 4], color: [f32; 3]| {
            let v = q.map(|c| Vertex::at(c, map, color));
            out.extend([v[0], v[1], v[2], v[0], v[2], v[3]]);
        };
        for (lo, hi, hex) in [(z0, zt, wall), (zt, z1, trim)] {
            quad(
                [p(x1, y0, lo), p(x1, y1, lo), p(x1, y1, hi), p(x1, y0, hi)],
                shade(hex, 0.9),
            ); // right wall
            quad(
                [p(x0, y1, lo), p(x1, y1, lo), p(x1, y1, hi), p(x0, y1, hi)],
                shade(hex, 0.65),
            ); // left wall
        }
        if b.door {
            // A hair in front of the left wall so the depth test keeps it.
            let (m, w, y) = (f32::midpoint(x0, x1), 0.22_f32.min(b.size / 6.0), y1 + 0.01);
            let top = z0 + (zt - z0).min(0.9) * 0.8;
            quad(
                [p(m - w, y, z0), p(m + w, y, z0), p(m + w, y, top), p(m - w, y, top)],
                shade(DOOR, 1.0),
            );
        }
        if b.pitched {
            // The ridge must rise more than half the footprint to show above the far eave.
            let (ym, zr) = (f32::midpoint(y0, y1), z1 + 0.7 * b.size);
            quad(
                [p(x0, y0, z1), p(x1, y0, z1), p(x1, ym, zr), p(x0, ym, zr)],
                shade(roof, 1.25),
            ); // far slope
            quad(
                [p(x0, ym, zr), p(x1, ym, zr), p(x1, y1, z1), p(x0, y1, z1)],
                shade(roof, 0.95),
            ); // near slope
            let ridge = p(x1, ym, zr);
            quad([p(x1, y0, z1), p(x1, y1, z1), ridge, ridge], shade(wall, 0.8)); // gable end
        } else {
            quad(
                [p(x0, y0, z1), p(x1, y0, z1), p(x1, y1, z1), p(x0, y1, z1)],
                shade(roof, 1.2),
            );
        }
    }
}

#[cfg(test)]
#[path = "../../../tests/crates/render/src/buildings.rs"]
mod tests;
