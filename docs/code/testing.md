# Testing

## Layout

Every test lives under `tests/`, at the same relative path as the source file it tests:

```text
crates/sim/src/systems/pathing.rs   ←→   tests/crates/sim/src/systems/pathing.rs
apps/saecula/src/selection.rs       ←→   tests/apps/saecula/src/selection.rs
```

The source file pulls the test file in as its `tests` child module, so tests can use private
items with `use super::*;`:

```rust
#[cfg(test)]
#[path = "../../../../tests/crates/sim/src/systems/pathing.rs"]
mod tests;
```

`#[path]` is relative to the folder of the file that declares the module. Shared fixtures
are separate files in the mirrored tree (`tests/crates/sim/src/support.rs`, included from
`crates/sim/src/lib.rs` as `test_support`).

These are unit tests compiled into each crate's test binary; `cargo test --workspace` runs
them all.

## Determinism tests (sim)

- `replay_reproduces_the_live_hash`: a scripted match re-run from its command log gives the
  same state hash.
- `golden_hash`: the scripted match must hash to a pinned constant. Once Linux CI exists,
  this is the cross-platform check (same hash on Windows and Linux). An intentional
  behaviour change means updating the constant in the same commit.

## Performance test

`perf_500_units` is `#[ignore]`d (timing is meaningless in debug builds and noisy on CI):

```sh
cargo test -p saecula-sim --release -- --ignored --nocapture
```

It fails if any tick takes 5 ms or more.

## What is not unit-tested

GPU code (surface, pipelines, drawing) and winit event handling are verified by running the
dev build. See `CLAUDE.md` for how to drive it from a script.
