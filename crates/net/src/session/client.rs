//! A joining player's side: say hello until welcomed, send commands until they appear in a
//! bundle, report checkpoint hashes, and follow the host's input delay.

use std::collections::BTreeMap;
use std::time::Instant;

use saecula_sim::Command;

use super::delay::MAX_DELAY;
use super::{Role, Session, Start};
use crate::protocol::Msg;
use crate::{PROTOCOL, Transport};

/// Recent checkpoint hashes reported per packet, so the host can compare them once it gets
/// there itself.
const REPORT_HASHES: usize = 4;

pub(super) struct Client {
    /// Our commands per turn, kept until a bundle for that turn arrives.
    unconfirmed: BTreeMap<u64, Vec<Command>>,
    /// The latest host timestamp received, echoed back for round-trip measurement.
    ping: u32,
    pub(super) host_heard: Instant,
}

impl Session {
    /// Joins the match hosted at peer 0 of `transport` (or rejoins one in progress).
    pub fn join(transport: Box<dyn Transport>) -> Self {
        let client = Client {
            unconfirmed: BTreeMap::new(),
            ping: 0,
            host_heard: Instant::now(),
        };
        Self::new(transport, Role::Client(client))
    }

    pub(super) fn client_receive(&mut self, msg: Msg) {
        let now = self.now;
        if let Role::Client(c) = &mut self.role {
            c.host_heard = now;
        }
        match msg {
            Msg::Welcome {
                slot,
                players,
                seed,
                delay,
            } if self.start.is_none() => {
                if slot == 0 || slot >= players || delay == 0 || u64::from(delay) > MAX_DELAY {
                    self.error = Some("the host sent invalid match settings".to_owned());
                    return;
                }
                self.delay = u64::from(delay);
                self.begin_match(Start {
                    me: slot,
                    players,
                    seed,
                });
            }
            Msg::Reject { reason } => {
                log::error!("host rejected us: {reason}");
                self.error = Some(reason);
            }
            Msg::Bundles {
                from,
                bundles,
                desync,
                delay,
                ping,
            } if self.start.is_some() => {
                let players = self.start.as_ref().map_or(0, |s| s.players);
                for (i, mut bundle) in bundles.into_iter().enumerate() {
                    if from + i as u64 == self.bundles.len() as u64 {
                        bundle.retain(|(player, _)| *player < players);
                        self.bundles.push(bundle);
                    }
                }
                if (1..=MAX_DELAY).contains(&u64::from(delay)) {
                    self.delay = u64::from(delay);
                }
                let built = self.bundles.len() as u64;
                if let Role::Client(c) = &mut self.role {
                    c.unconfirmed.retain(|&turn, _| turn >= built);
                    c.ping = ping;
                }
                if let Some(tick) = desync {
                    self.flag_desync(tick);
                }
            }
            _ => {}
        }
    }

    pub(super) fn client_commit(&mut self, turn: u64, commands: Vec<Command>) {
        if let Role::Client(c) = &mut self.role
            && turn >= self.bundles.len() as u64
        {
            c.unconfirmed.insert(turn, commands);
        }
    }

    pub(super) fn client_send(&mut self) {
        let Role::Client(c) = &self.role else { return };
        if self.error.is_some() {
            return;
        }
        let msg = if self.start.is_none() {
            Msg::Hello { protocol: PROTOCOL }
        } else {
            Msg::Commands {
                next: self.bundles.len() as u64,
                turns: c.unconfirmed.iter().map(|(&t, c)| (t, c.clone())).collect(),
                hashes: self
                    .hashes
                    .iter()
                    .rev()
                    .take(REPORT_HASHES)
                    .map(|(&t, &h)| (t, h))
                    .collect(),
                pong: c.ping,
            }
        };
        self.send(0, &msg);
    }
}
