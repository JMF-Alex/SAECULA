use super::*;

const VIEW: Vec2 = Vec2::new(800.0, 600.0);

#[test]
fn keys_pan_and_diagonals_are_normalised() {
    let mut i = Input::default();
    i.keys.insert(KeyCode::KeyD);
    assert_eq!(pan_direction(&i, VIEW, false, Keys::default()), Vec2::X);
    i.keys.insert(KeyCode::ArrowUp);
    assert!((pan_direction(&i, VIEW, false, Keys::default()).length() - 1.0).abs() < 1e-6);
}

#[test]
fn edge_scroll_only_when_enabled_focused_and_not_dragging() {
    let mut i = Input {
        cursor: Some(Vec2::new(1.0, 300.0)),
        focused: true,
        ..Default::default()
    };
    assert_eq!(pan_direction(&i, VIEW, true, Keys::default()), Vec2::NEG_X);
    assert_eq!(pan_direction(&i, VIEW, false, Keys::default()), Vec2::ZERO);
    i.middle_drag = true;
    assert_eq!(pan_direction(&i, VIEW, true, Keys::default()), Vec2::ZERO);
    i.middle_drag = false;
    i.focused = false;
    assert_eq!(pan_direction(&i, VIEW, true, Keys::default()), Vec2::ZERO);
}

#[test]
fn opposite_keys_cancel() {
    let mut i = Input::default();
    i.keys.extend([KeyCode::KeyA, KeyCode::KeyD]);
    assert_eq!(pan_direction(&i, VIEW, false, Keys::default()), Vec2::ZERO);
}
