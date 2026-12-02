use glam::{Mat4, Vec2};
use saecula_math::iso;

/// Orthographic camera over world-screen pixel space (see `saecula_math::iso`).
#[derive(Clone, Copy, Debug)]
pub struct Camera {
    /// World-screen pixel at the centre of the window.
    pub center: Vec2,
    pub zoom: f32,
    /// Window size in physical pixels.
    pub viewport: Vec2,
}

impl Camera {
    pub const MIN_ZOOM: f32 = 0.25;
    pub const MAX_ZOOM: f32 = 4.0;

    pub fn new(center: Vec2, viewport: Vec2) -> Self {
        Self {
            center,
            zoom: 1.0,
            viewport,
        }
    }

    /// The world-screen rectangle `(min, max)` currently visible.
    pub fn visible_rect(&self) -> (Vec2, Vec2) {
        let half = self.viewport / (2.0 * self.zoom);
        (self.center - half, self.center + half)
    }

    pub fn view_proj(&self) -> Mat4 {
        let (min, max) = self.visible_rect();
        // y grows downward on screen, so "bottom" is max.y.
        glam::camera::rh::proj::directx::orthographic(min.x, max.x, max.y, min.y, -1.0, 1.0)
    }

    /// Window pixel (origin top-left) to world-screen pixel.
    /// World-screen pixels to window pixels (inverse of [`Camera::window_to_world`]).
    pub fn world_to_window(&self, world: Vec2) -> Vec2 {
        (world - self.center) * self.zoom + self.viewport / 2.0
    }

    pub fn window_to_world(&self, px: Vec2) -> Vec2 {
        self.center + (px - self.viewport / 2.0) / self.zoom
    }

    /// Moves the view by `delta` window pixels.
    pub fn pan(&mut self, delta: Vec2) {
        self.center += delta / self.zoom;
    }

    /// Multiplies zoom by `factor`, keeping the world point under `cursor` fixed.
    pub fn zoom_at(&mut self, factor: f32, cursor: Vec2) {
        let anchor = self.window_to_world(cursor);
        self.zoom = (self.zoom * factor).clamp(Self::MIN_ZOOM, Self::MAX_ZOOM);
        self.center = anchor - (cursor - self.viewport / 2.0) / self.zoom;
    }

    /// Keeps the view centre over the `width × height` map diamond (at sea level).
    pub fn clamp_to_map(&mut self, width: u32, height: u32) {
        let t = iso::screen_to_world(self.center, 0.0);
        let t = t.clamp(Vec2::ZERO, Vec2::new(width as f32, height as f32));
        self.center = iso::world_to_screen(t.extend(0.0));
    }
}

#[cfg(test)]
#[path = "../../../tests/crates/render/src/camera.rs"]
mod tests;
