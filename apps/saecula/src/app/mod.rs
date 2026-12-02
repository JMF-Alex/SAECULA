//! winit application: window lifecycle. Event routing is in `events.rs`, the per-frame work in
//! `frame.rs`, the screens (menu, lobby, match) in `screen.rs`.

mod events;
mod frame;
mod screen;

use std::sync::Arc;
use std::time::Instant;

use saecula_render::Renderer;
use winit::application::ApplicationHandler;
use winit::dpi::PhysicalSize;
use winit::event::WindowEvent;
use winit::event_loop::ActiveEventLoop;
use winit::window::{Window, WindowId};

use self::screen::Screen;
use crate::menu::Menu;
use crate::platform::cli::Mode;
use crate::platform::config::Config;

pub struct App {
    config: Config,
    /// A mode from the command line skips the menu.
    start: Option<Mode>,
    running: Option<Running>,
    failed: bool,
}

/// Everything that exists once the window is open.
struct Running {
    window: Arc<Window>,
    renderer: Renderer,
    egui_ctx: egui::Context,
    egui_state: egui_winit::State,
    screen: Screen,
    last_frame: Instant,
    audio: crate::audio::Audio,
    #[cfg(feature = "dev")]
    show_debug: bool,
}

impl App {
    pub fn new(config: Config, start: Option<Mode>) -> Self {
        Self {
            config,
            start,
            running: None,
            failed: false,
        }
    }

    pub fn failed(&self) -> bool {
        self.failed
    }

    fn fail(&mut self, event_loop: &ActiveEventLoop, msg: &str) {
        log::error!("{msg}");
        self.failed = true;
        event_loop.exit();
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.running.is_some() {
            return;
        }
        let [w, h] = self.config.resolution;
        let attrs = Window::default_attributes()
            .with_title("SAECULA")
            .with_inner_size(PhysicalSize::new(w, h))
            .with_fullscreen((self.config.fullscreen).then_some(winit::window::Fullscreen::Borderless(None)));
        let window = match event_loop.create_window(attrs) {
            Ok(w) => Arc::new(w),
            Err(e) => return self.fail(event_loop, &format!("could not create window: {e}")),
        };
        let renderer = match Renderer::new(window.clone(), self.config.vsync) {
            Ok(r) => r,
            Err(e) => return self.fail(event_loop, &format!("graphics initialisation failed: {e}")),
        };
        let egui_ctx = egui::Context::default();
        let scale = Some(window.scale_factor() as f32);
        let egui_state = egui_winit::State::new(egui_ctx.clone(), egui::ViewportId::ROOT, &window, scale, None, None);
        let screen = match self.start.take() {
            Some(mode) => Screen::open(&mode, &self.config),
            None => Screen::Menu(Menu::default()),
        };
        self.running = Some(Running {
            window,
            renderer,
            egui_ctx,
            egui_state,
            screen,
            last_frame: Instant::now(),
            audio: crate::audio::Audio::new(self.config.volume, self.config.music),
            #[cfg(feature = "dev")]
            show_debug: false,
        });
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        let Some(r) = self.running.as_mut() else { return };
        if let Err(msg) = r.handle(event_loop, event, &mut self.config) {
            self.fail(event_loop, &msg);
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(r) = &self.running {
            r.window.request_redraw(); // uncapped rendering; vsync (if on) paces us
        }
    }
}
