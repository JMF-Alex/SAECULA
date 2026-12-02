//! The Menu button in the top-right corner and the game menu it opens (also on Escape):
//! resume, save (against the computer), quit to the main menu after a confirmation.
//! Games against the computer pause while it is open.

use super::Action;
use crate::game::Game;

pub fn draw(ctx: &egui::Context, game: &Game, actions: &mut Vec<Action>) {
    egui::Area::new(egui::Id::unique("menu button"))
        .anchor(egui::Align2::RIGHT_TOP, [-10.0, 10.0])
        .show(ctx, |ui| {
            let button =
                egui::Button::new(egui::RichText::new("Menu").size(16.0).strong()).min_size(egui::vec2(84.0, 30.0));
            if ui.add(button).on_hover_text("Game menu (Esc)").clicked() {
                actions.push(Action::Menu(!game.menu_open));
            }
        });
    let confirm_id = egui::Id::NULL.with("confirm quit");
    if !game.menu_open {
        ctx.data_mut(|d| d.remove::<bool>(confirm_id)); // reopen on the main page
        return;
    }
    let confirming = ctx.data(|d| d.get_temp::<bool>(confirm_id).unwrap_or(false));
    let modal = egui::Modal::new(egui::Id::NULL.with("game menu")).show(ctx, |ui| {
        ui.set_width(280.0);
        let wide =
            |label: &str| egui::Button::new(egui::RichText::new(label).size(17.0)).min_size(egui::vec2(280.0, 40.0));
        if confirming {
            ui.vertical_centered(|ui| {
                ui.heading("Quit to the main menu?");
                let lost = if game.can_save() {
                    "Progress since your last save will be lost."
                } else {
                    "You will leave the match."
                };
                ui.label(lost);
                ui.add_space(12.0);
            });
            if ui.add(wide("Quit")).clicked() {
                ctx.data_mut(|d| d.insert_temp(confirm_id, false));
                actions.push(Action::Leave);
            }
            ui.add_space(6.0);
            if ui.add(wide("Cancel")).clicked() {
                ctx.data_mut(|d| d.insert_temp(confirm_id, false));
            }
            return;
        }
        ui.vertical_centered(|ui| {
            ui.heading(if game.can_save() { "Game paused" } else { "Game menu" });
            ui.add_space(12.0);
        });
        if ui.add(wide("Resume")).clicked() {
            actions.push(Action::Menu(false));
        }
        ui.add_space(6.0);
        if game.can_save() {
            if ui.add(wide("Save game")).clicked() {
                actions.push(Action::Save);
            }
            if let Some((text, at)) = &game.notice
                && at.elapsed().as_secs() < 3
            {
                ui.vertical_centered(|ui| ui.label(egui::RichText::new(text).italics()));
            }
            ui.add_space(6.0);
        }
        if ui.add(wide("Quit to main menu")).clicked() {
            ctx.data_mut(|d| d.insert_temp(confirm_id, true));
        }
    });
    // Escape is handled in `app/events.rs` (it also opens the menu), so only a click outside closes here.
    if modal.backdrop_response.clicked() {
        actions.push(Action::Menu(false));
    }
}
