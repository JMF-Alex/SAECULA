use super::*;

fn obj(id: u32, owner: Option<PlayerId>, kind: Kind, min: (f32, f32), max: (f32, f32), nearness: f32) -> ScreenObject {
    ScreenObject {
        id: ObjectId(id),
        owner,
        kind,
        min: Vec2::new(min.0, min.1),
        max: Vec2::new(max.0, max.1),
        nearness,
    }
}

#[test]
fn click_hits_the_rectangle_not_beside_it() {
    let o = [obj(1, Some(0), Kind::Unit, (94.0, 78.0), (106.0, 100.0), 5.0)];
    assert_eq!(
        pick(&o, Vec2::new(100.0, 90.0), |_| true).map(|o| o.id),
        Some(ObjectId(1))
    );
    assert!(pick(&o, Vec2::new(130.0, 90.0), |_| true).is_none());
}

#[test]
fn overlapping_objects_pick_the_front_most() {
    let o = [
        obj(1, Some(0), Kind::Building, (0.0, 0.0), (200.0, 200.0), 5.0),
        obj(2, Some(0), Kind::Unit, (90.0, 80.0), (110.0, 100.0), 9.0),
    ];
    assert_eq!(
        pick(&o, Vec2::new(100.0, 90.0), |_| true).map(|o| o.id),
        Some(ObjectId(2))
    );
    assert_eq!(
        pick(&o, Vec2::new(10.0, 10.0), |_| true).map(|o| o.id),
        Some(ObjectId(1))
    );
}

#[test]
fn filter_skips_objects() {
    let o = [obj(1, Some(1), Kind::Unit, (0.0, 0.0), (10.0, 10.0), 5.0)];
    assert!(pick(&o, Vec2::new(5.0, 5.0), |o| o.owner == Some(0)).is_none());
}

#[test]
fn box_selects_own_units_by_centre_only() {
    let o = [
        obj(1, Some(0), Kind::Unit, (40.0, 50.0), (60.0, 70.0), 1.0),
        obj(2, Some(0), Kind::Unit, (300.0, 300.0), (310.0, 320.0), 1.0),
        obj(3, Some(1), Kind::Unit, (40.0, 50.0), (60.0, 70.0), 1.0),
        obj(4, Some(0), Kind::Building, (40.0, 50.0), (60.0, 70.0), 1.0),
    ];
    assert_eq!(units_in_rect(&o, 0, Vec2::ZERO, Vec2::splat(100.0)), vec![ObjectId(1)]);
}
