use super::*;

#[test]
fn world_pos_tile_floors() {
    assert_eq!(WorldPos::new(1023, 1024, 0).tile(), TilePos::new(0, 1));
    assert_eq!(WorldPos::new(-1, 0, 0).tile(), TilePos::new(-1, 0));
}

#[test]
fn to_tiles_scales_by_sub() {
    assert_eq!(WorldPos::new(SUB * 3 / 2, 0, SUB).to_tiles(), Vec3::new(1.5, 0.0, 1.0));
}
