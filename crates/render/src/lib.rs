//! wgpu renderer: surface/device setup, terrain chunks, sprites, buildings, outlines, and the
//! egui pass. It only reads plain data handed to it; it never touches simulation internals.

mod atlas;
mod buildings;
mod camera;
mod error;
mod gpu;
mod outline;
mod renderer;
mod terrain;
mod units;
mod vertex;

pub use atlas::{CELL as PORTRAIT, Look, portrait};
pub use buildings::BuildingSprite;
pub use camera::Camera;
pub use error::RenderError;
pub use outline::Outline;
pub use renderer::{EguiFrame, Renderer, Scene};
pub use units::{SPRITE_H, SPRITE_W, UnitSprite};
