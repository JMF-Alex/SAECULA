//! Saving and loading a match against the computer. A save is the match setup plus its
//! command log (a [`Replay`]); loading re-simulates it, so the state is exactly what it was.
//
// shortcut: one save slot, single player only, and computer opponents restart their plans on
// load (their orders so far are in the log; only their internal counters reset). Upgrade with
// named slots, and AI state in the save, when the launcher (6c) gets a load screen.

use std::path::PathBuf;
use std::time::Instant;

use glam::Vec2;
use saecula_net::{PROTOCOL, Session};
use saecula_sim::Replay;
use serde::{Deserialize, Serialize};

use super::Game;
use crate::platform::config::base_dir;

#[derive(Serialize, Deserialize)]
struct Save {
    /// Saves only load in the build that made them: the sim changes when the protocol does.
    version: u16,
    replay: Replay,
}

/// The save slot, next to the game (or the config in dev builds).
pub fn path() -> PathBuf {
    base_dir().join("saecula.sav")
}

impl Game {
    /// Saving is for matches against the computer only.
    pub fn can_save(&self) -> bool {
        self.session.start().is_some_and(|s| s.players == 1)
    }

    /// Writes the save slot and leaves a notice in the resource bar.
    pub fn save(&mut self) {
        let save = Save {
            version: PROTOCOL,
            replay: Replay::of(&self.sim, self.seed, self.players, self.custom.clone()),
        };
        let result = postcard::to_stdvec(&save)
            .map_err(|e| e.to_string())
            .and_then(|bytes| std::fs::write(path(), bytes).map_err(|e| e.to_string()));
        let text = match result {
            Ok(()) => "Saved".to_owned(),
            Err(e) => {
                log::error!("could not save to {}: {e}", path().display());
                format!("Save failed: {e}")
            }
        };
        self.notice = Some((text, Instant::now()));
    }

    /// Loads the save slot: re-simulates the match and continues it.
    pub fn load(viewport: Vec2) -> Result<Self, String> {
        let bytes = std::fs::read(path()).map_err(|e| format!("no saved game: {e}"))?;
        let save: Save = postcard::from_bytes(&bytes).map_err(|_| "the saved game is damaged".to_owned())?;
        if save.version != PROTOCOL {
            return Err("the saved game is from another version of SAECULA".to_owned());
        }
        Ok(Self::from_replay(viewport, &save.replay))
    }

    fn from_replay(viewport: Vec2, replay: &Replay) -> Self {
        let mut session = Session::single(replay.map_seed);
        session.resume_at(replay.ticks);
        let mut game = Self::assemble(viewport, session, replay);
        game.notice = Some(("Loaded".to_owned(), Instant::now()));
        game
    }
}

#[cfg(test)]
#[path = "../../../../tests/apps/saecula/src/game/save.rs"]
mod tests;
