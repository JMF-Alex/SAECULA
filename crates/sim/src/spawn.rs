//! Object bundles, spawning, and destination spreading.

use bevy_ecs::prelude::{Bundle, Commands};
use saecula_data::{BuildingKindId, Defs, NodeKindId, TechSet, UnitKindId};
use saecula_math::{TilePos, WorldPos};

use crate::components::{
    Building, Carry, Cooldown, Health, Movement, Node, Owner, Position, Production, Task, UnitKind,
};
use crate::geometry::tile_center;
use crate::resources::{GameDefs, Map, NextId, ObjectIndex};
use crate::{ObjectId, PlayerId, SPREAD_RADIUS, Sim};

/// A unit with the hp bonus of its owner's `techs`.
pub(crate) fn unit_bundle(
    defs: &Defs,
    map: &Map,
    owner: PlayerId,
    kind: UnitKindId,
    tile: TilePos,
    techs: TechSet,
) -> impl Bundle {
    let hp = defs.unit(kind).hp + defs.bonus(techs, kind).hp;
    let c = tile_center(tile);
    let pos = WorldPos::new(c.x, c.y, map.tiles.height_fixed(c.x, c.y));
    (
        Owner(owner),
        UnitKind(kind),
        Position(pos),
        Movement::default(),
        Health { hp, max: hp },
        Task::Idle,
        Carry::default(),
        Cooldown(0),
    )
}

/// A building; `complete` ones start at full health, foundations at 1 hp.
pub(crate) fn building_bundle(
    defs: &Defs,
    owner: PlayerId,
    kind: BuildingKindId,
    origin: TilePos,
    complete: bool,
) -> impl Bundle {
    let def = defs.building(kind);
    let building = Building {
        kind,
        origin,
        size: def.size,
        built: if complete { def.build_ticks } else { 0 },
        build_ticks: def.build_ticks,
    };
    let hp = if complete { def.hp } else { 1 };
    (
        Owner(owner),
        building,
        Health { hp, max: def.hp },
        Production::default(),
    )
}

pub(crate) fn node_bundle(defs: &Defs, kind: NodeKindId, tile: TilePos) -> impl Bundle {
    let def = defs.node(kind);
    Node {
        kind,
        resource: def.resource,
        tile,
        size: def.size,
        remaining: def.amount,
    }
}

/// Spawns from inside a system (deferred). The id is reserved and indexed immediately.
pub(crate) fn spawn_deferred(
    commands: &mut Commands,
    next: &mut NextId,
    index: &mut ObjectIndex,
    bundle: impl Bundle,
) -> ObjectId {
    let id = next.take();
    index.0.insert(id, commands.spawn((id, bundle)).id());
    id
}

impl Sim {
    pub(crate) fn spawn(&mut self, bundle: impl Bundle) -> ObjectId {
        let id = self.world.resource_mut::<NextId>().take();
        let entity = self.world.spawn((id, bundle)).id();
        self.world.resource_mut::<ObjectIndex>().0.insert(id, entity);
        id
    }

    /// Spawns a start-kind unit (a worker) at the centre of `tile`. For tests and setup.
    pub fn spawn_unit(&mut self, owner: PlayerId, tile: TilePos) -> ObjectId {
        let defs = self.world.resource::<GameDefs>().0.clone();
        let techs = self.techs(owner);
        let bundle = unit_bundle(&defs, self.world.resource::<Map>(), owner, defs.start.unit, tile, techs);
        self.spawn(bundle)
    }

    /// Two players, `per_player` units each, packed around opposite quarters of the map. A
    /// movement stress setup; real matches use [`Sim::setup_match`].
    pub fn spawn_start_units(&mut self, per_player: u32) {
        let (w, h) = (self.map().width() as i32, self.map().height() as i32);
        for (player, anchor) in [(0, TilePos::new(w / 4, h / 4)), (1, TilePos::new(w * 3 / 4, h * 3 / 4))] {
            let map = self.world.resource::<Map>();
            // Keep a player's army in one connected region so every unit can be ordered anywhere it can reach.
            let home = spread(map, anchor, 1, SPREAD_RADIUS * 2, None)
                .first()
                .and_then(|&t| map.region(t));
            let tiles = spread(map, anchor, per_player as usize, SPREAD_RADIUS * 2, home);
            for tile in tiles {
                self.spawn_unit(player, tile);
            }
        }
    }
}

/// Up to `count` walkable tiles around `center` (only in `region` when given), nearest square
/// rings first, in a fixed order.
pub(crate) fn spread(map: &Map, center: TilePos, count: usize, max_radius: i32, region: Option<u32>) -> Vec<TilePos> {
    let mut out = Vec::with_capacity(count);
    for r in 0..=max_radius {
        for dy in -r..=r {
            for dx in -r..=r {
                if out.len() == count {
                    return out;
                }
                let t = TilePos::new(center.x + dx, center.y + dy);
                if dx.abs().max(dy.abs()) == r
                    && map.walkable(t)
                    && region.is_none_or(|want| map.region(t) == Some(want))
                {
                    out.push(t);
                }
            }
        }
    }
    out
}

#[cfg(test)]
#[path = "../../../tests/crates/sim/src/spawn.rs"]
mod tests;
