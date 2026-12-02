# SAECULA: Roadmap

Each phase ends with a build that compiles, passes its tests, and can be played or demoed.

| Phase | Goal | Exit criteria |
|---|---|---|
| **1. Engine foundation** ✅ | Window, wgpu, iso camera, terrain, mouse | See below |
| **2. World & entities** ✅ | Chunks with elevation, bevy_ecs sim at 20 Hz, units, selection, A* movement | 500 units move at < 5 ms/tick; a replay gives an identical hash on Windows and Linux |
| **3. Gameplay** ✅ | Data-driven defs, gathering, placement, construction, production, combat, basic AI | AI-vs-AI headless match finishes; human vs AI playable |
| 4. Multiplayer | Lockstep session, loopback, UDP + relay, serverless peer-to-peer by connection code, lobbies, desync detection | Two machines on different home networks, no port forwarding, finish a match peer-to-peer and through the relay |
| **5. Content** ✅ | 14 ages, civs, tech trees, animations, sound | Full age progression playable |
| **6. Polish** ✅ | Profiling, flow fields, LOD, save/load, map editor, launcher | 4000 units, 8 players stable |

## Phase 1: Engine foundation (detailed)

### Steps

1. **Workspace.** Turn the current `game` package into the `saecula` workspace:
   `apps/saecula`, `crates/{math,world,render}`. Set shared `[workspace.dependencies]`,
   `[workspace.lints]` (clippy pedantic-lite, `unsafe_code = "forbid"` except in render if it
   is ever needed), and `rust-toolchain.toml` pinned to stable.
2. **Window + loop** (`apps/saecula`). Use the winit 0.30 `ApplicationHandler`, handle resize,
   and run a fixed 20 Hz tick accumulator (an empty sim for now) with uncapped rendering.
   Configuration comes from `saecula.toml`: resolution, vsync, and the edge-scroll toggle.
3. **wgpu setup** (`render`). Surface, device, clear pass, and a WGSL pipeline for coloured
   triangles. Errors use `thiserror` and are surfaced with a message. Lost or outdated
   surfaces are handled.
4. **Math** (`math`). `WorldPos` (fixed-point i32), `TilePos`, and
   `iso::world_to_screen` / `screen_to_world`. Unit tests check round-trips and tile corners.
5. **Camera** (`render`). Pan with WASD, the arrow keys, middle-drag, and screen edges. Zoom
   with the mouse wheel (0.25×–4×, centred on the cursor). Clamp to the map bounds. The
   view-projection is a `glam::Mat4` orthographic matrix.
6. **Terrain** (`world` + `render`). A 128×128 tile map with seeded value-noise heights and
   4 terrain types: water, grass, dirt, rock. Placeholder art is per-type flat colours with
   slope shading, so no assets are needed yet. Meshes are built per 32×32 chunk, and only
   visible chunks are drawn.
7. **Mouse interaction.** Picking accounts for height, a diamond highlights the hovered
   tile, and a click logs the tile coordinates and height. An egui overlay (F3) shows FPS,
   frame time, the hovered tile, and the number of drawn chunks.
8. **Docs + scripts.** A README covering how to build and run, `scripts/run.{sh,ps1}`, and a
   CI workflow (`cargo fmt --check`, `clippy -D warnings`, `test`) on Windows and Linux.

### Phase 1 exit criteria

- `cargo run -p saecula` opens a window showing the terrain at ≥ 60 FPS on integrated GPUs.
- Panning, zooming, and edge scrolling work, and the camera stays inside the map.
- The highlighted tile is correct on raised terrain. A unit test covers picking on a slope.
- `cargo test --workspace` and `cargo clippy --workspace -- -D warnings` pass.
- Phase 1 has no simulation logic and no networking, by design.

### Phase 1 dependencies

`wgpu`, `winit`, `glam`, `bytemuck`, `pollster`, `egui` + `egui-wgpu` + `egui-winit`,
`serde` + `toml`, `thiserror`, `log` + `env_logger`. Exact versions are chosen at
implementation time, as the latest mutually compatible set (egui-wgpu pins a wgpu version).

## Phase 2: World & entities (done, 2026-11-28)

