use std::time::{Duration, Instant};

use saecula_math::TilePos;

use super::*;
use crate::test_support::{ids, scripted, sim};

#[test]
fn units_reach_their_goal_tiles() {
    let mut s = sim(10);
    let a = ids(&mut s, 0);
    let target = TilePos::new(48, 48);
    s.submit(
        0,
        Command::Move {
            units: a.clone(),
            target,
        },
    );
    for _ in 0..1200 {
        s.tick();
    }
    let mut goals = crate::spawn::spread(s.world.resource::<Map>(), target, a.len(), crate::SPREAD_RADIUS, None);
    let mut reached: Vec<TilePos> = s
        .units()
        .iter()
        .filter(|u| u.owner == 0)
        .map(|u| u.pos.tile())
        .collect();
    goals.sort();
    reached.sort();
    assert_eq!(reached, goals);
    assert!(s.units().iter().all(|u| !u.moving));
}

#[test]
fn players_cannot_command_enemy_units() {
    let mut s = sim(5);
    let before = s.units();
    let enemy = ids(&mut s, 1);
    s.submit(
        0,
        Command::Move {
            units: enemy,
            target: TilePos::new(1, 1),
        },
    );
    for _ in 0..20 {
        s.tick();
    }
    assert_eq!(s.units(), before);
}

#[test]
fn stop_cancels_movement() {
    let mut s = sim(5);
    let a = ids(&mut s, 0);
    s.submit(
        0,
        Command::Move {
            units: a.clone(),
            target: TilePos::new(48, 48),
        },
    );
    for _ in 0..5 {
        s.tick();
    }
    s.submit(0, Command::Stop { units: a });
    s.tick();
    let frozen = s.units();
    assert!(frozen.iter().all(|u| !u.moving));
    s.tick();
    assert_eq!(s.units(), frozen);
}

#[test]
fn units_stay_on_walkable_ground() {
    let mut s = sim(30);
    scripted(&mut s, 300);
    let map = s.map().clone();
    for u in s.units() {
        assert!(map.walkable(u.pos.tile()), "{u:?}");
        assert_eq!(u.pos.z, map.height_fixed(u.pos.x, u.pos.y));
    }
}

#[test]
fn commands_are_logged_with_their_tick() {
    let mut s = sim(2);
    s.tick();
    s.submit(0, Command::Stop { units: vec![] });
    assert_eq!(s.log().len(), 1);
    assert_eq!(s.log()[0].tick, 1);
}

/// Two armies of `per_player` units cross a `size` map. Returns the average and worst tick
/// time, the tick by which every unit has stopped, and how many were moving one second (20
/// ticks) after the order compared with the most ever moving at once.
fn march(size: u32, per_player: u32, ticks: u32) -> (Duration, Duration, Option<u32>, (usize, usize)) {
    let mut s = Sim::new(Arc::new(TileMap::generate(size, size, 0x5AEC_0001)));
    s.spawn_start_units(per_player);
    let (a, b) = (ids(&mut s, 0), ids(&mut s, 1));
    assert_eq!(a.len() + b.len(), 2 * per_player as usize);
    let (near, far) = (size as i32 / 4, size as i32 * 3 / 4);
    s.submit(
        0,
        Command::Move {
            units: a,
            target: TilePos::new(far, far),
        },
    );
    s.submit(
        1,
        Command::Move {
            units: b,
            target: TilePos::new(near, near),
        },
    );
    let (mut times, mut settled, mut started) = (Vec::new(), None, (0, 0));
    for tick in 0..ticks {
        let t = Instant::now();
        s.tick();
        times.push(t.elapsed());
        let moving = s.units().iter().filter(|u| u.moving).count();
        if tick == 20 {
            started.0 = moving;
        }
        started.1 = started.1.max(moving);
        if settled.is_none() && tick > 0 && moving == 0 {
            settled = Some(tick);
        }
    }
    let avg = times.iter().sum::<Duration>() / times.len() as u32;
    (avg, times.iter().max().copied().unwrap_or_default(), settled, started)
}

/// Phase 2 exit criterion: 500 units moving at < 5 ms per tick.
/// Run with `cargo test -p saecula-sim --release -- --ignored --nocapture`.
#[test]
#[ignore = "timing; run in release"]
fn perf_500_units() {
    let (avg, max, ..) = march(128, 250, 400);
    println!("500 units: avg {avg:?}, worst {max:?} per tick");
    assert!(max < Duration::from_millis(5), "worst tick {max:?}");
}

// Phase 6a exit criterion: 4000 units cross a 256 map; ticks stay far inside the 50 ms budget,
/// nearly every unit starts within a second (flow fields), and the armies arrive.
#[test]
#[ignore = "timing; run in release"]
fn perf_4000_units() {
    let (avg, max, settled, (started, peak)) = march(256, 2000, 4800);
    println!(
        "4000 units: avg {avg:?}, worst {max:?} per tick; {started} of {peak} moving after 1 s; all stopped at tick {settled:?}"
    );
    assert!(started * 10 >= peak * 9, "most units start within a second");
    assert!(
        avg < Duration::from_millis(5) && max < Duration::from_millis(25),
        "avg {avg:?} worst {max:?}"
    );
    assert!(settled.is_some_and(|t| t < 4800), "still walking after 4 minutes");
}
