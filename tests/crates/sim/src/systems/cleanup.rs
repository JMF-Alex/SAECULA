use crate::components::Health;
use crate::resources::ObjectIndex;
use crate::test_support::{match_sim, run, town_center};

#[test]
fn losing_every_building_loses_the_match() {
    let mut s = match_sim();
    let tc = town_center(&mut s, 1);
    run(&mut s, 5);
    assert_eq!(s.winner(), None);
    let e = s.world.resource::<ObjectIndex>().0[&tc.id];
    s.world.get_mut::<Health>(e).unwrap().hp = 0;
    s.tick();
    assert!(s.buildings().iter().all(|b| b.owner == 0));
    assert_eq!(s.winner(), Some(0));
    assert!(s.can_place(tc.kind, tc.origin), "the footprint is free again");
}
