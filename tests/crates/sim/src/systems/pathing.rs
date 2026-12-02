use saecula_math::TilePos;

use crate::resources::PathQueue;
use crate::test_support::{ids, sim};
use crate::{Command, PATH_BUDGET};

#[test]
fn at_most_budget_searches_per_tick() {
    let mut s = sim(PATH_BUDGET as u32 * 2 + 3);
    let a = ids(&mut s, 0);
    // Small groups: a big one would get a flow field instead of searches.
    for group in a.chunks(5) {
        let target = TilePos::new(48, 48);
        s.submit(
            0,
            Command::Move {
                units: group.to_vec(),
                target,
            },
        );
    }
    s.tick();
    assert_eq!(s.world.resource::<PathQueue>().0.len(), a.len() - PATH_BUDGET);
    s.tick();
    s.tick();
    assert!(s.world.resource::<PathQueue>().0.is_empty());
}
