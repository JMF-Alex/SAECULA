//! Soldiers: keep military buildings busy with the newest units the age allows (a mix of
//! them), without spending the savings for the next age; attack in waves.

use saecula_sim::{Activity, Command};

use crate::progress::reserve;
use crate::world::World;
use crate::{WAVE, WAVE_PER_AGE};

pub(crate) fn plan(w: &World, attacks: bool, orders: &mut Vec<Command>) {
    train(w, orders);
    if attacks {
        attack(w, orders);
    }
}

fn train(w: &World, orders: &mut Vec<Command>) {
    let mut stock = w.stock;
    let keep = reserve(w);
    for b in w.buildings.iter().filter(|b| b.complete() && b.queue.len() < 2) {
        let unlocked: Vec<_> = (w.defs.building(b.kind).trains.iter().copied())
            .filter(|&k| !w.defs.unit(k).worker && w.defs.unit(k).age <= w.age && w.defs.civ_allows(w.civ, k))
            .collect();
        // The newest tier; within it, whichever kind we have fewest of.
        let tier = unlocked.iter().map(|&k| w.defs.unit(k).age).max();
        let pick = (unlocked.into_iter())
            .filter(|&k| Some(w.defs.unit(k).age) == tier)
            .min_by_key(|&k| (w.soldiers.iter().filter(|u| u.kind == k).count(), k));
        let mut after = stock;
        if let Some(kind) = pick
            && after.pay(&w.defs.unit(kind).cost)
            && after.covers(&keep)
        {
            stock = after;
            orders.push(Command::Train {
                building: b.id,
                unit: kind,
            });
        }
    }
}

/// Once enough soldiers stand idle, send them at the enemy building nearest home.
fn attack(w: &World, orders: &mut Vec<Command>) {
    let idle: Vec<_> = w
        .soldiers
        .iter()
        .filter(|u| u.activity == Activity::Idle)
        .map(|u| u.id)
        .collect();
    if idle.len() < WAVE + WAVE_PER_AGE * usize::from(w.age) {
        return;
    }
    let target = w
        .enemy_buildings
        .iter()
        .min_by_key(|b| (World::dist2(b.origin, w.home), b.id));
    if let Some(t) = target {
        orders.push(Command::Target {
            units: idle,
            target: t.id,
        });
    }
}
