//! Keys and mouse in the editor: left paints, middle drags the view, the wheel zooms, the
//! scroll keys pan.

use glam::Vec2;
use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::keyboard::PhysicalKey;

use super::Editor;

pub fn handle(ed: &mut Editor, event: WindowEvent) {
    match event {
        WindowEvent::Focused(focused) => {
            ed.input.focused = focused;
            if !focused {
                ed.input.clear();
            }
        }
        WindowEvent::KeyboardInput { event, .. } => {
            if let PhysicalKey::Code(code) = event.physical_key {
                if event.state == ElementState::Pressed {
                    ed.input.keys.insert(code);
                } else {
                    ed.input.keys.remove(&code);
                }
            }
        }
        WindowEvent::CursorMoved { position, .. } => {
            let pos = Vec2::new(position.x as f32, position.y as f32);
            if let (true, Some(prev)) = (ed.input.middle_drag, ed.input.cursor) {
                ed.camera.pan(prev - pos);
            }
            ed.input.cursor = Some(pos);
        }
        WindowEvent::CursorLeft { .. } => ed.input.cursor = None,
        WindowEvent::MouseInput { state, button, .. } => {
            let pressed = state == ElementState::Pressed;
            match button {
                MouseButton::Middle => ed.input.middle_drag = pressed,
                MouseButton::Left if pressed => ed.input.left_down_at = ed.input.cursor,
                MouseButton::Left => ed.input.left_down_at = None,
                _ => {}
            }
        }
        WindowEvent::MouseWheel { delta, .. } => {
            let lines = match delta {
                MouseScrollDelta::LineDelta(_, y) => y,
                MouseScrollDelta::PixelDelta(p) => p.y as f32 / 50.0,
            };
            let cursor = ed.input.cursor.unwrap_or(ed.camera.viewport / 2.0);
            ed.camera.zoom_at(1.1_f32.powf(lines), cursor);
        }
        _ => {}
    }
}
