//! Train, advance and research orders: checked, paid for, and queued at a building.

use bevy_ecs::prelude::Query;
use saecula_data::{Defs, has};

use crate::components::{Building, Owner, Production};
use crate::progress::{Progresses, Queued};
use crate::resources::{ObjectIndex, Players};
use crate::{MAX_QUEUE, ObjectId, PlayerId};

pub(super) type Producers<'w, 's> = Query<'w, 's, (&'static Owner, &'static Building, &'static mut Production)>;

pub(super) fn enqueue(
    defs: &Defs,
    index: &ObjectIndex,
    players: &mut Players,
    progress: &Progresses,
    producers: &mut Producers,
    player: PlayerId,
    building: ObjectId,
    item: Queued,
) {
    let Some(&e) = index.0.get(&building) else { return };
    let Ok((owner, b, prod)) = producers.get(e) else { return };
    if owner.0 != player || !b.complete() || prod.queue.len() >= MAX_QUEUE {
        return;
    }
    let me = progress.of(player);
    // Ages and techs are researched once: not again while queued anywhere.
    let queued_anywhere = producers
        .iter()
        .any(|(o, _, p)| o.0 == player && p.queue.contains(&item));
    let cost = match item {
        Queued::Unit(k)
            if defs.building(b.kind).trains.contains(&k)
                && me.age >= defs.unit(k).age
                && defs.civ_allows(me.civ, k) =>
        {
            defs.unit(k).cost
        }
        Queued::Age(a)
            if b.kind == defs.start.building && a == me.age + 1 && a <= defs.max_age() && !queued_anywhere =>
        {
            defs.ages[usize::from(a)].cost
        }
        Queued::Tech(t)
            if usize::from(t.0) < defs.techs.len()
                && !defs.tech(t).civ_only
                && defs.tech(t).at == b.kind
                && me.age >= defs.tech(t).age
                && !has(me.techs, t)
                && !queued_anywhere =>
        {
            defs.tech(t).cost
        }
        _ => return,
    };
    let paid = (players.0.get_mut(usize::from(player))).is_some_and(|stock| stock.pay(&cost));
    if paid && let Ok((_, _, mut prod)) = producers.get_mut(e) {
        prod.queue.push(item);
    }
}

#[cfg(test)]
#[path = "../../../../tests/crates/sim/src/systems/enqueue.rs"]
mod tests;
