use std::time::Duration;

use super::*;

fn played(players: u8) -> Game {
    let mut g = Game::new(Vec2::new(1280.0, 720.0), Session::single(11), players, 0, None);
    g.choose_civ(saecula_data::CivId(2));
    for _ in 0..200 {
        g.update(Duration::from_millis(50), false);
    }
    g
}

#[test]
fn a_loaded_save_is_the_same_match_and_keeps_running() {
    let mut g = played(4);
    assert!(g.can_save());
    assert!(g.sim.tick_count() > 100, "only {} ticks ran", g.sim.tick_count());
    let save = Save {
        version: PROTOCOL,
        replay: Replay::of(&g.sim, g.seed, g.players, None),
    };
    let bytes = postcard::to_stdvec(&save).unwrap();
    let back: Save = postcard::from_bytes(&bytes).unwrap();
    let mut loaded = Game::from_replay(Vec2::new(1280.0, 720.0), &back.replay);
    assert_eq!(loaded.sim.state_hash(), g.sim.state_hash(), "exit criterion: same hash");
    assert_eq!(loaded.sim.tick_count(), g.sim.tick_count());
    assert_eq!(
        (loaded.players, loaded.ais.len(), loaded.sim.civ(0)),
        (4, 3, g.sim.civ(0))
    );
    assert_eq!(
        g.sim.civ(0),
        Some(saecula_data::CivId(2)),
        "the civ picked in the match applied"
    );
    assert!(
        (1..4).all(|p| loaded.sim.civ(p).is_some()),
        "computer players have civs"
    );
    let before = loaded.sim.tick_count();
    for _ in 0..20 {
        loaded.update(Duration::from_millis(50), false);
    }
    assert!(
        loaded.sim.tick_count() >= before + 15,
        "the loaded match does not stall"
    );
}

#[test]
fn eight_players_get_a_bigger_map_and_a_base_each() {
    let mut g = Game::new(Vec2::new(1280.0, 720.0), Session::single(5), 8, 0, None);
    assert_eq!(g.map.width(), saecula_sim::map_size(8));
    // The sim, not the view: other bases are in the fog.
    let mut owners: Vec<u8> = g.sim.buildings().iter().map(|b| b.owner).collect();
    owners.dedup();
    assert_eq!(owners, (0..8).collect::<Vec<_>>());
}

#[test]
fn the_game_menu_pauses_a_game_against_the_computer() {
    let mut g = played(2);
    g.menu_open = true;
    let paused_at = g.sim.tick_count();
    for _ in 0..20 {
        g.update(Duration::from_millis(50), false);
    }
    assert_eq!(g.sim.tick_count(), paused_at);
    g.menu_open = false;
    g.update(Duration::from_millis(200), false);
    assert!(g.sim.tick_count() > paused_at, "resumes");
}

#[test]
fn the_civ_window_pauses_a_game_against_the_computer_until_a_civ_is_picked() {
    let mut g = Game::new(Vec2::new(1280.0, 720.0), Session::single(3), 2, 0, None);
    assert!(g.picking_civ);
    g.update(Duration::from_millis(500), false);
    assert_eq!(g.sim.tick_count(), 0);
    g.choose_civ(saecula_data::CivId(1));
    for _ in 0..20 {
        g.update(Duration::from_millis(50), false);
    }
    assert_eq!(g.sim.civ(0), Some(saecula_data::CivId(1)));
}

#[test]
fn escape_cancels_first_and_only_then_has_nothing_left() {
    let mut g = played(2);
    let unit = g.view.units.iter().find(|u| u.owner == g.me).unwrap().id;
    g.selection.units.insert(unit);
    assert!(g.cancel(), "clears the selection");
    assert!(!g.cancel(), "nothing left: Escape opens the menu");
}
