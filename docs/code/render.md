# saecula-render

wgpu renderer. It draws plain data (`Scene`) and never reads simulation internals.

| File | Contents |
|---|---|
| `src/lib.rs` | re-exports: `Camera`, `Renderer`, `Scene`, `EguiFrame`, `UnitSprite`, `RenderError`, sprite size |
| `src/renderer/mod.rs` | `Renderer`, `Scene { camera, map, sprites, buildings, outlines }`, `EguiFrame`; frame orchestration |
| `src/renderer/world_pass.rs`, `egui_pass.rs` | the two render passes |
| `src/camera.rs` | `Camera`: pan, zoom at cursor (0.25×–4×), clamp to map diamond, ortho matrix |
| `src/terrain.rs` | per-chunk terrain meshes, slope shading, quad index pattern |
| `src/units.rs` | `UnitSprite` (pos, size, tint, `Look`, frame, flip): units, trees, bushes as textured upright quads; `SpriteVertex` |
| `src/atlas/` | `Look`; the pixel-art atlas drawn in code (`canvas.rs`, `people.rs`, `machines.rs`, `nature.rs` for trees, bushes and ore piles with 4 variant frames): one row per look, 4 frames of 24×24; team pixels have alpha 128 |
| `src/buildings.rs` | `BuildingSprite`: walls, team trim band, door, flat or pitched roof (materials chosen by the app) |
| `src/outline.rs` | `Outline`: footprint diamonds (hover, placement ghost, selected building), drawn on top |
| `src/vertex.rs` | `Vertex` (pos xy + depth, linear colour), `depth()`, `srgb_to_linear` |
| `src/error.rs` | `RenderError` (thiserror) |
| `src/gpu/context.rs` | `Gpu`: instance, adapter, device, surface; resize; acquire with lost/outdated recovery |
| `src/gpu/pipeline.rs` | `Pipelines` (depth-tested triangles, on-top line lists), depth texture |
| `src/gpu/buffer.rs` | `DynamicBuffer`: per-frame vertex buffer that doubles when outgrown |
| `src/gpu/sprites.rs`, `src/shaders/sprite.wgsl` | atlas texture (nearest sampling) and the sprite pipeline: discard clear texels, tint team texels |
| `src/shaders/coloured.wgsl` | untextured geometry: terrain, buildings, outlines |

## Frame

1. Upload egui texture deltas (always, even if the frame is skipped: egui 0.37 asserts that
   every delta is applied).
2. Acquire the surface texture (skip the frame on timeout/occluded; reconfigure if outdated;
   recreate the surface if lost).
3. World pass through an **sRGB view**: terrain chunks inside the camera rectangle, buildings,
   atlas sprites, then the outlines with no depth test.
4. egui pass through the **non-sRGB view** of the same texture (what egui expects).
5. Free egui textures.

## Depth

Depth = `1 - (x + y) / (w + h + 2)` in tile space. Along any view ray, `x + y` grows toward
the viewer, so a plain depth test sorts terrain and sprites. Sprites use the depth of
`x + y + 0.5` so they draw over the ground they stand on.

## Culling

Each 32×32 chunk stores its world-screen bounding box (including height). Only chunks that
overlap `Camera::visible_rect` are drawn.

Tests: `tests/crates/render/src/{camera,terrain,units,buildings,vertex,atlas/mod}.rs` (CPU-side only; GPU code is
checked by running the app).
