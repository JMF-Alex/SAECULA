//! The command grid on the left of the HUD: picture buttons, no labels (the name, cost or the
//! age needed show on hover). Workers get one button per building; an own building gets its
//! units to train, the next age and its techs.

use saecula_data::{Cost, Defs, has};
use saecula_sim::{BuildingView, MAX_QUEUE, Queued};

use super::art::{self, Art};
use crate::game::Game;
use crate::ui::{Action, age_label, cost_label, pretty};

pub const SLOT: f32 = 46.0;
pub const COLUMNS: usize = 6;

/// One grid cell: art, tooltip, and whether it can be used now.
struct Cell {
    art: Art,
    name: String,
    unlocked: bool,
    affordable: bool,
    age: u8,
    cost: Cost,
    action: Action,
}

pub fn draw(ui: &mut egui::Ui, game: &Game, actions: &mut Vec<Action>) {
    let cells = cells(game);
    let defs = game.sim.defs();
    egui::Grid::new("commands").spacing([4.0, 4.0]).show(ui, |ui| {
        for (i, c) in cells.into_iter().enumerate() {
            let hover = if c.unlocked {
                format!("{}\n{}", c.name, cost_label(c.cost))
            } else {
                format!("{}\nRequires the {}", c.name, age_label(defs, c.age))
            };
            let r = art::button(ui, game, SLOT, c.art, c.unlocked && c.affordable).on_hover_text(hover);
            if r.clicked() {
                actions.push(c.action);
            }
            if (i + 1) % COLUMNS == 0 {
                ui.end_row();
            }
        }
    });
}

fn cells(game: &Game) -> Vec<Cell> {
    let defs = game.sim.defs();
    let (age, stock) = (game.view.age, game.view.stock);
    if let Some(b) = game.selection.building.and_then(|id| game.view.building(id)) {
        return if b.owner == game.me && b.complete() {
            building_cells(game, defs, b)
        } else {
            Vec::new()
        };
    }
    let workers = (game.selection.units.iter())
        .filter_map(|&id| game.view.unit(id))
        .any(|u| defs.unit(u.kind).worker);
    if !workers {
        return Vec::new();
    }
    (defs.building_ids())
        .map(|kind| {
            let def = defs.building(kind);
            Cell {
                art: Art::Building(kind),
                name: format!("Build {}", pretty(&def.name)),
                unlocked: def.age <= age,
                affordable: stock.covers(&def.cost),
                age: def.age,
                cost: def.cost,
                action: Action::Place(kind),
            }
        })
        .collect()
}

fn building_cells(game: &Game, defs: &Defs, b: &BuildingView) -> Vec<Cell> {
    let (age, stock) = (game.view.age, game.view.stock);
    let room = b.queue.len() < MAX_QUEUE;
    let mut out: Vec<Cell> = (defs.building(b.kind).trains.iter())
        .filter(|&&k| defs.civ_allows(game.sim.civ(game.me), k))
        .map(|&kind| {
            let unit = defs.unit(kind);
            Cell {
                art: Art::Unit(kind),
                name: format!("Train {}", pretty(&unit.name)),
                unlocked: unit.age <= age,
                affordable: room && stock.covers(&unit.cost),
                age: unit.age,
                cost: unit.cost,
                action: Action::Train(b.id, kind),
            }
        })
        .collect();
    let mine = || game.view.buildings.iter().filter(|o| o.owner == game.me);
    let advancing = mine().any(|o| o.queue.iter().any(|q| matches!(q, Queued::Age(_))));
    if b.kind == defs.start.building
        && let Some(next) = defs.ages.get(usize::from(age) + 1)
        && !advancing
    {
        out.push(Cell {
            art: Art::Age,
            name: format!("Advance to the {}", next.name),
            unlocked: true,
            affordable: room && stock.covers(&next.cost),
            age: 0,
            cost: next.cost,
            action: Action::Advance(b.id),
        });
    }
    for tech in defs.tech_ids() {
        let t = defs.tech(tech);
        let queued = mine().any(|o| o.queue.contains(&Queued::Tech(tech)));
        if t.civ_only || t.at != b.kind || has(game.view.techs, tech) || queued {
            continue;
        }
        out.push(Cell {
            art: Art::Tech(tech),
            name: format!("Research {}", pretty(&t.name)),
            unlocked: t.age <= age,
            affordable: room && stock.covers(&t.cost),
            age: t.age,
            cost: t.cost,
            action: Action::Research(b.id, tech),
        });
    }
    out
}
