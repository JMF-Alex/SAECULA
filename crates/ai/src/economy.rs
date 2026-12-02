//! Workers: train them, keep them gathering (food and wood balanced), and put up the next
//! building the base wants (barracks, farms, lumber camps, stable, workshop) as ages unlock them.

use saecula_data::Cost;
use saecula_data::Resource;
use saecula_math::TilePos;
use saecula_sim::{Activity, Command, Sim};

use crate::WORKERS;
use crate::progress::reserve;
use crate::world::World;

pub(crate) fn plan(w: &World, sim: &Sim, orders: &mut Vec<Command>) {
    train_workers(w, orders);
    build_next(w, sim, orders);
    gather(w, sim, orders);
}

fn train_workers(w: &World, orders: &mut Vec<Command>) {
    let Some(tc) = w.town_center() else { return };
    let Some(&worker) = w.defs.building(tc.kind).trains.first() else {
        return;
    };
    if w.workers.len() + tc.queue.len() < WORKERS && tc.queue.is_empty() && w.stock.covers(&w.defs.unit(worker).cost) {
        orders.push(Command::Train {
            building: tc.id,
            unit: worker,
        });
    }
}

/// How many of each building the base wants in its current age, most important first.
fn wishlist(age: u8) -> [(&'static str, usize); 5] {
    let age = usize::from(age);
    [
        ("barracks", 1),
        ("farm", (2 + age / 3).min(6)),
        ("lumber_camp", 1 + age / 3),
        ("stable", 1),
        ("workshop", 1),
    ]
}

/// One construction at a time: finish a site if there is one, else place the first wanted
/// building that is unlocked and affordable.
fn build_next(w: &World, sim: &Sim, orders: &mut Vec<Command>) {
    let Some(builder) = w
        .workers
        .iter()
        .find(|u| u.activity != Activity::Building)
        .map(|u| u.id)
    else {
        return;
    };
    if let Some(site) = w.buildings.iter().find(|b| !b.complete()) {
        if w.workers.iter().all(|u| u.activity != Activity::Building) {
            orders.push(Command::Target {
                units: vec![builder],
                target: site.id,
            });
        }
        return;
    }
    if w.workers.len() < 6 {
        return;
    }
    for (name, want) in wishlist(w.age) {
        let Some(kind) = w.defs.building_named(name) else {
            continue;
        };
        let def = w.defs.building(kind);
        if def.age > w.age || w.buildings.iter().filter(|b| b.kind == kind).count() >= want {
            continue;
        }
        // Income buildings pay for the next age, so they may dip into the savings for it.
        let keep = if def.income == Cost::default() {
            reserve(w)
        } else {
            Cost::default()
        };
        let mut after = w.stock;
        if !(after.pay(&def.cost) && after.covers(&keep)) {
            return; // wait for this one rather than skipping to a cheaper one
        }
        if let Some(origin) = spot(w, sim, kind, def.size) {
            orders.push(Command::Place {
                units: vec![builder],
                building: kind,
                origin,
            });
        }
        return;
    }
}

/// The free spot nearest home, 5 to 12 tiles out, keeping a 1-tile walkway around it.
fn spot(w: &World, sim: &Sim, kind: saecula_data::BuildingKindId, size: i32) -> Option<TilePos> {
    let mut best: Option<(i32, TilePos)> = None;
    for dy in -12..=12 {
        for dx in -12..=12 {
            let t = TilePos::new(w.home.x + dx, w.home.y + dy);
            let ring = dx.abs().max(dy.abs());
            if (5..=12).contains(&ring)
                && sim.can_place(kind, t)
                && sim.area_free(TilePos::new(t.x - 1, t.y - 1), size + 2)
                && sim.reachable(w.home_ground, t)
                && best.is_none_or(|(d, _)| World::dist2(t, w.home) < d)
            {
                best = Some((World::dist2(t, w.home), t));
            }
        }
    }
    best.map(|(_, t)| t)
}

/// Idle workers go to the resource fewer workers are on, at the node nearest home. When farms
/// have piled up food, wood gets everyone idle plus a couple of food gatherers each time.
fn gather(w: &World, sim: &Sim, orders: &mut Vec<Command>) {
    let on = |r| {
        w.workers
            .iter()
            .filter(|u| u.activity == Activity::Gathering(r))
            .count()
    };
    let wood_short = w.stock.food > 2 * w.stock.wood + 300;
    let (mut food, mut wood) = (on(Resource::Food), on(Resource::Wood));
    let mut groups: [Vec<_>; 2] = [Vec::new(), Vec::new()];
    let moved = (w.workers.iter())
        .filter(|u| wood_short && u.activity == Activity::Gathering(Resource::Food))
        .take(2);
    for u in w.workers.iter().filter(|u| u.activity == Activity::Idle).chain(moved) {
        if food <= wood && !wood_short {
            groups[0].push(u.id);
            food += 1;
        } else {
            groups[1].push(u.id);
            wood += 1;
        }
    }
    for (units, resource) in groups.into_iter().zip([Resource::Food, Resource::Wood]) {
        let node = w
            .nodes
            .iter()
            .filter(|n| n.resource == resource && sim.reachable(w.home_ground, n.tile))
            .min_by_key(|n| (World::dist2(n.tile, w.home), n.id));
        if let (false, Some(n)) = (units.is_empty(), node) {
            orders.push(Command::Target { units, target: n.id });
        }
    }
}
