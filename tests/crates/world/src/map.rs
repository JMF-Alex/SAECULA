use super::*;

/// A 4×1 map that ramps up one level per tile along x, then flat.
fn ramp() -> TileMap {
    let corners = vec![0, 1, 2, 3, 3, 0, 1, 2, 3, 3];
    TileMap {
        width: 4,
        height: 1,
        corners,
        tiles: vec![Terrain::Grass; 4],
    }
}

#[test]
fn height_matches_corners_and_mesh_triangles() {
    let m = ramp();
    assert!((m.height_at(Vec2::new(1.0, 0.0)) - 1.0).abs() < 1e-6);
    assert!((m.height_at(Vec2::new(2.5, 0.5)) - 2.5).abs() < 1e-6);
    assert!((m.height_at(Vec2::new(3.5, 0.2)) - 3.0).abs() < 1e-6);
    assert_eq!(m.height_at(Vec2::new(-1.0, 0.0)), 0.0);
}

#[test]
fn fixed_height_matches_float_height() {
    let m = TileMap::generate(16, 16, 3);
    for (x, y) in [
        (0, 0),
        (1500, 700),
        (700, 1500),
        (5000, 9000),
        (16 * SUB - 1, 3 * SUB + 1),
    ] {
        let f = m.height_at(Vec2::new(x as f32, y as f32) / SUB as f32);
        let i = m.height_fixed(x, y) as f32 / SUB as f32;
        assert!((f - i).abs() < 1e-3, "({x},{y}): {f} vs {i}");
    }
    assert_eq!(m.height_fixed(-1, 0), 0);
}

#[test]
fn walkable_excludes_water_rock_and_off_map() {
    let mut m = ramp();
    m.tiles = vec![Terrain::Water, Terrain::Grass, Terrain::Dirt, Terrain::Rock];
    let w: Vec<bool> = (-1..5).map(|x| m.walkable(TilePos::new(x, 0))).collect();
    assert_eq!(w, [false, false, true, true, false, false]);
}
