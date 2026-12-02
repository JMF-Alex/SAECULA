//! The multiplayer modal: one tab per way to connect (direct code, online relay, LAN), each
//! with its own Host and Join.

use super::single::primary;
use super::{Choice, Menu, Network, error, modal, new_room_code};
use crate::platform::cli::Mode;
use crate::platform::config::Config;

impl Menu {
    /// Returns `true` when the modal closes.
    pub(super) fn multi(&mut self, ctx: &egui::Context, config: &mut Config, choice: &mut Option<Choice>) -> bool {
        modal(ctx, "Multiplayer", |ui| {
            ui.horizontal(|ui| {
                for (tab, label) in [
                    (Network::Direct, "Direct connection"),
                    (Network::Online, "Online (relay)"),
                    (Network::Lan, "Local network"),
                ] {
                    ui.selectable_value(&mut self.network, tab, egui::RichText::new(label).size(15.0));
                }
            });
            ui.separator();
            match self.network {
                Network::Direct => {
                    ui.label("Two players swap connection codes (by chat or voice). No server needed.");
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui.add(primary("Host game")).clicked() {
                            *choice = Some(Choice::Start(Mode::PeerHost));
                        }
                        if ui.add(primary("Join game")).clicked() {
                            *choice = Some(Choice::Start(Mode::PeerJoin));
                        }
                    });
                }
                Network::Online => {
                    ui.label("Up to 8 players meet in a room on a relay server. Works on any network.");
                    ui.add_space(8.0);
                    egui::Grid::new("online")
                        .num_columns(2)
                        .spacing([16.0, 10.0])
                        .show(ui, |ui| {
                            ui.label("Relay server");
                            ui.add(egui::TextEdit::singleline(&mut config.relay).hint_text("host:port"));
                            ui.end_row();
                            ui.label("Players");
                            ui.add(egui::Slider::new(&mut config.players, 2..=8));
                            ui.end_row();
                        });
                    if ui.add(primary("Host game")).clicked() {
                        *choice = Some(Choice::Start(Mode::HostRoom(new_room_code())));
                    }
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.label("Room code");
                        ui.add(egui::TextEdit::singleline(&mut self.room).desired_width(100.0));
                        if ui.add(primary("Join game")).clicked() {
                            match self.room.trim().parse() {
                                Ok(code) => *choice = Some(Choice::Start(Mode::JoinRoom(code))),
                                Err(_) => self.error = Some("The room code is a number.".to_owned()),
                            }
                        }
                    });
                }
                Network::Lan => {
                    ui.label("Players on the same network, or with a forwarded port.");
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.label("Players");
                        ui.add(egui::Slider::new(&mut config.players, 2..=8));
                    });
                    if ui
                        .add(primary("Host game"))
                        .on_hover_text(format!("UDP port {}", config.port))
                        .clicked()
                    {
                        *choice = Some(Choice::Start(Mode::Host));
                    }
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.label("Address");
                        ui.add(
                            egui::TextEdit::singleline(&mut self.address)
                                .hint_text("ip:port")
                                .desired_width(160.0),
                        );
                        if ui.add(primary("Join game")).clicked() {
                            *choice = Some(Choice::Start(Mode::Join(self.address.trim().to_owned())));
                        }
                    });
                }
            }
            if let Some(e) = &self.error {
                ui.add_space(8.0);
                error(ui, e);
            }
            ui.add_space(12.0);
            ui.separator();
            ui.add(egui::Button::new("Back").min_size(egui::vec2(80.0, 34.0)))
                .clicked()
        })
    }
}
