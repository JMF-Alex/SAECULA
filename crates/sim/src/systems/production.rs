//! Completed buildings work on the front of their queue: a trained unit appears next to the
//! building; a finished age or tech takes effect for the owner at once.

use bevy_ecs::prelude::{Commands, Entity, Query, Res, ResMut};
use saecula_data::{Defs, TechId};
use saecula_math::TilePos;

use std::collections::BTreeSet;

use crate::components::{Building, Health, Owner, Position, Production, UnitKind};
use crate::progress::{Progresses, Queued};
use crate::resources::{GameDefs, Map, NextId, ObjectIndex};
use crate::spawn::{spawn_deferred, spread, unit_bundle};
use crate::{ObjectId, PlayerId};

pub(crate) fn train(
    mut commands: Commands,
    defs: Res<GameDefs>,
    map: Res<Map>,
    mut index: ResMut<ObjectIndex>,
    mut next: ResMut<NextId>,
    mut progress: ResMut<Progresses>,
    mut buildings: Query<(Entity, &ObjectId, &Owner, &Building, &mut Production)>,
    mut units: Query<(&Owner, &UnitKind, &mut Health)>,
    positions: Query<&Position, bevy_ecs::prelude::With<UnitKind>>,
) {
    // Tiles with a unit on them: new units take a free one instead of stacking on one spot.
    let mut taken: BTreeSet<TilePos> = positions.iter().map(|p| p.0.tile()).collect();
    // Id order: new units take ids in sequence.
    let mut order: Vec<(ObjectId, Entity)> = buildings.iter().map(|(e, id, ..)| (*id, e)).collect();
    order.sort_unstable_by_key(|&(id, _)| id);
    for (_, e) in order {
        let Ok((_, _, owner, b, mut prod)) = buildings.get_mut(e) else {
            continue;
        };
        let Some(&item) = prod.queue.first() else { continue };
        if !b.complete() {
            continue;
        }
        prod.progress += 1;
        if prod.progress < item.ticks(&defs.0) {
            continue;
        }
        let player = owner.0;
        let Some(me) = progress.0.get_mut(usize::from(player)) else {
            continue;
        };
        match item {
            Queued::Unit(kind) => {
                // The corner facing the camera, so new units are not hidden behind the building.
                let front = TilePos::new(b.origin.x + b.size, b.origin.y + b.size);
                // All taken nearby: stand on the nearest walkable tile anyway; boxed in: hold the
                // finished unit until a tile frees up.
                let r = b.size + 3;
                let near = spread(
                    &map,
                    front,
                    ((2 * r + 1) * (2 * r + 1)) as usize,
                    r,
                    map.region_near(b.origin),
                );
                let Some(&tile) = near.iter().find(|t| !taken.contains(t)).or(near.first()) else {
                    continue;
                };
                taken.insert(tile);
                let bundle = unit_bundle(&defs.0, &map, player, kind, tile, me.techs);
                spawn_deferred(&mut commands, &mut next, &mut index, bundle);
            }
            Queued::Age(age) => me.age = age,
            Queued::Tech(tech) => {
                me.techs |= 1 << tech.0;
                toughen(&defs.0, player, tech, &mut units);
            }
        }
        prod.queue.remove(0);
        prod.progress = 0;
    }
}

/// An hp tech raises the health of the owner's existing units too.
fn toughen(defs: &Defs, player: PlayerId, tech: TechId, units: &mut Query<(&Owner, &UnitKind, &mut Health)>) {
    let t = defs.tech(tech);
    if t.hp == 0 {
        return;
    }
    for (owner, kind, mut health) in units.iter_mut() {
        if owner.0 == player && t.units.contains(&kind.0) {
            health.max += t.hp;
            health.hp += t.hp;
        }
    }
}

#[cfg(test)]
#[path = "../../../../tests/crates/sim/src/systems/production.rs"]
mod tests;
