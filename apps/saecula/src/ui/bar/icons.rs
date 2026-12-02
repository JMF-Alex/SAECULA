//! Small vector icons for the resource bar, painted with egui shapes (no emoji, no image
//! files): crisp at any UI scale.

use egui::{Color32, Pos2, Rect, Stroke, Vec2, vec2};

pub const SIZE: f32 = 18.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    /// A flag in the player's colour.
    Civ(u32),
    Age,
    Food,
    Wood,
    Stone,
    Gold,
    Iron,
    Units,
}

fn rgb(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

/// Allocates an icon-sized square and paints `icon` in it.
pub fn icon(ui: &mut egui::Ui, icon: Icon) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(SIZE), egui::Sense::hover());
    paint(ui.painter(), rect, icon);
    response
}

pub fn paint(p: &egui::Painter, r: Rect, icon: Icon) {
    // Points on a 0..1 grid inside the icon.
    let at = |x: f32, y: f32| -> Pos2 { r.min + vec2(x, y) * r.width() };
    let s = r.width();
    let outline = Stroke::new(1.0, rgb(0x1A1612));
    match icon {
        Icon::Civ(color) => {
            p.line_segment([at(0.2, 0.08), at(0.2, 0.95)], Stroke::new(1.6, rgb(0xC8B89A)));
            let flag = vec![
                at(0.24, 0.1),
                at(0.9, 0.22),
                at(0.75, 0.38),
                at(0.9, 0.55),
                at(0.24, 0.55),
            ];
            p.add(egui::Shape::convex_polygon(flag, rgb(color), outline));
        }
        Icon::Age => {
            // An hourglass: time passing through the ages.
            let frame = rgb(0x8B5A2B);
            p.rect_filled(Rect::from_min_max(at(0.18, 0.06), at(0.82, 0.16)), 1.0, frame);
            p.rect_filled(Rect::from_min_max(at(0.18, 0.84), at(0.82, 0.94)), 1.0, frame);
            let glass = rgb(0xCFE3E8);
            p.add(egui::Shape::convex_polygon(
                vec![at(0.26, 0.16), at(0.74, 0.16), at(0.5, 0.5)],
                glass,
                outline,
            ));
            p.add(egui::Shape::convex_polygon(
                vec![at(0.5, 0.5), at(0.74, 0.84), at(0.26, 0.84)],
                glass,
                outline,
            ));
            let sand = rgb(0xE0B45A);
            p.add(egui::Shape::convex_polygon(
                vec![at(0.36, 0.84), at(0.64, 0.84), at(0.5, 0.62)],
                sand,
                Stroke::NONE,
            ));
        }
        Icon::Food => {
            // A berry cluster with a leaf, like the bushes on the map.
            p.add(egui::Shape::convex_polygon(
                vec![at(0.5, 0.2), at(0.85, 0.05), at(0.7, 0.3)],
                rgb(0x3E7A3C),
                Stroke::NONE,
            ));
            for (x, y) in [(0.33, 0.45), (0.62, 0.45), (0.48, 0.72)] {
                p.circle(at(x, y), s * 0.19, rgb(0xB8304E), outline);
                p.circle_filled(at(x - 0.06, y - 0.06), s * 0.05, rgb(0xF08AA8));
            }
        }
        Icon::Wood => {
            // A log seen from the end.
            p.rect(
                Rect::from_min_max(at(0.08, 0.3), at(0.72, 0.74)),
                2.0,
                rgb(0x7A5232),
                outline,
                egui::StrokeKind::Inside,
            );
            p.line_segment([at(0.15, 0.45), at(0.6, 0.45)], Stroke::new(1.0, rgb(0x5C4028)));
            p.circle(at(0.72, 0.52), s * 0.24, rgb(0xD9B27C), outline);
            p.circle_stroke(at(0.72, 0.52), s * 0.12, Stroke::new(1.0, rgb(0x9A7044)));
        }
        Icon::Stone | Icon::Gold | Icon::Iron => {
            // A boulder pile like the ones on the map, with ore glinting for gold and iron.
            let (rock, fleck) = match icon {
                Icon::Stone => (0x9A968C, 0xE4E0D4),
                Icon::Gold => (0x6E6458, 0xFFD54A),
                _ => (0x6B5A50, 0xD8845A),
            };
            for (x, y, rad) in [(0.3, 0.68, 0.22), (0.7, 0.68, 0.22), (0.5, 0.4, 0.26)] {
                p.circle(at(x, y), s * rad, rgb(rock), outline);
            }
            for (x, y) in [(0.42, 0.36), (0.62, 0.46), (0.28, 0.7), (0.72, 0.66)] {
                p.circle_filled(at(x, y), s * 0.07, rgb(fleck));
            }
        }
        Icon::Units => {
            let body = rgb(0xD8D2C4);
            p.circle(at(0.5, 0.27), s * 0.17, body, outline);
            let torso = vec![at(0.22, 0.95), at(0.3, 0.55), at(0.7, 0.55), at(0.78, 0.95)];
            p.add(egui::Shape::convex_polygon(torso, body, outline));
        }
    }
}

#[cfg(test)]
#[path = "../../../../../tests/apps/saecula/src/ui/bar/icons.rs"]
mod tests;
