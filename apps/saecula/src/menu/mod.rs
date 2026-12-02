//! The main menu: a title screen with big buttons; Single player, Multiplayer and Settings
//! each open their own modal window.

pub mod codes;
pub mod lobby;
mod multi;
mod settings;
mod single;

use crate::platform::cli::Mode;
use crate::platform::config::Config;

/// What the player picked on a pre-match screen.
pub enum Choice {
    Start(Mode),
    /// Continue the saved match.
    Load,
    /// Open the map editor.
    Editor,
    /// The settings were changed: apply and save them.
    Settings,
    Cancel,
    Quit,
}

/// Which modal is open over the title screen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Page {
    #[default]
    Title,
    Single,
    Multi,
    Settings,
}

/// The multiplayer modal's tabs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Network {
    #[default]
    Direct,
    Online,
    Lan,
}

#[derive(Default)]
pub struct Menu {
    page: Page,
    network: Network,
    room: String,
    address: String,
    /// Why the last attempt failed, shown on the title screen.
    pub error: Option<String>,
    /// The key slot waiting for a key press (see `app/events.rs`).
    pub rebinding: Option<usize>,
    /// Saved custom maps (read once per menu visit).
    maps: Option<Vec<String>>,
}

impl Menu {
    pub fn with_error(error: Option<String>) -> Self {
        Self {
            error,
            ..Self::default()
        }
    }

    pub fn draw(&mut self, ctx: &egui::Context, config: &mut Config) -> Option<Choice> {
        let mut choice = self.title(ctx);
        let closed = match self.page {
            Page::Title => false,
            Page::Single => self.single(ctx, config, &mut choice),
            Page::Multi => self.multi(ctx, config, &mut choice),
            Page::Settings => {
                let closed = settings::window(ctx, config, &mut self.rebinding);
                if closed {
                    self.rebinding = None;
                    choice = Some(Choice::Settings);
                }
                closed
            }
        };
        if closed {
            self.page = Page::Title;
        }
        choice
    }

    /// The title and the main buttons.
    fn title(&mut self, ctx: &egui::Context) -> Option<Choice> {
        let mut choice = None;
        egui::Area::new(egui::Id::unique("title"))
            .anchor(egui::Align2::CENTER_CENTER, [0.0, -20.0])
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    ui.label(egui::RichText::new("SAECULA").size(64.0).strong());
                    ui.label(egui::RichText::new("Fourteen ages. One empire.").size(16.0).italics());
                    ui.add_space(36.0);
                    let enabled = self.page == Page::Title;
                    for (label, page) in [
                        ("Single player", Some(Page::Single)),
                        ("Multiplayer", Some(Page::Multi)),
                        ("Map editor", None),
                        ("Settings", Some(Page::Settings)),
                    ] {
                        if big_button(ui, label, enabled) {
                            self.error = None;
                            match page {
                                Some(p) => self.page = p,
                                None => choice = Some(Choice::Editor),
                            }
                        }
                        ui.add_space(8.0);
                    }
                    ui.add_space(16.0);
                    if big_button(ui, "Quit", enabled) {
                        choice = Some(Choice::Quit);
                    }
                    if let Some(e) = &self.error {
                        ui.add_space(16.0);
                        error(ui, e);
                    }
                });
            });
        choice
    }
}

fn big_button(ui: &mut egui::Ui, label: &str, enabled: bool) -> bool {
    let button = egui::Button::new(egui::RichText::new(label).size(20.0)).min_size(egui::vec2(280.0, 46.0));
    ui.add_enabled(enabled, button).clicked()
}

/// A dimmed-background modal with a heading. The closure returns whether to close it;
/// Escape or a click outside closes it too.
fn modal(ctx: &egui::Context, title: &str, add: impl FnOnce(&mut egui::Ui) -> bool) -> bool {
    let response = egui::Modal::new(egui::Id::NULL.with(title)).show(ctx, |ui| {
        ui.set_width(440.0);
        ui.heading(title);
        ui.separator();
        add(ui)
    });
    response.inner || response.should_close()
}

fn error(ui: &mut egui::Ui, text: &str) {
    ui.colored_label(egui::Color32::from_rgb(0xE0, 0x5A, 0x47), text);
}

/// A random 6-digit room code.
fn new_room_code() -> u32 {
    use std::hash::{BuildHasher, Hasher};
    let random = std::collections::hash_map::RandomState::new().build_hasher().finish();
    100_000 + (random % 900_000) as u32
}
