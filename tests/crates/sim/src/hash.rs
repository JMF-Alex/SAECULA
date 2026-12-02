use saecula_math::TilePos;

use super::*;
use crate::Command;
use crate::test_support::{ids, sim};

#[test]
fn fnv_matches_reference_vector() {
    let mut h = Fnv::default();
    h.bytes(b"a");
    assert_eq!(h.0, 0xaf63_dc4c_8601_ec8c);
}

#[test]
fn equal_states_hash_equal_and_changes_show() {
    let (mut a, mut b) = (sim(5), sim(5));
    assert_eq!(a.state_hash(), b.state_hash());
    let units = ids(&mut a, 0);
    a.submit(
        0,
        Command::Move {
            units,
            target: TilePos::new(40, 40),
        },
    );
    a.tick();
    b.tick();
    assert_ne!(a.state_hash(), b.state_hash());
}
