use saecula_math::TilePos;

use crate::Command;
use crate::test_support::{ids, match_sim, run, town_center};

fn free_spot(s: &mut crate::Sim, kind: saecula_data::BuildingKindId) -> TilePos {
    let tc = town_center(s, 0).origin;
    (0..20)
        .map(|d| TilePos::new(tc.x + 5 + d, tc.y))
        .find(|&t| s.can_place(kind, t))
        .expect("room")
}

#[test]
fn workers_build_a_paid_foundation_to_completion() {
    let mut s = match_sim();
    let barracks = s.defs().building_named("barracks").unwrap();
    let def = s.defs().building(barracks).clone();
    let at = free_spot(&mut s, barracks);
    let workers = ids(&mut s, 0);
    let before = s.stock(0);
    s.submit(
        0,
        Command::Place {
            units: workers,
            building: barracks,
            origin: at,
        },
    );
    s.tick();
    assert_eq!(s.stock(0).wood, before.wood - def.cost.wood);
    assert!(!s.can_place(barracks, at), "the footprint is taken");
    let site = s.buildings().into_iter().find(|b| b.kind == barracks).unwrap();
    assert!(!site.complete());
    run(&mut s, def.build_ticks);
    let done = s.buildings().into_iter().find(|b| b.kind == barracks).unwrap();
    assert!(done.complete(), "{done:?}");
    assert_eq!(done.hp, done.max_hp);
}

#[test]
fn placement_needs_money_room_and_a_worker() {
    let mut s = match_sim();
    let tc_kind = s.defs().start.building;
    let tc = town_center(&mut s, 0);
    let workers = ids(&mut s, 0);
    // On top of the existing town center.
    s.submit(
        0,
        Command::Place {
            units: workers.clone(),
            building: tc_kind,
            origin: tc.origin,
        },
    );
    // Unaffordable: a town center costs 300 wood, the start stock has 250.
    let barracks = s.defs().building_named("barracks").unwrap();
    let at = free_spot(&mut s, tc_kind);
    s.submit(
        0,
        Command::Place {
            units: workers,
            building: tc_kind,
            origin: at,
        },
    );
    // No workers given.
    s.submit(
        0,
        Command::Place {
            units: vec![],
            building: barracks,
            origin: at,
        },
    );
    s.tick();
    assert_eq!(s.buildings().len(), 2);
    assert_eq!(s.stock(0), s.defs().start.resources);
}
