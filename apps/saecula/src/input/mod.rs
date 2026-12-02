//! Raw input state collected from window events, and what it means for the camera.

pub mod camera_control;

use std::collections::BTreeSet;

use glam::Vec2;
use winit::keyboard::KeyCode;

/// Drag distance (window px) under which a left press-release counts as a click.
pub const CLICK_SLOP: f32 = 5.0;

#[derive(Default)]
pub struct Input {
    pub keys: BTreeSet<KeyCode>,
    /// Cursor in window pixels, `None` when outside the window.
    pub cursor: Option<Vec2>,
    pub middle_drag: bool,
    /// Where the left button went down, while it is held.
    pub left_down_at: Option<Vec2>,
    pub focused: bool,
}

impl Input {
    pub fn held(&self, codes: &[KeyCode]) -> bool {
        codes.iter().any(|c| self.keys.contains(c))
    }

    pub fn shift(&self) -> bool {
        self.held(&[KeyCode::ShiftLeft, KeyCode::ShiftRight])
    }

    /// Releases everything, e.g. when the window loses focus.
    pub fn clear(&mut self) {
        self.keys.clear();
        self.middle_drag = false;
        self.left_down_at = None;
    }

    /// The current box-selection rectangle (window px), once the drag exceeds [`CLICK_SLOP`].
    pub fn drag_rect(&self) -> Option<(Vec2, Vec2)> {
        let (start, now) = (self.left_down_at?, self.cursor?);
        (start.distance(now) >= CLICK_SLOP).then(|| (start.min(now), start.max(now)))
    }
}

#[cfg(test)]
#[path = "../../../../tests/apps/saecula/src/input/mod.rs"]
mod tests;
