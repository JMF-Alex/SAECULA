//! One frame: advance the current screen, run its UI, apply what the UI asked for, render.

use std::time::Instant;

use glam::Vec2;
use saecula_render::{EguiFrame, RenderError, Scene};

use super::Running;
use super::screen::Screen;
use crate::editor::Editor;
use crate::game::Game;
use crate::menu::{Choice, Menu};
use crate::platform::config::Config;
use crate::ui;

impl Running {
    /// Returns `true` when the player chose to quit.
    pub(super) fn frame(&mut self, config: &mut Config) -> Result<bool, RenderError> {
        let now = Instant::now();
        let dt = now - self.last_frame;
        self.last_frame = now;
        self.advance_codes();
        self.advance_lobby();
        match &mut self.screen {
            Screen::Match(game) => {
                game.keys = config.keys;
                game.update(dt, config.edge_scroll);
                let mut cues = std::mem::take(&mut game.cues);
                for sfx in cues.update(game) {
                    self.audio.play(sfx);
                }
                game.cues = cues;
            }
            Screen::Editor(ed) => {
                ed.keys = config.keys;
                ed.update(dt, config.edge_scroll);
                // shortcut: rebuilds every terrain chunk after a stroke (a few ms on 192×192); rebuild only touched chunks if bigger maps lag.
                if std::mem::take(&mut ed.dirty) {
                    self.renderer.set_map(&ed.map);
                }
            }
            _ => {}
        }

        #[cfg(feature = "dev")]
        let debug = match &mut self.screen {
            Screen::Match(game) if self.show_debug => Some(ui::debug::DebugInfo::collect(game)),
            _ => None,
        };
        let input = self.egui_state.take_egui_input(&self.window);
        let (mut choice, mut actions, mut leave) = (None, Vec::new(), false);
        let screen = &mut self.screen;
        let output = self.egui_ctx.run_ui(input, |ui| match screen {
            Screen::Menu(menu) => choice = menu.draw(ui.ctx(), config),
            Screen::Codes(codes) => choice = codes.draw(ui.ctx()),
            Screen::Lobby(lobby) => choice = lobby.draw(ui.ctx()),
            Screen::Editor(ed) => leave = ed.panel(ui.ctx()),
            Screen::Match(game) => {
                actions = ui::draw(ui.ctx(), game);
                #[cfg(feature = "dev")]
                if let Some(info) = &debug {
                    ui::debug::overlay(ui.ctx(), game, info);
                }
            }
        });

        if let Screen::Match(game) = &mut self.screen {
            for action in actions {
                leave |= action.apply(game);
            }
        }
        let size = self.window.inner_size();
        let viewport = Vec2::new(size.width as f32, size.height as f32);
        match choice {
            Some(Choice::Start(mode)) => self.screen = Screen::open(&mode, config),
            Some(Choice::Load) => {
                self.screen = match Game::load(viewport) {
                    Ok(game) => {
                        self.renderer.set_map(&game.map);
                        Screen::Match(Box::new(game))
                    }
                    Err(e) => Screen::Menu(Menu::with_error(Some(e))),
                };
            }
            Some(Choice::Editor) => {
                let seed = crate::menu::lobby::random_seed();
                self.screen = Screen::Editor(Box::new(Editor::new(viewport, 128, seed, false)));
            }
            Some(Choice::Settings) => self.apply_settings(config),
            Some(Choice::Cancel) => leave = true,
            Some(Choice::Quit) => return Ok(true),
            None => {}
        }
        if leave {
            self.screen = Screen::Menu(Menu::default()); // dropping the session closes its socket
        }

        self.egui_state
            .handle_platform_output(&self.window, output.platform_output);
        let primitives = self.egui_ctx.tessellate(output.shapes, output.pixels_per_point);
        let ui = EguiFrame {
            primitives: &primitives,
            textures: output.textures_delta,
            pixels_per_point: output.pixels_per_point,
        };
        match &mut self.screen {
            Screen::Match(game) => {
                let data = game.scene_data();
                let scene = Scene {
                    camera: &game.camera,
                    map: &game.map,
                    sprites: &data.sprites,
                    buildings: &data.buildings,
                    outlines: &data.outlines,
                };
                game.stats.drawn_sprites = data.sprites.len();
                game.stats.drawn_chunks = self.renderer.render(Some(&scene), ui)?;
            }
            Screen::Editor(ed) => {
                let (sprites, outlines) = ed.scene();
                let scene = Scene {
                    camera: &ed.camera,
                    map: &ed.map,
                    sprites: &sprites,
                    buildings: &[],
                    outlines: &outlines,
                };
                self.renderer.render(Some(&scene), ui)?;
            }
            _ => {
                self.renderer.render(None, ui)?;
            }
        }
        Ok(false)
    }

    /// Applies the settings window's changes and writes `saecula.toml`.
    fn apply_settings(&mut self, config: &Config) {
        use winit::window::Fullscreen;
        self.window
            .set_fullscreen(config.fullscreen.then_some(Fullscreen::Borderless(None)));
        if !config.fullscreen {
            let [w, h] = config.resolution;
            let _ = self.window.request_inner_size(winit::dpi::PhysicalSize::new(w, h));
        }
        self.audio.set_levels(config.volume, config.music);
        config.save();
    }
}
