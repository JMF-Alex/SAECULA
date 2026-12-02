use super::*;

#[test]
fn small_drags_are_clicks() {
    let mut i = Input {
        left_down_at: Some(Vec2::new(10.0, 10.0)),
        cursor: Some(Vec2::new(12.0, 11.0)),
        ..Default::default()
    };
    assert_eq!(i.drag_rect(), None);
    i.cursor = Some(Vec2::new(4.0, 30.0));
    assert_eq!(i.drag_rect(), Some((Vec2::new(4.0, 10.0), Vec2::new(10.0, 30.0))));
}

#[test]
fn clear_releases_everything() {
    let mut i = Input {
        middle_drag: true,
        left_down_at: Some(Vec2::ZERO),
        ..Default::default()
    };
    i.keys.insert(KeyCode::KeyW);
    i.clear();
    assert!(i.keys.is_empty() && !i.middle_drag && i.left_down_at.is_none());
}
