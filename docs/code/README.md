# Code documentation

How the code is organised, crate by crate. For the *why* behind the big decisions, see
[`../ARCHITECTURE.md`](../ARCHITECTURE.md); for what comes next, [`../ROADMAP.md`](../ROADMAP.md).

| Page | Covers |
|---|---|
| [math.md](math.md) | `saecula-math`: fixed-point positions, isometric projection |
| [world.md](world.md) | `saecula-world`: tile map, generation, height queries, picking |
| [pathfinding.md](pathfinding.md) | `saecula-pathfinding`: deterministic grid A* |
| [data.md](data.md) | `saecula-data`: JSON unit/building/node definitions |
| [sim.md](sim.md) | `saecula-sim`: ECS simulation, gameplay, commands, hashing, replays |
| [ai.md](ai.md) | `saecula-ai` and `apps/headless`: computer opponent, AI-vs-AI runner |
| [net.md](net.md) | `saecula-net` and `apps/relay`: lockstep session, transports, relay |
| [render.md](render.md) | `saecula-render`: wgpu setup, terrain, sprites, buildings, egui pass |
| [app.md](app.md) | `apps/saecula`: main loop, input, selection, HUD, dev overlay |
| [testing.md](testing.md) | Test layout, determinism tests, performance test |
| [builds.md](builds.md) | Dev vs prod builds, scripts, CI, Linux readiness |

## Dependency graph

```text
apps/saecula ──► render ──► world ──► math
      │                       ▲
      ├──► ai ──► sim ────────┤
      └─────────► sim ──► data
                   └─► pathfinding ──► math
apps/headless ──► ai
apps/saecula ──► net ──► sim      apps/relay ──► net
```

`render` never depends on `sim`: the app turns sim state into plain draw data.

## Coordinate spaces

| Space | Units | Used by |
|---|---|---|
| Fixed-point world (`WorldPos`) | 1 tile = 1024 sub-units, `i32` | sim |
| Tile space | tiles as `f32` (`Vec3`, z = height levels) | render, picking |
| World-screen | pixels at zoom 1, y down (`iso::world_to_screen`) | meshes, camera, selection |
| Window | physical pixels, origin top-left | input |
| egui points | window px / pixels-per-point | HUD |
