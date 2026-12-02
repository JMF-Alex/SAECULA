//! The stall dialog: shown when the match has been waiting for someone for a while. The host
//! may drop a silent player (their units go idle); anyone may leave. Silent players are
//! dropped automatically after 60 s, and a client whose host is gone can only leave.

use std::time::Duration;

use super::Action;
use crate::game::Game;

/// Shorter waits only get the small banner.
pub const DIALOG_AFTER: Duration = Duration::from_secs(3);

pub fn draw(ctx: &egui::Context, game: &Game, actions: &mut Vec<Action>) {
    let lost = game.session.host_lost();
    let long_wait = game.stalled_since.is_some_and(|t| t.elapsed() >= DIALOG_AFTER);
    if !(lost || long_wait) || game.session.desync().is_some() {
        return;
    }
    egui::Window::new(if lost {
        "Host disconnected"
    } else {
        "Waiting for players"
    })
    .collapsible(false)
    .resizable(false)
    .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
    .show(ctx, |ui| {
        if lost {
            ui.label("The host stopped answering. The match is over.");
        } else {
            let waiting = game.session.waiting();
            if waiting.is_empty() {
                ui.label("The connection is slow; the match continues when it catches up.");
            }
            for w in waiting {
                ui.horizontal(|ui| {
                    let who = if w.player == 0 {
                        "The host".to_owned()
                    } else {
                        format!("Player {}", w.player + 1)
                    };
                    ui.label(format!("{who}: no answer for {} s", w.silent.as_secs()));
                    if game.session.is_host() && ui.button("Drop").clicked() {
                        actions.push(Action::Drop(w.player));
                    }
                });
            }
            ui.label("Players silent for 60 s are dropped; they can rejoin with the same room or address.");
        }
        if ui.button("Leave match").clicked() {
            actions.push(Action::Leave);
        }
    });
}
