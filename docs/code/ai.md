# saecula-ai and apps/headless

A deterministic computer opponent. It reads the public sim views and issues ordinary
`Command`s, exactly like a human player, so it never touches sim internals.

| File | Contents |
|---|---|
| `src/lib.rs` | `Ai::new(player)`, `Ai::update(&mut Sim)` (thinks every 20 ticks, offset per player) |
| `src/world.rs` | `World`: a per-think snapshot of the AI's units, buildings, stock and visible nodes |
| `src/economy.rs` | train workers up to 16, put up the next wanted building (barracks, farms, lumber camps, stable, workshop as ages unlock them), split workers between food and wood (more to wood when food piles up) |
| `src/progress.rs` | advance ages (with 10+ workers), research unlocked techs, keep a reserve for the next age once 4 soldiers guard the base |
| `src/military.rs` | train the newest unlocked tier its civ may train (fewest kind first) without touching the reserve; attack with 8 + age idle soldiers (never, for `Ai::peaceful`) |
| `src/runner.rs` | `run_match(size, seed, players, max_ticks) -> MatchResult { winner, ticks, hash }` (free for all, civs from the seed), `run_custom(map_file, seed, players, max_ticks)`, `random_civ` |

The AI uses no randomness, so the same seed always plays out the same game. Building spots
and resource nodes must be reachable from home (`Sim::reachable`).

## Headless runner

```sh
cargo run --release -p saecula-headless -- [first_seed] [matches]
```

This plays AI-vs-AI matches on a 128×128 map and prints the winner, the game time, the final
hash and the real time for each. A match takes about 0.1–0.3 s.

Tests: `tests/crates/ai/src/{lib,runner}.rs`. `ai_climbs_every_age` (ignored, run with `--release -- --ignored`)
plays two peaceful AIs for up to an hour of game time until one reaches the last age (about 43 min).
