//! Resolving ages and techs.

use super::raw::{RawAge, RawCiv, RawTech};
use super::{Names, check, unique};
use crate::DataError;
use crate::progress::{AgeDef, CivDef, TechDef, TechId};
use crate::{BuildingKindId, Cost};

/// Ages: at least one; every age after the first costs research time.
pub(super) fn ages(raw: &[RawAge]) -> Result<Vec<AgeDef>, DataError> {
    check(!raw.is_empty() && raw.len() <= 255, "there must be 1 to 255 ages")?;
    unique("age", raw.iter().map(|a| &a.name))?;
    raw.iter()
        .enumerate()
        .map(|(i, a)| {
            check(
                i == 0 || a.research_ticks > 0,
                &format!("age {}: research_ticks must be positive", a.name),
            )?;
            Ok(AgeDef {
                name: a.name.clone(),
                cost: a.cost,
                research_ticks: a.research_ticks,
            })
        })
        .collect()
}

/// Techs: at most 64 (a bit each), referring to known ages, buildings and units.
pub(super) fn techs(raw: &[RawTech], ages: usize, names: &Names) -> Result<Vec<TechDef>, DataError> {
    check(raw.len() <= 64, "at most 64 techs")?;
    unique("tech", raw.iter().map(|t| &t.name))?;
    raw.iter()
        .map(|t| {
            let context = format!("tech {}", t.name);
            check(
                usize::from(t.age) < ages && t.research_ticks > 0 && t.hp >= 0 && t.damage >= 0,
                &format!("{context}: bad stats or unknown age"),
            )?;
            Ok(TechDef {
                name: t.name.clone(),
                age: t.age,
                at: names.building(&context, &t.at)?,
                cost: t.cost,
                research_ticks: t.research_ticks,
                units: (t.units.iter())
                    .map(|u| names.unit(&context, u))
                    .collect::<Result<_, _>>()?,
                hp: t.hp,
                damage: t.damage,
                carry: t.carry,
                civ_only: false,
            })
        })
        .collect()
}

/// Civs: each bonus becomes a civ-only tech appended to `techs` (so the usual tech bonus maths
/// applies), and unique units must exist.
pub(super) fn civs(
    raw: &[RawCiv],
    techs: &mut Vec<TechDef>,
    names: &Names,
    home: BuildingKindId,
) -> Result<Vec<CivDef>, DataError> {
    check(raw.len() <= 255, "at most 255 civs")?;
    unique("civ", raw.iter().map(|c| &c.name))?;
    let mut civs = Vec::new();
    for c in raw {
        let context = format!("civ {}", c.name);
        let b = &c.bonus;
        check(
            b.hp >= 0 && b.damage >= 0,
            &format!("{context}: bonuses must not be negative"),
        )?;
        techs.push(TechDef {
            name: format!("{}_bonus", c.name),
            age: 0,
            at: home,
            cost: Cost::default(),
            research_ticks: 1,
            units: (b.units.iter())
                .map(|u| names.unit(&context, u))
                .collect::<Result<_, _>>()?,
            hp: b.hp,
            damage: b.damage,
            carry: b.carry,
            civ_only: true,
        });
        civs.push(CivDef {
            name: c.name.clone(),
            description: c.description.clone(),
            start: c.start,
            bonus: TechId((techs.len() - 1) as u8),
            units: (c.units.iter())
                .map(|u| names.unit(&context, u))
                .collect::<Result<_, _>>()?,
        });
    }
    check(techs.len() <= 64, "at most 64 techs, civ bonuses included")?;
    Ok(civs)
}
