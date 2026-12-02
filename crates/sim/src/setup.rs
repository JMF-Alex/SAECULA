//! Standard match setup: a town center, workers, two berry bushes, a wood and stone, gold and
//! iron deposits per player (`minerals.rs`), plus forests and a rare wild node scattered over
//! the rest of the map.

use saecula_math::TilePos;

use crate::resources::{GameDefs, Map, Players};
use crate::spawn::{building_bundle, node_bundle, spread};
use crate::{MAX_PLAYERS, PlayerId, Sim};

/// Start spots in eighths of the map, ordered so any first `n` are spread out (the first two
/// face each other across the diagonal).
const ANCHORS: [(i32, i32); MAX_PLAYERS] = [(2, 2), (6, 6), (6, 2), (2, 6), (4, 1), (4, 7), (1, 4), (7, 4)];

/// Integer hash for placement decisions (no RNG state to keep in sync).
pub(crate) fn mix(mut x: u32) -> u32 {
    x = (x ^ (x >> 16)).wrapping_mul(0x7feb_352d);
    x = (x ^ (x >> 15)).wrapping_mul(0x846c_a68b);
    x ^ (x >> 16)
}

/// Trees only on even-x, even-y tiles (thinned by hash): every forest has walkways, so it can
/// never wall a base in and every tree can be reached.
fn grove(seed: u32, t: TilePos) -> bool {
    t.x.rem_euclid(2) == 0
        && t.y.rem_euclid(2) == 0
        && !mix(seed ^ (t.x as u32 * 7919 + t.y as u32 * 31)).is_multiple_of(4)
}

impl Sim {
    /// Sets up a match for `players` players (2 to [`MAX_PLAYERS`]). `seed` varies the forest
    /// layout (the terrain comes from the map).
    pub fn setup_match(&mut self, seed: u32, players: u8) {
        let bases = self.place_bases(seed, players);
        self.place_wild(seed, &bases);
        let defs = self.world.resource::<GameDefs>().0.clone();
        let (w, h) = (self.map().width() as i32, self.map().height() as i32);
        let tree = defs.node_named("tree").expect("defs have trees");
        for i in 0..(w * h / 450) as u32 {
            let r = mix(seed.wrapping_add(i).wrapping_mul(0x9e37_79b9));
            let at = TilePos::new((r % w as u32) as i32, ((r >> 16) % h as u32) as i32);
            if bases.iter().any(|b| (b.x - at.x).abs().max((b.y - at.y).abs()) <= 14) {
                continue;
            }
            self.place_cluster(tree, at, 18, 5, None, |t| grove(seed, t));
        }
        self.finish_setup();
    }

    /// Sets up a match on a custom map: bases as on generated maps, then the map's hand-placed
    /// resources (those on blocked or taken tiles, or of unknown kinds, are skipped).
    pub fn setup_custom(&mut self, seed: u32, players: u8, nodes: &[(TilePos, String)]) {
        self.place_bases(seed, players);
        let defs = self.world.resource::<GameDefs>().0.clone();
        for (t, name) in nodes {
            let map = self.world.resource::<Map>();
            if let Some(kind) = defs.node_named(name).filter(|&k| map.can_place(*t, defs.node(k).size)) {
                self.spawn(node_bundle(&defs, kind, *t));
                self.world
                    .resource_mut::<Map>()
                    .set_occupied(*t, defs.node(kind).size, true);
            }
        }
        self.finish_setup();
    }

    fn finish_setup(&mut self) {
        let start = self.world.resource::<GameDefs>().0.start;
        self.world.resource_mut::<Map>().relabel();
        self.world.resource_mut::<Players>().0 = vec![start.resources; MAX_PLAYERS];
    }

