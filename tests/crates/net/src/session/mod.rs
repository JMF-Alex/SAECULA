use saecula_sim::{Command, Sim};

use super::*;
use crate::PROTOCOL;
use crate::protocol::{Msg, encode};
use crate::support::Match;

/// A host, its client, and a spare endpoint for a rejoining client.
fn trio(loss: u32) -> (Vec<Session>, Loopback) {
    let mut ends = Loopback::hub(3).into_iter();
    let host = Session::host(Box::new(ends.next().unwrap().lossy(loss)), 2, 7);
    let client = Session::join(Box::new(ends.next().unwrap().lossy(loss)));
    (vec![host, client], ends.next().unwrap())
}

#[test]
fn lobby_gives_everyone_the_same_match() {
    let m = Match::start(trio(0).0, 64);
    let (h, c) = (m.peers[0].session.start().unwrap(), m.peers[1].session.start().unwrap());
    assert_eq!((h.me, c.me), (0, 1));
    assert_eq!((h.players, h.seed), (c.players, c.seed));
}

#[test]
fn ai_match_over_lossy_link_ends_identically() {
    let mut m = Match::start(trio(3).0, 64);
    let results = m.play(20 * 60 * 30);
    assert_eq!(results[0], results[1]);
    assert_eq!(m.peers[0].session.desync(), None);
    // Both players' orders really crossed the link.
    let log = m.peers[1].sim.log();
    assert!(log.iter().any(|c| c.player == 0) && log.iter().any(|c| c.player == 1));
}

#[test]
fn diverged_state_is_reported_as_desync() {
    let mut m = Match::start(trio(0).0, 64);
    m.play(30);
    // Tamper with the client's sim outside the session.
    let units = m.peers[1]
        .sim
        .units()
        .iter()
        .filter(|u| u.owner == 1)
        .map(|u| u.id)
        .collect();
    let target = saecula_math::TilePos::new(1, 1);
    m.peers[1].sim.submit(1, Command::Move { units, target });
    m.play(400);
    assert!(m.peers[0].session.desync().is_some());
    assert!(m.peers[1].session.desync().is_some(), "the host tells the client");
}

#[test]
fn a_silent_player_is_waited_for_then_dropped_then_can_rejoin() {
    let (sessions, spare) = trio(0);
    let mut m = Match::start(sessions, 64);
    m.play(200);
    m.peers.pop(); // the client's game crashes
    let stalled = m.run(300, 200); // 2 s: well before the automatic drop
    assert!(stalled[0].1 < 300, "the host must wait for the missing player");
    let waiting = m.peers[0].session.waiting();
    assert_eq!(waiting.iter().map(|w| w.player).collect::<Vec<_>>(), vec![1]);

    m.now += DROP_AFTER + Duration::from_secs(1);
    m.poll();
    assert_eq!(m.play(600)[0].1, 600, "after the drop the host plays on alone");

    // The player comes back as a new process: it replays the match and takes its slot again.
    m.join(Session::join(Box::new(spare)));
    assert_eq!(m.peers[1].session.start().map(|s| s.me), Some(1));
    let results = m.play(1400);
    assert_eq!(results[0].1, 1400);
    assert_eq!(results[0], results[1]);
}

#[test]
fn a_client_gives_up_on_a_silent_host() {
    let mut m = Match::start(trio(0).0, 64);
    m.play(20);
    m.peers.remove(0);
    assert!(!m.peers[0].session.host_lost());
    m.now += DROP_AFTER + Duration::from_secs(1);
    m.poll();
    assert!(m.peers[0].session.host_lost());
}

#[test]
fn single_player_runs_without_waiting() {
    let mut s = Session::single(5);
    let mut sim = Sim::new(std::sync::Arc::new(saecula_world::TileMap::generate(16, 16, 5)));
    for _ in 0..10 {
        s.poll(Instant::now());
        assert!(s.begin_tick(&mut sim));
        sim.tick();
    }
}

#[test]
fn version_mismatch_is_rejected() {
    let mut ends = Loopback::hub(2).into_iter();
    let mut host = Session::host(Box::new(ends.next().unwrap()), 2, 1);
    let mut wire = ends.next().unwrap();
    wire.send(0, &encode(&Msg::Hello { protocol: PROTOCOL + 1 }));
    host.poll(Instant::now());
    let (_, reply) = wire.recv().unwrap();
    assert!(matches!(crate::protocol::decode(&reply), Some(Msg::Reject { .. })));
    assert_eq!(host.start(), None);
}

#[test]
fn a_resumed_single_session_continues_a_loaded_match() {
    let mut sim = saecula_sim::Sim::new(std::sync::Arc::new(saecula_world::TileMap::generate(64, 64, 5)));
    sim.setup_match(5, 2);
    for _ in 0..37 {
        sim.tick(); // the replayed part of a save, run without the session
    }
    let mut s = Session::single(5);
    s.resume_at(sim.tick_count());
    s.issue(saecula_sim::Command::Stop { units: vec![] });
    let mut ran = 0;
    for _ in 0..20 {
        s.poll(std::time::Instant::now());
        if s.begin_tick(&mut sim) {
            sim.tick();
            ran += 1;
        }
    }
    assert_eq!(ran, 20, "never waits on turns before the save");
    assert_eq!(
        sim.log().last().map(|c| c.tick >= 37),
        Some(true),
        "new orders still run"
    );
}
