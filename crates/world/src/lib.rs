//! Tile map: per-corner heightmap, terrain types, seeded generation, and height-aware picking.

mod custom;
mod generate;
mod map;
mod pick;
mod terrain;

pub use custom::MapFile;
pub use map::TileMap;
pub use terrain::Terrain;

/// Tiles per chunk side. Render meshes and culls per chunk.
pub const CHUNK: u32 = 32;
