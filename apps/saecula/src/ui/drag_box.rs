//! The box-selection rectangle.

use glam::Vec2;

use super::to_points;

/// Draws the box-selection rectangle given in window pixels.
pub fn draw(ctx: &egui::Context, rect: Option<(Vec2, Vec2)>) {
    let Some((min, max)) = rect else { return };
    let r = egui::Rect::from_min_max(to_points(ctx, min), to_points(ctx, max));
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::unique("drag_box"),
    ));
    let cyan = egui::Color32::from_rgb(0x3F, 0xD0, 0xD4);
    painter.rect_filled(r, 0.0, cyan.gamma_multiply(0.12));
    painter.rect_stroke(r, 0.0, egui::Stroke::new(1.0, cyan), egui::StrokeKind::Inside);
}
