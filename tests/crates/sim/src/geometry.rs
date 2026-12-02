use std::sync::Arc;

use saecula_world::TileMap;

use super::*;
use crate::test_support::{SEED, SIZE};

#[test]
fn distance_is_zero_inside_and_measures_to_the_edge() {
    let b = Shape::Tiles {
        min: TilePos::new(2, 2),
        size: 2,
    };
    assert_eq!(b.distance(WorldPos::new(3 * SUB, 3 * SUB, 0)), 0);
    assert_eq!(b.distance(WorldPos::new(5 * SUB, 3 * SUB, 0)), i64::from(SUB));
    assert_eq!(
        b.distance(WorldPos::new(0, 0, 0)),
        (2 * i64::from(SUB) * i64::from(SUB) * 4).isqrt()
    );
    assert_eq!(Shape::Point(WorldPos::new(0, 0, 9)).distance(WorldPos::new(3, 4, 0)), 5);
}

#[test]
fn approach_picks_the_nearest_free_tile_next_to_a_footprint() {
    let mut map = Map::new(Arc::new(TileMap::generate(SIZE, SIZE, SEED)));
    let min = TilePos::new(16, 16);
    map.set_occupied(min, 2, true);
    let from = tile_center(TilePos::new(10, 16));
    let t = approach(&map, from, Shape::Tiles { min, size: 2 }).unwrap();
    assert!(map.walkable(t));
    let shape = Shape::Tiles { min, size: 2 };
    assert!(shape.distance(tile_center(t)) <= REACH, "{t:?} is not adjacent");
    assert!(t.x < min.x, "{t:?} should be on the side facing the unit");
}
