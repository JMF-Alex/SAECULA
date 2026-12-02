use super::*;

#[test]
fn noise_stays_in_range() {
    for y in (0..200).step_by(7) {
        for x in (0..200).step_by(5) {
            assert!(fbm(x, y, 42) < 65536);
            assert!(value_noise(x, y, 8, 1) < 65536);
        }
    }
}

#[test]
fn value_noise_equals_the_hash_at_lattice_points() {
    assert_eq!(value_noise(16, 24, 8, 3), hash(2, 3, 3));
}
