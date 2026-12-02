//! SAECULA client: window, main loop, menus, input, HUD, and glue between the lockstep session,
//! the sim and the renderer.
//!
//! Two builds: `--features dev` (console, F3 debug overlay, dev logging) and the default prod
//! build (no console window on Windows, logs to `saecula.log` next to the executable).
//!
//! Layout: `app/` (winit shell, screens), `menu/` (main menu, lobby), `game/` (match state,
//! picking, orders, scene), `input/`, `ui/` (egui HUD), `platform/` (config, CLI, logging).

// Prod builds are GUI apps on Windows: no console window. Elsewhere this has no effect.
#![cfg_attr(all(windows, not(feature = "dev")), windows_subsystem = "windows")]

mod app;
mod audio;
mod editor;
mod game;
mod input;
mod menu;
mod platform;
mod ui;

use winit::event_loop::{ControlFlow, EventLoop};

use crate::platform::{cli, config, logging};

fn main() {
    logging::init();
    let config = config::Config::load(&config::Config::path());
    let start = cli::parse(std::env::args().skip(1)).unwrap_or_else(|e| {
        log::error!("{e}\n{}", cli::USAGE);
        std::process::exit(2);
    });
    let mut app = app::App::new(config, start);
    let result = EventLoop::new().and_then(|event_loop| {
        event_loop.set_control_flow(ControlFlow::Poll);
        event_loop.run_app(&mut app)
    });
    if let Err(e) = result {
        log::error!("event loop error: {e}");
        std::process::exit(1);
    }
    if app.failed() {
        std::process::exit(1);
    }
}
