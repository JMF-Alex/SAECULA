use saecula_math::TilePos;

use crate::Command;
use crate::test_support::{ids, sim};

#[test]
fn units_never_move_faster_than_their_speed() {
    let mut s = sim(8);
    let speed = s.defs().units.iter().map(|u| u.speed).max().unwrap_or_default();
    let a = ids(&mut s, 0);
    s.submit(
        0,
        Command::Move {
            units: a,
            target: TilePos::new(48, 48),
        },
    );
    let mut prev = s.units();
    for _ in 0..100 {
        s.tick();
        let now = s.units();
        for (p, n) in prev.iter().zip(&now) {
            let (dx, dy) = (i64::from(n.pos.x - p.pos.x), i64::from(n.pos.y - p.pos.y));
            assert!((dx * dx + dy * dy).isqrt() <= i64::from(speed), "{p:?} -> {n:?}");
        }
        prev = now;
    }
}