Built: `crates/sim` (bevy_ecs, single-threaded chained schedule, integer-only), `crates/pathfinding`
(deterministic A*), 2 × 250 units, click/box selection, move/stop orders, tick interpolation,
dev/prod builds.

- **500 units < 5 ms/tick:** met. About 0.15 ms average and 2.7 ms worst in release
  (`cargo test -p saecula-sim --release -- --ignored`).
- **Identical replay hash on Windows and Linux:** replays and a pinned golden hash are in place
  and pass on Windows. Linux was deferred by decision; enabling it is one line in CI
  (see `docs/code/builds.md`).

Differences from the plan, recorded in `docs/code/sim.md`: FNV-1a instead of xxh3 for the
state hash (no dependency), `Command::Move` targets a `TilePos`, path searches are budgeted
at 16 per tick, and connected-region labels make unreachable goals cheap. Unit-to-unit
collision/separation is not in yet (units get distinct destination tiles instead).

## Phase 6: Polish (done, 2026-11-28)

Split into three parts, each ending in a playable build:

| Part | Scope | Exit criteria |
|---|---|---|
| **6a. Scale** ✅ | Flow fields for group moves, sprite culling, draw counts in the F3 overlay, a 4000-unit benchmark; HUD resource bar along the bottom with drawn icons | 4000 units march with ticks far under budget and nearly all start within a second |
| **6b. Eight players and saves** ✅ | Up to 8 players (start positions, colours, lobby, AIs), save and load a match (setup + command log, re-simulated) | An 8-player AI match finishes; a loaded save reaches the same hash |
| **6c. Tools** ✅ | Map editor (paint terrain, place resources, save maps), launcher/settings screen (resolution, volume, keys) | A custom map made in the editor is played to the end |

**6a status (2026-11-28):** done.
- `saecula_pathfinding::FlowField`: one Dijkstra from a goal gives every tile its cost (same
  costs and corner rule as A*). A move order for 16 or more units builds one field from the
  nearest reachable spread tile; units step downhill (`systems/flow.rs`) and hand over to A*
  within 4 tiles of their own tile, or if a new building blocks the way. Fields are freed
  when no unit follows them. Small groups still use A*, so the golden hash did not change.
- Benchmark (`perf_4000_units`, release): 4000 units on 256×256, avg 0.17 ms and worst 5.2 ms
  per tick; every unit that can move is moving one second after the order (was 16 per tick,
  about 12 s for the last one). 500 units: avg 0.03 ms.
- The app culls off-screen sprites; F3 shows drawn chunks and sprites.
- Resource bar: bottom edge, full width, painted icons (flag, hourglass, berries, log,
  person); the selection panel sits above it.
- Shortcut: no LOD beyond culling (sprites are already one quad each); revisit if the GPU
  ever shows up in profiles. No unit separation: followers of one field share lanes.

**6b status (2026-11-28):** done.
- Up to 8 players, free for all: `setup_match(seed, players)` places bases on spread-out
  anchors (the first two face each other as before); the map grows with the count
  (`map_size`: 128, 160 or 192). Eight player colours. The menu picks 1-7 computer opponents
  and how many players a hosted LAN or relay game waits for (peer-to-peer stays 2).
  `saecula-headless [seed] [n] [players]` runs N-player AI matches.
- Saves: the HUD Save button (games against the computer) writes `saecula.sav` next to the
  game: a postcard `Replay` (map, players, civs, command log, ticks) tagged with the protocol
  version. "Load saved game" re-simulates it and continues through `Session::resume_at`.
- Tests: an 8-player AI match ends with a winner; a loaded save has the same state hash and
  keeps running. Golden hash re-pinned (`0x3245_7cdf_d967_b375`): the sim now keeps 8 stock
  and progress slots, which the hash covers. `PROTOCOL` 5.
- Shortcuts: one save slot, single player only; computer opponents restart their plans
  after a load.

**6c status (2026-11-28):** done.
- Map editor (main menu → Map editor): brushes for grass, dirt, rock, water, trees, berries
  and erase, with a size slider; new generated or flat maps (96-192 tiles); save and open
  `maps/<name>.map` (postcard `MapFile` with a format tag, validated on load; names cannot
  leave the folder). Start positions stay automatic, so every map takes 2-8 players.