    /// Every player's town center, workers and home resources; returns the base centers.
    fn place_bases(&mut self, seed: u32, players: u8) -> Vec<TilePos> {
        let defs = self.world.resource::<GameDefs>().0.clone();
        let (w, h) = (self.map().width() as i32, self.map().height() as i32);
        let start = defs.start;
        let tc_size = defs.building(start.building).size;
        let berries = defs.node_named("berries").expect("defs have berries");
        let tree = defs.node_named("tree").expect("defs have trees");
        let mut bases = Vec::new();

        let players = usize::from(players).clamp(1, MAX_PLAYERS);
        for (player, &(ax, ay)) in ANCHORS.iter().enumerate().take(players) {
            let (player, anchor) = (player as PlayerId, TilePos::new(w * ax / 8, h * ay / 8));
            let map = self.world.resource::<Map>();
            // Both bases in the largest region, so they can reach each other and the match can end;
            // with a free ring around the town center so it is not jammed against rocks.
            let main = map.largest_region();
            let fits = |t: TilePos| map.can_place(TilePos::new(t.x - 1, t.y - 1), tc_size + 2);
            let Some(origin) = spread(map, anchor, (w * h) as usize, w.max(h), main)
                .into_iter()
                .find(|&t| fits(t))
            else {
                continue; // no room: this player starts with nothing (only on degenerate maps)
            };
            self.spawn(building_bundle(&defs, player, start.building, origin, true));
            self.world.resource_mut::<Map>().set_occupied(origin, tc_size, true);
            let center = TilePos::new(origin.x + tc_size / 2, origin.y + tc_size / 2);
            // Units appear at the corner facing the camera, not hidden behind the building.
            let front = TilePos::new(origin.x + tc_size, origin.y + tc_size);
            bases.push(center);
            let region = self.world.resource::<Map>().region(origin);

            for tile in spread(self.world.resource::<Map>(), front, start.units as usize, 6, region) {
                self.spawn_unit(player, tile);
            }
            // Two berry bushes on one side of the town center, wood on the other, both in the home region.
            let ring = |r: i32, map: &Map| {
                spread(map, center, 400, r, region)
                    .into_iter()
                    .filter(move |t| (t.x - center.x).abs().max((t.y - center.y).abs()) == r)
            };
            let food_at = ring(5, self.world.resource::<Map>()).next();
            if let Some(at) = food_at {
                for _ in 0..2 {
                    self.place_bush(berries, at, region);
                }
            }
            let wood_at = ring(8, self.world.resource::<Map>())
                .max_by_key(|t| food_at.map_or(0, |f| (t.x - f.x).pow(2) + (t.y - f.y).pow(2)));
            if let Some(at) = wood_at {
                self.place_cluster(tree, at, 16, 5, region, |t| grove(seed, t));
            }
            self.place_minerals(center, region, food_at.into_iter().chain(wood_at).collect());
        }
        bases
    }

    /// One node of `kind` (any size) as near `at` as it fits with a free tile all around, so
    /// workers can stand on every side.
    pub(crate) fn place_bush(&mut self, kind: saecula_data::NodeKindId, at: TilePos, region: Option<u32>) {
        let defs = self.world.resource::<GameDefs>().0.clone();
        let size = defs.node(kind).size;
        let map = self.world.resource::<Map>();
        let spot = spread(map, at, 15 * 15, 7, region)
            .into_iter()
            .find(|&t| map.can_place(TilePos::new(t.x - 1, t.y - 1), size + 2));
        if let Some(t) = spot {
            self.spawn(node_bundle(&defs, kind, t));
            self.world.resource_mut::<Map>().set_occupied(t, size, true);
        }
    }

    /// Up to `count` nodes of `kind` on free tiles near `at` that pass `keep` (gaps let workers in).
    fn place_cluster(
        &mut self,
        kind: saecula_data::NodeKindId,
        at: TilePos,
        count: usize,
        radius: i32,
        region: Option<u32>,
        keep: impl Fn(TilePos) -> bool,
    ) {
        let defs = self.world.resource::<GameDefs>().0.clone();
        let tiles: Vec<TilePos> = spread(
            self.world.resource::<Map>(),
            at,
            ((2 * radius + 1) * (2 * radius + 1)) as usize,
            radius,
            region,
        )
        .into_iter()
        .filter(|&t| keep(t))
        .take(count)
        .collect();
        for t in tiles {
            self.spawn(node_bundle(&defs, kind, t));
            self.world.resource_mut::<Map>().set_occupied(t, 1, true);
        }
    }
}

#[cfg(test)]
#[path = "../../../tests/crates/sim/src/setup.rs"]
mod tests;
