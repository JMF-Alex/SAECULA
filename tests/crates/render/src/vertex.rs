use super::*;

#[test]
fn srgb_endpoints_and_midpoint() {
    assert_eq!(srgb_to_linear(0x000000), [0.0; 3]);
    assert_eq!(srgb_to_linear(0xFFFFFF), [1.0; 3]);
    let mid = srgb_to_linear(0x808080)[0];
    assert!((mid - 0.2158).abs() < 1e-3, "{mid}");
}

#[test]
fn nearer_points_get_smaller_depth() {
    let map = TileMap::generate(8, 8, 1);
    assert!(depth(10.0, &map) < depth(2.0, &map));
    assert!((0.0..=1.0).contains(&depth(0.0, &map)));
    assert!((0.0..=1.0).contains(&depth(16.0, &map)));
}
