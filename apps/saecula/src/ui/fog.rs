//! Draws the fog of war over the world: a grey veil, heavier where never explored, lighter
//! where explored but out of sight, so the map still reads underneath. Corners blend their four tiles so the edge of sight is soft.

use glam::{Vec2, Vec3};
use saecula_math::{TilePos, iso};

use super::to_points;
use crate::game::Game;

const UNEXPLORED: f32 = 0.6;
const OUT_OF_SIGHT: f32 = 0.38;
/// The veil's grey (sRGB).
const GREY: u8 = 70;

pub fn draw(ctx: &egui::Context, game: &Game) {
    let fog = &game.fog;
    let darkness = |x: i32, y: i32| {
        let t = TilePos::new(x, y);
        if fog.visible(t) {
            0.0
        } else if fog.explored(t) {
            OUT_OF_SIGHT
        } else {
            UNEXPLORED
        }
    };
    // A corner's darkness: the mean of the (up to) four tiles that share it.
    let corner =
        |x: i32, y: i32| (darkness(x - 1, y - 1) + darkness(x, y - 1) + darkness(x - 1, y) + darkness(x, y)) / 4.0;
    let (lo, hi) = game.camera.visible_rect();
    let margin = Vec2::splat(iso::TILE_W + f32::from(game.map.max_height()) * iso::HEIGHT_PX);
    let (lo, hi) = (lo - margin, hi + margin);
    let mut mesh = egui::Mesh::default();
    for y in 0..game.map.height() {
        for x in 0..game.map.width() {
            let center = iso::world_to_screen(Vec3::new(x as f32 + 0.5, y as f32 + 0.5, 0.0));
            if center.cmplt(lo).any() || center.cmpgt(hi).any() {
                continue;
            }
            let (x, y) = (x as i32, y as i32);
            let heights = game.map.tile_corners(TilePos::new(x, y));
            let corners = [(0, 0), (1, 0), (1, 1), (0, 1)].map(|(dx, dy)| corner(x + dx, y + dy));
            if corners.iter().all(|&d| d == 0.0) {
                continue;
            }
            let base = mesh.vertices.len() as u32;
            for (i, (dx, dy)) in [(0, 0), (1, 0), (1, 1), (0, 1)].into_iter().enumerate() {
                let world = iso::world_to_screen(Vec3::new((x + dx) as f32, (y + dy) as f32, f32::from(heights[i])));
                let pos = to_points(ctx, game.camera.world_to_window(world));
                let alpha = (corners[i] * 255.0) as u8;
                mesh.colored_vertex(pos, egui::Color32::from_rgba_unmultiplied(GREY, GREY, GREY + 4, alpha));
            }
            // Same split as the terrain mesh: (a, b, c) + (a, c, d).
            mesh.add_triangle(base, base + 1, base + 2);
            mesh.add_triangle(base, base + 2, base + 3);
        }
    }
    ctx.layer_painter(egui::LayerId::background())
        .add(egui::Shape::mesh(mesh));
}
