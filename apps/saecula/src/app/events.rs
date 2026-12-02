//! Window event routing: window-wide events here, gameplay input only during a match.
//! Anything egui consumes stops here.

use glam::Vec2;
use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::ActiveEventLoop;
use winit::keyboard::{KeyCode, PhysicalKey};

use super::Running;
use super::screen::Screen;
use crate::game::Game;
use crate::platform::config::Config;

impl Running {
    /// Handles one event; an `Err` is fatal (it ends the app with that message).
    pub(super) fn handle(
        &mut self,
        event_loop: &ActiveEventLoop,
        event: WindowEvent,
        config: &mut Config,
    ) -> Result<(), String> {
        if let (Screen::Menu(menu), WindowEvent::KeyboardInput { event: key, .. }) = (&mut self.screen, &event)
            && let (Some(slot), PhysicalKey::Code(code)) = (menu.rebinding, key.physical_key)
            && key.state == ElementState::Pressed
        {
            // The settings window waits for a key: take it before egui does.
            if code != KeyCode::Escape
                && let Some((_, bound)) = config.keys.slots().into_iter().nth(slot)
            {
                *bound = code;
            }
            menu.rebinding = None;
            return Ok(());
        }
        if self.egui_state.on_window_event(&self.window, &event).consumed {
            return Ok(());
        }
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::RedrawRequested => {
                if self.frame(config).map_err(|e| format!("rendering failed: {e}"))? {
                    event_loop.exit();
                }
            }
            WindowEvent::Resized(size) => {
                self.renderer.resize(size.width, size.height);
                let viewport = Vec2::new(size.width as f32, size.height as f32);
                match &mut self.screen {
                    _ if size.width == 0 || size.height == 0 => {}
                    Screen::Match(game) => game.camera.viewport = viewport,
                    Screen::Editor(ed) => ed.camera.viewport = viewport,
                    _ => {}
                }
            }
            #[cfg(feature = "dev")]
            WindowEvent::KeyboardInput { event: ref key, .. }
                if key.physical_key == PhysicalKey::Code(KeyCode::F3)
                    && key.state == ElementState::Pressed
                    && !key.repeat =>
            {
                self.show_debug = !self.show_debug;
            }
            event => match &mut self.screen {
                Screen::Match(game) => game_input(game, event),
                Screen::Editor(ed) => crate::editor::input::handle(ed, event),
                _ => {}
            },
        }
        Ok(())
    }
}

/// Keys, mouse and focus during a match.
fn game_input(game: &mut Game, event: WindowEvent) {
    match event {
        WindowEvent::Focused(focused) => {
            game.input.focused = focused;
            if !focused {
                game.input.clear();
            }
        }
        WindowEvent::KeyboardInput { event, .. } => {
            let PhysicalKey::Code(code) = event.physical_key else {
                return;
            };
            if event.state == ElementState::Released {
                game.input.keys.remove(&code);
                return;
            }
            game.input.keys.insert(code);
            if code == game.keys.stop {
                game.stop();
            } else if code == KeyCode::Escape && (game.menu_open || !game.cancel()) {
                game.menu_open = !game.menu_open;
            }
        }
        WindowEvent::CursorMoved { position, .. } => {
            let pos = Vec2::new(position.x as f32, position.y as f32);
            if let (true, Some(prev)) = (game.input.middle_drag, game.input.cursor) {
                game.camera.pan(prev - pos);
            }
            game.input.cursor = Some(pos);
        }
        WindowEvent::CursorLeft { .. } => game.input.cursor = None,
        WindowEvent::MouseInput { state, button, .. } => {
            let pressed = state == ElementState::Pressed;
            match (button, pressed) {
                (MouseButton::Middle, _) => game.input.middle_drag = pressed,
                (MouseButton::Left, true) => game.input.left_down_at = game.input.cursor,
                (MouseButton::Left, false) => {
                    if let Some(at) = game.input.cursor {
                        game.finish_left_click(at);
                    }
                    game.input.left_down_at = None;
                }
                (MouseButton::Right, true) => game.right_click(),
                _ => {}
            }
        }
        WindowEvent::MouseWheel { delta, .. } => {
            let lines = match delta {
                MouseScrollDelta::LineDelta(_, y) => y,
                MouseScrollDelta::PixelDelta(p) => p.y as f32 / 50.0,
            };
            let cursor = game.input.cursor.unwrap_or(game.camera.viewport / 2.0);
            game.camera.zoom_at(1.1_f32.powf(lines), cursor);
        }
        _ => {}
    }
}
