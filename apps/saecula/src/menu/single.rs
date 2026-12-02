//! The single-player modal: opponents and map, then start or load.

use super::{Choice, Menu, modal};
use crate::platform::cli::Mode;
use crate::platform::config::Config;

impl Menu {
    /// Returns `true` when the modal closes.
    pub(super) fn single(&mut self, ctx: &egui::Context, config: &mut Config, choice: &mut Option<Choice>) -> bool {
        let maps = self.maps.get_or_insert_with(crate::editor::files::list).clone();
        modal(ctx, "Single player", |ui| {
            ui.label("You against computer opponents, every empire for itself.");
            ui.add_space(8.0);
            egui::Grid::new("single")
                .num_columns(2)
                .spacing([16.0, 10.0])
                .show(ui, |ui| {
                    ui.label("Opponents");
                    ui.add(egui::Slider::new(&mut config.opponents, 1..=7));
                    ui.end_row();
                    ui.label("Map");
                    map_picker(ui, config, &maps);
                    ui.end_row();
                    ui.label("Map size");
                    // A custom map brings its own size.
                    ui.add_enabled_ui(config.map.is_empty(), |ui| size_picker(ui, config));
                    ui.end_row();
                });
            ui.add_space(16.0);
            let mut close = false;
            ui.horizontal(|ui| {
                if ui.add(primary("Start game")).clicked() {
                    *choice = Some(Choice::Start(Mode::Single));
                }
                let saved = crate::game::save::path().exists();
                if ui
                    .add_enabled(
                        saved,
                        egui::Button::new("Load saved game").min_size(egui::vec2(0.0, 34.0)),
                    )
                    .clicked()
                {
                    *choice = Some(Choice::Load);
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    close = ui
                        .add(egui::Button::new("Back").min_size(egui::vec2(80.0, 34.0)))
                        .clicked();
                });
            });
            close
        })
    }
}

/// The main action of a modal, in the player colour.
pub(super) fn primary(label: &str) -> egui::Button<'_> {
    egui::Button::new(
        egui::RichText::new(label)
            .strong()
            .size(16.0)
            .color(egui::Color32::WHITE),
    )
    .fill(egui::Color32::from_rgb(0x8A, 0x5A, 0x2B))
    .min_size(egui::vec2(140.0, 34.0))
}

/// Generated map sizes (side in tiles); 0 grows the map with the number of players.
const SIZES: [(u32, &str); 5] = [
    (0, "Auto (by players)"),
    (128, "Small (128)"),
    (160, "Medium (160)"),
    (192, "Large (192)"),
    (256, "Huge (256)"),
];

fn size_picker(ui: &mut egui::Ui, config: &mut Config) {
    let label = SIZES.iter().find(|s| s.0 == config.map_size).map_or("Custom", |s| s.1);
    egui::ComboBox::from_id_salt("map_size")
        .width(200.0)
        .selected_text(label)
        .show_ui(ui, |ui| {
            for (size, name) in SIZES {
                ui.selectable_value(&mut config.map_size, size, name);
            }
        });
}

/// Generated, or one of the saved custom maps.
fn map_picker(ui: &mut egui::Ui, config: &mut Config, maps: &[String]) {
    let label = if config.map.is_empty() {
        "Generated"
    } else {
        &config.map
    };
    egui::ComboBox::from_id_salt("map")
        .width(200.0)
        .selected_text(label)
        .show_ui(ui, |ui| {
            ui.selectable_value(&mut config.map, String::new(), "Generated");
            for m in maps {
                ui.selectable_value(&mut config.map, m.clone(), m);
            }
        });
}
