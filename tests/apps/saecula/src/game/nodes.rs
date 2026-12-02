use super::*;

#[test]
fn a_two_by_two_node_draws_one_clump_per_tile() {
    let sprites: Vec<UnitSprite> = resource_sprites(TilePos::new(4, 6), Resource::Gold, 2).collect();
    assert_eq!(sprites.len(), 4);
    let mut tiles: Vec<(i32, i32)> = sprites.iter().map(|s| (s.pos.x as i32, s.pos.y as i32)).collect();
    tiles.sort_unstable();
    assert_eq!(tiles, [(4, 6), (4, 7), (5, 6), (5, 7)]);
    assert!(sprites.iter().all(|s| s.look == Look::Gold));
    let frames: std::collections::BTreeSet<u8> = sprites.iter().map(|s| s.frame).collect();
    assert_eq!(frames.len(), 4, "every tile a different variant");
}

#[test]
fn a_tree_is_one_sprite() {
    assert_eq!(resource_sprites(TilePos::new(0, 0), Resource::Wood, 1).count(), 1);
}
