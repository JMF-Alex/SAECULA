# apps/saecula

The executable: the window, menus, the main loop, input, and the HUD.
Feature `dev` adds the debug tools.

| Folder / file | Contents |
|---|---|
| `src/main.rs` | entry point; `windows_subsystem = "windows"` in prod |
| `app/mod.rs` | `App` (winit `ApplicationHandler`): window lifecycle |
| `app/screen.rs` | `Screen` (menu, code swap, lobby, match) and moving from lobby to match |
| `app/events.rs` | window event routing; gameplay input only during a match |
| `app/frame.rs` | one frame: update the screen, egui, apply choices and UI actions, render |
| `menu/mod.rs` | title screen (Single player, Multiplayer, Map editor, Settings, Quit) and the shared modal, civ picker and error helpers |
| `menu/single.rs` | Single player modal: civilisation, opponents (1-7), map, Start game, Load saved game |
| `menu/multi.rs` | Multiplayer modal with tabs: Direct connection (codes), Online (relay room), Local network (LAN); each with Host and Join |
| `menu/lobby.rs` | `Lobby`: opens the session for a mode, shows who has joined, Cancel |
| `menu/codes.rs` | `CodeSwap`: peer-to-peer code screen (our code, their code, Connect) |
| `menu/settings.rs` | Settings modal (closing applies and saves): window size, fullscreen, vsync, effects and music volume, edge scroll, key rebinding (the key press is taken in `app/events.rs`) |
| `editor/mod.rs` | `Editor`: map, resources by tile, camera, brushes (`Brush`: terrain, trees, berries, erase), `apply`, `file()`, scene data |
| `editor/panel.rs` | editor tool window: brushes, size, name, save, open, new (generated or flat), back |
| `editor/files.rs` | `maps/<name>.map`: `list`, `save`, `open`, `encode`, `decode` (format tag + validation), safe names |
| `editor/input.rs` | editor mouse and keys (left paints, middle drags, wheel zooms) |
| `game/mod.rs` | `Game`: lockstep session, sim, local AIs, fixed 20 Hz clock, camera, hover |
| `game/snapshot.rs` | `Snapshot`: views captured per tick; unit interpolation |
| `game/selection.rs` | `Selection`: own units, one own building, or a resource node to inspect (amount left) |
| `game/picking.rs` | `ScreenObject`, `pick` (front-most hit), `units_in_rect` |
| `game/scene.rs` | draw data (off-screen sprites culled; animated sprites with their look and facing, per-era buildings, outlines) and the matching screen rectangles |
| `game/hall.rs` | the town center drawn as a citadel: keep and corner turrets added as extra building boxes |
| `game/nodes.rs` | resource node sprites: one clump per footprint tile, `resource_look` |
| `game/orders.rs` | clicks and keys turned into selection changes and `Command`s |
| `game/save.rs` | save slot `saecula.sav` (postcard `Replay` + protocol version), `Game::save`, `Game::load` (re-simulates) |
| `input/mod.rs` | `Input`: held keys, cursor, drags, focus; `drag_rect` |
| `input/camera_control.rs` | `pan_direction` from keys and screen edges |
| `audio/mod.rs` | `Audio`: cpal output stream (f32 or i16), effect volume; silent without a device |
| `audio/mixer.rs`, `synth.rs`, `music.rs` | voice mixer with soft clipping; the nine synthesised `Sfx`; the 38 s epic music loop (drums, bass ostinato, horn theme) |
| `audio/cues.rs` | `Cues`: snapshot changes to sounds (trained, built, age, select, order, on-screen hits and deaths, the end) |
| `ui/mod.rs` | `ui::draw` returns `Action`s (train, place, drop player, leave), applied after the egui pass |
| `ui/bar/` | resource bar along the bottom, full width: civ, age, food, wood, units, notices; `icons.rs` paints the icons with egui shapes |
| `ui/game_menu.rs` | top-right Menu button and the game menu (also Esc): Resume, Save game (vs computer), Quit to main menu with a confirmation; games against the computer pause while it is open |
| `ui/hud/` | bottom command panel (Empire Earth style): `commands.rs` picture-button grid (build for workers; train, advance, research for a building; name, cost or needed age on hover), `info.rs` the selection (a portrait per unit: click keeps only it, right click drops it; one unit, building or resource as a card), `art.rs` atlas portraits and painted building/tech art |
| `ui/fog.rs` | grey fog-of-war veil over the world (from `game/fog.rs`, which also filters the view: enemy units only in sight, town centers always and explored buildings as silhouettes) |
| `ui/civ_picker.rs` | in-match civ window: civs on the left, benefits on the right |
| `health_bars.rs`, `banner.rs`, `drag_box.rs` | HUD pieces |
| `ui/stall.rs` | stall dialog: who the match waits for, Drop (host), Leave; "Host disconnected" |
| `ui/debug.rs` | **dev only**: F3 overlay (FPS, tick time, state hash, counts, input delay) |
| `platform/cli.rs` | `Mode` from the command line (`--host`, `--host-room`, `--join`, `--join-room`) |
| `platform/config.rs` | `Config` from `saecula.toml` (`civ`: the civilisation by name, empty = random; `volume`, `music`: 0-100); `fullscreen`, `map` (custom map name), `keys` (rebindable scroll and stop keys); `Config::save` writes it back; `base_dir()` (cwd in dev, exe folder in prod) |
| `platform/logging.rs` | stderr in dev, `saecula.log` in prod |

