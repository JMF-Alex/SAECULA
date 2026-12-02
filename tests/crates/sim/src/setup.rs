use saecula_math::TilePos;

use crate::test_support::{match_sim, town_center};

#[test]
fn each_player_starts_with_a_town_center_workers_and_resources() {
    let mut s = match_sim();
    let start = s.defs().start;
    for p in 0..2 {
        let tc = town_center(&mut s, p);
        assert!(tc.complete());
        assert_eq!(tc.kind, start.building);
        let workers = s.units().iter().filter(|u| u.owner == p).count();
        assert_eq!(workers, start.units as usize);
        assert_eq!(s.stock(p), start.resources);
    }
    let nodes = s.nodes();
    let berries = s.defs().node_named("berries").unwrap();
    let bushes: Vec<_> = nodes.iter().filter(|n| n.kind == berries).collect();
    assert!(bushes.len() >= 4, "two bushes per player, maybe a rare wild one");
    for p in 0..2 {
        let tc = town_center(&mut s, p);
        let near = |n: &&&crate::NodeView| (n.tile.x - tc.origin.x).abs().max((n.tile.y - tc.origin.y).abs()) <= 12;
        assert_eq!(bushes.iter().filter(near).count(), 2, "player {p}'s bushes by the hall");
    }
    assert!(bushes.iter().all(|n| n.size == 2), "a bush covers 2x2 tiles");
    assert!(nodes.len() >= 100, "forests: {}", nodes.len());
    assert_eq!(s.winner(), None);
}

#[test]
fn nothing_overlaps() {
    let mut s = match_sim();
    let mut tiles: Vec<_> = s
        .nodes()
        .iter()
        .flat_map(|n| crate::map::footprint(n.tile, n.size))
        .collect();
    for b in s.buildings() {
        tiles.extend(crate::map::footprint(b.origin, b.size));
    }
    let n = tiles.len();
    tiles.sort();
    tiles.dedup();
    assert_eq!(tiles.len(), n);
}

#[test]
fn a_custom_map_keeps_its_resources_and_still_gets_bases() {
    use saecula_world::{MapFile, Terrain, TileMap};
    let mut map = TileMap::generate(64, 64, 9);
    for x in 0..64 {
        for y in 0..64 {
            map.paint(TilePos::new(x, y), Terrain::Grass);
        }
    }
    map.paint(TilePos::new(30, 30), Terrain::Water);
    // Away from the three bases (and their home resources).
    let nodes = vec![
        (TilePos::new(20, 44), "tree".to_owned()),
        (TilePos::new(21, 44), "berries".to_owned()), // 2x2: 21..=22, 44..=45
        (TilePos::new(22, 45), "tree".to_owned()),    // under the bush: skipped
        (TilePos::new(30, 30), "tree".to_owned()),    // on water: skipped
        (TilePos::new(24, 44), "dragon".to_owned()),  // unknown kind: skipped
    ];
    let file = MapFile { map, nodes };
    let replay = crate::Replay {
        map_size: 64,
        map_seed: 9,
        players: 3,
        custom: Some(file),
        civs: vec![],
        commands: vec![],
        ticks: 0,
    };
    let mut sim = replay.sim();
    let nodes = sim.nodes();
    let at = |t: TilePos| nodes.iter().any(|n| n.tile == t);
    assert!(at(TilePos::new(20, 44)) && at(TilePos::new(21, 44)));
    assert!(!at(TilePos::new(22, 45)) && !at(TilePos::new(30, 30)) && !at(TilePos::new(24, 44)));
    let mut owners: Vec<u8> = sim.buildings().iter().map(|b| b.owner).collect();
    owners.dedup();
    assert_eq!(owners, vec![0, 1, 2]);
}
