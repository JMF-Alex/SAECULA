//! The host's side, part 2: building and sending bundles, dropping silent players, adapting
//! the input delay, and reporting who the match is waiting for.

use saecula_sim::{Command, PlayerId};

use super::{DROP_AFTER, Role, Session, Waiting};
use crate::MAX_PACKET;
use crate::protocol::{Bundle, Msg, encode};

/// Most bundles in one packet (fewer if they do not fit); a rejoining peer catches up fast.
const BUNDLES_PER_PACKET: usize = 256;

impl Session {
    pub(super) fn host_commit(&mut self, turn: u64, commands: Vec<Command>) {
        let Role::Host(h) = &mut self.role else { return };
        let entry = h
            .pending
            .entry(turn)
            .or_insert_with(|| vec![None; usize::from(h.players)]);
        entry[0] = Some(commands);
        self.build_bundles();
    }

    /// Turns every complete turn (all players' commands present) into the next bundle.
    /// Dropped and catching-up players count as present with no commands.
    pub(super) fn build_bundles(&mut self) {
        let Role::Host(h) = &mut self.role else { return };
        if self.start.is_none() {
            return;
        }
        loop {
            let turn = self.bundles.len() as u64;
            let entry = h
                .pending
                .entry(turn)
                .or_insert_with(|| vec![None; usize::from(h.players)]);
            for r in h.remotes.iter().filter(|r| r.dropped || r.catching_up) {
                entry[usize::from(r.slot)].get_or_insert_with(Vec::new);
            }
            if !entry.iter().all(Option::is_some) {
                return;
            }
            let bundle: Bundle = (h.pending.remove(&turn).into_iter().flatten())
                .enumerate()
                .filter_map(|(slot, c)| c.filter(|c| !c.is_empty()).map(|c| (slot as PlayerId, c)))
                .collect();
            self.bundles.push(bundle);
            self.next_send = None;
        }
    }

    /// Per-poll upkeep: drop players silent for too long, adapt the delay, build what is due.
    pub(super) fn host_maintain(&mut self) {
        let now = self.now;
        let Role::Host(h) = &mut self.role else { return };
        if self.start.is_none() {
            return;
        }
        let silent: Vec<PlayerId> = (h.remotes.iter())
            .filter(|r| !r.dropped && now.saturating_duration_since(r.last_heard) > DROP_AFTER)
            .map(|r| r.slot)
            .collect();
        let rtt = (h.remotes.iter())
            .filter(|r| !r.dropped && !r.catching_up)
            .filter_map(|r| r.rtt)
            .max();
        if let Some(rtt) = rtt {
            let delay = h.adapter.next(self.delay, rtt, now);
            if delay != self.delay {
                log::info!("input delay {} -> {delay} turns (round trip {rtt} ms)", self.delay);
                self.delay = delay;
            }
        }
        for player in silent {
            self.drop_player(player);
        }
        self.build_bundles();
    }

    pub(super) fn host_waiting(&self) -> Vec<Waiting> {
        let Role::Host(h) = &self.role else { return Vec::new() };
        let entry = h.pending.get(&(self.bundles.len() as u64));
        (h.remotes.iter())
            .filter(|r| !r.dropped && entry.is_none_or(|e| e[usize::from(r.slot)].is_none()))
            .map(|r| Waiting {
                player: r.slot,
                silent: self.now.saturating_duration_since(r.last_heard),
            })
            .collect()
    }

    pub(super) fn host_send(&mut self) {
        let Role::Host(h) = &self.role else { return };
        if self.start.is_none() {
            return;
        }
        let ping = self.clock_ms().max(1); // 0 means "no ping yet"
        for r in h.remotes.iter().filter(|r| !r.dropped) {
            let from = (r.next as usize).min(self.bundles.len());
            let mut count = (self.bundles.len() - from).min(BUNDLES_PER_PACKET);
            loop {
                let msg = Msg::Bundles {
                    from: from as u64,
                    bundles: self.bundles[from..from + count].to_vec(),
                    desync: self.desync,
                    delay: self.delay as u8,
                    ping,
                };
                let bytes = encode(&msg);
                if bytes.len() <= MAX_PACKET || count <= 1 {
                    self.transport.send(r.peer, &bytes);
                    break;
                }
                count /= 2;
            }
        }
    }
}
