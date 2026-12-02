# SAECULA: Architecture

Status: proposal, written before Phase 1. Decisions marked **ADR-n** are explained in §9.

## 1. Requirements summary

- A 2D isometric RTS with height (2.5D), 14 data-driven ages, hundreds of units now and
  thousands later, 2 to 8 players.
- **Deterministic lockstep.** Peers exchange commands, never world state. The game must work
  through ordinary NAT with no port forwarding: Steam Datagram Relay first, then a
  self-hosted relay.
- **Custom engine.** Rust + wgpu + winit, with bevy_ecs as the only Bevy crate.
- **Simulation and rendering are fully separate.** Rendering only reads the simulation.

## 2. Workspace layout

Crates are added **when a phase needs them**, not up front. Empty crates are just overhead.

```text
saecula/
├── Cargo.toml                 workspace, shared deps & lints
├── apps/
│   └── saecula/               binary: winit loop, input → commands, glue
├── crates/
│   ├── math/        (P1)      fixed-point scalar/vec, iso projection, deterministic RNG
│   ├── world/       (P1)      tile map, chunks, heightmap, map gen/loading
│   ├── render/      (P1)      wgpu device, camera, terrain chunk meshes, sprite batcher
│   ├── sim/         (P2)      bevy_ecs World + fixed-tick schedule, commands, state hash
│   ├── pathfinding/ (P2)      grid A*, later flow fields / hierarchical
│   ├── data/        (P3)      serde defs: ages, units, buildings, techs, civs (JSON)
│   ├── ai/          (P3)      AI players, emit the same `Command`s as humans
│   ├── ui/          (P3)      egui debug + in-game HUD
│   ├── net/         (P4)      Transport trait, lockstep session, protocol
│   └── net-steam/   (P4)      Steamworks transport (feature-gated)
├── services/
│   └── rendezvous/  (P4)      tokio: lobbies, rendezvous, UDP relay (single binary)
├── assets/{sprites,terrain,animations,sounds,data}/
├── tools/                     Python: atlas packing, map gen, placeholder art
├── scripts/                   build/run/ci (.sh + .ps1)
└── docs/
```

Differences from the suggested layout:

- `combat`, `economy`, `technology`, and `entities` are **modules inside `sim`**, not separate
  crates. They all change the same ECS world in the same tick schedule, so splitting them
  only adds cross-crate plumbing.
- `matchmaking` and `relay` are **one service** to start with. They split if load ever
  requires it.
- The launcher (Tauri) is deferred until there is something to launch.

### Dependency rule

```
apps/saecula ─► render, ui, net, sim, world, math
render ─► world, math              (never sim internals; reads a snapshot)
sim ─► world, math, pathfinding, data   (NO wgpu/winit/rapier/f32 in game logic)
net ─► sim (Command, Turn types only)
```

`sim` must build and run headless. That allows replays, desync tests, dedicated
verification, and AI-vs-AI soak tests in CI.

## 3. Simulation model

| Item | Choice |
|---|---|
| Tick rate | 20 Hz (50 ms) fixed. Rendering runs uncapped and interpolates between the last two ticks. |
| Numbers | `i32`/`i64` fixed-point. World unit: **1 tile = 1024 sub-units**. Heights are in the same unit. |
| Trig / sqrt | Squared distances and products use `i64`. Integer `isqrt` (std). Angles come from a 1024-entry sin LUT. No `f32` in `sim`. |
| RNG | One seeded `Pcg32`-style RNG (hand-written, ~20 lines) per match, kept in the sim state. Rendering uses its own RNG. |
| ECS | `bevy_ecs` World. The sim `Schedule` is **single-threaded and fully `.chain()`ed** (ADR-2). |
| Ordering | Commands for a tick are applied sorted by `(player_id, seq)`. Entities are processed in a stable order (sorted by a sim-assigned `ObjectId(u32)`, not `Entity`). |
| Collections | `BTreeMap`/`Vec` in the sim. A clippy lint (`disallowed_types`) bans `std::collections::HashMap/HashSet` in `sim`. |
| Physics | No rapier in the sim (ADR-3). Unit separation and collision use a fixed-point spatial grid. |
| State hash | An xxh3 hash of a canonical byte encoding of sim components, computed every N ticks and exchanged between peers. |

### Command (the only input to the sim)

