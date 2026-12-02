# AGENTS.md

Instructions for AI coding agents (and humans) working in this repo. `CLAUDE.md` imports this file.

## Project

SAECULA: a 2.5D isometric RTS in Rust (wgpu + winit + `bevy_ecs`), deterministic lockstep
multiplayer planned. Read `docs/ROADMAP.md` for the current phase and `docs/ARCHITECTURE.md` for
the decisions (ADRs). Per-crate code docs are in `docs/code/`.

## Commands

```sh
./scripts/dev.ps1                      # run the dev build (console, F3 overlay)   [.sh on Linux]
./scripts/prod.ps1                     # build + package the prod build into dist/saecula/
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings                 # prod feature set
cargo clippy --workspace --all-targets --all-features -- -D warnings  # dev feature set
cargo test --workspace --all-features
cargo test -p saecula-sim --release -- --ignored --nocapture          # 500-unit timing test
```

All of these must pass before work is considered done. CI runs the first four on Windows.

## Layout

```text
apps/saecula/        binary: app/ (winit, screens), menu/ (menu, lobby, settings), game/ (match, picking, orders, saves), editor/ (map editor), input/, ui/ (HUD), audio/ (sound), platform/
apps/headless/       AI-vs-AI match runner, no window
apps/relay/          UDP relay server (rooms, no port forwarding)
crates/math/         fixed-point positions, isometric projection
crates/world/        tile map, terrain generation, picking
crates/data/         JSON game definitions (assets/data/defs.json)
crates/pathfinding/  deterministic grid A*
crates/sim/          bevy_ecs simulation: commands, gameplay systems, state hash, replays
crates/ai/           deterministic computer opponent
crates/net/          lockstep session, transports (loopback, UDP, relay)
crates/render/       wgpu renderer: terrain chunks, sprites, buildings, outlines, egui pass
tests/               ALL tests, mirroring source paths (see below)
docs/                architecture, roadmap, identity, code docs
scripts/             dev/prod scripts (.ps1 + .sh)
```

## Rules

1. **Tests live in `tests/`, mirroring the source path.** Tests for `crates/sim/src/hash.rs`
   go in `tests/crates/sim/src/hash.rs`. The source file includes them as a child module so
   they can test private items:
   ```rust
   #[cfg(test)]
   #[path = "../../../tests/crates/sim/src/hash.rs"]
   mod tests;
   ```
   The path is relative to the source file's folder, so files in a subfolder need one more `../`.
   Never put `mod tests { ... }` inline in source files. Shared fixtures go in a `support.rs`
   next to the tests (see `tests/crates/sim/src/support.rs`).
2. **Determinism in `crates/sim` is sacred.** No floats, no `HashMap`/`HashSet` (clippy bans
   them there), no wall-clock time, no thread-dependent order. Iterate units by `ObjectId`.
   The only input is `Command`. If you change sim behaviour on purpose, the golden hash test
   (`tests/crates/sim/src/replay.rs`) fails: update the constant and say so in the commit.
3. **The renderer never reads sim internals.** The app converts `UnitView`s into `UnitSprite`s.
4. **Small files, organised in folders.** One concern per file, **250 lines max (hard limit 300)**,
   tests included in their own file. When a folder holds more than ~8 files, group them into
   subfolders by feature (e.g. `apps/saecula/src/ui/`, `src/input/`).
5. **Dev vs prod.** Debug-only features go behind `#[cfg(feature = "dev")]` in `apps/saecula`.
   Prod has no console on Windows and logs to `saecula.log` next to the executable.
6. **Portable code.** Windows is the only target right now, but keep the code Linux-ready:
   no Windows-only APIs outside `cfg(windows)`, paths via `std::path`, scripts in both `.ps1`
   and `.sh`.
7. **No `unsafe`** (forbidden workspace-wide).
8. **Dependencies** are declared once in the root `[workspace.dependencies]`. egui-wgpu pins
   the wgpu version; bump wgpu, winit and egui together.
9. Keep comments for the *why*. A known limitation gets a `// shortcut: <limit>, <when to upgrade>` comment.
10. Update `docs/code/` when you change a crate's structure or public API.
