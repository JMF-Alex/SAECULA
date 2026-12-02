use super::*;

#[test]
fn painting_sets_the_terrain_and_shapes_the_shore() {
    let mut m = TileMap::generate(32, 32, 1);
    let t = TilePos::new(4, 5);
    m.paint(t, Terrain::Water);
    assert_eq!((m.terrain(t), m.tile_corners(t)), (Terrain::Water, [0; 4]));
    assert!(!m.walkable(t));
    m.paint(t, Terrain::Grass);
    assert_eq!((m.terrain(t), m.tile_corners(t)), (Terrain::Grass, [1; 4]));
    m.paint(TilePos::new(-1, 0), Terrain::Rock); // off the map: ignored
}

#[test]
fn broken_files_are_rejected() {
    let good = MapFile {
        map: TileMap::generate(32, 32, 1),
        nodes: vec![(TilePos::new(3, 3), "tree".to_owned())],
    };
    assert_eq!(good.validate(), Ok(()));
    let mut bad = good.clone();
    bad.map.tiles.pop();
    assert!(bad.validate().is_err());
    let mut bad = good.clone();
    bad.nodes.push((TilePos::new(32, 0), "tree".to_owned()));
    assert!(bad.validate().is_err());
    let mut bad = good;
    bad.map.width = 9000;
    assert!(bad.validate().is_err());
}
