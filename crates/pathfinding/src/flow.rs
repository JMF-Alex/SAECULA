//! Flow fields: one search from a goal gives every tile its cost to reach it, so a whole army
//! can walk there without one A* search per unit. Same costs and corner rule as A*.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use saecula_math::TilePos;

const STRAIGHT: u32 = 10;
const DIAGONAL: u32 = 14;
/// Neighbour order: fixed, so ties always break the same way.
const DIRS: [(i32, i32); 8] = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)];

/// Unreachable tiles in a field.
pub const UNREACHABLE: u32 = u32::MAX;

/// A `width × height` grid of costs to reach a goal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FlowField {
    width: u32,
    height: u32,
    cost: Vec<u32>,
}

/// May a unit step from `t` by `(dx, dy)`? Diagonals must not cut a blocked corner.
fn can_step(walkable: &impl Fn(TilePos) -> bool, t: TilePos, (dx, dy): (i32, i32)) -> bool {
    walkable(TilePos::new(t.x + dx, t.y + dy))
        && (dx == 0 || dy == 0 || (walkable(TilePos::new(t.x + dx, t.y)) && walkable(TilePos::new(t.x, t.y + dy))))
}

impl FlowField {
    /// Costs from every tile to `goal` (Dijkstra outward from the goal). The goal itself
    /// costs 0 even when it is not walkable, so clicking on a rock still draws units to it.
    pub fn new(width: u32, height: u32, walkable: impl Fn(TilePos) -> bool, goal: TilePos) -> Self {
        let mut f = Self {
            width,
            height,
            cost: vec![UNREACHABLE; (width * height) as usize],
        };
        let Some(g) = f.index(goal) else { return f };
        let inside = |t: TilePos| {
            t.x >= 0 && t.y >= 0 && (t.x as u32) < width && (t.y as u32) < height && (walkable(t) || t == goal)
        };
        let mut open = BinaryHeap::from([Reverse((0, g))]);
        f.cost[g] = 0;
        while let Some(Reverse((c, i))) = open.pop() {
            if c > f.cost[i] {
                continue;
            }
            let t = f.tile(i);
            for (dx, dy) in DIRS {
                // Steps are symmetric, so "can walk n → t" is "can walk t → n".
                if !can_step(&inside, t, (dx, dy)) {
                    continue;
                }
                let n = TilePos::new(t.x + dx, t.y + dy);
                let Some(ni) = f.index(n) else { continue };
                let nc = c + if dx != 0 && dy != 0 { DIAGONAL } else { STRAIGHT };
                if nc < f.cost[ni] {
                    f.cost[ni] = nc;
                    open.push(Reverse((nc, ni)));
                }
            }
        }
        f
    }

    fn index(&self, t: TilePos) -> Option<usize> {
        let ok = t.x >= 0 && t.y >= 0 && (t.x as u32) < self.width && (t.y as u32) < self.height;
        ok.then(|| (t.y as u32 * self.width + t.x as u32) as usize)
    }

    fn tile(&self, i: usize) -> TilePos {
        TilePos::new((i as u32 % self.width) as i32, (i as u32 / self.width) as i32)
    }

    pub fn cost(&self, t: TilePos) -> u32 {
        self.index(t).map_or(UNREACHABLE, |i| self.cost[i])
    }

    /// The next tile downhill from `from` that is walkable now (the map may have changed
    /// since the field was made), or `None` at the goal or when stuck.
    pub fn step(&self, walkable: impl Fn(TilePos) -> bool, from: TilePos) -> Option<TilePos> {
        let here = self.cost(from);
        let mut best = (here, None);
        for d in DIRS {
            let n = TilePos::new(from.x + d.0, from.y + d.1);
            let c = self.cost(n);
            if c < best.0 && can_step(&walkable, from, d) {
                best = (c, Some(n));
            }
        }
        best.1
    }
}

#[cfg(test)]
#[path = "../../../tests/crates/pathfinding/src/flow.rs"]
mod tests;
