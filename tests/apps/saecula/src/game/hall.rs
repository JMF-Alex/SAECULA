use super::*;

#[test]
fn the_citadel_rises_above_the_hall_within_its_footprint() {
    let mut hall = BuildingSprite {
        origin: Vec3::new(10.0, 10.0, 1.0),
        size: 3.0,
        height: 3.0,
        wall: 1,
        roof: 2,
        trim: 3,
        pitched: true,
        door: true,
    };
    let parts = citadel(&mut hall);
    assert!(!hall.pitched, "the courtyard roof is flat");
    for p in parts {
        assert!(
            p.origin.z + p.height > hall.origin.z + hall.height,
            "every part rises above the hall"
        );
        assert!(
            p.origin.x >= 9.8 && p.origin.x + p.size <= 13.2,
            "parts stay near the footprint"
        );
        assert_eq!((p.wall, p.trim, p.door), (1, 3, false));
    }
}
