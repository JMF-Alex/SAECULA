//! The map editor: paint terrain and place resources on a map, save it to `maps/`, and play
//! it against the computer from the main menu. Start positions are automatic (same rule as
//! generated maps), so every map supports 2 to 8 players.

pub mod files;
pub mod input;
pub mod panel;

use std::collections::BTreeMap;
use std::sync::Arc;

use glam::{Vec2, Vec3};
use saecula_math::{TilePos, iso};
use saecula_render::{Camera, Outline, UnitSprite};
use saecula_world::{MapFile, Terrain, TileMap};

use crate::input::Input;
use crate::input::camera_control::{PAN_SPEED, pan_direction};
use crate::platform::config::Keys;

/// What a left click (or drag) does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Brush {
    Terrain(Terrain),
    Tree,
    Berries,
    /// Removes resources.
    Erase,
}

pub struct Editor {
    pub map: Arc<TileMap>,
    /// Resources by tile: `"tree"` or `"berries"` (the names in the game data).
    pub nodes: BTreeMap<TilePos, &'static str>,
    pub camera: Camera,
    pub input: Input,
    pub keys: Keys,
    pub brush: Brush,
    /// Brush half-width in tiles (0: one tile).
    pub radius: i32,
    /// File name (without `.map`) for saving.
    pub name: String,
    /// The terrain changed since it was last sent to the renderer.
    pub dirty: bool,
    /// Last save/open result, shown in the panel.
    pub message: Option<String>,
    hovered: Option<TilePos>,
}

impl Editor {
    /// A new map: generated from `seed`, or flat grassland when `flat`.
    pub fn new(viewport: Vec2, size: u32, seed: u32, flat: bool) -> Self {
        let mut map = TileMap::generate(size, size, seed);
        if flat {
            for t in tiles(size) {
                map.paint(t, Terrain::Grass);
            }
        }
        Self::with(viewport, MapFile { map, nodes: Vec::new() }, String::new())
    }

    /// Edits an existing map.
    pub fn with(viewport: Vec2, file: MapFile, name: String) -> Self {
        let center = Vec3::new(file.map.width() as f32 / 2.0, file.map.height() as f32 / 2.0, 0.0);
        let nodes = (file.nodes.iter())
            .filter_map(|(t, n)| kind(n).map(|k| (*t, k)))
            .collect();
        Self {
            map: Arc::new(file.map),
            nodes,
            camera: Camera::new(iso::world_to_screen(center), viewport),
            input: Input {
                focused: true,
                ..Input::default()
            },
            keys: Keys::default(),
            brush: Brush::Terrain(Terrain::Grass),
            radius: 1,
            name,
            dirty: true,
            message: None,
            hovered: None,
        }
    }

    /// The map as saved and played.
    pub fn file(&self) -> MapFile {
        MapFile {
            map: (*self.map).clone(),
            nodes: self.nodes.iter().map(|(t, n)| (*t, (*n).to_owned())).collect(),
        }
    }

    /// Pans the camera and paints while the left button is held.
    pub fn update(&mut self, dt: std::time::Duration, edge_scroll: bool) {
        let dir = pan_direction(&self.input, self.camera.viewport, edge_scroll, self.keys);
        self.camera.pan(dir * PAN_SPEED * dt.as_secs_f32());
        self.camera.clamp_to_map(self.map.width(), self.map.height());
        self.hovered = (self.input.cursor)
            .and_then(|c| self.map.pick(self.camera.window_to_world(c)))
            .map(|p| TilePos::new(p.x.floor() as i32, p.y.floor() as i32));
        if let (Some(t), Some(_)) = (self.hovered, self.input.left_down_at) {
            self.apply(t);
        }
    }

    /// Uses the brush on the square of tiles around `center`.
    pub fn apply(&mut self, center: TilePos) {
        let r = self.radius;
        for t in (-r..=r).flat_map(|dy| (-r..=r).map(move |dx| TilePos::new(center.x + dx, center.y + dy))) {
            if !self.map.in_bounds(t) {
                continue;
            }
            match self.brush {
                Brush::Terrain(terrain) => {
                    if self.map.terrain(t) != terrain || terrain == Terrain::Water {
                        Arc::make_mut(&mut self.map).paint(t, terrain);
                        self.dirty = true;
                    }
                    if !terrain.walkable() {
                        self.nodes.remove(&t);
                    }
                }
                Brush::Tree | Brush::Berries if self.map.walkable(t) => {
                    self.nodes
                        .insert(t, if self.brush == Brush::Tree { "tree" } else { "berries" });
                }
                Brush::Erase => {
                    self.nodes.remove(&t);
                }
                Brush::Tree | Brush::Berries => {}
            }
        }
    }

    /// Resource sprites and the brush outline for the renderer.
    pub fn scene(&self) -> (Vec<UnitSprite>, Vec<Outline>) {
        let defs = saecula_data::Defs::builtin();
        let sprites = (self.nodes.iter())
            .filter_map(|(t, n)| defs.node_named(n).map(|k| (*t, defs.node(k))))
            .flat_map(|(t, def)| crate::game::nodes::resource_sprites(t, def.resource, def.size))
            .map(|mut s| {
                s.pos.z = self.map.height_at(s.pos.truncate());
                s
            })
            .collect();
        let outlines = (self.hovered.iter())
            .map(|t| {
                let r = self.radius;
                Outline::footprint(&self.map, (t.x - r, t.y - r), 2 * r + 1, 0xFFFFFF)
            })
            .collect();
        (sprites, outlines)
    }
}

/// The resource kinds the editor places, by their game-data name.
fn kind(name: &str) -> Option<&'static str> {
    ["tree", "berries"].into_iter().find(|k| *k == name)
}

fn tiles(size: u32) -> impl Iterator<Item = TilePos> {
    let s = size as i32;
    (0..s).flat_map(move |y| (0..s).map(move |x| TilePos::new(x, y)))
}

#[cfg(test)]
#[path = "../../../../tests/apps/saecula/src/editor/mod.rs"]
mod tests;
