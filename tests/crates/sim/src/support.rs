//! Shared fixtures for the sim tests.

use std::sync::Arc;

use saecula_math::TilePos;
use saecula_world::TileMap;

use crate::resources::{GameDefs, Map};
use crate::spawn::{building_bundle, unit_bundle};
use crate::{BuildingView, Command, ObjectId, PlayerId, Sim};

pub const SIZE: u32 = 64;
pub const SEED: u32 = 7;

/// A 64×64 sim with `per_player` workers for players 0 and 1, and nothing else.
pub fn sim(per_player: u32) -> Sim {
    let mut s = Sim::new(Arc::new(TileMap::generate(SIZE, SIZE, SEED)));
    s.spawn_start_units(per_player);
    s
}

/// A 64×64 standard match (town centers, workers, resources).
pub fn match_sim() -> Sim {
    let mut s = Sim::new(Arc::new(TileMap::generate(SIZE, SIZE, SEED)));
    s.setup_match(SEED, 2);
    s
}

pub fn ids(s: &mut Sim, owner: PlayerId) -> Vec<ObjectId> {
    s.units()
        .into_iter()
        .filter(|u| u.owner == owner)
        .map(|u| u.id)
        .collect()
}

pub fn town_center(s: &mut Sim, owner: PlayerId) -> BuildingView {
    s.buildings()
        .into_iter()
        .find(|b| b.owner == owner)
        .expect("player has a town center")
}

/// Spawns a unit of the named kind on `tile`.
pub fn spawn(s: &mut Sim, owner: PlayerId, kind: &str, tile: TilePos) -> ObjectId {
    let defs = s.world.resource::<GameDefs>().0.clone();
    let kind = defs.unit_named(kind).expect("known unit kind");
    let techs = s.techs(owner);
    let bundle = unit_bundle(&defs, s.world.resource::<Map>(), owner, kind, tile, techs);
    s.spawn(bundle)
}

/// Sets a player's stockpile.
pub fn give(s: &mut Sim, player: PlayerId, food: u32, wood: u32) {
    s.world.resource_mut::<crate::resources::Players>().0[usize::from(player)] = saecula_data::Cost {
        food,
        wood,
        ..Default::default()
    };
}

/// Spawns a complete building of the named kind with its top corner at `origin`.
pub fn build(s: &mut Sim, owner: PlayerId, kind: &str, origin: TilePos) -> ObjectId {
    let defs = s.world.resource::<GameDefs>().0.clone();
    let kind = defs.building_named(kind).expect("known building kind");
    s.spawn(building_bundle(&defs, owner, kind, origin, true))
}

pub fn run(s: &mut Sim, ticks: u32) {
    for _ in 0..ticks {
        s.tick();
    }
}

/// The nearest node of `resource_name`'s kind to `owner`'s town center.
pub fn nearest_node(s: &mut Sim, owner: PlayerId, node: &str) -> ObjectId {
    let kind = s.defs().node_named(node).expect("known node");
    let tc = town_center(s, owner).origin;
    s.nodes()
        .into_iter()
        .filter(|n| n.kind == kind)
        .min_by_key(|n| (n.tile.x - tc.x).pow(2) + (n.tile.y - tc.y).pow(2))
        .expect("node exists")
        .id
}

/// A fixed scenario: both players cross the map, a few units are re-ordered and stopped mid-way.
pub fn scripted(s: &mut Sim, ticks: u64) {
    let (a, b) = (ids(s, 0), ids(s, 1));
    for t in 0..ticks {
        match t {
            0 => s.submit(
                0,
                Command::Move {
                    units: a.clone(),
                    target: TilePos::new(48, 48),
                },
            ),
            3 => s.submit(
                1,
                Command::Move {
                    units: b.clone(),
                    target: TilePos::new(10, 10),
                },
            ),
            40 => s.submit(
                0,
                Command::Move {
                    units: a[..5].to_vec(),
                    target: TilePos::new(5, 50),
                },
            ),
            60 => s.submit(1, Command::Stop { units: b[..3].to_vec() }),
            _ => {}
        }
        s.tick();
    }
}

/// A fixed match scenario touching every system: gathering, training, building and attacking.
pub fn scripted_match(s: &mut Sim, ticks: u64) {
    let (a, b) = (ids(s, 0), ids(s, 1));
    let (berries, trees) = (nearest_node(s, 0, "berries"), nearest_node(s, 1, "tree"));
    let (tc0, tc1) = (town_center(s, 0), town_center(s, 1));
    let worker = s.defs().unit_named("worker").expect("worker");
    let barracks = s.defs().building_named("barracks").expect("barracks");
    let site = (0..20)
        .map(|d| TilePos::new(tc1.origin.x - 4 - d, tc1.origin.y))
        .find(|&t| s.can_place(barracks, t))
        .expect("room for barracks");
    for t in 0..ticks {
        match t {
            0 => s.submit(
                0,
                Command::Target {
                    units: a.clone(),
                    target: berries,
                },
            ),
            1 => s.submit(
                1,
                Command::Target {
                    units: b[1..].to_vec(),
                    target: trees,
                },
            ),
            2 => s.submit(
                0,
                Command::Train {
                    building: tc0.id,
                    unit: worker,
                },
            ),
            5 => s.submit(
                1,
                Command::Place {
                    units: b[..1].to_vec(),
                    building: barracks,
                    origin: site,
                },
            ),
            300 => s.submit(
                0,
                Command::Target {
                    units: a[..2].to_vec(),
                    target: tc1.id,
                },
            ),
            _ => {}
        }
        s.tick();
    }
}
