use glam::Vec2;
use saecula_net::Session;

use crate::game::Game;

#[test]
fn only_what_is_near_own_units_and_buildings_is_seen() {
    let mut g = Game::new(Vec2::new(1280.0, 720.0), Session::single(3), 2, 0, None);
    assert!(
        g.view.units.iter().any(|u| u.owner == g.me),
        "own units are always shown"
    );
    assert!(
        g.view.units.iter().all(|u| u.owner == g.me),
        "the enemy base is far away, in the fog"
    );
    let tc = g.sim.defs().start.building;
    let enemy: Vec<_> = g.view.buildings.iter().filter(|b| b.owner != g.me).collect();
    assert!(
        !enemy.is_empty() && enemy.iter().all(|b| b.kind == tc),
        "only the enemy town center is known"
    );
    assert!(
        enemy.iter().all(|b| g.fog.silhouettes.contains(&b.id)),
        "as a silhouette"
    );
    assert_eq!(
        g.view.nodes.len(),
        g.sim.nodes().len(),
        "the map's resources always show"
    );
    let home = g.view.units.iter().find(|u| u.owner == g.me).unwrap().pos.tile();
    assert!(g.fog.visible(home) && g.fog.explored(home));
    assert!(!g.fog.explored(saecula_math::TilePos::new(-1, 0)));
}
