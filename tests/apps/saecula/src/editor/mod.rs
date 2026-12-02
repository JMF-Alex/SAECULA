use super::*;

fn editor() -> Editor {
    Editor::new(Vec2::new(1280.0, 720.0), 96, 0, true)
}

#[test]
fn brushes_paint_terrain_and_place_resources() {
    let mut ed = editor();
    ed.brush = Brush::Tree;
    ed.radius = 1;
    ed.apply(TilePos::new(10, 10));
    assert_eq!(ed.nodes.len(), 9);
    ed.brush = Brush::Terrain(Terrain::Water);
    ed.radius = 0;
    ed.apply(TilePos::new(10, 10));
    assert_eq!(ed.map.terrain(TilePos::new(10, 10)), Terrain::Water);
    assert_eq!(ed.nodes.len(), 8, "water drowns the tree on it");
    ed.brush = Brush::Berries;
    ed.apply(TilePos::new(10, 10));
    assert_eq!(ed.nodes.len(), 8, "no berries on water");
    ed.brush = Brush::Erase;
    ed.radius = 1;
    ed.apply(TilePos::new(10, 10));
    assert!(ed.nodes.is_empty());
}

#[test]
fn a_map_made_in_the_editor_is_played_to_the_end() {
    // Exit criterion for 6c: paint a map, save it, open it, and an AI match on it finishes.
    let mut ed = editor();
    ed.radius = 3;
    ed.brush = Brush::Terrain(Terrain::Water);
    for i in 0..12 {
        ed.apply(TilePos::new(48, 20 + i * 4)); // a lake down the middle, with a gap
    }
    ed.brush = Brush::Terrain(Terrain::Rock);
    ed.apply(TilePos::new(20, 70));
    ed.brush = Brush::Tree;
    for (x, y) in [(30, 30), (66, 66), (30, 66), (66, 30)] {
        ed.apply(TilePos::new(x, y));
    }
    ed.brush = Brush::Berries;
    ed.radius = 1;
    for (x, y) in [(40, 80), (56, 14)] {
        ed.apply(TilePos::new(x, y));
    }
    let bytes = files::encode(&ed.file()).unwrap();
    let file = files::decode(&bytes).unwrap();
    assert_eq!(file, ed.file());
    let r = saecula_ai::run_custom(&file, 4, 2, 20 * 60 * 60);
    assert!(r.winner.is_some(), "no winner after {} ticks", r.ticks);
}

#[test]
fn map_names_cannot_escape_the_maps_folder() {
    assert!(files::valid_name("Twin Lakes_2"));
    for bad in ["", "../x", "a/b", "c:x", r"a\b", "..", &"x".repeat(41)] {
        assert!(!files::valid_name(bad), "{bad:?}");
    }
    assert!(files::decode(b"junk").is_err());
}
