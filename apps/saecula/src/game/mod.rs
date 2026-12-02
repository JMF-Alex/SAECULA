//! The match on the client: the lockstep session, the sim, local AIs, the fixed-tick clock, and
//! the camera.

pub mod fog;
mod hall;
pub mod nodes;
mod orders;
pub mod picking;
pub mod save;
pub mod scene;
mod selection;
mod snapshot;

use std::sync::Arc;
use std::time::{Duration, Instant};

use glam::{Vec2, Vec3};
use saecula_ai::Ai;
use saecula_data::BuildingKindId;
use saecula_math::{TilePos, iso};
use saecula_net::Session;
use saecula_render::Camera;
use saecula_sim::{Command, MAX_PLAYERS, PlayerId, Replay, Sim, TICK_HZ};
use saecula_world::{MapFile, TileMap};

pub use selection::Selection;
pub use snapshot::Snapshot;

use crate::input::Input;
use crate::input::camera_control::{PAN_SPEED, pan_direction};
use crate::platform::config::Keys;

const TICK: Duration = Duration::from_millis(1000 / TICK_HZ as u64);
const MAX_TICKS_PER_FRAME: u32 = 5;
/// Time per frame spent replaying when far behind.
const CATCH_UP_BUDGET: Duration = Duration::from_millis(12);

/// Rolling frame statistics, shown by the dev overlay.
#[derive(Default)]
pub struct Stats {
    pub frame_ms: f32,
    pub tick_ms: f32,
    pub drawn_chunks: usize,
    pub drawn_sprites: usize,
}

pub struct Game {
    pub map: Arc<TileMap>,
    pub sim: Sim,
    pub session: Session,
    /// The local player.
    pub me: PlayerId,
    /// Computer players for the slots no human took. They run on every peer identically.
    ais: Vec<Ai>,
    pub camera: Camera,
    pub input: Input,
    pub selection: Selection,
    /// Sim state at the latest tick (and the one before, for interpolation).
    pub view: Snapshot,
    /// What the local player can see; `view` is already filtered by it.
    pub fog: fog::Fog,
    tick_acc: Duration,
    /// Since when the clock has been waiting for another player's commands.
    pub stalled_since: Option<Instant>,
    /// Terrain point under the cursor (tile space).
    pub hovered: Option<Vec3>,
    /// Building being placed, while the placement ghost follows the cursor.
    pub placing: Option<BuildingKindId>,
    /// Orders given by the player so far (the order sound plays when it changes).
    pub issued: u32,
    pub cues: crate::audio::cues::Cues,
    pub stats: Stats,
    /// Match setup, kept for saving: the seed and the number of players (AIs included).
    pub seed: u32,
    pub players: u8,
    /// The editor map played on, if any (kept for saving).
    pub custom: Option<MapFile>,
    /// A short message in the resource bar (e.g. "Saved") and when it was set.
    pub notice: Option<(String, Instant)>,
    /// Key bindings from the settings.
    pub keys: Keys,
    /// The game menu is open (games against the computer pause meanwhile).
    pub menu_open: bool,
    /// The civ window is open: no civ picked yet (also pauses games against the computer).
    pub picking_civ: bool,
}

impl Game {
    /// A match for a session whose lobby has completed. `players` counts computer opponents
    /// too (they fill the slots after the humans); 0 means just the humans. `custom`: an
    /// editor map instead of a generated one. `map_size`: the map side in tiles; 0 picks one
    /// by player count.
    pub fn new(viewport: Vec2, session: Session, players: u8, map_size: u32, custom: Option<MapFile>) -> Self {
        let start = session.start().expect("the lobby completes before the game starts");
        let players = players.max(start.players).clamp(2, MAX_PLAYERS as u8);
        // A new match is a replay with no commands yet.
        let replay = Replay {
            map_size: if map_size == 0 {
                saecula_sim::map_size(players)
            } else {
                map_size
            },
            map_seed: start.seed,
            players,
            civs: Vec::new(),
            custom,
            commands: Vec::new(),
            ticks: 0,
        };
        let mut game = Self::assemble(viewport, session, &replay);
        // Humans pick their civ in the match; computer players pick now, on every peer alike.
        let defs = game.sim.defs().clone();
        for p in start.players..players {
            if let Some(civ) = saecula_ai::random_civ(&defs, start.seed, p) {
                game.sim.submit(p, Command::ChooseCiv { civ });
            }
        }
        game
    }

