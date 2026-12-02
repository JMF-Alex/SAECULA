# SAECULA: Game Design

*Every age must fall to the next.* Status: living document. **Decided** items are built or
locked by the architecture; **Proposed** items are direction, open to change.

## 1. Vision

A real-time strategy game about carrying a people through fourteen ages, from the first
settlements to a glass-and-signal future. Each age changes what you can build and how you
fight, so a match plays like a compressed history: you are always racing toward the next age
while your opponents try to make sure you never reach it.

## 2. Pillars

1. **Ages as the spine.** Advancing an age is the biggest decision in a match: a costly,
   visible commitment that changes your units, buildings and look.
2. **Readable at a glance.** Isometric 2.5D, clear silhouettes, strong colour per player and
   per age (see `docs/IDENTITY.md`): parchment and bronze early, steel later, cyan glass late.
3. **Fair, deterministic multiplayer.** Lockstep simulation: every client runs the same match
   from the same commands. Desyncs are bugs, never "netcode feel".
4. **Scale without mush.** Hundreds of units now, thousands later, all individually
   commandable, and still smooth.

## 3. Core loop (Proposed)

Gather resources, then build an economy and army, then advance an age, then use the
new age's power spike to attack or defend. Repeat until one civilisation remains.

## 4. World (Decided)

- Square tile grid seen as a 2:1 isometric diamond, with height: every tile corner has an
  elevation level, so terrain has slopes and plateaus.
- Terrain types: water, grass, dirt, rock. Water and rock are impassable for ground units.
- Maps are generated from a seed with integer noise (identical on every machine).
- Phase 1–2 map: 128×128 tiles.

## 5. Units and control (Decided, Phase 2)

- Left-click selects one of your units; left-drag box-selects; Shift adds to the selection.
- Right-click orders the selection to move. Units spread over nearby free tiles instead of
  stacking, and path around water and rock (8-directional A*).
- `H` halts the selection.
- Camera: WASD / arrows / screen edges / middle-drag to pan, wheel to zoom 0.25×–4×.
- Units walk at 2 tiles per second and follow the terrain height.

## 6. Ages and civilisations (decided, Phase 5a and 5b)

- Fourteen ages, from the Settlement Age to the Signal Age, data-driven. Advancing is
  researched at the town center for a rising price; each age unlocks units, buildings and
  techs (stat upgrades).
- Farms and lumber camps give a steady trickle of food and wood, so late ages stay reachable
  after the map's berries and trees run out.
- Four civilisations share the tech tree; each has a bonus, extra starting resources and one
  unique unit: Riverfolk, Highlanders, Steppe Clans, Glass Republic. Chosen in the menu.
- Ages share sprite "slots" so art can be produced in sets.

## 7. Economy and combat (Decided, Phase 3)

- There are two resources, food (berries) and wood (trees). Gathering limits (tuned in
  `assets/data/defs.json`):
  - a worker gathers **1 unit every 2 seconds** (`gather.ticks_per_unit` = 40 ticks at 20 Hz);
  - a worker's inventory holds **15 units** (`gather.carry`; carry techs and civ bonuses add
    to it); when it is full the worker walks to the **closest own town center** to deposit,
    then goes back;
  - a **berry bush is one object covering 2×2 tiles** (`nodes[].size`) with 1000 food; at
    most **6 workers gather one bush** at a time (`nodes[].max_workers`; trees have no
    limit); extra workers move to another bush within 10 tiles, or stand idle;
  - a **tree holds 500 wood** and covers one tile;
  - every player starts with **2 berry bushes next to their town center** and 2-4 (by map
    size) **stone, gold and iron deposits** of 500 000 each (2×2); rarely a lone bush or
    deposit appears in the wild; food beyond that comes from farms.
  - The HUD shows each worker's inventory (amount and resource).
- Buildings are placed on the tile grid and built by workers. Units are trained in queues of
  up to 5.
- Workers are weak fighters. Spearmen are sturdy melee units. Archers are fragile and fight
  at range.
- The computer opponent issues the same commands a player does.
- You win when the enemy has no buildings left.
- All numbers are in `assets/data/defs.json`.

## 8. Multiplayer (Decided, Phase 4)

- 2–8 players, deterministic lockstep, host-ordered turns, works without port forwarding
  (Steam relay first, self-hosted relay as fallback). Single-player uses the same path.
- Replays are the seed plus the command log, so they are tiny and exact.

## 9. Art and audio (Proposed, Phase 5)

- 2D sprites (not 3D models) in texture atlases, with sprite-sheet animations.
- Current units are placeholder two-tone blocks in player colour (bronze vs brick red,
  cyan when selected); terrain is flat colour with slope shading.

## 10. Open questions

- Population cap and resource types.
- Victory conditions beyond conquest (wonders? an "age race" win?).
