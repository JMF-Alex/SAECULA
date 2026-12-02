//! Button art for the HUD: unit portraits from the sprite atlas (team-coloured), and buildings,
//! techs and the age painted with egui shapes. No image files, like the rest of the art.

use egui::{Color32, Pos2, Rect, Sense, Stroke, Vec2, vec2};
use saecula_data::{BuildingKindId, Defs, TechId, UnitKindId};
use saecula_render::{Look, PORTRAIT, portrait};

use crate::game::Game;
use crate::game::scene::player_color;
use crate::ui::bar::icons::{Icon, paint as paint_icon};

fn rgb(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

/// One texture per [`Look`], in the local player's colour, loaded once per colour.
fn portraits(ctx: &egui::Context, team: u32) -> Vec<egui::TextureHandle> {
    let id = egui::Id::NULL.with(("portraits", team));
    if let Some(t) = ctx.data(|d| d.get_temp::<Vec<egui::TextureHandle>>(id)) {
        return t;
    }
    let textures: Vec<_> = (Look::ALL.iter())
        .map(|&look| {
            let image = egui::ColorImage::from_rgba_unmultiplied([PORTRAIT, PORTRAIT], &portrait(look, team));
            ctx.load_texture(format!("{look:?}"), image, egui::TextureOptions::NEAREST)
        })
        .collect();
    ctx.data_mut(|d| d.insert_temp(id, textures.clone()));
    textures
}

/// What a button or info slot shows.
#[derive(Clone, Copy)]
pub enum Art {
    Unit(UnitKindId),
    Look(Look),
    Building(BuildingKindId),
    Tech(TechId),
    Age,
}

pub fn unit_look(defs: &Defs, kind: UnitKindId) -> Look {
    Look::from_name(&defs.unit(kind).look).unwrap_or(Look::Spearman)
}

/// Paints `art` into `r`.
pub fn paint(ui: &egui::Ui, game: &Game, r: Rect, art: Art) {
    let defs = game.sim.defs();
    let p = ui.painter();
    match art {
        Art::Unit(kind) => look(ui, game, r, unit_look(defs, kind)),
        Art::Look(l) => look(ui, game, r, l),
        Art::Building(kind) => building(ui, game, r, kind),
        Art::Tech(tech) => {
            let t = defs.tech(tech);
            let l = t.units.first().map_or(Look::Worker, |&u| unit_look(defs, u));
            look(ui, game, r, l);
            // A gold arrow: an upgrade.
            let at = |x: f32, y: f32| r.min + vec2(x, y) * r.width();
            let arrow = vec![
                at(0.72, 0.52),
                at(0.98, 0.78),
                at(0.84, 0.78),
                at(0.84, 0.98),
                at(0.6, 0.98),
                at(0.6, 0.78),
                at(0.46, 0.78),
            ];
            p.add(egui::Shape::convex_polygon(
                arrow,
                rgb(0xE0B45A),
                Stroke::new(1.0, rgb(0x1A1612)),
            ));
        }
        Art::Age => paint_icon(p, r.shrink(r.width() * 0.12), Icon::Age),
    }
}

fn look(ui: &egui::Ui, game: &Game, r: Rect, l: Look) {
    let textures = portraits(ui.ctx(), player_color(game.me));
    let i = Look::ALL.iter().position(|&x| x == l).unwrap_or(0);
    egui::Image::new(&textures[i]).paint_at(ui, r);
}

/// A small isometric house; what the building is for sits in front of it (the unit it trains,
/// or the resource it serves), and the town center flies the player's flag.
fn building(ui: &egui::Ui, game: &Game, r: Rect, kind: BuildingKindId) {
    let defs = game.sim.defs();
    let def = defs.building(kind);
    let p = ui.painter();
    let at = |x: f32, y: f32| -> Pos2 { r.min + vec2(x, y) * r.width() };
    let line = Stroke::new(1.0, rgb(0x1A1612));
    let (wall, roof) = (rgb(0x8B6A45), rgb(0xC9A55A));
    let shade = rgb(0x6E5236);
    // Walls: left face lit, right face shaded; then a pitched roof.
    p.add(egui::Shape::convex_polygon(
        vec![at(0.1, 0.42), at(0.5, 0.6), at(0.5, 0.92), at(0.1, 0.74)],
        wall,
        line,
    ));
    p.add(egui::Shape::convex_polygon(
        vec![at(0.5, 0.6), at(0.9, 0.42), at(0.9, 0.74), at(0.5, 0.92)],
        shade,
        line,
    ));
    p.add(egui::Shape::convex_polygon(
        vec![at(0.1, 0.42), at(0.38, 0.12), at(0.78, 0.3), at(0.5, 0.6)],
        roof,
        line,
    ));
    p.add(egui::Shape::convex_polygon(
        vec![at(0.5, 0.6), at(0.78, 0.3), at(0.9, 0.42)],
        rgb(0xA8884A),
        line,
    ));
    if kind == defs.start.building {
        p.line_segment([at(0.38, 0.12), at(0.38, -0.02)], Stroke::new(1.5, rgb(0xC8B89A)));
        let flag = vec![at(0.4, -0.02), at(0.62, 0.03), at(0.4, 0.09)];
        p.add(egui::Shape::convex_polygon(flag, rgb(player_color(game.me)), line));
    }
    let badge = match def.trains.first() {
        Some(&u) => Some(unit_look(defs, u)),
        None if def.name.contains("farm") => Some(Look::Bush),
        None if def.name.contains("lumber") => Some(Look::Tree),
        None => None,
    };
    if let Some(l) = badge {
        look(
            ui,
            game,
            Rect::from_min_size(at(0.42, 0.42), Vec2::splat(r.width() * 0.6)),
            l,
        );
    }
}

/// A square button showing `art`: greyed and unclickable while `enabled` is false. The
/// response also reports right clicks (`secondary_clicked`).
pub fn button(ui: &mut egui::Ui, game: &Game, size: f32, art: Art, enabled: bool) -> egui::Response {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), sense);
    let visuals = ui.style().interact(&response);
    let p = ui.painter();
    p.rect(
        rect,
        4.0,
        visuals.weak_bg_fill,
        visuals.bg_stroke,
        egui::StrokeKind::Inside,
    );
    paint(ui, game, rect.shrink(size * 0.1), art);
    if !enabled {
        ui.painter().rect_filled(rect, 4.0, Color32::from_black_alpha(150));
    }
    response
}

/// A thin health bar under a slot.
pub fn hp_bar(ui: &egui::Ui, r: Rect, hp: i32, max: i32) {
    let frac = (hp.max(0) as f32 / max.max(1) as f32).clamp(0.0, 1.0);
    let back = Rect::from_min_size(r.left_bottom() - vec2(0.0, 4.0), vec2(r.width(), 4.0));
    let color = if frac > 0.5 { rgb(0x6BBF59) } else { rgb(0xD98E2B) };
    ui.painter().rect_filled(back, 0.0, Color32::from_black_alpha(180));
    ui.painter().rect_filled(
        Rect::from_min_size(back.min, vec2(back.width() * frac, 4.0)),
        0.0,
        color,
    );
}
