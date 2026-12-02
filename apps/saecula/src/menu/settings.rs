//! The settings window: display, sound, controls. Edits the config in place; "Done" applies
//! and saves it (`app/frame.rs`).

use crate::platform::config::Config;

const RESOLUTIONS: [[u32; 2]; 5] = [[1280, 720], [1366, 768], [1600, 900], [1920, 1080], [2560, 1440]];

/// Draws the modal. `rebinding` is the key slot waiting for a press. Returns `true` when it
/// closes (Done, Escape or a click outside): the changes are then applied and saved.
pub fn window(ctx: &egui::Context, config: &mut Config, rebinding: &mut Option<usize>) -> bool {
    super::modal(ctx, "Settings", |ui| {
        ui.label(egui::RichText::new("Display").strong());
        let [w, h] = config.resolution;
        egui::ComboBox::from_label("window size")
            .selected_text(format!("{w}×{h}"))
            .show_ui(ui, |ui| {
                for [w, h] in RESOLUTIONS {
                    ui.selectable_value(&mut config.resolution, [w, h], format!("{w}×{h}"));
                }
            });
        ui.checkbox(&mut config.fullscreen, "Fullscreen");
        ui.checkbox(&mut config.vsync, "VSync (after a restart)");
        ui.separator();
        ui.label(egui::RichText::new("Sound").strong());
        ui.add(egui::Slider::new(&mut config.volume, 0..=100).text("effects"));
        ui.add(egui::Slider::new(&mut config.music, 0..=100).text("music"));
        ui.separator();
        ui.label(egui::RichText::new("Controls").strong());
        ui.checkbox(&mut config.edge_scroll, "Scroll at the screen edge");
        egui::Grid::new("keys").num_columns(2).show(ui, |ui| {
            for (i, (name, key)) in config.keys.slots().into_iter().enumerate() {
                ui.label(name);
                let text = if *rebinding == Some(i) {
                    "press a key...".to_owned()
                } else {
                    key_name(*key)
                };
                if ui.button(text).clicked() {
                    *rebinding = Some(i);
                }
                ui.end_row();
            }
        });
        ui.label(egui::RichText::new("Arrow keys always scroll. Esc cancels a key change.").small());
        ui.separator();
        let done = ui.add(super::single::primary("Done")).clicked();
        if done {
            *rebinding = None;
        }
        done
    })
}

/// `KeyW` → "W", `Digit1` → "1", others as winit names them.
pub fn key_name(key: winit::keyboard::KeyCode) -> String {
    let name = format!("{key:?}");
    let short = name.strip_prefix("Key").or_else(|| name.strip_prefix("Digit"));
    short.unwrap_or(&name).to_owned()
}
