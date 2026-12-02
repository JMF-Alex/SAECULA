use super::*;

#[test]
fn zoom_keeps_cursor_point_fixed_and_clamps() {
    let mut c = Camera::new(Vec2::new(100.0, 50.0), Vec2::new(800.0, 600.0));
    let cursor = Vec2::new(700.0, 120.0);
    let before = c.window_to_world(cursor);
    c.zoom_at(2.0, cursor);
    assert!((c.window_to_world(cursor) - before).length() < 1e-3);
    c.zoom_at(100.0, cursor);
    assert_eq!(c.zoom, Camera::MAX_ZOOM);
    c.zoom_at(0.0001, cursor);
    assert_eq!(c.zoom, Camera::MIN_ZOOM);
}

#[test]
fn clamp_keeps_centre_on_the_map() {
    let mut c = Camera::new(Vec2::new(-1e6, 1e6), Vec2::new(800.0, 600.0));
    c.clamp_to_map(128, 128);
    let t = iso::screen_to_world(c.center, 0.0);
    assert!((0.0..=128.001).contains(&t.x) && (0.0..=128.001).contains(&t.y), "{t}");
}

#[test]
fn view_proj_maps_visible_rect_to_ndc() {
    let c = Camera::new(Vec2::new(10.0, 20.0), Vec2::new(800.0, 600.0));
    let (min, max) = c.visible_rect();
    let ndc = |p: Vec2| c.view_proj().project_point3(p.extend(0.0)).truncate();
    assert!((ndc(min) - Vec2::new(-1.0, 1.0)).length() < 1e-5); // top-left
    assert!((ndc(max) - Vec2::new(1.0, -1.0)).length() < 1e-5); // bottom-right
}

#[test]
fn world_to_window_inverts_window_to_world() {
    let mut cam = Camera::new(Vec2::new(300.0, -40.0), Vec2::new(800.0, 600.0));
    cam.zoom_at(1.7, Vec2::new(100.0, 500.0));
    let px = Vec2::new(123.0, 456.0);
    assert!(cam.world_to_window(cam.window_to_world(px)).abs_diff_eq(px, 1e-3));
}
