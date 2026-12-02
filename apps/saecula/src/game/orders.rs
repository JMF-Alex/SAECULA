//! What clicks and keys do: select, place buildings, and turn the selection into commands.

use glam::Vec2;
use saecula_data::{BuildingKindId, CivId, UnitKindId};
use saecula_sim::{Command, ObjectId};

use super::Game;
use super::picking::{Kind, pick, units_in_rect};
use crate::input::CLICK_SLOP;

impl Game {
    /// Left button released at `at` (window px): place the pending building, or click-select /
    /// box-select. Shift adds to the selection (and keeps placing).
    pub fn finish_left_click(&mut self, at: Vec2) {
        let Some(start) = self.input.left_down_at.take() else {
            return;
        };
        if let Some(kind) = self.placing {
            self.place(kind);
            if !self.input.shift() {
                self.placing = None;
            }
            return;
        }
        let objects = self.screen_objects();
        if !self.input.shift() {
            self.selection.clear();
        }
        if start.distance(at) < CLICK_SLOP {
            let point = self.camera.window_to_world(at);
            // Own units and buildings, or a resource to inspect.
            match pick(&objects, point, |o| o.owner == Some(self.me) || o.kind == Kind::Node) {
                Some(o) if o.kind == Kind::Unit => {
                    self.selection.building = None;
                    self.selection.node = None;
                    self.selection.units.insert(o.id);
                }
                Some(o) if o.kind == Kind::Node => {
                    self.selection.clear();
                    self.selection.node = Some(o.id);
                }
                Some(o) => {
                    self.selection.clear();
                    self.selection.building = Some(o.id);
                }
                None => {}
            }
        } else {
            let (a, b) = (self.camera.window_to_world(start), self.camera.window_to_world(at));
            self.selection.building = None;
            self.selection.node = None;
            self.selection
                .units
                .extend(units_in_rect(&objects, self.me, a.min(b), a.max(b)));
        }
    }

    /// Right click: cancels placement, otherwise sends the selected units at whatever is under
    /// the cursor (gather, build, attack), or walks them to the hovered tile.
    pub fn right_click(&mut self) {
        if self.placing.take().is_some() || self.selection.units.is_empty() {
            return;
        }
        let units: Vec<ObjectId> = self.selection.units.iter().copied().collect();
        let objects = self.screen_objects();
        let target = self.input.cursor.and_then(|c| {
            let point = self.camera.window_to_world(c);
            pick(&objects, point, |o| !(o.kind == Kind::Unit && o.owner == Some(self.me))).map(|o| o.id)
        });
        let command = match (target, self.hovered_tile()) {
            (Some(target), _) => Command::Target { units, target },
            (None, Some(t)) => Command::Move { units, target: t },
            (None, None) => return,
        };
        self.session.issue(command);
        self.issued += 1;
    }

    pub fn stop(&mut self) {
        if !self.selection.units.is_empty() {
            let units = self.selection.units.iter().copied().collect();
            self.session.issue(Command::Stop { units });
        }
    }

    /// Escape: leave placement mode, else clear the selection. Returns `false` when there
    /// was nothing to cancel (Escape then opens the game menu).
    pub fn cancel(&mut self) -> bool {
        let s = &self.selection;
        let selected = !s.units.is_empty() || s.building.is_some() || s.node.is_some();
        if self.placing.take().is_none() {
            self.selection.clear();
            return selected;
        }
        true
    }

    pub fn train(&mut self, building: ObjectId, unit: UnitKindId) {
        self.session.issue(Command::Train { building, unit });
    }

    pub fn advance(&mut self, building: ObjectId) {
        self.session.issue(Command::Advance { building });
    }

    pub fn research(&mut self, building: ObjectId, tech: saecula_data::TechId) {
        self.session.issue(Command::Research { building, tech });
    }

    /// Plays as `civ` (once per match) and closes the civ window.
    pub fn choose_civ(&mut self, civ: CivId) {
        self.session.issue(Command::ChooseCiv { civ });
        self.picking_civ = false;
    }

    pub fn start_placing(&mut self, kind: BuildingKindId) {
        self.placing = Some(kind);
    }

    fn place(&mut self, kind: BuildingKindId) {
        let Some(t) = self.hovered_tile() else { return };
        let origin = self.placement_origin(kind, t);
        if self.sim.can_place(kind, origin) {
            let units = self.selection.units.iter().copied().collect();
            self.session.issue(Command::Place {
                units,
                building: kind,
                origin,
            });
            self.issued += 1;
        }
    }
}

#[cfg(test)]
#[path = "../../../../tests/apps/saecula/src/game/orders.rs"]
mod tests;
