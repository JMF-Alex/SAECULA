use saecula_math::iso;

use super::*;

fn house(pitched: bool, door: bool) -> BuildingSprite {
    BuildingSprite {
        origin: Vec3::new(4.0, 4.0, 1.0),
        size: 3.0,
        height: 2.0,
        wall: 0x8B6A45,
        roof: 0xC9A55A,
        trim: 0xB0753A,
        pitched,
        door,
    }
}

#[test]
fn walls_reach_from_ground_to_eaves() {
    let map = TileMap::generate(16, 16, 1);
    let mut v = Vec::new();
    building_vertices(&[house(false, false)], &map, &mut v);
    assert_eq!(v.len(), 5 * 6, "two walls in two bands, plus a flat roof");
    // The near bottom corner sits on the ground; the eaves are `height` levels above it.
    let near_ground = iso::world_to_screen(Vec3::new(7.0, 7.0, 1.0));
    let near_roof = iso::world_to_screen(Vec3::new(7.0, 7.0, 3.0));
    let has = |p: glam::Vec2| {
        v.iter()
            .any(|v| (v.pos[0] - p.x).abs() < 1e-3 && (v.pos[1] - p.y).abs() < 1e-3)
    };
    assert!(has(near_ground) && has(near_roof));
}

#[test]
fn a_pitched_roof_rises_above_the_eaves_and_adds_a_door() {
    let map = TileMap::generate(16, 16, 1);
    let (mut flat, mut pitched) = (Vec::new(), Vec::new());
    building_vertices(&[house(false, false)], &map, &mut flat);
    building_vertices(&[house(true, true)], &map, &mut pitched);
    assert_eq!(pitched.len(), (4 + 1 + 3) * 6);
    let top = |v: &[Vertex]| v.iter().map(|v| v.pos[1]).fold(f32::MAX, f32::min);
    assert!(top(&pitched) < top(&flat), "the ridge is higher on screen");
}

#[test]
fn near_corner_is_nearer_than_far_corner() {
    let map = TileMap::generate(16, 16, 1);
    let mut v = Vec::new();
    building_vertices(&[house(true, true)], &map, &mut v);
    let depths: Vec<f32> = v.iter().map(|v| v.pos[2]).collect();
    let (near, far) = depths
        .iter()
        .fold((f32::MAX, f32::MIN), |(lo, hi), &d| (lo.min(d), hi.max(d)));
    assert!(near < far);
}
