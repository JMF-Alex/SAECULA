//! The code-swap screen for peer-to-peer games: shows our connection code (our public
//! address, from STUN) and takes the other player's. Once both are entered, the session opens
//! and the normal lobby waits for the connection.

use std::net::{SocketAddr, ToSocketAddrs};

use saecula_net::{Session, Udp, code};

use super::Choice;
use super::lobby::{Lobby, P2P_PLAYERS, random_seed};
use crate::platform::config::Config;

pub struct CodeSwap {
    udp: Option<Udp>,
    host: bool,
    mine: Option<String>,
    theirs: String,
    error: Option<String>,
    /// Set once connected: the lobby to move on to.
    pub ready: Option<Lobby>,
}

impl CodeSwap {
    pub fn open(host: bool, config: &Config) -> Result<Self, String> {
        let stun = config.stun.trim();
        let stun = (stun.to_socket_addrs())
            .map_err(|e| format!("cannot resolve the STUN server {stun:?}: {e}"))?
            .find(SocketAddr::is_ipv4) // codes are IPv4
            .ok_or_else(|| format!("the STUN server {stun:?} has no IPv4 address"))?;
        let udp = Udp::p2p(stun).map_err(|e| format!("network error: {e}"))?;
        Ok(Self {
            udp: Some(udp),
            host,
            mine: None,
            theirs: String::new(),
            error: None,
            ready: None,
        })
    }

    /// Waits for our public address.
    pub fn poll(&mut self) {
        if let (None, Some(udp)) = (&self.mine, &mut self.udp)
            && let Some(SocketAddr::V4(addr)) = udp.poll_public_addr()
        {
            self.mine = Some(code::encode(addr));
        }
    }

    fn connect(&mut self) {
        let Some(addr) = code::decode(&self.theirs).map(SocketAddr::V4) else {
            self.error = Some("that code is not valid: 10 letters and digits, like 3KX9A-QW2M7".to_owned());
            return;
        };
        let Some(mut udp) = self.udp.take() else { return };
        let mine = self.mine.clone().unwrap_or_default();
        let (session, title) = if self.host {
            udp.expect_client(addr);
            (
                Session::host(Box::new(udp), P2P_PLAYERS, random_seed()),
                "Hosting peer-to-peer",
            )
        } else {
            udp.set_host(addr);
            (Session::join(Box::new(udp)), "Joining peer-to-peer")
        };
        let hint = format!("Your code: {mine}");
        let mut lobby = Lobby::waiting(session, title.to_owned(), hint, true);
        lobby.players = P2P_PLAYERS;
        self.ready = Some(lobby);
    }

    pub fn draw(&mut self, ctx: &egui::Context) -> Option<Choice> {
        let mut choice = None;
        egui::Window::new(if self.host {
            "Host peer-to-peer"
        } else {
            "Join peer-to-peer"
        })
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .show(ctx, |ui| {
            ui.set_width(340.0);
            ui.label("Swap codes with the other player (chat, voice). No game server needed.");
            ui.horizontal(|ui| {
                ui.label("Your code:");
                if let Some(mine) = &self.mine {
                    ui.label(egui::RichText::new(mine).monospace().size(20.0).strong());
                    if ui.button("Copy").clicked() {
                        ui.ctx().copy_text(mine.clone());
                    }
                } else {
                    ui.spinner();
                    ui.label("finding your public address...");
                }
            });
            ui.horizontal(|ui| {
                ui.label("Their code:");
                ui.text_edit_singleline(&mut self.theirs);
            });
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(self.mine.is_some(), egui::Button::new("Connect"))
                    .clicked()
                {
                    self.connect();
                }
                if ui.button("Cancel").clicked() {
                    choice = Some(Choice::Cancel);
                }
            });
            if let Some(e) = &self.error {
                ui.colored_label(egui::Color32::from_rgb(0xC0, 0x39, 0x2B), e);
            }
        });
        choice
    }
}
