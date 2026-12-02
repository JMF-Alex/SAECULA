use glam::Vec2;
use saecula_net::Session;

use super::*;
use crate::game::picking::Kind;

fn click(g: &mut Game, world: Vec2) {
    let at = g.camera.world_to_window(world);
    g.input.left_down_at = Some(at);
    g.finish_left_click(at);
}

#[test]
fn clicking_a_resource_inspects_it_and_clicking_away_clears_it() {
    let mut g = Game::new(Vec2::new(1280.0, 720.0), Session::single(3), 2, 0, None);
    let tree = g.screen_objects().into_iter().find(|o| o.kind == Kind::Node).unwrap();
    click(&mut g, (tree.min + tree.max) / 2.0);
    let picked = g.selection.node.expect("a resource is selected");
    assert!(g.view.node(picked).is_some());
    assert!(g.selection.units.is_empty() && g.selection.building.is_none());

    // Selecting an own unit replaces the resource.
    let unit = (g.screen_objects().into_iter())
        .find(|o| o.kind == Kind::Unit && o.owner == Some(g.me))
        .unwrap();
    click(&mut g, (unit.min + unit.max) / 2.0);
    assert_eq!(g.selection.node, None);
    assert!(!g.selection.units.is_empty());
}
