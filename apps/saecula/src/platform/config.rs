//! Runtime settings (`saecula.toml`) and where files live.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use winit::keyboard::KeyCode;

/// Runtime settings from `saecula.toml`. Missing keys use the defaults.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub resolution: [u32; 2],
    /// Borderless fullscreen on the current monitor.
    pub fullscreen: bool,
    pub vsync: bool,
    pub edge_scroll: bool,
    /// UDP port for `--host`.
    pub port: u16,
    /// Relay server `host:port` for `--host-room` / `--join-room` (empty: none).
    pub relay: String,
    /// Old configs still name a civ (now picked in the match): read so they stay valid, never written.
    #[serde(skip_serializing)]
    civ: String,
    /// Computer opponents when playing against the computer (1-7).
    pub opponents: u8,
    /// Players in a hosted LAN or relay game (2-8).
    pub players: u8,
    /// Sound effects volume, 0-100.
    pub volume: u8,
    /// Music volume, 0-100 (0: no music).
    pub music: u8,
    /// Public STUN server `host:port` that tells a peer-to-peer player their public address.
    pub stun: String,
    /// The custom map to play against the computer (a file name in `maps/`); empty: generated.
    pub map: String,
    /// Generated map side in tiles against the computer; 0: sized by the number of players.
    pub map_size: u32,
    pub keys: Keys,
}

/// Rebindable keys (the arrow keys always pan too).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Keys {
    pub up: KeyCode,
    pub down: KeyCode,
    pub left: KeyCode,
    pub right: KeyCode,
    pub stop: KeyCode,
}

impl Default for Keys {
    fn default() -> Self {
        Self {
            up: KeyCode::KeyW,
            down: KeyCode::KeyS,
            left: KeyCode::KeyA,
            right: KeyCode::KeyD,
            stop: KeyCode::KeyH,
        }
    }
}

impl Keys {
    /// Names and slots, for the settings screen.
    pub fn slots(&mut self) -> [(&'static str, &mut KeyCode); 5] {
        [
            ("Scroll up", &mut self.up),
            ("Scroll down", &mut self.down),
            ("Scroll left", &mut self.left),
            ("Scroll right", &mut self.right),
            ("Stop units", &mut self.stop),
        ]
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            resolution: [1280, 720],
            fullscreen: false,
            vsync: true,
            edge_scroll: true,
            port: 27015,
            relay: String::new(),
            stun: "stun.l.google.com:19302".to_owned(),
            civ: String::new(),
            opponents: 1,
            players: 2,
            volume: 70,
            music: 40,
            map: String::new(),
            map_size: 0,
            keys: Keys::default(),
        }
    }
}

impl Config {
    /// Where the config lives.
    pub fn path() -> PathBuf {
        base_dir().join("saecula.toml")
    }

    /// Writes the settings back (comments in the file are not kept).
    pub fn save(&self) {
        let written = toml::to_string(self)
            .map_err(|e| e.to_string())
            .and_then(|text| std::fs::write(Self::path(), text).map_err(|e| e.to_string()));
        if let Err(e) = written {
            log::error!("could not save {}: {e}", Self::path().display());
        }
    }

    /// Loads the config, falling back to defaults (with a logged reason) if it is missing or invalid.
    pub fn load(path: &Path) -> Self {
        match std::fs::read_to_string(path) {
            Ok(text) => toml::from_str(&text).unwrap_or_else(|e| {
                log::error!("{} is invalid, using defaults: {e}", path.display());
                Self::default()
            }),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                log::info!("{} not found, using defaults", path.display());
                Self::default()
            }
            Err(e) => {
                log::error!("could not read {}, using defaults: {e}", path.display());
                Self::default()
            }
        }
    }
}

/// Folder for `saecula.toml` and `saecula.log`: the working directory in dev builds (the repo
/// root under `cargo run`), and the executable's folder in prod builds, so a shipped game
/// works no matter where it is launched from. Same logic on Windows and Linux.
pub fn base_dir() -> PathBuf {
    if cfg!(feature = "dev") {
        return PathBuf::from(".");
    }
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from("."))
}

#[cfg(test)]
#[path = "../../../../tests/apps/saecula/src/platform/config.rs"]
mod tests;
