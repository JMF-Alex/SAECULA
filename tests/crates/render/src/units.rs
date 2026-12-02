use super::*;

#[test]
fn six_vertices_per_sprite_standing_on_its_feet() {
    let map = TileMap::generate(8, 8, 1);
    let u = UnitSprite::unit(Vec3::new(3.5, 2.5, 1.0), 0xB0753A, Look::Worker, 0);
    let mut v = Vec::new();
    sprite_vertices(&[u, u], &map, &mut v);
    assert_eq!(v.len(), 12);
    let feet = iso::world_to_screen(u.pos);
    let max_y = v.iter().map(|v| v.pos[1]).fold(f32::MIN, f32::max);
    let min_y = v.iter().map(|v| v.pos[1]).fold(f32::MAX, f32::min);
    assert_eq!(max_y, feet.y);
    assert_eq!(min_y, feet.y - SPRITE_H);
}

#[test]
fn sprite_is_nearer_than_the_ground_it_stands_on() {
    let map = TileMap::generate(8, 8, 1);
    let u = UnitSprite::unit(Vec3::new(3.5, 2.5, 0.0), 0xB0753A, Look::Worker, 0);
    let mut v = Vec::new();
    sprite_vertices(&[u], &map, &mut v);
    assert!(v[0].pos[2] < depth(u.pos.x + u.pos.y, &map));
}

#[test]
fn flipping_mirrors_the_texture() {
    let map = TileMap::generate(8, 8, 1);
    let u = UnitSprite::unit(Vec3::new(3.5, 2.5, 0.0), 0xB0753A, Look::Tank, 3);
    let (mut a, mut b) = (Vec::new(), Vec::new());
    sprite_vertices(&[u], &map, &mut a);
    sprite_vertices(&[UnitSprite { flip: true, ..u }], &map, &mut b);
    assert_eq!(a[0].uv[0], b[1].uv[0]);
    assert_eq!(a[0].pos, b[0].pos);
}
