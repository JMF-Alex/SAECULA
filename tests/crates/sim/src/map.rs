use saecula_world::TileMap;

use super::*;
use crate::test_support::{SEED, SIZE};

fn map() -> Map {
    Map::new(Arc::new(TileMap::generate(SIZE, SIZE, SEED)))
}

/// A free row of tiles with free rows above and below it.
fn open_row(m: &Map) -> TilePos {
    (2..SIZE as i32 - 2)
        .flat_map(|y| (2..SIZE as i32 - 12).map(move |x| TilePos::new(x, y)))
        .find(|&t| (-1..=1).all(|dy| (0..10).all(|dx| m.walkable(TilePos::new(t.x + dx, t.y + dy)))))
        .expect("an open 10x3 strip")
}

#[test]
fn walls_of_objects_split_regions_after_relabel() {
    let mut m = map();
    let t = open_row(&m);
    let (left, right) = (TilePos::new(t.x, t.y), TilePos::new(t.x + 9, t.y));
    assert_eq!(m.region(left), m.region(right));
    // A wall across the whole map height splits it (water may already split it elsewhere).
    for y in 0..SIZE as i32 {
        m.set_occupied(TilePos::new(t.x + 5, y), 1, true);
    }
    m.relabel();
    assert_ne!(m.region(left), m.region(right));
    assert_eq!(m.region(TilePos::new(t.x + 5, t.y)), None);
    assert_eq!(
        m.region_near(TilePos::new(t.x + 5, t.y)),
        m.region(TilePos::new(t.x + 6, t.y))
    );
}

#[test]
fn occupied_tiles_cannot_be_built_on() {
    let mut m = map();
    let t = open_row(&m);
    assert!(m.can_place(t, 2));
    m.set_occupied(TilePos::new(t.x + 1, t.y), 1, true);
    assert!(!m.can_place(t, 2));
    assert!(!m.walkable(TilePos::new(t.x + 1, t.y)));
}
