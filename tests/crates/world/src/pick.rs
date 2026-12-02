use super::*;
use crate::Terrain;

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
fn picking_on_a_slope_hits_the_raised_tile() {
    let m = ramp();
    // The middle of slope tile (2,0) is drawn 2.5 levels up.
    let target = Vec3::new(2.5, 0.5, 2.5);
    let screen = iso::world_to_screen(target);
    let hit = m.pick(screen).expect("on map");
    assert!((hit - target).length() < 0.01, "{hit}");
    // A naive z=0 unprojection lands on a different tile.
    assert_ne!(iso::screen_to_world(screen, 0.0).x.floor() as i32, 2);
}

#[test]
fn picking_prefers_the_nearer_surface() {
    let m = ramp();
    let xy = Vec2::new(1.9, 0.9);
    let behind = xy.extend(m.height_at(xy));
    let hit = m.pick(iso::world_to_screen(behind)).expect("on map");
    assert!(
        (hit.z - m.height_at(hit.truncate())).abs() < 0.01,
        "hit is not on the surface: {hit}"
    );
    assert!(
        hit.x + hit.y >= behind.x + behind.y - 0.01,
        "picked a hidden point: {hit}"
    );
}

#[test]
fn picking_off_map_is_none() {
    assert_eq!(ramp().pick(iso::world_to_screen(Vec3::new(-5.0, -5.0, 0.0))), None);
}