```rust
enum Command {
    Move { units: Vec<ObjectId>, target: WorldPos, queue: bool },
    Attack { units: Vec<ObjectId>, target: ObjectId },
    Gather { units: Vec<ObjectId>, resource: ObjectId },
    Build { builders: Vec<ObjectId>, kind: BuildingKindId, tile: TilePos },
    Train { building: ObjectId, kind: UnitKindId, count: u8 },
    Research { building: ObjectId, tech: TechId },
    SetFormation { units: Vec<ObjectId>, formation: FormationId },
    Stop { units: Vec<ObjectId> }, Patrol {..}, Guard {..},
}
```

Local UI, the AI, and replays all produce `Command`s. Single-player also runs through
the lockstep session, using a loopback transport, so the multiplayer path is exercised daily.

## 4. Networking

### Topology: host-ordered lockstep over a peer mesh (ADR-4)

- Each player sends its commands for **turn `T + delay`** to the **host**. A turn is
  2 ticks (100 ms), and `delay` adapts to measured RTT (minimum 2 turns).
- The host waits for every player's packet for turn `T`, which may be empty, then broadcasts
  `TurnBundle { turn, commands_by_player, host_ack }`. A client advances to `T` only once it
  holds that bundle.
- A slow or missing player stalls everyone (this is normal for lockstep). After a timeout the
  host shows a "waiting for player" dialog and can drop that player.
- The host is a peer that also plays. It runs **no** special simulation.

### Transport abstraction

```rust
trait Transport {
    fn send(&mut self, peer: PeerId, channel: Channel, bytes: &[u8]);
    fn poll(&mut self) -> Option<TransportEvent>; // Connected / Disconnected / Message / Stats
}
enum Channel { Reliable, Unreliable }
```

Implementations, in priority order:

1. **Loopback**: in-process, for single-player and tests.
2. **Steam** (deferred until a store release) (`steamworks` crate, `ISteamNetworkingMessages`): identity, lobbies, invites,
   NAT traversal, and **Steam Datagram Relay**. No ports are opened. Development uses App ID
   480; a real App ID needs Steam Direct.
3. **Serverless peer-to-peer** (built in 4c): STUN tells each player its public address,
   players swap it as a connection code, and both punch through their NATs. No server of
   ours; fails only on strict (symmetric) NATs, which then use the relay.
4. 3. **Direct UDP + self-hosted rendezvous/relay**: clients register with `services/rendezvous`,
   exchange observed addresses, and try simultaneous UDP hole punching for about 3 s. **If
   that fails, they always fall back to the relay.** The relay forwards opaque datagrams
   between session tokens. It never reads or simulates game data. Reliability over UDP uses
   redundant resend of unacked turn packets, which is standard for lockstep. Lockstep traffic
   is roughly 1–5 KB/s per player, so relaying is cheap.

All network packets are postcard-encoded (bincode is no longer maintained), versioned (`protocol_version: u16`), and
size-checked before decoding. They are trust-boundary input.

### Protocol messages

```
Hello{proto, build_hash, player}   Welcome{slot, seed, settings}
LobbyUpdate{slots, ready, map, civs}   StartAt{tick0_wallclock_offset}
TurnCommands{turn, player, cmds}   TurnBundle{turn, all_cmds}
Ack{turn}   Ping{t} / Pong{t}   StateHash{tick, hash}   Desync{tick, hashes}
Leave / Kick / Resume{from_turn}
```

### Failure handling

| Event | Behavior |
|---|---|
| Late commands | The host includes them in the next open turn and does not rewrite the past. Persistent lateness raises `delay`. |
| Packet loss | Unacked packets are re-sent inside every outgoing packet until acked. |
| Player disconnect | Stall, wait up to 60 s for a reconnect, then drop: the player's units go idle or become AI-controlled. |
| Reconnect | The client receives `seed + full command log` and fast-forwards headless. A snapshot is the later optimisation. |
| Host disconnect | v1: the match ends with a save. Later: **host migration**, since every peer holds the full command log; the lowest slot becomes host and resumes from the last fully-acked turn. |
| Desync | On a hash mismatch, both sides dump state at the tick, the match pauses, and a report is written. Desync is always a bug, so it is never auto-corrected. |

### Known limits of P2P lockstep

- **Maphacks.** Every client holds the full state, so fog of war is enforced only on the
  client. This is inherent to lockstep.
- **Host manipulation.** The host can delay or drop other players' commands. It cannot
  *forge* them once commands are signed per player (planned for P4+).
- **Speed hacks and stat edits** can't work: they cause a desync immediately.
- **Peer IP exposure** on direct connections. Steam SDR or relay-only mode hides IPs.

## 5. Rendering

