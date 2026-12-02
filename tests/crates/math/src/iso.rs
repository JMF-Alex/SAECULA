use super::*;

#[test]
fn round_trip() {
    for &(x, y, z) in &[(0.0, 0.0, 0.0), (3.5, 7.25, 2.0), (127.0, 1.0, 5.5), (-4.0, 9.0, 0.0)] {
        let p = Vec3::new(x, y, z);
        let back = screen_to_world(world_to_screen(p), z);
        assert!((back - p.truncate()).length() < 1e-4, "{p} -> {back}");
    }
}

#[test]
fn tile_corners_form_a_2_to_1_diamond() {
    let s = |x, y| world_to_screen(Vec3::new(x, y, 0.0));
    assert_eq!(s(0.0, 0.0), Vec2::new(0.0, 0.0)); // top
    assert_eq!(s(1.0, 0.0), Vec2::new(32.0, 16.0)); // right
    assert_eq!(s(1.0, 1.0), Vec2::new(0.0, 32.0)); // bottom
    assert_eq!(s(0.0, 1.0), Vec2::new(-32.0, 16.0)); // left
}

#[test]
fn one_height_level_lifts_16_px() {
    assert_eq!(world_to_screen(Vec3::new(0.0, 0.0, 1.0)), Vec2::new(0.0, -16.0));
}
