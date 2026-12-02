use crate::Command;
use crate::test_support::{ids, match_sim, nearest_node, run, spawn, town_center};

#[test]
fn workers_bring_food_home() {
    let mut s = match_sim();
    let before = s.stock(0);
    let workers = ids(&mut s, 0);
    let berries = nearest_node(&mut s, 0, "berries");
    s.submit(
        0,
        Command::Target {
            units: workers,
            target: berries,
        },
    );
    run(&mut s, 1500);
    assert!(s.stock(0).food > before.food + 30, "{:?}", s.stock(0));
    assert_eq!(s.stock(0).wood, before.wood);
    assert_eq!(s.stock(1), before, "the other player is untouched");
}

#[test]
fn depleted_nodes_disappear_and_workers_move_on() {
    let mut s = match_sim();
    let worker = ids(&mut s, 0)[0];
    let tree = nearest_node(&mut s, 0, "tree");
    s.submit(
        0,
        Command::Target {
            units: vec![worker],
            target: tree,
        },
    );
    // A full tree (500 wood) takes 20 000 ticks to chop: start this one nearly used up.
    let e = s.world.resource::<crate::resources::ObjectIndex>().0[&tree];
    s.world.get_mut::<crate::components::Node>(e).unwrap().remaining = 20;
    run(&mut s, 1500);
    assert!(s.nodes().iter().all(|n| n.id != tree), "tree should be used up");
    let w = s.units().into_iter().find(|u| u.id == worker).unwrap();
    assert_eq!(w.activity, crate::Activity::Gathering(saecula_data::Resource::Wood));
}

#[test]
fn at_most_six_workers_share_one_berry_bush() {
    let mut s = match_sim();
    let tc = town_center(&mut s, 0);
    for i in 0..6 {
        spawn(
            &mut s,
            0,
            "worker",
            saecula_math::TilePos::new(tc.origin.x - 1, tc.origin.y + i),
        );
    }
    let workers = ids(&mut s, 0);
    assert!(workers.len() >= 8);
    let berries = nearest_node(&mut s, 0, "berries");
    s.submit(
        0,
        Command::Target {
            units: workers,
            target: berries,
        },
    );
    run(&mut s, 5);
    let on_bush = |s: &mut crate::Sim| {
        let ids: Vec<_> = s.units().iter().map(|u| u.id).collect();
        ids.iter()
            .filter(|&&id| {
                let e = s.world.resource::<crate::resources::ObjectIndex>().0[&id];
                matches!(s.world.get::<crate::components::Task>(e), Some(crate::components::Task::Gather { node, .. }) if *node == berries)
            })
            .count()
    };
    assert_eq!(on_bush(&mut s), 6, "the rest moved to other bushes");
}

#[test]
fn a_worker_carries_fifteen_and_gathers_one_per_two_seconds() {
    let s = match_sim();
    let g = s.defs().gather;
    assert_eq!((g.carry, g.ticks_per_unit), (15, 2 * crate::TICK_HZ));
    let berries = s.defs().nodes.iter().find(|n| n.name == "berries").unwrap();
    assert_eq!(berries.max_workers, 6);
}
