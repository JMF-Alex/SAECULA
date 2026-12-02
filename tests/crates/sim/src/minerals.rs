use std::sync::Arc;

use saecula_world::TileMap;

use super::*;
use crate::test_support::town_center;

fn deposits_by_each_hall(side: u32) -> Vec<usize> {
    let mut s = Sim::new(Arc::new(TileMap::generate(side, side, 7)));
    s.setup_match(7, 2);
    let nodes = s.nodes();
    let mut counts = Vec::new();
    for p in 0..2 {
        let tc = town_center(&mut s, p);
        for name in MINERALS {
            let kind = s.defs().node_named(name).unwrap();
            let near = |n: &&crate::NodeView| {
                n.kind == kind && (n.tile.x - tc.origin.x).abs().max((n.tile.y - tc.origin.y).abs()) <= 22
            };
            counts.push(nodes.iter().filter(near).count());
        }
    }
    counts
}

#[test]
fn every_hall_gets_each_mineral_more_on_bigger_maps() {
    assert_eq!(per_base(128), 2);
    assert_eq!(per_base(160), 3);
    assert_eq!(per_base(256), 4);
    assert!(
        deposits_by_each_hall(128).iter().all(|&c| c == 2),
        "{:?}",
        deposits_by_each_hall(128)
    );
    assert!(
        deposits_by_each_hall(192).iter().all(|&c| c == 4),
        "{:?}",
        deposits_by_each_hall(192)
    );
}

#[test]
fn deposits_are_huge_and_cover_four_tiles() {
    let defs = saecula_data::Defs::builtin();
    for name in MINERALS {
        let def = defs.node(defs.node_named(name).unwrap());
        assert_eq!((def.amount, def.size), (500_000, 2), "{name}");
    }
}
