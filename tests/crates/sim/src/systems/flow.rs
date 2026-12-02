use std::sync::Arc;

use saecula_math::TilePos;
use saecula_world::TileMap;

use super::*;
use crate::test_support::ids;
use crate::{Command, Sim};

fn army(per_player: u32) -> (Sim, Vec<crate::ObjectId>) {
    let mut s = Sim::new(Arc::new(TileMap::generate(128, 128, 0x5AEC_0001)));
    s.spawn_start_units(per_player);
    let a = ids(&mut s, 0);
    (s, a)
}

fn moving(s: &mut Sim) -> usize {
    s.units().iter().filter(|u| u.owner == 0 && u.moving).count()
}

#[test]
fn a_big_group_starts_moving_at_once_and_arrives() {
    let (mut s, a) = army(200);
    let target = TilePos::new(96, 96);
    s.submit(
        0,
        Command::Move {
            units: a.clone(),
            target,
        },
    );
    s.tick();
    s.tick();
    // A* alone would start only PATH_BUDGET units per tick.
    assert!(moving(&mut s) > 150, "{} moving", moving(&mut s));
    assert_eq!(s.world.resource::<Flows>().len(), 1);
    for _ in 0..2400 {
        s.tick();
    }
    assert_eq!(moving(&mut s), 0);
    assert_eq!(s.world.resource::<Flows>().len(), 0, "the field is freed");
    let near = s.units().iter().filter(|u| u.owner == 0).all(|u| {
        let t = u.pos.tile();
        (t.x - target.x).abs().max((t.y - target.y).abs()) <= crate::SPREAD_RADIUS
    });
    assert!(near, "every unit ends around the target");
}

#[test]
fn small_groups_and_stopped_units_use_no_field() {
    let (mut s, a) = army(200);
    s.submit(
        0,
        Command::Move {
            units: a[..FLOW_MIN - 1].to_vec(),
            target: TilePos::new(96, 96),
        },
    );
    s.tick();
    assert_eq!(s.world.resource::<Flows>().len(), 0);
    s.submit(
        0,
        Command::Move {
            units: a.clone(),
            target: TilePos::new(96, 96),
        },
    );
    s.tick();
    s.submit(0, Command::Stop { units: a });
    s.tick();
    s.tick();
    assert_eq!(moving(&mut s), 0);
    assert_eq!(s.world.resource::<Flows>().len(), 0);
}

#[test]
fn flow_matches_are_deterministic() {
    let run = || {
        let (mut s, a) = army(300);
        s.submit(
            0,
            Command::Move {
                units: a,
                target: TilePos::new(90, 100),
            },
        );
        for _ in 0..600 {
            s.tick();
        }
        s.state_hash()
    };
    assert_eq!(run(), run());
}
