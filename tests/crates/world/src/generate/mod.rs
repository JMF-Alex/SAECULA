use super::*;

#[test]
fn deterministic_and_in_range() {
    let (a, b) = (TileMap::generate(64, 64, 7), TileMap::generate(64, 64, 7));
    assert_eq!(a.corners, b.corners);
    assert_eq!(a.tiles, b.tiles);
    assert!(a.max_height() <= 6);
    assert_ne!(a.corners, TileMap::generate(64, 64, 8).corners);
}

#[test]
fn has_both_water_and_land() {
    let m = TileMap::generate(64, 64, 7);
    assert!(m.tiles.contains(&Terrain::Water));
    assert!(m.tiles.iter().any(|t| t.walkable()));
}

#[test]
fn only_flat_sea_level_tiles_are_water() {
    let m = TileMap::generate(64, 64, 7);
    for y in 0..64 {
        for x in 0..64 {
            let t = TilePos::new(x, y);
            let flat_at_sea = m.tile_corners(t).iter().all(|&h| h == 0);
            assert_eq!(m.terrain(t) == Terrain::Water, flat_at_sea, "{t:?}");
        }
    }
}