- Playing a custom map: the menu's Map picker (vs the computer). `Sim::setup_custom` places
  the usual bases, then the map's resources; `Replay.custom` carries the map, so saves of
  custom-map games load. The golden hash did not change.
- Settings (main menu → Settings): window size, fullscreen, vsync (on restart), effects and
  music volume (live), edge scroll, rebindable scroll and stop keys. "Done" writes
  `saecula.toml` (which now also keeps the menu's civ, opponents and map choices).
- Exit test: `a_map_made_in_the_editor_is_played_to_the_end` paints a lake, rock and
  resources with the editor brushes, saves and reopens the file, and an AI match on it ends
  with a winner.
- Shortcuts: custom maps are single player only (the map is not sent to peers); the editor
  rebuilds all terrain chunks per stroke; no height brush and no undo.

## Phase 5: Content (done, 2026-11-28)

Split into three parts, each ending in a playable build:

| Part | Scope | Exit criteria |
|---|---|---|
| **5a. Ages and tech** ✅ | 14 ages with advancement at the town center, age-locked units and buildings, a tech tree of stat upgrades, farms and lumber camps (income), HUD for all of it, AI that advances and researches | Every age is reachable in a match; AIs climb to the last age |
| **5b. Civilisations** ✅ | Civ definitions with bonuses and unique units; choosing a civ in the menu and lobby; the AI picks one | Two different civs play a full match |
| **5c. Art and sound** ✅ | Sprite atlases and animations replacing the blocks, per-age looks, sound effects and music | A match looks and sounds like the game, not a prototype |

**5c status (2026-11-28):** done. All art and sound is generated by our own code (no asset files, no
licences).
- `crates/render/src/atlas/`: a 13-look pixel-art atlas (24×24 frames: idle, two walk frames,
  an action frame) drawn in code at startup; team pixels are tinted per player by a new
  textured sprite pipeline. Units pick a look via `"look"` in `defs.json`; facing follows the
  last walk direction.
- Buildings: walls, a team-coloured trim band, a door, and per-era materials (timber and
  thatch, stone and tile, brick and slate, then concrete with flat roofs).
- `apps/saecula/src/audio/`: cpal output, a mixer, nine synthesised effects (select, order,
  trained, built, age, hit, death, victory, defeat) and a 48-second composed music loop;
  cues come from snapshot changes (fights and deaths only when on screen, throttled).
  `volume` and `music` in `saecula.toml`. No device: the game runs silent.
- Shortcut: legionary and clansman share the swordsman look, knight the horseman look;
  sprites are generated, not painted (a PNG with the same layout could replace them).

**5b status (2026-11-28):** done.
- Four civs in `defs.json`: Riverfolk (workers carry +3, +150 food, chariot), Highlanders
  (infantry +15 hp, +100 wood, clansman), Steppe Clans (cavalry +3 damage, +50/+50, horse
  archer), Glass Republic (ranged +3 damage, +100 wood, sharpshooter).
- A civ bonus is a hidden civ-only tech granted by `Sim::set_civ` at match start, so it uses
  the tech maths; unique units are trainable only by their civ.
- Civs are match setup, not commands: `Hello` carries the player's pick, `Welcome` lists every
  slot's civ, replays store them. `PROTOCOL` 4; golden hash re-pinned (the civ is hashed).
- Menu picker (or `civ` in `saecula.toml`; empty = random); the HUD shows your civ. AIs get
  a civ from the match seed (`saecula_ai::random_civ`), the same on every peer.
- Tests: different civs finish an AI-vs-AI match; civ bonuses, starting resources and unique
  units in the sim; civs exchanged in the lobby.
- Shortcut: one bonus and one unique unit per civ; balance is untested beyond AI matches.

**5a status (2026-11-28):** done.
- Data: 14 ages (Settlement to Signal), 12 units across them (worker to drone), 6 buildings
  (farm, lumber camp, stable, workshop are new), 10 techs. All in `assets/data/defs.json`.
- Sim: `Advance` and `Research` commands go through the building queue; checks live in
  `systems/enqueue.rs`. Every age is reachable in order (test).
- Balance: town center 1200 to 4000 hp and barracks 600 to 1200 hp, so a first rush no longer
  ends a match in 4 minutes. Golden hash re-pinned, `PROTOCOL` 3.
- AI: advances, researches, saves for the next age, builds what each age unlocks. Two peaceful
  AIs reach the Signal Age in about 43 minutes (ignored test); a normal AI-vs-AI match on a
  64 map ends around minute 14, in age 4 or 5.
- Shortcuts: one new unit or so per age (not full per-age tiers), techs are plain stat bonuses,
  and the AI rarely researches stable and workshop techs.

## Phase 4: Multiplayer (done, 2026-11-28; exit criteria need a real two-network test)

Split into three parts, each ending in a playable build:

| Part | Scope | Exit criteria |
|---|---|---|
| **4a. Lockstep core** ✅ | `crates/net`: protocol, `Transport` trait, loopback + UDP (direct and via relay), host-ordered lockstep session, desync detection; `apps/relay`; single-player runs through the session; `--host` / `--join` from the command line | Two processes finish a match over localhost, both direct and through the relay, with matching hashes; an AI-vs-AI match over a lossy loopback ends identical on both peers |
| **4b. Lobby and resilience** ✅ | In-game menu and lobby screen (host, join by room code), UDP hole punching with relay fallback, stall dialog, player drop and reconnect, adaptive input delay | Two machines on different home networks finish a match through the relay, no port forwarding |
| **4c. Serverless peer-to-peer** ✅ | STUN client (public address from a free public STUN server), connection codes, code-swap screen, direct hole punching with no server of ours | Two machines on different home networks swap codes and finish a match with no server of ours |

**4a status (2026-11-28):** done.
- Tests play full AI-vs-AI matches on real localhost UDP sockets, both direct and through
  the relay, and over a loopback that drops every 3rd packet. Each ends with the same winner
  and hash on both peers.
- A live run with two game processes and the relay binary stayed in lockstep with no stall
  or desync.
- Desync detection is tested by tampering with one peer.
- Changes from ARCHITECTURE: postcard instead of bincode (bincode is unmaintained), a star
  topology (clients talk only to the host), and the relay is a std UDP binary
  (`apps/relay`), not a tokio service.

**4b status (2026-11-28):** done, except the exit criterion, which needs two real home
networks and a public relay.
- Main menu and lobby screen; the command-line options still skip them.
- Hole punching: relayed peers learn each other's public address from the relay and switch to
  a direct path when it opens (verified on localhost: test and a live two-process run),
  falling back to the relay after 3 s of silence.
- Adaptive input delay (2..=10 turns) from the host-measured round trip.
- Stall dialog after 3 s; the host can drop a player, silent players are dropped after 60 s,
  and a dropped or crashed player rejoins and replays the match (tested over loopback).
- Shortcuts: room-code-only access, peers see each other's IP, no host migration.

**4c status (2026-11-28):** done.
- Each player's game asks a public STUN server (default `stun.l.google.com:19302`) for its
  public address and shows it as a 10-character code. Players swap codes and both punch
  through their routers; the host accepts only the code it was given.
- Tested: a full AI match between two peers that connected only by swapped codes (fake
  STUN on localhost); a live run got a real code from Google's STUN server.
- Not verified: two different home networks. Strict (symmetric) NATs, e.g. some mobile
  networks, cannot punch; those players use a relay room. IPv4 only; players behind the
  same router need hairpin support (or a LAN game); rejoining needs a new code swap.
- Steam (identity, invites, Steam Datagram Relay) moved out of phase 4: it is optional and
  comes with a store release.

## Phase 3: Gameplay (done, 2026-11-28)

Built:
- `crates/data`: JSON defs for the worker, spearman and archer; the town center and barracks;
  berries and trees.
- In the sim: gathering, placement, construction, production queues, melee and ranged
  combat, and victory.
- `crates/ai`: economy plus attack waves.
- `apps/headless`.
- The in-game HUD: resources, selection panel, train and build buttons, placement ghost,
  health bars, and the victory or defeat banner.

- **AI-vs-AI headless match finishes:** met. `cargo run --release -p saecula-headless`
  plays seeds 1–12 to a winner in about 0.1–0.3 s each, and a test pins one outcome.
- **Human vs AI playable:** met. The client runs the AI as player 1.

Shortcuts left for later:
- No unit collision.
- No fog of war.
- No farms: food comes from berry clusters only.
- The client uses one fixed map seed.
- Attack waves are simple.