## Main loop

- `ControlFlow::Poll` and a redraw request every iteration: rendering is uncapped (vsync
  paces it when enabled).
- `Game::update` accumulates frame time. Every 50 ms it runs `Ai::update` and then
  `Sim::tick`, at most 5 ticks per frame (a longer stall drops the backlog). When far behind (rejoining) it
  replays as many ticks as fit in 12 ms per frame.
- Units are drawn interpolated between the previous and the latest tick.
- Picking uses the same geometry as drawing (`scene.rs`), so a click hits what is visible.

## Controls

| Input | Action |
|---|---|
| Left click / drag | select an own unit or building, or box-select units (Shift adds) |
| Right click | gather, build, or attack what is under the cursor; otherwise move; cancels placement |
| Panel buttons | train units, advance the age, research techs (selected building); place buildings (selected workers) |
| Left click while placing | place (green ghost = valid); Shift keeps placing |
| H / Esc | stop / cancel placement, then clear the selection |
| WASD, arrows, screen edges, middle drag | pan |
| Wheel | zoom at cursor |
| F3 (dev) | debug overlay |

Player 0 is bronze, player 1 brick red. Single-player: you are player 0 and the AI plays 1.

## Multiplayer

"Peer-to-peer" needs no server of ours: each player gets a connection code (their public
address, from a public STUN server), they swap codes and press Connect. If that fails (strict
routers), use a relay room. The main menu hosts or joins a game. "Host online game" picks a random room code on the relay
set in the menu (default from `saecula.toml`); the other player types it and joins. Players
reach each other directly when hole punching works, through the relay otherwise. LAN games
use the UDP `port` directly. Command-line options skip the menu:

| Command | Does |
|---|---|
| `saecula --host` | host a 2-player game on the UDP `port` from `saecula.toml` (LAN or a forwarded port) |
| `saecula --join HOST:PORT` | join it |
| `saecula --host-room 1234` | host through the relay set in `saecula.toml` (`relay = "host:port"`) |
| `saecula --join-room 1234` | join that room |
| `saecula --p2p-host` / `--p2p-join` | open the peer-to-peer code screen |

The lobby screen waits until both players are in. During a match, a stall over 3 s opens the
stall dialog; victory, defeat, desync and Leave go back to the menu. Local orders go through
`Session::issue`, never straight to the sim. See [net.md](net.md).

Tests: `tests/apps/saecula/src/{platform/cli,platform/config,input/mod,input/camera_control,game/picking,ui/mod}.rs`.
