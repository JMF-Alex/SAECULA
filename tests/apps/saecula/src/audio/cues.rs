use glam::Vec2;
use saecula_net::Session;

use super::*;

fn game() -> Game {
    let mut g = Game::new(Vec2::new(1280.0, 720.0), Session::single(3), 2, 0, None);
    // Look at our own units so on-screen cues count.
    let p = g.view.units.iter().find(|u| u.owner == g.me).unwrap().pos.to_tiles();
    g.camera.center = iso::world_to_screen(p);
    g
}

#[test]
fn the_first_frame_is_silent_then_changes_make_sounds() {
    let mut g = game();
    let mut cues = Cues::default();
    assert_eq!(cues.update(&g), vec![], "nothing plays for what was already there");
    assert_eq!(cues.update(&g), vec![]);

    let mut unit = *g.view.units.iter().find(|u| u.owner == g.me).unwrap();
    unit.id = ObjectId(9999);
    g.view.units.push(unit);
    g.issued += 1;
    g.selection.units.insert(unit.id);
    assert_eq!(cues.update(&g), vec![Sfx::Trained, Sfx::Select, Sfx::Order]);

    g.view.units.retain(|u| u.id != unit.id);
    g.view.age += 1;
    assert_eq!(cues.update(&g), vec![Sfx::Age, Sfx::Death]);
}

#[test]
fn fights_on_screen_are_heard_but_throttled() {
    let mut g = game();
    let mut cues = Cues::default();
    cues.update(&g);
    g.view.units[0].activity = Activity::Attacking;
    let id = g.view.units[0].id;
    g.camera.center = cues.seen[&id];
    assert_eq!(cues.update(&g), vec![Sfx::Hit]);
    assert_eq!(cues.update(&g), vec![], "same tick: no second hit");
}

#[test]
fn the_end_plays_once() {
    let mut g = game();
    let mut cues = Cues::default();
    cues.update(&g);
    g.view.winner = Some(g.me);
    assert_eq!(cues.update(&g), vec![Sfx::Victory]);
    assert_eq!(cues.update(&g), vec![]);
}
