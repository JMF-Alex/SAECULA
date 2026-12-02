# SAECULA

*Every age must fall to the next.* A 2.5D isometric RTS in Rust (wgpu + winit + bevy_ecs).

**Status:** Phase 5 (content) done: 14 ages, four civilisations, animated pixel-art units, per-age buildings, and synthesised sound and music. Phase 6 (polish) done: flow fields and 4000 units, up to 8 players, save/load, a map editor and a settings screen. Every roadmap phase is built. Play against the computer, or a 2-player game from
the main menu: peer-to-peer by swapping connection codes (no server), by room code through
`saecula-relay`, or by LAN address. In a match: gather
food and wood, climb 14 ages from the Settlement Age to the Signal Age, research techs, train
anything from spearmen to tanks and drones, and destroy the enemy buildings. All gameplay numbers live in `assets/data/defs.json`. Run AI-vs-AI matches
without a window using `cargo run --release -p saecula-headless`.

## Build and run (Windows)

Requires stable Rust (pinned by `rust-toolchain.toml`) and a GPU with Vulkan or DX12.

```powershell
.\scripts\dev.ps1     # dev build: console, F3 debug overlay
.\scripts\prod.ps1    # prod build, packaged into dist\saecula\
```

`saecula.toml` sets resolution, vsync and edge scrolling. See
[docs/code/builds.md](docs/code/builds.md) for the difference between the two builds.

## Controls

| Input | Action |
|---|---|
| Left click / drag | Select your unit / box-select (Shift adds) |
| Right click | Move the selection |
| H | Stop the selection |
| WASD, arrows, screen edges, middle drag | Pan |
| Mouse wheel | Zoom (0.25×–4×) |
| F3 | Debug overlay (dev build only) |

## Documentation

| File | For |
|---|---|
| [DESIGN.md](DESIGN.md) | Game design: vision, pillars, mechanics |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | Technical architecture and decisions (ADRs) |
| [docs/ROADMAP.md](docs/ROADMAP.md) | Phases and exit criteria |
| [docs/IDENTITY.md](docs/IDENTITY.md) | Name, palette, visual direction |
| [docs/code/](docs/code/README.md) | Code docs, crate by crate |
| [AGENTS.md](AGENTS.md) / [CLAUDE.md](CLAUDE.md) | Rules and commands for contributors and AI agents |

## Development

```sh
cargo fmt --all
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
```

Tests live in `tests/`, mirroring the source tree (see [docs/code/testing.md](docs/code/testing.md)).
