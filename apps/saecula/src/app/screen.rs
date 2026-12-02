//! Which screen is up (menu, code swap, lobby, match) and the moves between them.

use glam::Vec2;

use super::Running;
use crate::game::Game;
use crate::menu::Menu;
use crate::menu::codes::CodeSwap;
use crate::menu::lobby::Lobby;
use crate::platform::cli::Mode;
use crate::platform::config::Config;

pub(super) enum Screen {
    Menu(Menu),
    Codes(Box<CodeSwap>),
    Lobby(Box<Lobby>),
    Match(Box<Game>),
    Editor(Box<crate::editor::Editor>),
}

impl Screen {
    /// Opens a lobby for `mode`; back to the menu with the reason if that fails.
    pub(super) fn open(mode: &Mode, config: &Config) -> Self {
        let opened = match mode {
            Mode::PeerHost | Mode::PeerJoin => {
                CodeSwap::open(*mode == Mode::PeerHost, config).map(|c| Screen::Codes(Box::new(c)))
            }
            _ => Lobby::open(mode, config).map(|l| Screen::Lobby(Box::new(l))),
        };
        match opened {
            Ok(screen) => screen,
            Err(e) => {
                log::error!("could not start: {e}");
                Screen::Menu(Menu::with_error(Some(e)))
            }
        }
    }
}

impl Running {
    /// Polls the code swap; on to the lobby once the other code is in.
    pub(super) fn advance_codes(&mut self) {
        let Screen::Codes(codes) = &mut self.screen else { return };
        codes.poll();
        if let Some(lobby) = codes.ready.take() {
            self.screen = Screen::Lobby(Box::new(lobby));
        }
    }

    /// Polls an open lobby: on to the match once everyone is in, back to the menu on error.
    pub(super) fn advance_lobby(&mut self) {
        let Screen::Lobby(lobby) = &mut self.screen else { return };
        lobby.poll();
        if let Some(e) = lobby.session.error() {
            self.screen = Screen::Menu(Menu::with_error(Some(e.to_owned())));
            return;
        }
        if lobby.session.start().is_none() {
            return;
        }
        let Screen::Lobby(lobby) = std::mem::replace(&mut self.screen, Screen::Menu(Menu::default())) else {
            return;
        };
        let size = self.window.inner_size();
        let game = Game::new(
            Vec2::new(size.width as f32, size.height as f32),
            lobby.session,
            lobby.players,
            lobby.map_size,
            lobby.map,
        );
        self.renderer.set_map(&game.map);
        self.screen = Screen::Match(Box::new(game));
    }
}
