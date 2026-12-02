use std::sync::Arc;

use saecula_world::TileMap;

use super::*;

fn ai_match(ticks: u64) -> Sim {
    let mut sim = Sim::new(Arc::new(TileMap::generate(64, 64, 7)));
    sim.setup_match(7, 2);
    let mut ai = Ai::new(0);
    for _ in 0..ticks {
        ai.update(&mut sim);
        sim.tick();
    }
    sim
}

#[test]
fn ai_grows_its_economy_and_builds_a_barracks() {
    let mut sim = ai_match(20 * 120);
    let start = sim.defs().start.units as usize;
    let workers = sim.units().iter().filter(|u| u.owner == 0).count();
    assert!(workers > start + 4, "workers: {workers}");
    let barracks = sim.defs().building_named("barracks").unwrap();
    assert!(sim.buildings().iter().any(|b| b.owner == 0 && b.kind == barracks));
}

#[test]
fn ai_only_commands_its_own_player() {
    let mut sim = ai_match(400);
    assert!(sim.log().iter().all(|c| c.player == 0));
    assert_ne!(sim.log().len(), 0);
    let enemy_busy = sim
        .units()
        .iter()
        .any(|u| u.owner == 1 && u.activity != saecula_sim::Activity::Idle);
    assert!(!enemy_busy);
}

/// Phase 5a exit criterion: the AI economy climbs every age (peaceful, so the match lasts). Slow in debug:
/// `cargo test -p saecula-ai --release -- --ignored`.
#[test]
#[ignore = "slow in debug: an hour of game time"]
fn ai_climbs_every_age() {
    let mut sim = Sim::new(Arc::new(TileMap::generate(128, 128, 7)));
    sim.setup_match(7, 2);
    let mut ais = [Ai::peaceful(0), Ai::peaceful(1)];
    let last = sim.defs().max_age();
    while sim.tick_count() < 20 * 60 * 60 && sim.age(0).max(sim.age(1)) < last {
        for ai in &mut ais {
            ai.update(&mut sim);
        }
        sim.tick();
    }
    let minutes = sim.tick_count() / (20 * 60);
    println!(
        "last age reached after {minutes} min; ages {} and {}",
        sim.age(0),
        sim.age(1)
    );
    assert_eq!(sim.age(0).max(sim.age(1)), last, "after {minutes} min");
}
