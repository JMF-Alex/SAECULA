# saecula-data

Game definitions loaded from JSON: ages, units, buildings, techs, resource nodes, gathering
and income rates, and the match start. The sim, the AI and the HUD read the same `Defs`.

| File | Contents |
|---|---|
| `src/lib.rs` | re-exports; `BUILTIN_JSON` (embeds `assets/data/defs.json`) |
| `src/defs.rs` | `Defs`, `UnitDef`, `BuildingDef`, `NodeDef`, `Gather`, `Start`, `Attack`; id newtypes `UnitKindId`, `BuildingKindId`, `NodeKindId` (`u8` indexes) |
| `src/load/mod.rs` | `Defs::from_json`: strict parsing (`deny_unknown_fields`), names resolved to ids, duplicates and dangling names rejected |
| `src/load/raw.rs` | the JSON shapes |
| `src/load/progress.rs` | resolving ages and techs |
| `src/progress.rs` | `AgeDef`, `TechDef`, `TechId`, `TechSet` (a bit per tech, max 64), `Bonus`; `CivDef`, `CivId`, `civ_allows`; `Defs::bonus`, `Defs::carry`, `max_age` |
| `src/resource.rs` | `Resource { Food, Wood, Stone, Gold, Iron }` with `name`, `Cost` (one field per resource) with `covers`, `pay`, `add`, `get` |
| `src/error.rs` | `DataError` |

## Ages and techs

- `ages`: 14 entries, in order. Age 0 is free; advancing into age `n` costs `ages[n].cost` and
  `research_ticks`, at the start building (town center).
- Units and buildings have an `age` (default 0): the age that unlocks them.
- `gather`: `ticks_per_unit` (40: one unit per 2 s) and `carry` (15: a worker's inventory).
- `nodes`: `name`, `resource`, `amount` (berries 1000, tree 500), optional `size` (footprint
  side in tiles, 1 to 4; berries: 2) and `max_workers` (most gatherers at once; 0 or missing:
  no limit; berries: 6).
- `techs`: researched once at building `at`, from age `age`. `hp` and `damage` add to the
  listed `units`; `carry` adds to every worker's load.
- Each unit has a `look` (sprite name for the renderer, e.g. `"cavalry"`); purely visual.
- `civs`: `start` (extra resources), `bonus` (`units`, `hp`, `damage`, `carry`; loaded as a
  civ-only tech named `<civ>_bonus`), `units` (unique: only this civ trains them).
- Buildings with `income` pay it every `income_ticks` (farm: food, lumber camp: wood), so a
  long match never runs dry.

## Editing balance

Change `assets/data/defs.json` and rebuild; the defs are embedded at compile time, so they
need no file I/O. All numbers are integers. Distances are in sub-units (1 tile = 1024),
speeds in sub-units per tick, and times in ticks (20 per second).

A balance change alters sim behaviour, so the golden replay hash
(`tests/crates/sim/src/replay.rs`) must be re-pinned.

Tests: `tests/crates/data/src/{load/mod,progress,resource}.rs`.
