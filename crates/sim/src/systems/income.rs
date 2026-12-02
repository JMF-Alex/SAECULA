//! Buildings with income (farms, lumber camps) pay their owner every `income_ticks`.

use bevy_ecs::prelude::{Query, Res, ResMut};
use saecula_data::Resource;

use crate::components::{Building, Owner};
use crate::resources::{GameDefs, Players, Tick};

pub(crate) fn pay(
    tick: Res<Tick>,
    defs: Res<GameDefs>,
    mut players: ResMut<Players>,
    buildings: Query<(&Owner, &Building)>,
) {
    if tick.0 == 0 || !tick.0.is_multiple_of(u64::from(defs.0.income_ticks)) {
        return;
    }
    // Order-free: adding to stockpiles commutes.
    for (owner, b) in &buildings {
        let income = defs.0.building(b.kind).income;
        if let (true, Some(stock)) = (b.complete(), players.0.get_mut(usize::from(owner.0))) {
            stock.add(Resource::Food, income.food);
            stock.add(Resource::Wood, income.wood);
        }
    }
}

#[cfg(test)]
#[path = "../../../../tests/crates/sim/src/systems/income.rs"]
mod tests;
