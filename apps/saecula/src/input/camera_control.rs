//! Keyboard and screen-edge panning.

use glam::Vec2;
use winit::keyboard::KeyCode;

use crate::input::Input;
use crate::platform::config::Keys;

pub const PAN_SPEED: f32 = 900.0; // window px per second
pub const EDGE_PX: f32 = 8.0;

/// Unit-length (or zero) pan direction in window space from held keys and, if enabled, the
/// cursor touching a window edge.
pub fn pan_direction(input: &Input, viewport: Vec2, edge_scroll: bool, keys: Keys) -> Vec2 {
    let axis = |neg: &[KeyCode], pos: &[KeyCode]| f32::from(input.held(pos)) - f32::from(input.held(neg));
    let mut dir = Vec2::new(
        axis(&[keys.left, KeyCode::ArrowLeft], &[keys.right, KeyCode::ArrowRight]),
        axis(&[keys.up, KeyCode::ArrowUp], &[keys.down, KeyCode::ArrowDown]),
    );
    if let (true, true, false, Some(c)) = (edge_scroll, input.focused, input.middle_drag, input.cursor) {
        dir.x += f32::from(c.x >= viewport.x - EDGE_PX) - f32::from(c.x <= EDGE_PX);
        dir.y += f32::from(c.y >= viewport.y - EDGE_PX) - f32::from(c.y <= EDGE_PX);
    }
    dir.clamp(Vec2::NEG_ONE, Vec2::ONE).normalize_or_zero()
}

#[cfg(test)]
#[path = "../../../../tests/apps/saecula/src/input/camera_control.rs"]
mod tests;
