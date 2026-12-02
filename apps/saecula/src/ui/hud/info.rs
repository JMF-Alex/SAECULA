//! The left of the HUD: on top, the civilisation and the details of what is selected (for a
//! unit: life, damage, inventory, activity; the first one of a group); below, the selected
//! people, a portrait each (click: keep only that one; right click: drop it).

use egui::{Rect, vec2};
use saecula_sim::{BuildingView, NodeView, Queued, UnitView};

use super::art::{self, Art};
use crate::game::Game;
use crate::game::scene::player_color;
use crate::ui::bar::icons::{Icon, icon};
use crate::ui::{Action, age_label, pretty};

const PORTRAIT: f32 = 36.0;
const BIG: f32 = 56.0;
/// Most portraits shown; more would not fit the panel.
const MAX_SHOWN: usize = 24;

fn selected(game: &Game) -> Vec<&UnitView> {
    (game.selection.units.iter())
        .filter_map(|&id| game.view.unit(id))
        .collect()
}

/// The top box: our civilisation, then the selected building, resource or (first) unit.
pub fn details(ui: &mut egui::Ui, game: &Game) {
    let defs = game.sim.defs();
    ui.horizontal(|ui| {
        icon(ui, Icon::Civ(player_color(game.me)));
        let civ = game.sim.civ(game.me).and_then(|c| defs.civ(c));
        let name = civ.map_or_else(|| "No civilisation".to_owned(), |c| pretty(&c.name));
        ui.label(egui::RichText::new(name).strong());
    });
    if let Some(b) = game.selection.building.and_then(|id| game.view.building(id)) {
        building(ui, game, b);
    } else if let Some(n) = game.selection.node.and_then(|id| game.view.node(id)) {
        node(ui, game, n);
    } else if let Some(u) = selected(game).first() {
        unit(ui, game, u);
    }
}

/// The bottom row: every selected unit.
pub fn list(ui: &mut egui::Ui, game: &Game, actions: &mut Vec<Action>) {
    let units = selected(game);
    if !units.is_empty() {
        portraits(ui, game, &units, actions);
    }
}

/// A big picture with a title and lines of detail beside it.
fn card(ui: &mut egui::Ui, game: &Game, picture: Art, title: &str, add: impl FnOnce(&mut egui::Ui)) {
    ui.horizontal_top(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(BIG, BIG), egui::Sense::hover());
        art::paint(ui, game, r, picture);
        ui.vertical(|ui| {
            ui.label(egui::RichText::new(title).size(17.0).strong());
            add(ui);
        });
    });
}

fn bar(ui: &mut egui::Ui, frac: f32, text: String) {
    ui.add(
        egui::ProgressBar::new(frac.clamp(0.0, 1.0))
            .desired_width(220.0)
            .text(text),
    );
}

/// Life, damage, inventory (workers) and what the unit is doing.
fn unit(ui: &mut egui::Ui, game: &Game, u: &UnitView) {
    let defs = game.sim.defs();
    let def = defs.unit(u.kind);
    // Our own units carry our techs; an enemy's bonuses are not ours to know.
    let bonus = if u.owner == game.me {
        defs.bonus(game.view.techs, u.kind).damage
    } else {
        0
    };
    card(ui, game, Art::Unit(u.kind), &pretty(&def.name), |ui| {
        bar(
            ui,
            u.hp as f32 / u.max_hp.max(1) as f32,
            format!("Life {} / {}", u.hp, u.max_hp),
        );
        if def.worker {
            let max = defs.carry(game.view.techs);
            let what = cargo(u).map_or(String::new(), |w| format!(" {w}"));
            bar(
                ui,
                u.carrying as f32 / max.max(1) as f32,
                format!("Inventory {} / {max}{what}", u.carrying),
            );
        }
        let damage = def
            .attack
            .map_or_else(|| "none".to_owned(), |a| (a.damage + bonus).to_string());
        ui.label(format!("Damage {damage}   ·   {:?}", u.activity));
    });
}

