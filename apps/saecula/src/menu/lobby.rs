//! The lobby screen: the session is open and we wait until every player is in.

use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::net::{SocketAddr, ToSocketAddrs};
use std::time::{Duration, Instant};

use saecula_net::{Session, Udp};

use super::Choice;
use crate::platform::cli::Mode;
use crate::platform::config::Config;

/// Peer-to-peer code swaps connect exactly two players.
pub(super) const P2P_PLAYERS: u8 = 2;
/// A peer-to-peer game not connected after this long is probably blocked by a strict router.
const P2P_HINT_AFTER: Duration = Duration::from_secs(15);

pub struct Lobby {
    pub session: Session,
    /// Players in the match, computer opponents included (0: as many as join).
    pub players: u8,
    /// The custom map to play (against the computer only).
    pub map: Option<saecula_world::MapFile>,
    /// Generated map side in tiles (against the computer only); 0: by player count.
    pub map_size: u32,
    /// What we are doing, e.g. "Hosting room 123456".
    title: String,
    hint: String,
    since: Instant,
    p2p: bool,
}

impl Lobby {
    /// Opens the session for `mode` (does not wait).
    pub fn open(mode: &Mode, config: &Config) -> Result<Self, String> {
        let io = |e: std::io::Error| format!("network error: {e}");
        let seed = random_seed();
        let hosted = config.players.clamp(2, saecula_sim::MAX_PLAYERS as u8);
        let (session, title, hint) = match mode {
            Mode::Single => (Session::single(seed), "Starting".to_owned(), String::new()),
            Mode::Host => (
                Session::host(Box::new(Udp::host(config.port).map_err(io)?), hosted, seed),
                format!("Hosting on UDP port {}", config.port),
                format!("Other players join <your IP>:{}", config.port),
            ),
            Mode::HostRoom(room) => (
                Session::host(
                    Box::new(Udp::relay(relay(config)?, *room, true).map_err(io)?),
                    hosted,
                    seed,
                ),
                format!("Hosting room {room}"),
                format!("Tell the other players the room code {room} (relay {})", config.relay),
            ),
            Mode::Join(addr) => (
                Session::join(Box::new(Udp::connect(resolve(addr)?).map_err(io)?)),
                format!("Joining {addr}"),
                String::new(),
            ),
            Mode::PeerHost | Mode::PeerJoin => return Err("peer-to-peer games start on the code screen".to_owned()),
            Mode::JoinRoom(room) => (
                Session::join(Box::new(Udp::relay(relay(config)?, *room, false).map_err(io)?)),
                format!("Joining room {room}"),
                "Waiting for the host to answer...".to_owned(),
            ),
        };
        let mut lobby = Self::waiting(session, title, hint, false);
        if *mode == Mode::Single && !config.map.is_empty() {
            lobby.map = Some(crate::editor::files::open(&config.map)?);
        }
        if *mode == Mode::Single {
            // shortcut: multiplayer maps are sized by player count; send the size in the lobby to choose it there.
            lobby.map_size = config.map_size;
        }
        lobby.players = match mode {
            Mode::Single => 1 + config.opponents.clamp(1, saecula_sim::MAX_PLAYERS as u8 - 1),
            Mode::Host | Mode::HostRoom(_) => hosted,
            _ => 0,
        };
        Ok(lobby)
    }

    /// Waits on an already open session.
    pub fn waiting(session: Session, title: String, hint: String, p2p: bool) -> Self {
        log::info!("{title}");
        Self {
            session,
            players: 0,
            map: None,
            map_size: 0,
            title,
            hint,
            since: Instant::now(),
            p2p,
        }
    }

    pub fn poll(&mut self) {
        self.session.poll(Instant::now());
    }

    pub fn draw(&self, ctx: &egui::Context) -> Option<Choice> {
        let mut choice = None;
        egui::Window::new("Lobby")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.set_width(320.0);
                ui.heading(&self.title);
                if !self.hint.is_empty() {
                    ui.label(&self.hint);
                }
                if self.session.is_host() {
                    ui.label(format!("Players: {} / {}", self.session.joined(), self.players));
                }
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label("Waiting for players...");
                });
                if self.p2p && self.since.elapsed() > P2P_HINT_AFTER {
                    ui.label("Still not connected. Check that both players entered the other's code. Strict routers (some mobile or office networks) block direct connections: use an online game with a relay instead.");
                }
                if ui.button("Cancel").clicked() {
                    choice = Some(Choice::Cancel);
                }
            });
        choice
    }
}

fn relay(config: &Config) -> Result<SocketAddr, String> {
    if config.relay.trim().is_empty() {
        return Err("no relay server set: enter its host:port".to_owned());
    }
    resolve(config.relay.trim())
}

pub(super) fn resolve(addr: &str) -> Result<SocketAddr, String> {
    addr.to_socket_addrs()
        .map_err(|e| format!("cannot resolve {addr:?}: {e}"))?
        .next()
        .ok_or_else(|| format!("{addr:?} has no address"))
}

/// A fresh map seed per match (the sim itself never uses randomness from outside).
pub(crate) fn random_seed() -> u32 {
    RandomState::new().build_hasher().finish() as u32
}
