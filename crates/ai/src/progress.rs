//! Ages and techs: advance once the base can afford it, research whatever is unlocked, and keep
//! a reserve so soldiers do not eat the savings for the next age.

use saecula_data::{Cost, has};
use saecula_sim::{Command, Queued};

use crate::world::World;

/// Soldiers kept for defence before the AI starts saving for the next age.
const GUARD: usize = 4;
/// Workers needed before the AI advances.
const ADVANCE_WORKERS: usize = 10;

/// What military spending must leave untouched: the next age's price, once the base is ready.
pub(crate) fn reserve(w: &World) -> Cost {
    let ready = w.soldiers.len() >= GUARD && w.workers.len() >= ADVANCE_WORKERS;
    match w.defs.ages.get(usize::from(w.age) + 1) {
        Some(next) if ready && !researching_age(w) => next.cost,
        _ => Cost::default(),
    }
}

fn researching_age(w: &World) -> bool {
    (w.buildings.iter()).any(|b| b.queue.iter().any(|q| matches!(q, Queued::Age(_))))
}

pub(crate) fn plan(w: &World, orders: &mut Vec<Command>) {
    let mut stock = w.stock;
    let next = w.defs.ages.get(usize::from(w.age) + 1);
    if let (Some(next), Some(tc)) = (next, w.town_center())
        && w.workers.len() >= ADVANCE_WORKERS
        && !researching_age(w)
        && stock.pay(&next.cost)
    {
        orders.push(Command::Advance { building: tc.id });
    }
    // Techs only from what is left over the reserve, one per building at a time.
    let reserve = reserve(w);
    for tech in w.defs.tech_ids() {
        let def = w.defs.tech(tech);
        let queued = (w.buildings.iter()).any(|b| b.queue.contains(&Queued::Tech(tech)));
        if def.civ_only || has(w.techs, tech) || queued || def.age > w.age {
            continue;
        }
        let at = (w.buildings.iter()).find(|b| b.kind == def.at && b.complete() && b.queue.len() < 2);
        let mut after = stock;
        if let Some(b) = at
            && after.pay(&def.cost)
            && after.covers(&reserve)
        {
            stock = after;
            orders.push(Command::Research { building: b.id, tech });
        }
    }
}
