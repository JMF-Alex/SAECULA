//! Centre-top banners: victory or defeat, a desync, or a short wait for another player.

use std::time::Duration;

use egui::Color32;

use super::Action;
use super::stall::DIALOG_AFTER;
use crate::game::Game;

/// Short stalls are normal in lockstep; only say so when one lasts.
const SHOW_WAIT_AFTER: Duration = Duration::from_millis(500);

pub fn draw(ctx: &egui::Context, game: &Game, actions: &mut Vec<Action>) {
    if let Some(tick) = game.session.desync() {
        let detail = format!("The players' games diverged at tick {tick}. This is a bug; the match is halted.");
        return show(
            ctx,
            "Desync",
            Color32::from_rgb(0xC0, 0x39, 0x2B),
            Some(&detail),
            actions,
        );
    }
    if let Some(winner) = game.view.winner {
        let (text, color) = if winner == game.me {
            ("Victory", Color32::from_rgb(0xD9, 0xB3, 0x5B))
        } else {
            ("Defeat", Color32::from_rgb(0xA3, 0x3B, 0x2E))
        };
        return show(ctx, text, color, None, actions);
    }
    if game
        .stalled_since
        .is_some_and(|t| (SHOW_WAIT_AFTER..DIALOG_AFTER).contains(&t.elapsed()))
    {
        egui::Area::new(egui::Id::unique("waiting"))
            .anchor(egui::Align2::CENTER_TOP, [0.0, 80.0])
            .show(ctx, |ui| {
                egui::Frame::window(ui.style()).show(ui, |ui| {
                    ui.label(egui::RichText::new("Waiting for other players...").size(20.0));
                });
            });
    }
}

/// A large title with an optional detail line and a way back to the menu.
fn show(ctx: &egui::Context, text: &str, color: Color32, detail: Option<&str>, actions: &mut Vec<Action>) {
    egui::Area::new(egui::Id::unique("banner"))
        .anchor(egui::Align2::CENTER_TOP, [0.0, 80.0])
        .show(ctx, |ui| {
            egui::Frame::window(ui.style()).inner_margin(16.0).show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    ui.label(egui::RichText::new(text).size(40.0).color(color).strong());
                    if let Some(d) = detail {
                        ui.label(d);
                    }
                    if ui.button("Back to menu").clicked() {
                        actions.push(Action::Leave);
                    }
                });
            });
        });
}
