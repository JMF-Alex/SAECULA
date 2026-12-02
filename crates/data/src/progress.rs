//! Ages and techs: what a player unlocks over a match, and the stat bonuses techs give.

use crate::{BuildingKindId, Cost, Defs, UnitKindId};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
pub struct TechId(pub u8);

/// A bit per researched tech, indexed by [`TechId`].
pub type TechSet = u64;

/// Ages are numbered from 0 (the starting age). Advancing into age `n` costs `ages[n].cost` and
/// is researched at the start building (the town center).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AgeDef {
    pub name: String,
    pub cost: Cost,
    pub research_ticks: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TechDef {
    /// A civilisation's built-in bonus: granted at the start, never researched.
    pub civ_only: bool,
    pub name: String,
    /// The age it becomes available in.
    pub age: u8,
    /// Researched at this building kind.
    pub at: BuildingKindId,
    pub cost: Cost,
    pub research_ticks: u32,
    /// The unit kinds `hp` and `damage` apply to.
    pub units: Vec<UnitKindId>,
    pub hp: i32,
    pub damage: i32,
    /// Extra resources every worker carries.
    pub carry: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
pub struct CivId(pub u8);

/// A civilisation: extra starting resources, a bonus (a civ-only tech) and unique units.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CivDef {
    pub name: String,
    pub description: String,
    pub start: Cost,
    pub bonus: TechId,
    /// Units only this civ may train.
    pub units: Vec<UnitKindId>,
}

/// Stat bonuses a unit kind gets from the researched techs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Bonus {
    pub hp: i32,
    pub damage: i32,
}

pub fn has(techs: TechSet, tech: TechId) -> bool {
    techs & (1 << tech.0) != 0
}

impl Defs {
    pub fn tech(&self, id: TechId) -> &TechDef {
        &self.techs[usize::from(id.0)]
    }

    pub fn tech_ids(&self) -> impl Iterator<Item = TechId> {
        (0..self.techs.len()).map(|i| TechId(i as u8))
    }

    pub fn civ(&self, id: CivId) -> Option<&CivDef> {
        self.civs.get(usize::from(id.0))
    }

    pub fn civ_ids(&self) -> impl Iterator<Item = CivId> {
        (0..self.civs.len()).map(|i| CivId(i as u8))
    }

    pub fn civ_named(&self, name: &str) -> Option<CivId> {
        self.civs.iter().position(|c| c.name == name).map(|i| CivId(i as u8))
    }

    /// Unique units are trainable only by their civ; all others by everyone.
    pub fn civ_allows(&self, civ: Option<CivId>, unit: UnitKindId) -> bool {
        let unique = self.civs.iter().any(|c| c.units.contains(&unit));
        !unique || civ.and_then(|c| self.civ(c)).is_some_and(|c| c.units.contains(&unit))
    }

    pub fn tech_named(&self, name: &str) -> Option<TechId> {
        self.techs.iter().position(|t| t.name == name).map(|i| TechId(i as u8))
    }

    /// The last age.
    pub fn max_age(&self) -> u8 {
        (self.ages.len() - 1) as u8
    }

    pub fn bonus(&self, techs: TechSet, unit: UnitKindId) -> Bonus {
        let mut b = Bonus::default();
        for t in self.tech_ids().filter(|&t| has(techs, t)).map(|t| self.tech(t)) {
            if t.units.contains(&unit) {
                b.hp += t.hp;
                b.damage += t.damage;
            }
        }
        b
    }

    /// What one worker carries with these techs.
    pub fn carry(&self, techs: TechSet) -> u32 {
        let extra: u32 = (self.tech_ids().filter(|&t| has(techs, t)))
            .map(|t| self.tech(t).carry)
            .sum();
        self.gather.carry + extra
    }
}

#[cfg(test)]
#[path = "../../../tests/crates/data/src/progress.rs"]
mod tests;
