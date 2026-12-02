# saecula-net and apps/relay

Lockstep multiplayer (ADR-4). Peers exchange commands, never world state. Single-player
runs through the same session, so the multiplayer path is used every day.

| File | Contents |
|---|---|
| `src/lib.rs` | constants: `PROTOCOL`, `TURN_TICKS` (2 ticks = 100 ms), `MAX_PACKET` (16 KB) |
| `src/code.rs` | connection codes: `encode` / `decode` a public IPv4 address as `XXXXX-XXXXX` |
| `src/protocol.rs` | `Msg` (`Hello`, `Welcome`, `Reject`, `Commands`, `Bundles`), postcard `encode` / `decode` (size-checked, fallible) |
| `src/transport/mod.rs` | `Transport` trait: unreliable datagrams to numbered peers (host = peer 0) |
| `src/transport/loopback.rs` | `Loopback::hub(n)`: in-process transport; `lossy(n)` drops every nth send |
| `src/transport/udp/mod.rs` | `Udp`: `host(port)`, `connect(addr)`, keep-alives, send and receive |
| `src/transport/udp/p2p.rs` | `Udp::p2p(stun)`, `poll_public_addr`, `expect_client`, `set_host` |
| `src/transport/udp/relay.rs` | `Udp::relay(server, room, host)`, `direct_paths()` |
| `src/transport/stun.rs` | minimal STUN Binding client (public address) |
| `src/transport/punch.rs` | `Paths`: hole-punched direct paths between relayed peers |
| `src/relay/mod.rs` | relay wire format: join, members reply, punch, `[peer, payload..]` framing |
| `src/relay/server.rs` | `Relay`: room bookkeeping (pure, tested) and the blocking `serve` loop |
| `src/session/mod.rs` | `Session`: `single`, `poll`, `issue`, `start`, `desync`, `waiting`, `host_lost` |
| `src/session/tick.rs` | `begin_tick`, `behind`, `resume_at` (continue a loaded single-player match), scheduling local commands |
| `src/session/delay.rs` | adaptive input delay from the measured round trip |
| `src/session/host.rs` | lobby, admitting and rejoining players, collecting commands, comparing hashes, `drop_player` |
| `src/session/host_turns.rs` | building and sending bundles, auto-drop, delay adaptation, `waiting` |
| `src/session/client.rs` | hello until welcomed, resend commands until bundled, report hashes, follow the delay |

## How a turn works

1. The app calls `session.issue(command)` instead of `sim.submit`.
2. When a turn `t` begins (`begin_tick` on an even tick), the commands issued during the last
   turn are scheduled for turn `t + delay` (online: adaptive, see below; 1 in single-player).
3. Clients send them to the host. The host collects every player's commands for a turn into a
   `Bundle` and sends it to everyone.
4. Every peer, the host included, runs turn `t` only once it holds bundle `t`. The bundle's
   commands are submitted to the sim in player order. While a bundle is missing,
   `begin_tick` returns `false` and the game shows "Waiting for other players".

Reliability: UDP may drop or reorder packets. Every 50 ms (and right after new input), a
client re-sends all of its commands not yet seen in a bundle. The host re-sends up to 256
bundles (fewer if they do not fit a packet) from where each client says it is.

## Input delay

The host stamps each bundle packet with a `ping` (ms); clients echo it as `pong`, giving a
smoothed round trip per player. The delay is `ceil((rtt + 60) / 100)` turns, clamped to 2..=10.
It rises at once and falls one turn after 5 s of lower round trips. The host sends the delay
in every bundle packet. Scheduling never goes backwards: a shorter delay waits for the turns
already used, and skipped turns get empty batches.

## Drop and rejoin

- `waiting()` lists the players the next bundle lacks and how long each has been silent.
  The app shows a stall dialog after 3 s; the host can `drop_player` there.
- A player silent for 60 s is dropped automatically. From then on the host fills that
  player's turns with no commands; their units go idle.
- A new `Hello` takes over a dropped slot, or one silent for over 5 s (a crashed client
  restarting). The rejoining client replays every bundle from turn 0, running ticks as fast
  as it can (the app spends up to 12 ms per frame), and plays along once caught up.
- A client whose host is silent for 60 s reports `host_lost()`; the match is over for it.


## Desync detection

Every 10 turns (1 s), each peer records its state hash. Clients report their last 4. If one
differs from the host's hash for the same tick, the host flags a desync and tells everyone.
Every peer then halts and shows a "Desync" banner.

## Peer-to-peer (no server)

1. `Udp::p2p(stun)` sends a STUN Binding request to a public STUN server (default
   `stun.l.google.com:19302`, the `stun` key in `saecula.toml`) and reads back the public
   address of its socket. No game data goes there.
2. The app shows it as a connection code; the players swap codes by chat or voice.
3. The host calls `expect_client(their address)`: only that address may join, as peer 1.
   The joiner calls `set_host(their address)`. Both send to each other at once (punches and
   `Hello`s), so each router sees outgoing traffic first and lets the other's packets in.
4. From there it is a direct game: the same session as LAN.

Limits: strict (symmetric) NATs cannot punch, so use a relay room there. IPv4 only. Players
behind the same router need hairpinning (or a LAN game). A rejoin needs a new code swap,
because the restarted game has a new public port.

## Relay

`cargo run --release -p saecula-relay -- [port]` (default 27015) forwards datagrams between
the members of a room. It never decodes game data. The host opens the room under a numeric
code, and clients join with the same code. Each peer re-sends its join every second, which
also keeps its NAT mapping open.

Hole punching: the relay answers each join with every member's public address. Peers send
punch packets (`[0xFE, room, my index]`) to each other; once one arrives, traffic to that
peer goes direct (`[my index, payload..]`). A path silent for 3 s falls back to the relay,
which always works (symmetric NATs, hairpinning failures).

Trust boundary:
- Packets are size-checked before decoding.
- The host assigns player slots itself and never trusts a player id from the wire.
- Each player is limited to 64 commands per turn and 64 turns ahead.
- The sim ignores orders for objects the player does not own.

Shortcuts:
- Anyone who knows a room code can join it, and punching shows peers each other's IP
  (per-room secrets and a relay-only option come with public servers, phase 4c/Steam).
- The host is a single point of failure: no host migration.

Tests: `tests/crates/net/src/`:
- An AI-vs-AI match over a loopback that drops every 3rd packet ends with the same hash on
  both peers.
- Desync detection.
- Waiting, auto-drop, and a rejoin that replays the match and stays in sync.
- A client giving up on a silent host.
- Direct and relayed matches over real localhost UDP; relayed peers punch a direct path.
- A full match between two peers connected only by swapped codes (fake STUN server); a
  peer-to-peer host ignores strangers.
- Connection code round trips and typos; STUN request and answer parsing.
- Relay rooms and the members reply.
- Delay formula and adaptation.
- Protocol fuzz cases.