    /// The game around a replay's sim (a new match, or a loaded save).
    fn assemble(viewport: Vec2, session: Session, replay: &Replay) -> Self {
        let start = session.start().expect("the lobby completes before the game starts");
        let mut sim = replay.sim();
        let picking_civ = sim.civ(start.me).is_none();
        let players = replay.players;
        let map = sim.map().clone();
        let mut view = Snapshot::capture(&mut sim, start.me, Vec::new(), &std::collections::BTreeSet::new());
        let mut fog = fog::Fog::new(map.width(), map.height());
        fog.apply(&mut view, start.me, sim.defs().start.building);
        // Start looking at our own town center.
        let home = view
            .buildings
            .iter()
            .find(|b| b.owner == start.me)
            .map_or(Vec3::ZERO, |b| {
                let c = b.origin.x as f32 + b.size as f32 / 2.0;
                Vec3::new(c, b.origin.y as f32 + b.size as f32 / 2.0, 0.0)
            });
        Self {
            camera: Camera::new(iso::world_to_screen(home), viewport),
            map,
            sim,
            session,
            me: start.me,
            ais: (start.players..players).map(Ai::new).collect(),
            input: Input {
                focused: true,
                ..Input::default()
            },
            selection: Selection::default(),
            view,
            fog,
            tick_acc: Duration::ZERO,
            stalled_since: None,
            hovered: None,
            placing: None,
            issued: 0,
            cues: crate::audio::cues::Cues::default(),
            stats: Stats::default(),
            seed: start.seed,
            players,
            custom: replay.custom.clone(),
            notice: None,
            keys: Keys::default(),
            menu_open: false,
            picking_civ,
        }
    }

    /// Advances the clock by `dt`: runs due sim ticks (when the session allows), pans the
    /// camera, updates the hover.
    pub fn update(&mut self, dt: Duration, edge_scroll: bool) {
        self.stats.frame_ms = self.stats.frame_ms * 0.95 + dt.as_secs_f32() * 1000.0 * 0.05;
        self.session.poll(Instant::now());
        if (self.menu_open || self.picking_civ) && self.can_save() {
            self.tick_acc = Duration::ZERO; // paused: nobody else is waiting on us
        } else {
            self.tick_acc += dt;
            self.run_ticks();
        }
        self.session.poll(Instant::now()); // send this frame's commands right away
        let dir = pan_direction(&self.input, self.camera.viewport, edge_scroll, self.keys);
        self.camera.pan(dir * PAN_SPEED * dt.as_secs_f32());
        self.camera.clamp_to_map(self.map.width(), self.map.height());
        self.hovered = self
            .input
            .cursor
            .and_then(|c| self.map.pick(self.camera.window_to_world(c)));
    }

    /// Runs the ticks that are due. While far behind (rejoining, or after a long stall) it
    /// replays as many as fit in [`CATCH_UP_BUDGET`], faster than real time.
    fn run_ticks(&mut self) {
        let frame_start = Instant::now();
        let catching_up = self.session.behind() > self.session.delay() + 2;
        let mut n = 0;
        while (self.tick_acc >= TICK && n < MAX_TICKS_PER_FRAME)
            || (catching_up && frame_start.elapsed() < CATCH_UP_BUDGET)
        {
            if !self.session.begin_tick(&mut self.sim) {
                self.stalled_since.get_or_insert_with(Instant::now);
                self.tick_acc = self.tick_acc.min(TICK); // resume smoothly instead of bursting
                break;
            }
            self.stalled_since = None;
            let start = Instant::now();
            for ai in &mut self.ais {
                ai.update(&mut self.sim);
            }
            self.sim.tick();
            self.stats.tick_ms = self.stats.tick_ms * 0.9 + start.elapsed().as_secs_f32() * 1000.0 * 0.1;
            self.tick_acc = self.tick_acc.saturating_sub(TICK);
            n += 1;
        }
        if n >= MAX_TICKS_PER_FRAME {
            self.tick_acc = Duration::ZERO; // drop the backlog after a long stall instead of spiralling
        }
        if n > 0 {
            let prev = std::mem::take(&mut self.view.units);
            self.view = Snapshot::capture(&mut self.sim, self.me, prev, &self.view.left);
            let town_center = self.sim.defs().start.building;
            self.fog.apply(&mut self.view, self.me, town_center);
            self.selection.retain_alive(&self.view);
        }
    }

    /// How far (0..1) the clock is between the last tick and the next, for interpolation.
    pub fn alpha(&self) -> f32 {
        (self.tick_acc.as_secs_f32() / TICK.as_secs_f32()).min(1.0)
    }

    pub fn hovered_tile(&self) -> Option<TilePos> {
        self.hovered
            .map(|p| TilePos::new(p.x.floor() as i32, p.y.floor() as i32))
    }
}
