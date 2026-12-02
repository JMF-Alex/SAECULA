//! Drives several lockstep peers in one thread on a synthetic clock, each with its own sim and
//! an AI for its own player whose orders go through the session like a human's.

use std::sync::Arc;
use std::time::{Duration, Instant};

use saecula_ai::Ai;
use saecula_sim::{PlayerId, Sim};
use saecula_world::TileMap;

use crate::Session;

/// Synthetic time per driver step.
const STEP: Duration = Duration::from_millis(10);

pub struct Peer {
    pub session: Session,
    pub sim: Sim,
    ai: Ai,
}

pub struct Match {
    pub peers: Vec<Peer>,
    pub now: Instant,
    size: u32,
}

fn peer(session: Session, size: u32) -> Peer {
    let start = session.start().expect("lobby did not complete");
    let mut sim = Sim::new(Arc::new(TileMap::generate(size, size, start.seed)));
    sim.setup_match(start.seed, start.players.max(2));
    Peer {
        session,
        sim,
        ai: Ai::new(start.me),
    }
}

impl Match {
    /// Polls until every session has started (or panics), then builds one sim per peer.
    pub fn start(sessions: Vec<Session>, size: u32) -> Self {
        let mut m = Self {
            peers: Vec::new(),
            now: Instant::now(),
            size,
        };
        let mut sessions = sessions;
        for _ in 0..2000 {
            for s in &mut sessions {
                s.poll(m.now);
            }
            if sessions.iter().all(|s| s.start().is_some()) {
                break;
            }
            m.step();
        }
        m.peers = sessions.into_iter().map(|s| peer(s, size)).collect();
        m
    }

    /// Adds a peer that joins (or rejoins) the running match.
    pub fn join(&mut self, mut session: Session) {
        for _ in 0..2000 {
            session.poll(self.now);
            self.poll();
            if session.start().is_some() {
                break;
            }
            self.step();
        }
        self.peers.push(peer(session, self.size));
    }

    pub fn poll(&mut self) {
        let now = self.now;
        self.peers.iter_mut().for_each(|p| p.session.poll(now));
    }

    fn step(&mut self) {
        self.now += STEP;
        std::thread::sleep(Duration::from_micros(200)); // lets UDP packets arrive
    }

    /// Runs every peer until each reaches `max_ticks` or a winner. A peer that is behind runs
    /// many ticks per step, like the app does. Returns per peer (winner, ticks, hash).
    pub fn play(&mut self, max_ticks: u64) -> Vec<(Option<PlayerId>, u64, u64)> {
        self.run(max_ticks, max_ticks * 200)
    }

    /// [`Self::play`], but gives up after `max_steps` driver steps of 10 ms.
    pub fn run(&mut self, max_ticks: u64, max_steps: u64) -> Vec<(Option<PlayerId>, u64, u64)> {
        let done = |p: &Peer| p.sim.winner().is_some() || p.sim.tick_count() >= max_ticks;
        for _ in 0..max_steps {
            self.poll();
            for p in &mut self.peers {
                let ticks = if p.session.behind() > p.session.delay() + 2 {
                    400
                } else {
                    1
                };
                for _ in 0..ticks {
                    if done(p) || !p.session.begin_tick(&mut p.sim) {
                        break;
                    }
                    for c in p.ai.decide(&mut p.sim) {
                        p.session.issue(c);
                    }
                    p.sim.tick();
                }
            }
            if self.peers.iter().all(done) || self.peers.iter().any(|p| p.session.desync().is_some()) {
                break;
            }
            self.step();
        }
        let results = self
            .peers
            .iter_mut()
            .map(|p| (p.sim.winner(), p.sim.tick_count(), p.sim.state_hash()));
        results.collect()
    }
}

/// A STUN Binding success answer telling the asker its address is `addr`.
pub fn stun_response(txid: [u8; 12], addr: std::net::SocketAddr) -> Vec<u8> {
    let std::net::SocketAddr::V4(a) = addr else {
        panic!("IPv4 only")
    };
    let mut p = vec![0x01, 0x01, 0, 12, 0x21, 0x12, 0xA4, 0x42];
    p.extend(txid);
    p.extend([0x00, 0x20, 0, 8, 0, 1]);
    p.extend((a.port() ^ 0x2112).to_be_bytes());
    p.extend((a.ip().to_bits() ^ 0x2112_A442).to_be_bytes());
    p
}
