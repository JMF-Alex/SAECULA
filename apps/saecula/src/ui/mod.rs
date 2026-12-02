//! The in-game HUD, drawn with egui. UI code never changes the game directly: it returns
//! [`Action`]s that the app applies after the egui pass.

mod banner;
mod bar;
mod civ_picker;
#[cfg(feature = "dev")]
pub mod debug;
mod drag_box;
mod fog;
mod game_menu;
mod health_bars;
mod hud;
mod stall;

use glam::Vec2;
use saecula_data::{BuildingKindId, CivId, Defs, TechId, UnitKindId};
use saecula_sim::{ObjectId, PlayerId};

use crate::game::Game;

pub enum Action {
    Train(ObjectId, UnitKindId),
    Place(BuildingKindId),
    Advance(ObjectId),
    Research(ObjectId, TechId),
    /// Host only: stop waiting for a player.
    Drop(PlayerId),
    /// Back to the main menu.
    Leave,
    /// Write the save slot (matches against the computer).
    Save,
    /// Open or close the game menu.
    Menu(bool),
    ChooseCiv(CivId),
    /// Keep only this unit selected.
    SelectOnly(ObjectId),
    /// Drop this unit from the selection.
    Deselect(ObjectId),
}

/// Draws the whole HUD for this frame.
pub fn draw(ctx: &egui::Context, game: &Game) -> Vec<Action> {
    let mut actions = Vec::new();
    fog::draw(ctx, game);
    health_bars::draw(ctx, game);
    drag_box::draw(ctx, game.input.drag_rect());
    bar::draw(ctx, game);
    game_menu::draw(ctx, game, &mut actions);
    hud::draw(ctx, game, &mut actions);
    banner::draw(ctx, game, &mut actions);
    stall::draw(ctx, game, &mut actions);
    civ_picker::draw(ctx, game, &mut actions);
    actions
}

impl Action {
    /// Applies the action; returns `true` for [`Action::Leave`], which the app handles.
    pub fn apply(self, game: &mut Game) -> bool {
        match self {
            Action::Train(building, unit) => game.train(building, unit),
            Action::Place(kind) => game.start_placing(kind),
            Action::Advance(building) => game.advance(building),
            Action::Research(building, tech) => game.research(building, tech),
            Action::Drop(player) => game.session.drop_player(player),
            Action::Leave => return true,
            Action::Save => game.save(),
            Action::Menu(open) => game.menu_open = open,
            Action::ChooseCiv(civ) => game.choose_civ(civ),
            Action::SelectOnly(id) => game.selection.units = [id].into(),
            Action::Deselect(id) => {
                game.selection.units.remove(&id);
            }
        }
        false
    }
}

/// Window pixels to egui points.
fn to_points(ctx: &egui::Context, v: Vec2) -> egui::Pos2 {
    let ppp = ctx.pixels_per_point();
    egui::pos2(v.x / ppp, v.y / ppp)
}

/// `town_center` -> `Town center`.
pub fn pretty(name: &str) -> String {
    let s = name.replace('_', " ");
    let mut c = s.chars();
    c.next()
        .map(|f| f.to_uppercase().chain(c).collect())
        .unwrap_or_default()
}

/// An age's name, e.g. "Iron Age".
fn age_label(defs: &Defs, age: u8) -> &str {
    defs.ages.get(usize::from(age)).map_or("?", |a| a.name.as_str())
}

fn cost_label(c: saecula_data::Cost) -> String {
    match (c.food, c.wood) {
        (0, w) => format!("{w} wood"),
        (f, 0) => format!("{f} food"),
        (f, w) => format!("{f} food, {w} wood"),
    }
}

#[cfg(test)]
#[path = "../../../../tests/apps/saecula/src/ui/mod.rs"]
mod tests;
