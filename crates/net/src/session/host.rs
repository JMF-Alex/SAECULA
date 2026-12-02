//! The host's side, part 1: the lobby, rejoins, and handling client packets.

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use saecula_sim::{Command, PlayerId};

use super::delay::{Adapter, smooth};
use super::{MAX_COMMANDS, Role, Session};
use crate::protocol::Msg;
use crate::{PROTOCOL, PeerId, Transport};

/// How far ahead of the last bundle a client may schedule commands.
const MAX_AHEAD: u64 = 64;
/// A new player may take over a slot whose player has been silent this long.
const REJOIN_AFTER: Duration = Duration::from_secs(5);

pub(super) struct Remote {
    pub(super) peer: PeerId,
    pub(super) slot: PlayerId,
    /// The next bundle this client needs.
    pub(super) next: u64,
    pub(super) last_heard: Instant,
    /// Smoothed round trip in ms.
    pub(super) rtt: Option<u32>,
    /// Dropped players get empty commands every turn; their units stand idle.
    pub(super) dropped: bool,
    /// A rejoined player replaying the match; filled with empty commands until it schedules
    /// commands for current turns again.
    pub(super) catching_up: bool,
}

pub(super) struct Host {
    pub(super) players: u8,
    pub(super) seed: u32,
    pub(super) remotes: Vec<Remote>,
    /// Commands per turn not yet bundled, indexed by player.
    pub(super) pending: BTreeMap<u64, Vec<Option<Vec<Command>>>>,
    pub(super) adapter: Adapter,
}

impl Session {
    /// Hosts a match for `players` players (including us, player 0) on `transport`. It starts
    /// once every other player has joined.
    pub fn host(transport: Box<dyn Transport>, players: u8, seed: u32) -> Self {
        let host = Host {
            players,
            seed,
            remotes: Vec::new(),
            pending: BTreeMap::new(),
            adapter: Adapter::default(),
        };
        Self::new(transport, Role::Host(host))
    }

    /// Players who have joined so far, the host included.
    pub fn joined(&self) -> u8 {
        match &self.role {
            Role::Host(h) => h.remotes.len() as u8 + 1,
            Role::Client(_) => 0,
        }
    }

    pub(super) fn host_receive(&mut self, peer: PeerId, msg: Msg) {
        let (now, now_ms) = (self.now, self.clock_ms());
        let Role::Host(h) = &mut self.role else { return };
        let known = h.remotes.iter().position(|r| r.peer == peer);
        if let Some(i) = known {
            h.remotes[i].last_heard = now;
        }
        match (msg, known) {
            (Msg::Hello { protocol, .. }, _) if protocol != PROTOCOL => {
                let reason = format!("version mismatch: host speaks protocol {PROTOCOL}, you speak {protocol}");
                self.send(peer, &Msg::Reject { reason });
            }
            (Msg::Hello { .. }, Some(_)) => self.welcome(peer),
            (Msg::Hello { .. }, None) => self.admit(peer),
            (
                Msg::Commands {
                    next,
                    turns,
                    hashes,
                    pong,
                },
                Some(i),
            ) if self.start.is_some() => {
                let built = self.bundles.len() as u64;
                let r = &mut h.remotes[i];
                r.next = r.next.max(next.min(built));
                if pong != 0 && pong <= now_ms {
                    r.rtt = Some(smooth(r.rtt, now_ms - pong));
                }
                if r.catching_up && turns.iter().any(|(t, _)| *t >= built) {
                    r.catching_up = false;
                    log::info!("player {} caught up", r.slot);
                }
                let (slot, accept) = (usize::from(r.slot), !r.dropped);
                for (turn, commands) in turns.into_iter().filter(|_| accept) {
                    if (built..built + MAX_AHEAD).contains(&turn) && commands.len() <= MAX_COMMANDS {
                        let entry = h
                            .pending
                            .entry(turn)
                            .or_insert_with(|| vec![None; usize::from(h.players)]);
                        entry[slot].get_or_insert(commands);
                    }
                }
                for (tick, hash) in hashes {
                    if self.hashes.get(&tick).is_some_and(|&own| own != hash) {
                        self.flag_desync(tick);
                    }
                }
                self.build_bundles();
            }
            _ => {}
        }
    }

    /// A hello from a new peer: fill the lobby, or take over the slot of a player who left.
    fn admit(&mut self, peer: PeerId) {
        let now = self.now;
        let Role::Host(h) = &mut self.role else { return };
        let remote = |slot| Remote {
            peer,
            slot,
            next: 0,
            last_heard: now,
            rtt: None,
            dropped: false,
            catching_up: false,
        };
        if self.start.is_none() && h.remotes.len() + 1 < usize::from(h.players) {
            let slot = h.remotes.len() as PlayerId + 1;
            h.remotes.push(remote(slot));
            log::info!("player {slot} joined ({} of {})", h.remotes.len() + 1, h.players);
            if h.remotes.len() + 1 == usize::from(h.players) {
                let start = super::Start {
                    me: 0,
                    players: h.players,
                    seed: h.seed,
                };
                let peers: Vec<PeerId> = h.remotes.iter().map(|r| r.peer).collect();
                self.begin_match(start);
                for p in peers {
                    self.welcome(p);
                }
            }
            return;
        }
        let gone = |r: &&mut Remote| r.dropped || now.saturating_duration_since(r.last_heard) > REJOIN_AFTER;
        if let Some(r) = h.remotes.iter_mut().find(gone).filter(|_| self.start.is_some()) {
            *r = Remote {
                catching_up: true,
                ..remote(r.slot)
            };
            log::info!("player {} rejoined; replaying the match for them", r.slot);
            self.welcome(peer);
        } else {
            let reason = if self.start.is_some() {
                "the match is in progress"
            } else {
                "the match is full"
            };
            self.send(
                peer,
                &Msg::Reject {
                    reason: reason.to_owned(),
                },
            );
        }
    }

    fn welcome(&mut self, peer: PeerId) {
        let Role::Host(h) = &self.role else { return };
        let Some(r) = h.remotes.iter().find(|r| r.peer == peer) else {
            return;
        };
        if self.start.is_none() {
            return; // welcomed when the lobby fills
        }
        let msg = Msg::Welcome {
            slot: r.slot,
            players: h.players,
            seed: h.seed,
            delay: self.delay as u8,
        };
        self.send(peer, &msg);
    }

    /// Stops waiting for `player`: from now on their turns are empty and their units idle.
    pub fn drop_player(&mut self, player: PlayerId) {
        if let Role::Host(h) = &mut self.role
            && let Some(r) = h.remotes.iter_mut().find(|r| r.slot == player && !r.dropped)
        {
            r.dropped = true;
            log::warn!("player {player} dropped");
        }
        self.build_bundles();
    }
}
