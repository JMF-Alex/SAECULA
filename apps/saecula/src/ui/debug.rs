//! Dev-build-only F3 overlay. Not compiled into prod builds.

use crate::game::Game;

/// Values computed before the egui pass (they need `&mut Game`).
pub struct DebugInfo {
    pub state_hash: u64,
}

impl DebugInfo {
    pub fn collect(game: &mut Game) -> Self {
        Self {
            state_hash: game.sim.state_hash(),
        }
    }
}

pub fn overlay(ctx: &egui::Context, game: &Game, info: &DebugInfo) {
    let v = &game.view;
    egui::Window::new("Debug (F3)")
        .resizable(false)
        .default_pos([8.0, 60.0])
        .show(ctx, |ui| {
            let s = &game.stats;
            ui.label(format!(
                "FPS: {:.0}  ({:.2} ms)",
                1000.0 / s.frame_ms.max(0.001),
                s.frame_ms
            ));
            ui.label(format!(
                "Sim: tick {}  ({:.3} ms/tick)",
                game.sim.tick_count(),
                s.tick_ms
            ));
            ui.label(format!("State hash: {:016x}", info.state_hash));
            let moving = v.units.iter().filter(|u| u.moving).count();
            ui.label(format!(
                "Units: {}  moving {}  selected {}",
                v.units.len(),
                moving,
                game.selection.units.len() + usize::from(game.selection.building.is_some())
            ));
            ui.label(format!("Buildings: {}  nodes {}", v.buildings.len(), v.nodes.len()));
            ui.label(match game.hovered {
                Some(p) => format!("Tile: ({}, {}) h {:.2}", p.x.floor(), p.y.floor(), p.z),
                None => "Tile: none".to_owned(),
            });
            ui.label(format!(
                "Drawn: {} chunks, {} sprites  zoom {:.2}x",
                s.drawn_chunks, s.drawn_sprites, game.camera.zoom
            ));
        });
}
