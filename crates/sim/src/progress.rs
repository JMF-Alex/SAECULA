//! Each player's age and researched techs, and the building queue items that train units or
//! change them.

use bevy_ecs::prelude::Resource;
use saecula_data::{CivId, Defs, TechId, TechSet, UnitKindId};

use crate::components::{Health, Owner, UnitKind};
use crate::resources::Players;
use crate::{PlayerId, Sim};

/// One entry of a building's queue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Queued {
    Unit(UnitKindId),
    /// Advancing into this age (at the town center).
    Age(u8),
    Tech(TechId),
}

impl Queued {
    /// Ticks of work it takes.
    pub fn ticks(self, defs: &Defs) -> u32 {
        match self {
            Queued::Unit(k) => defs.unit(k).train_ticks,
            Queued::Age(a) => defs.ages[usize::from(a)].research_ticks,
            Queued::Tech(t) => defs.tech(t).research_ticks,
        }
    }

    /// Stable words for the state hash.
    pub(crate) fn word(self) -> u32 {
        match self {
            Queued::Unit(k) => u32::from(k.0),
            Queued::Age(a) => 0x100 | u32::from(a),
            Queued::Tech(t) => 0x200 | u32::from(t.0),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Progress {
    pub age: u8,
    pub techs: TechSet,
    pub civ: Option<CivId>,
}

/// Every player's [`Progress`], indexed by [`PlayerId`].
#[derive(Resource)]
pub(crate) struct Progresses(pub Vec<Progress>);

impl Progresses {
    pub fn of(&self, player: PlayerId) -> Progress {
        self.0.get(usize::from(player)).copied().unwrap_or_default()
    }
}

impl Sim {
    /// The age a player is in (0 = the first).
    pub fn age(&self, player: PlayerId) -> u8 {
        self.world.resource::<Progresses>().of(player).age
    }

    /// The techs a player has researched.
    pub fn techs(&self, player: PlayerId) -> TechSet {
        self.world.resource::<Progresses>().of(player).techs
    }

    pub fn civ(&self, player: PlayerId) -> Option<CivId> {
        self.world.resource::<Progresses>().of(player).civ
    }

    /// Gives `player` civilisation `civ`: its bonus (also on units already standing) and its
    /// extra starting resources. Called at setup (after [`Sim::setup_match`]) or through
    /// [`crate::Command::ChooseCiv`] during the match. Unknown civs and repeat calls are ignored.
    pub fn set_civ(&mut self, player: PlayerId, civ: CivId) {
        let defs = self.defs().clone();
        let Some(c) = defs.civ(civ) else { return };
        let mut progress = self.world.resource_mut::<Progresses>();
        let Some(p) = progress.0.get_mut(usize::from(player)).filter(|p| p.civ.is_none()) else {
            return;
        };
        p.civ = Some(civ);
        p.techs |= 1 << c.bonus.0;
        if let Some(stock) = self.world.resource_mut::<Players>().0.get_mut(usize::from(player)) {
            stock.add(saecula_data::Resource::Food, c.start.food);
            stock.add(saecula_data::Resource::Wood, c.start.wood);
        }
        let bonus = defs.tech(c.bonus);
        let mut units = self.world.query::<(&Owner, &UnitKind, &mut Health)>();
        for (owner, kind, mut health) in units.iter_mut(&mut self.world) {
            if owner.0 == player && bonus.units.contains(&kind.0) {
                health.max += bonus.hp;
                health.hp += bonus.hp;
            }
        }
    }
}

#[cfg(test)]
#[path = "../../../tests/crates/sim/src/progress.rs"]
mod tests;
