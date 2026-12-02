//! The resource bar along the bottom edge, full window width: civ and age on the left, food,
//! wood and unit count in the middle, notices ("Saved") on the right.

pub mod icons;

use icons::{Icon, icon};

use super::{age_label, pretty};
use crate::game::Game;
use crate::game::scene::player_color;

/// Height of the bar, so panels above it can sit clear of it.
pub const HEIGHT: f32 = 34.0;
/// How long a notice ("Saved") stays up.
const NOTICE: std::time::Duration = std::time::Duration::from_secs(3);

pub fn draw(ctx: &egui::Context, game: &Game) {
    let units = game.view.units.iter().filter(|u| u.owner == game.me).count();
    let (stock, defs) = (game.view.stock, game.sim.defs());
    let width = ctx.content_rect().width();
    egui::Area::new(egui::Id::unique("resource bar"))
        .anchor(egui::Align2::LEFT_BOTTOM, [0.0, 0.0])
        .show(ctx, |ui| {
            let frame = egui::Frame::window(ui.style())
                .corner_radius(0)
                .inner_margin(egui::Margin::symmetric(12, 0));
            frame.show(ui, |ui| {
                ui.set_width(width - 24.0);
                ui.set_height(HEIGHT);
                ui.horizontal_centered(|ui| {
                    let civ = game.sim.civ(game.me).and_then(|c| defs.civ(c));
                    let flag = icon(ui, Icon::Civ(player_color(game.me)));
                    let name = civ.map_or_else(|| "No civilisation".to_owned(), |c| pretty(&c.name));
                    let label = ui.label(egui::RichText::new(name).strong());
                    if let Some(c) = civ {
                        flag.union(label).on_hover_text(&c.description);
                    }
                    ui.separator();
                    icon(ui, Icon::Age);
                    ui.label(egui::RichText::new(age_label(defs, game.view.age)).strong());
                    // Resources in the middle of the bar.
                    let middle = (ui.available_width() - 560.0) / 2.0;
                    ui.add_space(middle.max(12.0));
                    for (i, text, tip) in [
                        (Icon::Food, stock.food, "Food"),
                        (Icon::Wood, stock.wood, "Wood"),
                        (Icon::Stone, stock.stone, "Stone"),
                        (Icon::Gold, stock.gold, "Gold"),
                        (Icon::Iron, stock.iron, "Iron"),
                        (Icon::Units, units as u32, "Units"),
                    ] {
                        let r = icon(ui, i).union(ui.label(egui::RichText::new(text.to_string()).strong().size(15.0)));
                        r.on_hover_text(tip);
                        ui.add_space(20.0);
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if let Some((text, _)) = game.notice.as_ref().filter(|n| n.1.elapsed() < NOTICE) {
                            ui.label(egui::RichText::new(text).italics());
                        }
                    });
                });
            });
        });
}
