//! Grid A*: integer costs, stable tie-breaking, no floats, so results match on every platform.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use saecula_math::TilePos;

const STRAIGHT: u32 = 10;
const DIAGONAL: u32 = 14;

/// Octile distance in the same units as the step costs.
fn heuristic(a: TilePos, b: TilePos) -> u32 {
    let (dx, dy) = (a.x.abs_diff(b.x), a.y.abs_diff(b.y));
    STRAIGHT * dx.max(dy) + (DIAGONAL - STRAIGHT) * dx.min(dy)
}

/// Finds a path from `start` to `goal` on a `width × height` grid, 8-directional, without
/// cutting blocked corners. Returns the tiles to walk through, excluding `start` and ending at
/// the goal. If the goal is unreachable, the path ends at the reachable tile nearest to it.
/// Returns an empty path when already there (or nothing nearer is reachable).
pub fn find_path(
    width: u32,
    height: u32,
    walkable: impl Fn(TilePos) -> bool,
    start: TilePos,
    goal: TilePos,
) -> Vec<TilePos> {
    let in_bounds = |t: TilePos| t.x >= 0 && t.y >= 0 && (t.x as u32) < width && (t.y as u32) < height;
    if !in_bounds(start) || start == goal {
        return Vec::new();
    }
    let idx = |t: TilePos| (t.y as u32 * width + t.x as u32) as usize;
    let tile = |i: usize| TilePos::new((i as u32 % width) as i32, (i as u32 / width) as i32);
    let n = (width * height) as usize;
    let mut g = vec![u32::MAX; n];
    let mut parent = vec![usize::MAX; n];
    let mut closed = vec![false; n];
    // Ties on f break on h, then on index, so the result never depends on heap internals.
    let mut open = BinaryHeap::new();
    let (s, h0) = (idx(start), heuristic(start, goal));
    g[s] = 0;
    open.push(Reverse((h0, h0, s)));
    let mut best = (h0, s);

    while let Some(Reverse((_, h, i))) = open.pop() {
        if closed[i] {
            continue;
        }
        closed[i] = true;
        if (h, i) < best {
            best = (h, i);
        }
        if h == 0 {
            break;
        }
        let t = tile(i);
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
            let nt = TilePos::new(t.x + dx, t.y + dy);
            if !in_bounds(nt) || !walkable(nt) {
                continue;
            }
            let diagonal = dx != 0 && dy != 0;
            if diagonal && !(walkable(TilePos::new(t.x + dx, t.y)) && walkable(TilePos::new(t.x, t.y + dy))) {
                continue;
            }
            let ng = g[i] + if diagonal { DIAGONAL } else { STRAIGHT };
            let ni = idx(nt);
            if ng < g[ni] {
                g[ni] = ng;
                parent[ni] = i;
                let nh = heuristic(nt, goal);
                open.push(Reverse((ng + nh, nh, ni)));
            }
        }
    }

    let mut path = Vec::new();
    let mut i = best.1;
    while i != s {
        path.push(tile(i));
        i = parent[i];
    }
    path.reverse();
    path
}

#[cfg(test)]
#[path = "../../../tests/crates/pathfinding/src/astar.rs"]
mod tests;