/// What a worker carries, e.g. "wood"; `None` when empty.
fn cargo(u: &UnitView) -> Option<&'static str> {
    u.cargo.map(saecula_data::Resource::name)
}

fn portraits(ui: &mut egui::Ui, game: &Game, units: &[&UnitView], actions: &mut Vec<Action>) {
    let defs = game.sim.defs();
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(3.0, 3.0);
        for u in units.iter().take(MAX_SHOWN) {
            let name = pretty(&defs.unit(u.kind).name);
            let load = cargo(u).map_or_else(String::new, |what| format!("\nCarrying {} {what}", u.carrying));
            let r = art::button(ui, game, PORTRAIT, Art::Unit(u.kind), true)
                .on_hover_text(format!("{name}  {} / {}{load}", u.hp, u.max_hp));
            art::hp_bar(ui, r.rect.shrink(3.0), u.hp, u.max_hp);
            if cargo(u).is_some() {
                // The load in the corner, coloured by resource.
                let color = match u.cargo {
                    Some(saecula_data::Resource::Food) => egui::Color32::from_rgb(0xF0, 0x8A, 0xA8),
                    _ => egui::Color32::from_rgb(0xD9, 0xB2, 0x7C),
                };
                let font = egui::FontId::proportional(11.0);
                let at = r.rect.right_top() + vec2(-3.0, 1.0);
                ui.painter()
                    .text(at, egui::Align2::RIGHT_TOP, u.carrying.to_string(), font, color);
            }
            if r.clicked() {
                actions.push(Action::SelectOnly(u.id));
            } else if r.secondary_clicked() {
                actions.push(Action::Deselect(u.id));
            }
        }
        if units.len() > MAX_SHOWN {
            ui.label(format!("+{}", units.len() - MAX_SHOWN));
        }
    });
}

fn building(ui: &mut egui::Ui, game: &Game, b: &BuildingView) {
    let defs = game.sim.defs();
    card(
        ui,
        game,
        Art::Building(b.kind),
        &pretty(&defs.building(b.kind).name),
        |ui| {
            bar(
                ui,
                b.hp as f32 / b.max_hp.max(1) as f32,
                format!("{} / {}", b.hp, b.max_hp),
            );
            if !b.complete() {
                bar(ui, b.built_pct as f32 / 100.0, format!("Building {}%", b.built_pct));
                return;
            }
            if b.owner != game.me || b.queue.is_empty() {
                return;
            }
            ui.horizontal(|ui| {
                for (i, &q) in b.queue.iter().enumerate() {
                    let (picture, tip) = match q {
                        Queued::Unit(k) => (Art::Unit(k), pretty(&defs.unit(k).name)),
                        Queued::Age(a) => (Art::Age, age_label(defs, a).to_owned()),
                        Queued::Tech(t) => (Art::Tech(t), pretty(&defs.tech(t).name)),
                    };
                    let (r, response) = ui.allocate_exact_size(vec2(30.0, 30.0), egui::Sense::hover());
                    art::paint(ui, game, r, picture);
                    if i == 0 {
                        // The front of the queue fills up as it trains.
                        let done = Rect::from_min_size(
                            r.left_bottom() - vec2(0.0, 3.0),
                            vec2(r.width() * b.train_pct as f32 / 100.0, 3.0),
                        );
                        ui.painter()
                            .rect_filled(done, 0.0, egui::Color32::from_rgb(0x3F, 0xD0, 0xD4));
                    }
                    response.on_hover_text(tip);
                }
            });
        },
    );
}

fn node(ui: &mut egui::Ui, game: &Game, n: &NodeView) {
    let def = game.sim.defs().node(n.kind);
    let picture = Art::Look(crate::game::nodes::resource_look(n.resource));
    card(ui, game, picture, &pretty(&def.name), |ui| {
        let what = n.resource.name();
        bar(
            ui,
            n.remaining as f32 / def.amount.max(1) as f32,
            format!("{} / {} {what}", n.remaining, def.amount),
        );
    });
}
