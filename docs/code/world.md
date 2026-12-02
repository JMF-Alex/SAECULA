# saecula-world

The tile map: terrain types, corner heights, generation and height-aware picking.

| File | Contents |
|---|---|
| `src/lib.rs` | `CHUNK` (32), re-exports |
| `src/terrain.rs` | `Terrain` enum (serde) and `walkable()` |
| `src/map.rs` | `TileMap` storage and queries: `terrain`, `walkable`, `tile_corners`, `height_at` (f32), `height_fixed` (integer) |
| `src/pick.rs` | `TileMap::pick(screen)`: terrain point under a world-screen pixel |
| `src/custom.rs` | `MapFile { map, nodes }` (editor maps, serde) with `validate()` for untrusted files; `TileMap::paint(tile, terrain)` (water sinks corners to sea level, land lifts them) |
| `src/generate/mod.rs` | `TileMap::generate(w, h, seed)` and terrain classification |
| `src/generate/noise.rs` | integer value noise and 4-octave fbm |

## Data model

- Heights are stored per **corner**: `(w+1) × (h+1)` levels (`u8`). Water is level 0.
- Terrain is stored per **tile**: `w × h`.
- Each tile surface is two triangles, (a,b,c) and (a,c,d), split along the a–c diagonal
  (a=(x,y), b=(x+1,y), c=(x+1,y+1), d=(x,y+1)). `height_at`, `height_fixed` and the render
  mesh all use this same split, so units, picking and the drawn terrain always agree.

## Generation

Integer-only noise, so a seed gives the same map on every platform. Raw level =
`fbm * 10 / 65536`, minus the sea level (3), clamped at 0. Classification per tile:
all corners at 0 → water; max ≥ 4 or slope ≥ 2 → rock; second noise → dirt; else grass.

## Picking

Walks down the view ray from above the highest terrain in 1/32-level steps until it hits the
surface, then refines with 12 bisection steps. The first hit from above is the nearest to
the camera, so raised tiles correctly hide tiles behind them.

Tests: `tests/crates/world/src/{map,pick}.rs`, `tests/crates/world/src/generate/{mod,noise}.rs`.
