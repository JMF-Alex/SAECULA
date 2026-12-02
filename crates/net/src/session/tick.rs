//! Running turns: handing bundles to the sim and scheduling local commands.

use saecula_sim::{Command, Sim};

use super::{CHECK_TURNS, KEEP_HASHES, Role, Session};
use crate::TURN_TICKS;
use crate::protocol::Bundle;

impl Session {
    /// Call before every [`Sim::tick`]. On a turn boundary it hands the turn's bundle to the sim
    /// and schedules the local commands; returns `false` (do not tick) while the bundle is
    /// missing, before the match starts, and after a desync.
    pub fn begin_tick(&mut self, sim: &mut Sim) -> bool {
        if self.start.is_none() || self.desync.is_some() {
            return false;
        }
        let tick = sim.tick_count();
        if !tick.is_multiple_of(TURN_TICKS) {
            return true;
        }
        let turn = tick / TURN_TICKS;
        let Some(bundle) = self.bundles.get(turn as usize).cloned() else {
            return false;
        };
        self.turn = Some(turn);
        if turn.is_multiple_of(CHECK_TURNS) {
            self.hashes.insert(tick, sim.state_hash());
            if self.hashes.len() > KEEP_HASHES {
                self.hashes.pop_first();
            }
        }
        let local = std::mem::take(&mut self.local);
        self.commit(turn, local);
        for (player, commands) in bundle {
            for c in commands {
                sim.submit(player, c);
            }
        }
        true
    }

    /// Turns that could run right now without waiting: more than a few means we are catching
    /// up (after a rejoin or a stall) and should run them faster than real time.
    pub fn behind(&self) -> u64 {
        let next = self.turn.map_or(0, |t| t + 1);
        (self.bundles.len() as u64).saturating_sub(next)
    }

    /// Schedules this turn's local commands for `turn + delay`, never earlier than the last
    /// scheduled turn + 1; skipped turns get empty batches so nobody waits for them.
    /// Continues a one-player session ([`Session::single`]) at `tick` of a loaded match whose
    /// earlier turns were replayed straight into the sim: those turns count as played.
    pub fn resume_at(&mut self, tick: u64) {
        let first = tick.div_ceil(TURN_TICKS) + self.delay;
        self.bundles = vec![Bundle::new(); first as usize];
        self.last_commit = first - 1;
    }

    fn commit(&mut self, turn: u64, commands: Vec<Command>) {
        let target = (turn + self.delay).max(self.last_commit + 1);
        for t in self.last_commit + 1..target {
            self.commit_turn(t, Vec::new());
        }
        self.commit_turn(target, commands);
        self.last_commit = target;
        self.next_send = None; // send right away: input latency matters
    }

    fn commit_turn(&mut self, turn: u64, commands: Vec<Command>) {
        match self.role {
            Role::Host(_) => self.host_commit(turn, commands),
            Role::Client(_) => self.client_commit(turn, commands),
        }
    }
}
