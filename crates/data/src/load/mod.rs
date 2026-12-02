//! JSON parsing (name-based) and resolution into [`Defs`] (index-based), with validation.

mod progress;
mod raw;

use crate::DataError;
use crate::defs::{Attack, BuildingDef, BuildingKindId, Defs, Gather, NodeDef, Start, UnitDef, UnitKindId};
use raw::RawDefs;

/// Name lookups into the raw lists, as ids.
struct Names<'a> {
    units: Vec<&'a str>,
    buildings: Vec<&'a str>,
}

impl Names<'_> {
    fn find(list: &[&str], kind: &'static str, context: &str, name: &str) -> Result<u8, DataError> {
        (list.iter().position(|n| *n == name).map(|i| i as u8)).ok_or_else(|| DataError::UnknownName {
            context: context.to_owned(),
            kind,
            name: name.to_owned(),
        })
    }

    fn unit(&self, context: &str, name: &str) -> Result<UnitKindId, DataError> {
        Self::find(&self.units, "unit", context, name).map(UnitKindId)
    }

    fn building(&self, context: &str, name: &str) -> Result<BuildingKindId, DataError> {
        Self::find(&self.buildings, "building", context, name).map(BuildingKindId)
    }
}

impl Defs {
    pub fn from_json(text: &str) -> Result<Self, DataError> {
        let raw: RawDefs = serde_json::from_str(text)?;
        check(
            raw.gather.ticks_per_unit > 0 && raw.gather.carry > 0 && raw.income_ticks > 0,
            "gather and income values must be positive",
        )?;
        check(
            raw.units.len() <= 255 && raw.buildings.len() <= 255 && raw.nodes.len() <= 255,
            "too many kinds",
        )?;
        unique("unit", raw.units.iter().map(|u| &u.name))?;
        unique("building", raw.buildings.iter().map(|b| &b.name))?;
        unique("node", raw.nodes.iter().map(|n| &n.name))?;
        let names = Names {
            units: raw.units.iter().map(|u| u.name.as_str()).collect(),
            buildings: raw.buildings.iter().map(|b| b.name.as_str()).collect(),
        };
        let ages = progress::ages(&raw.ages)?;
        let known_age = |age: u8| usize::from(age) < ages.len();

        let mut units = Vec::new();
        for u in &raw.units {
            check(
                u.hp > 0 && u.speed > 0 && u.sight >= 0 && u.train_ticks > 0 && known_age(u.age),
                &format!("unit {}: bad stats or unknown age", u.name),
            )?;
            if let Some(a) = &u.attack {
                check(
                    a.damage > 0 && a.range > 0 && a.cooldown > 0,
                    &format!("unit {}: bad attack", u.name),
                )?;
            }
            units.push(UnitDef {
                name: u.name.clone(),
                age: u.age,
                hp: u.hp,
                speed: u.speed,
                sight: u.sight,
                cost: u.cost,
                train_ticks: u.train_ticks,
                worker: u.worker,
                look: u.look.clone(),
                attack: u.attack.as_ref().map(|a| Attack {
                    damage: a.damage,
                    range: a.range,
                    cooldown: a.cooldown,
                }),
            });
        }

        let mut buildings = Vec::new();
        for b in &raw.buildings {
            let context = format!("building {}", b.name);
            check(
                (1..=8).contains(&b.size) && b.hp > 0 && b.build_ticks > 0 && known_age(b.age),
                &format!("{context}: bad stats or unknown age"),
            )?;
            buildings.push(BuildingDef {
                name: b.name.clone(),
                age: b.age,
                size: b.size,
                hp: b.hp,
                height: b.height,
                cost: b.cost,
                build_ticks: b.build_ticks,
                trains: (b.trains.iter())
                    .map(|t| names.unit(&context, t))
                    .collect::<Result<Vec<_>, _>>()?,
                drop_off: b.drop_off,
                income: b.income,
            });
        }

        let nodes = raw
            .nodes
            .iter()
            .map(|n| {
                check(n.amount > 0, &format!("node {}: amount must be positive", n.name))?;
                check(
                    (1..=4).contains(&n.size),
                    &format!("node {}: size must be 1 to 4", n.name),
                )?;
                Ok(NodeDef {
                    name: n.name.clone(),
                    resource: n.resource,
                    amount: n.amount,
                    max_workers: n.max_workers,
                    size: n.size,
                })
            })
            .collect::<Result<Vec<_>, DataError>>()?;

        let start = Start {
            resources: raw.start.resources,
            building: names.building("start", &raw.start.building)?,
            unit: names.unit("start", &raw.start.unit)?,
            units: raw.start.units,
        };
        let mut techs = progress::techs(&raw.techs, ages.len(), &names)?;
        let civs = progress::civs(&raw.civs, &mut techs, &names, start.building)?;
        let gather = Gather {
            ticks_per_unit: raw.gather.ticks_per_unit,
            carry: raw.gather.carry,
        };
        Ok(Defs {
            units,
            buildings,
            nodes,
            gather,
            income_ticks: raw.income_ticks,
            ages,
            techs,
            civs,
            start,
        })
    }
}

fn check(ok: bool, msg: &str) -> Result<(), DataError> {
    if ok {
        Ok(())
    } else {
        Err(DataError::Invalid(msg.to_owned()))
    }
}

fn unique<'a>(kind: &'static str, names: impl Iterator<Item = &'a String>) -> Result<(), DataError> {
    let mut seen: Vec<&String> = Vec::new();
    for n in names {
        if seen.contains(&n) {
            return Err(DataError::Duplicate { kind, name: n.clone() });
        }
        seen.push(n);
    }
    Ok(())
}

#[cfg(test)]
#[path = "../../../../tests/crates/data/src/load/mod.rs"]
mod tests;
