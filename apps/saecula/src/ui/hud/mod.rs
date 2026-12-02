//! The command panel along the bottom, above the resource bar, laid out like a classic RTS
//! (Empire Earth). Bottom left, in a panel: a box with the civilisation and the selection's
//! details on top, the selected people below. Bottom right, with no background over the map:
//! the build / train / research buttons.

mod art;
mod commands;
mod info;

use super::Action;
use crate::game::Game;

/// Panel height in points, so other HUD parts can sit clear of it.
pub const HEIGHT: f32 = 184.0;
/// Width of the left panel.
const PANEL_W: f32 = 460.0;

pub fn draw(ctx: &egui::Context, game: &Game, actions: &mut Vec<Action>) {
    let selected =
        !game.selection.units.is_empty() || game.selection.building.is_some() || game.selection.node.is_some();
    egui::Area::new(egui::Id::NULL.with("hud"))
        .anchor(egui::Align2::LEFT_BOTTOM, [0.0, -super::bar::HEIGHT])
        .show(ctx, |ui| {
            let frame = egui::Frame::window(ui.style())
                .corner_radius(0)
                .inner_margin(egui::Margin::same(8));
            frame.show(ui, |ui| {
                ui.set_width(PANEL_W);
                ui.set_height(HEIGHT - 16.0);
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.set_min_height(100.0);
                    info::details(ui, game);
                });
                ui.add_space(4.0);
                info::list(ui, game, actions);
            });
        });
    if selected {
        egui::Area::new(egui::Id::NULL.with("commands"))
            .anchor(egui::Align2::RIGHT_BOTTOM, [-8.0, -(super::bar::HEIGHT + 8.0)])
            .show(ctx, |ui| commands::draw(ui, game, actions));
    }
}
