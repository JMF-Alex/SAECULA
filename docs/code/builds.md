# Builds

## Dev and prod

| | Dev | Prod |
|---|---|---|
| Command | `scripts/dev.ps1` (`cargo run -p saecula --features dev`) | `scripts/prod.ps1` (`cargo build --release -p saecula`, then packaged) |
| Cargo profile | `dev` (own crates opt-level 1, deps opt-level 2) | `release` (thin LTO, 1 codegen unit, stripped) |
| Console window (Windows) | yes | no (`windows_subsystem = "windows"`) |
| Logs | stderr | `saecula.log` next to the executable |
| Config/log folder | working directory (repo root) | executable's folder |
| F3 debug overlay, click logging | yes | not compiled in |
| Output | `target/debug/saecula.exe` | `dist/saecula/` (exe + `saecula.toml`) |

`RUST_LOG` overrides the log filter in both builds.

## CI

`.github/workflows/ci.yml` runs on Windows: fmt check, clippy for the prod feature set,
clippy for the dev feature set, and all tests.

## Linux readiness

Linux is not a target yet, but the code is kept portable:

- No Windows-only APIs; `windows_subsystem` is behind `cfg(windows)`.
- Paths use `std::path`; `base_dir()` uses `current_exe()`, which works on both.
- wgpu gets the window's display handle, which GLES/Wayland requires on Linux.
- winit is built with its default features (X11 and Wayland).
- Every script has a `.sh` twin.

To enable Linux: add `ubuntu-latest` to the CI matrix. The golden hash test then checks
cross-platform determinism. Building may need system packages for windowing (e.g.
`libxkbcommon-dev`, `libwayland-dev`).