- **Projection:** 2:1 isometric diamond. The tile is 64×32 px at zoom 1, and `HEIGHT_PX`
  is 16 px per height unit.
  `screen.x = (x - y) * 32`, `screen.y = (x + y) * 16 - z * HEIGHT_PX`, in world→screen
  space, then the camera applies pan and zoom.
- **Picking:** unproject the mouse at `z = 0`, then iterate a few times along the screen
  ray using the heightmap to get the right tile on elevated terrain. Entities are picked
  with screen-space bounding boxes, testing front-most (highest depth) first.
- **Terrain:** the map is split into 32×32-tile chunks. Each chunk is one vertex buffer
  that is rebuilt only when it changes. Only chunks inside the camera rectangle are drawn.
  Slopes come from per-vertex corner heights, and cliffs are separate side quads.
- **Sprites:** a texture-array atlas plus one instanced draw per layer. Depth is
  `x + y` (+ height bias), sorted on the GPU through depth-buffer comparison, with
  alpha-tested sprites. Translucent effects use a small CPU-sorted pass.
- **Later (P5/P6):** sprite-sheet animation, projected shadow quads, a light/fog-of-war
  texture, and LOD (impostor dots at far zoom).

## 6. Performance targets (measured, not assumed)

| Target | P2 | P6 |
|---|---|---|
| Units simulated at 20 Hz | 500 @ < 5 ms/tick | 4000 @ < 15 ms/tick |
| Frame time, 256×256 map, 1080p | < 4 ms GPU | < 8 ms with 4000 sprites |

Tools: the `tracing` + `tracy` feature for profiling, a `cargo bench` for sim ticks, and an
egui frame-time overlay.

## 7. Testing strategy

- Unit tests for math (fixed-point, projection round-trip), map, and pathfinding.
- **Determinism test:** run a recorded command log twice, and in CI on both Windows and
  Linux. The final state hashes must match.
- Protocol fuzzing (decode arbitrary bytes and never panic) from P4.
- Headless AI-vs-AI soak runs from P3.

## 8. Technical risks

| Risk | Impact | Mitigation |
|---|---|---|
| Hidden nondeterminism (bevy scheduler, `Entity` order, HashMap, floats) | Fatal for MP | ADR-2/3, banned types, cross-OS hash test in CI from P2 onward |
| Steamworks needs a paid App ID and the Steam client | Blocks the SDR path | Transport trait; the self-hosted relay path is first-class, not a fallback hack |
| Hole punching fails (symmetric NAT, CGNAT) | Players can't connect | Always fall back to the relay; never require punching |
| Pathfinding cost with thousands of units | Tick overruns | Grid A* first, then flow fields for groups and hierarchical paths (P6), with budgeted work per tick |
| Lockstep input latency (100–300 ms) | Feels sluggish | Instant local feedback (click marker, voice line, selection ack) before the command executes |
| Art volume (14 ages × civs × units × animations) | Biggest *production* risk | Data-driven defs; a Python placeholder generator; ages share sprite slots |
| Scope | Never ships | Phase gates; each phase ends playable |

## 9. Decisions (ADRs)

- **ADR-1: Fixed-point integer simulation, no fixed-point crate.** Integer math is
  bit-identical everywhere. One tile = 1024 units in `i32` gives maps up to about 2M tiles
  wide, far beyond what we need. A crate like `fixed` adds trait noise for no gain.
  *Alternative:* soft-float or `f32` with strict flags. That is fragile across compilers and
  targets, so it was rejected.
- **ADR-2: bevy_ecs with a chained, single-threaded sim schedule.** We keep ECS ergonomics
  but avoid scheduler-order nondeterminism. Data-parallel work that is provably
  order-independent (e.g. per-unit independent movement integration into separate buffers)
  can be parallelised later, behind the determinism test.
- **ADR-3: rapier2d is not used in the simulation.** Its float solver is not cross-platform
  deterministic without `enhanced-determinism`, which still uses floats and is slow. It may
  be used later for **visual-only** effects such as debris and ragdoll corpses, or not at all.
- **ADR-4: Host-ordered turns instead of full-mesh ordering.** There is one authority for
  ordering, the simplest late-command policy, and the same topology works over Steam, the
  relay, and loopback. The cost is one extra hop of latency for non-host players. Every peer
  keeps the command log, which makes host migration possible later.
- **ADR-5: Single-player uses the lockstep path.** There is one code path. Replays and saves
  are `seed + command log`.
- **ADR-6: Crates are created per phase.** Abstractions appear when a second user exists.
