//! The civ window, open at the start of a match until the player picks: the civs in a sidebar
//! on the left, the highlighted one's benefits on the right. Each player picks their own.

use saecula_data::{CivDef, CivId, Defs};

use super::{Action, pretty};
use crate::game::Game;

pub fn draw(ctx: &egui::Context, game: &Game, actions: &mut Vec<Action>) {
    if !game.picking_civ {
        return;
    }
    let defs = game.sim.defs();
    let id = egui::Id::NULL.with("civ highlighted");
    let mut current = ctx.data(|d| d.get_temp::<u8>(id).unwrap_or(0));
    egui::Modal::new(egui::Id::NULL.with("civ picker")).show(ctx, |ui| {
        ui.set_width(620.0);
        ui.heading("Choose your civilisation");
        ui.separator();
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(170.0);
                for c in defs.civ_ids() {
                    let name = defs.civ(c).map_or_else(String::new, |d| pretty(&d.name));
                    let button = egui::Button::selectable(current == c.0, egui::RichText::new(name).size(16.0))
                        .min_size(egui::vec2(170.0, 34.0));
                    if ui.add(button).clicked() {
                        current = c.0;
                    }
                }
            });
            ui.separator();
            ui.vertical(|ui| {
                ui.set_min_height(240.0);
                let Some(civ) = defs.civ(CivId(current)) else { return };
                benefits(ui, defs, civ);
                ui.add_space(16.0);
                let play = egui::Button::new(
                    egui::RichText::new(format!("Play as {}", pretty(&civ.name)))
                        .strong()
                        .size(16.0)
                        .color(egui::Color32::WHITE),
                )
                .fill(egui::Color32::from_rgb(0x8A, 0x5A, 0x2B))
                .min_size(egui::vec2(180.0, 36.0));
                if ui.add(play).clicked() {
                    actions.push(Action::ChooseCiv(CivId(current)));
                }
            });
        });
    });
    ctx.data_mut(|d| d.insert_temp(id, current));
}

/// Name, description, and what the civ gets: starting resources, its bonus, unique units.
fn benefits(ui: &mut egui::Ui, defs: &Defs, civ: &CivDef) {
    ui.label(egui::RichText::new(pretty(&civ.name)).size(22.0).strong());
    ui.label(egui::RichText::new(&civ.description).italics());
    ui.add_space(10.0);
    let row = |ui: &mut egui::Ui, title: &str, text: String| {
        ui.label(egui::RichText::new(title).strong());
        ui.label(text);
        ui.add_space(6.0);
    };
    if civ.start.food > 0 || civ.start.wood > 0 {
        row(ui, "Starting resources", format!("+{}", super::cost_label(civ.start)));
    }
    let bonus = defs.tech(civ.bonus);
    let units = || {
        bonus
            .units
            .iter()
            .map(|&u| pretty(&defs.unit(u).name))
            .collect::<Vec<_>>()
            .join(", ")
    };
    if bonus.hp != 0 {
        row(ui, "Tougher units", format!("{}: {:+} hp", units(), bonus.hp));
    }
    if bonus.damage != 0 {
        row(ui, "Stronger units", format!("{}: {:+} damage", units(), bonus.damage));
    }
    if bonus.carry != 0 {
        row(ui, "Better workers", format!("Workers carry {} more", bonus.carry));
    }
    if !civ.units.is_empty() {
        let names: Vec<String> = civ.units.iter().map(|&u| pretty(&defs.unit(u).name)).collect();
        row(ui, "Unique units", names.join(", "));
    }
}
