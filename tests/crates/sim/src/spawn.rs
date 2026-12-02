use std::sync::Arc;

use saecula_world::TileMap;

use super::*;
use crate::test_support::{SEED, SIZE, sim};

fn map() -> Map {
    Map::new(Arc::new(TileMap::generate(SIZE, SIZE, SEED)))
}

#[test]
fn spread_gives_distinct_walkable_tiles_nearest_first() {
    let m = map();
    let center = TilePos::new(16, 16);
    let tiles = spread(&m, center, 40, SPREAD_RADIUS, None);
    assert_eq!(tiles.len(), 40);
    let mut unique = tiles.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), 40);
    assert!(tiles.iter().all(|&t| m.walkable(t)));
    let ring = |t: &TilePos| (t.x - center.x).abs().max((t.y - center.y).abs());
    assert!(tiles.windows(2).all(|w| ring(&w[0]) <= ring(&w[1])));
}

#[test]
fn spread_stops_at_max_radius() {
    assert_eq!(spread(&map(), TilePos::new(-100, -100), 5, 3, None), vec![]);
}

#[test]
fn start_units_get_sequential_ids_and_two_owners() {
    let mut s = sim(12);
    let units = s.units();
    assert_eq!(units.len(), 24);
    assert!(units.iter().enumerate().all(|(i, u)| u.id == ObjectId(i as u32)));
    assert_eq!(units.iter().filter(|u| u.owner == 1).count(), 12);
}
