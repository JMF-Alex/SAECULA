//! Health bars over selected and damaged units and buildings.

use glam::Vec2;

use super::to_points;
use crate::game::Game;
use crate::game::picking::Kind;

const WIDTH: f32 = 26.0; // window px at zoom 1
const HEIGHT: f32 = 4.0;

pub fn draw(ctx: &egui::Context, game: &Game) {
    let painter = ctx.layer_painter(egui::LayerId::background());
    for o in game.screen_objects() {
        let (hp, max) = match o.kind {
            Kind::Unit => game.view.unit(o.id).map(|u| (u.hp, u.max_hp)),
            Kind::Building => game.view.building(o.id).map(|b| (b.hp, b.max_hp)),
            Kind::Node => None,
        }
        .unwrap_or((0, 0));
        if max == 0 || (hp >= max && !game.selection.contains(o.id)) {
            continue;
        }
        let top = game.camera.world_to_window(Vec2::new(o.center().x, o.min.y));
        let w = if o.kind == Kind::Building { WIDTH * 2.0 } else { WIDTH } * game.camera.zoom.clamp(0.6, 1.5);
        let min = top - Vec2::new(w / 2.0, HEIGHT + 4.0);
        let frac = (hp.max(0) as f32 / max as f32).clamp(0.0, 1.0);
        let back = egui::Rect::from_min_max(to_points(ctx, min), to_points(ctx, min + Vec2::new(w, HEIGHT)));
        let bar = egui::Rect::from_min_max(back.min, egui::pos2(back.min.x + back.width() * frac, back.max.y));
        let color = if frac > 0.5 {
            egui::Color32::from_rgb(0x6B, 0xBF, 0x59)
        } else {
            egui::Color32::from_rgb(0xD9, 0x8E, 0x2B)
        };
        painter.rect_filled(back, 0.0, egui::Color32::from_black_alpha(180));
        painter.rect_filled(bar, 0.0, color);
    }
}
