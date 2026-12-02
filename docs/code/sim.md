# saecula-sim

The deterministic lockstep simulation. A `bevy_ecs` `World` is advanced at 20 Hz by a
single-threaded, fully chained `Schedule`. Integer math only. Game numbers come from
`saecula-data` (see [data.md](data.md)).

| File | Contents |
|---|---|
| `src/lib.rs` | constants: `TICK_HZ`, `MAX_PLAYERS` (8), `map_size(players)`, `PATH_BUDGET`, `SPREAD_RADIUS`, `MAX_QUEUE` |
| `src/command.rs` | `PlayerId`, `ObjectId`, `Command` (`Move`, `Stop`, `Target`, `Place`, `Train`, `Advance`, `Research`), `LoggedCommand` |
| `src/sim.rs` | `Sim`: `new`, `submit`, `tick`, `stock`, `winner`, `can_place`, `reachable`, `area_free` |
| `src/progress.rs` | `Queued` (unit, age or tech in a building queue); per-player age and techs; `Sim::age`, `Sim::techs`, `Sim::civ`, `Sim::set_civ` |
| `src/setup.rs` | `Sim::setup_match(seed, players)`: up to 8 town centers on spread anchors, workers, berries, forests, start stock; `setup_custom(seed, players, nodes)`: the same bases plus an editor map's hand-placed resources |
| `src/minerals.rs` | stone, gold and iron deposits by every hall (2-4 of each by map size), rare wild nodes across the map |
| `src/view.rs` | read-only views for the app and AI: `UnitView`, `BuildingView`, `NodeView`, `Activity` |
| `src/spawn.rs` | bundles for units, buildings and nodes; `spread` (free tiles around a point) |
| `src/map.rs` | `Map`: terrain + occupancy + region labels (`relabel`, `region_near`, `can_place`) |
| `src/geometry.rs` | `Shape` (point or footprint), distances, `approach` (a free tile next to a target) |
| `src/hash.rs` | `Fnv` (FNV-1a 64) and `Sim::state_hash` |
| `src/replay.rs` | `Replay` (serde): map (generated, or `custom: Option<MapFile>`), players, setup civs, command log; `of(sim, ...)` (a save: civs picked in the match stay in the log), `sim()` re-simulates, `run()` → final hash |
| `src/components.rs` | private components: `Owner`, `Position`, `Movement`, `Health`, `Task`, `Carry`, `Building`, `Production`, `Node`, … |
| `src/resources.rs` | private resources: `GameDefs`, `Players` (stock), `Progresses` (age, techs), `Outcome`, `Pending`, `PathQueue`, `ObjectIndex`, `NextId`, `Tick` |
| `src/systems/` | the schedule, in this order: `commands` → `cool_down` → `targeting` → `gather` → `build` → `combat` → `production` (units, ages, techs; validation in `enqueue.rs`) → `income` → `flow` → `pathing` → `movement` → `cleanup` (deaths, then victory) → tick |

## Gameplay rules

- **Gather:** a worker harvests one unit per `gather.ticks_per_unit` ticks (40 = 2 s), carries
  up to `gather.carry` units (15, plus carry bonuses), and delivers to its nearest own drop-off
  (town center). A node takes at most `max_workers` gatherers (berries: 6; counted in id
  order each tick); when a node runs out or is full, the worker looks for another one of the
  same resource within 10 tiles that has room. Nodes have a footprint `size` (a berry bush is
  2×2); `NodeView::size` exposes it.
- **Setup:** each base gets its town center, workers, 2 berry bushes beside the town center (a
  free tile all around each) and a forest; the rest of the map gets forests only. `UnitView::cargo` / `carrying` expose the load.
- **Place / build:** `Place` checks the footprint, that the builders can reach it, and the
  cost. The site is a building with `built = false` that gains HP as workers build it.
- **Train:** a queue of up to 5 per building, paid up front. A finished unit appears at the
  building's front corner. Units and buildings unlock by age.
- **Group moves:** a `Move` of 16+ units shares one flow field (`systems/flow.rs`, resource
  `Flows`); each unit hands over to A* near its own spread tile.
- **Ages:** `Advance` at the town center pays the next age's price and researches it in the
  queue; the new age applies when it finishes. Only one age advance can be queued per player.
- **Techs:** `Research` at the tech's building, once its age is reached; each is researched once.
  Hp bonuses also raise existing units; damage and carry bonuses apply from then on.
- **Civs:** `set_civ` (at setup, or through `Command::ChooseCiv` during the match, applied at
  the start of `tick`; once per player) grants the civ's bonus tech, its extra resources and its
  hp bonus on units already standing. Unique units need the civ.
- **Income:** complete buildings with `income` (farm, lumber camp) pay their owner every
  `income_ticks` (5 s).
- **Combat:** soldiers scan every 10 ticks for the nearest enemy unit in sight (or a
  building when idle) and hit on a cooldown. Workers fight only when ordered.
- **Victory:** the last player who still has buildings wins.

## Determinism rules

- No floats, no `HashMap`/`HashSet` (banned by `crates/sim/clippy.toml`), no clocks.
- Order-dependent work iterates `ObjectIndex` (`ObjectId` order), never `Entity`.
- `bevy_ecs` is built without `multi_threaded`.
- `state_hash` encodes everything gameplay depends on, using an explicit encoding (no
  `Debug` strings).

## Regions

`Map` labels 8-connected walkable regions, counting buildings and trees as blocked. It
relabels after setup, placement and removals. This makes reachability an O(1) check. Trees
are placed on a 2×2 lattice, so forests never wall anything in.

## Performance

`cargo test -p saecula-sim --release -- --ignored --nocapture` runs the benchmarks: 500 units
on 128×128 (avg 0.03 ms/tick, worst 1.5 ms) and 4000 on 256×256 (avg 0.17 ms, worst 5.2 ms,
all moving within a second thanks to flow fields).

Tests: `tests/crates/sim/src/` (fixtures in `support.rs`).
