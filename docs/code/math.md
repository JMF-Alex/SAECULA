# saecula-math

Positions and projection shared by every other crate. No dependencies besides `glam`.

| File | Contents |
|---|---|
| `src/pos.rs` | `SUB` (1024 sub-units per tile), `TilePos`, `WorldPos` |
| `src/iso.rs` | `TILE_W`/`TILE_H`/`HEIGHT_PX`, `world_to_screen`, `screen_to_world` |

## `WorldPos` (fixed point, ADR-1)

`WorldPos { x, y, z: i32 }` with 1 tile = `SUB` = 1024. Height uses the same unit, so one
height level is 1024. `tile()` floors toward negative infinity (`div_euclid`).
`to_tiles()` converts to `Vec3` for rendering only, never for the simulation.

## Isometric projection

2:1 diamond, tile 64×32 px at zoom 1, 16 px per height level:

```text
screen.x = (x - y) * 32
screen.y = (x + y) * 16 - z * 16
```

`screen_to_world(s, z)` inverts it for a known height. Picking on raised terrain needs the
heightmap, so it lives in `saecula-world` (`TileMap::pick`).

Tests: `tests/crates/math/src/{pos,iso}.rs`.
