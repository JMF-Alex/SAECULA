//! The editor's tool window: brushes, brush size, new / open / save, back to the menu.

use saecula_world::Terrain;

use super::{Brush, Editor, files};

const SIZES: [u32; 4] = [96, 128, 160, 192];

impl Editor {
    /// Draws the tools; returns `true` when the player wants to go back to the menu.
    pub fn panel(&mut self, ctx: &egui::Context) -> bool {
        let mut back = false;
        egui::Window::new("Map editor")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::LEFT_TOP, [8.0, 8.0])
            .show(ctx, |ui| {
                ui.set_width(230.0);
                ui.label(egui::RichText::new("Brush").strong());
                ui.horizontal_wrapped(|ui| {
                    for (label, brush) in [
                        ("Grass", Brush::Terrain(Terrain::Grass)),
                        ("Dirt", Brush::Terrain(Terrain::Dirt)),
                        ("Rock", Brush::Terrain(Terrain::Rock)),
                        ("Water", Brush::Terrain(Terrain::Water)),
                        ("Trees", Brush::Tree),
                        ("Berries", Brush::Berries),
                        ("Erase resources", Brush::Erase),
                    ] {
                        ui.selectable_value(&mut self.brush, brush, label);
                    }
                });
                ui.add(egui::Slider::new(&mut self.radius, 0..=6).text("brush size"));
                ui.label(egui::RichText::new("Left: paint · middle: drag · wheel: zoom").small());
                ui.label(egui::RichText::new("Start positions are automatic (2-8 players).").small());
                ui.separator();
                self.files(ui);
                ui.separator();
                self.new_map(ui);
                ui.separator();
                back = ui.button("Back to menu").clicked();
                if let Some(m) = &self.message {
                    ui.label(m);
                }
            });
        back
    }

    fn files(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label("Name");
            ui.text_edit_singleline(&mut self.name);
        });
        ui.horizontal(|ui| {
            if ui.button("Save").clicked() {
                self.message = Some(match files::save(&self.name, &self.file()) {
                    Ok(()) => format!("Saved {}: play it from the main menu", self.name.trim()),
                    Err(e) => format!("Not saved: {e}"),
                });
            }
            egui::ComboBox::from_id_salt("open map")
                .selected_text("Open...")
                .show_ui(ui, |ui| {
                    for name in files::list() {
                        if ui.selectable_label(false, &name).clicked() {
                            match files::open(&name) {
                                Ok(file) => *self = Self::with(self.camera.viewport, file, name),
                                Err(e) => self.message = Some(e),
                            }
                        }
                    }
                });
        });
    }

    fn new_map(&mut self, ui: &mut egui::Ui) {
        let id = egui::Id::NULL.with("editor new size");
        let mut size = ui.data_mut(|d| *d.get_temp_mut_or(id, 128u32));
        ui.horizontal(|ui| {
            egui::ComboBox::from_id_salt("new size")
                .selected_text(format!("{size}×{size}"))
                .show_ui(ui, |ui| {
                    for s in SIZES {
                        ui.selectable_value(&mut size, s, format!("{s}×{s}"));
                    }
                });
            let viewport = self.camera.viewport;
            if ui.button("New generated").clicked() {
                *self = Self::new(viewport, size, crate::menu::lobby::random_seed(), false);
            }
            if ui.button("New flat").clicked() {
                *self = Self::new(viewport, size, 0, true);
            }
        });
        ui.data_mut(|d| d.insert_temp(id, size));
    }
}
