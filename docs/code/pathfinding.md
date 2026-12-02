# saecula-pathfinding

| File | Contents |
|---|---|
| `src/astar.rs` | `find_path(width, height, walkable, start, goal) -> Vec<TilePos>` |
| `src/flow.rs` | `FlowField::new(width, height, walkable, goal)`, `cost`, `step` (next tile downhill, walkable now), `UNREACHABLE` |

## Behaviour

- 8-directional grid, costs 10 (straight) and 14 (diagonal), octile heuristic. All integer.
- No corner cutting: a diagonal step needs both adjacent orthogonal tiles walkable.
- Deterministic: heap ties break on `(f, h, index)`, never on heap internals.
- Returns the tiles to walk, excluding `start`, ending at `goal`.
- Unreachable goal: the path ends at the reachable tile with the smallest heuristic. The sim
  avoids that full flood by checking connected regions first (see [sim.md](sim.md)).
- `walkable` is a closure, so the crate does not depend on `saecula-world`.

Cost: about 0.15–0.25 ms for a cross-map search on 128×128 around a large lake (release).

Flow fields: one Dijkstra from the goal (the goal counts as walkable, so a blocked goal still
draws units next to it); `step` picks the cheapest neighbour in a fixed order. Building two
256×256 fields fits in the 5.2 ms worst tick of the 4000-unit benchmark (release).

Tests: `tests/crates/pathfinding/src/{astar,flow}.rs`.
