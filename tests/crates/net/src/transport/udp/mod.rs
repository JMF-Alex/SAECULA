use std::net::{Ipv4Addr, SocketAddr};

use super::*;
use crate::Session;
use crate::relay::Relay;
use crate::support::Match;

fn localhost(port: u16) -> SocketAddr {
    SocketAddr::from((Ipv4Addr::LOCALHOST, port))
}

fn check_lockstep(host: Udp, client: Udp) {
    let sessions = vec![Session::host(Box::new(host), 2, 7), Session::join(Box::new(client))];
    let results = Match::start(sessions, 64).play(20 * 60 * 30);
    assert_eq!(results[0], results[1]);
}

#[test]
fn direct_match_over_localhost() {
    let host = Udp::host(0).unwrap();
    let port = host.local_addr().unwrap().port();
    check_lockstep(host, Udp::connect(localhost(port)).unwrap());
}

#[test]
fn relayed_match_over_localhost() {
    let socket = std::net::UdpSocket::bind(localhost(0)).unwrap();
    let server = socket.local_addr().unwrap();
    std::thread::spawn(move || Relay::serve(&socket)); // dies with the test process
    let host = Udp::relay(server, 4242, true).unwrap();
    check_lockstep(host, Udp::relay(server, 4242, false).unwrap());
}

#[test]
fn relayed_peers_punch_a_direct_path() {
    let socket = std::net::UdpSocket::bind(localhost(0)).unwrap();
    let server = socket.local_addr().unwrap();
    std::thread::spawn(move || Relay::serve(&socket));
    let mut host = Udp::relay(server, 9, true).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(50)); // the host opens the room first
    let mut client = Udp::relay(server, 9, false).unwrap();
    let mut got = Vec::new();
    for _ in 0..300 {
        client.send(0, b"hi");
        host.send(1, b"yo");
        got.extend(std::iter::from_fn(|| host.recv()).chain(std::iter::from_fn(|| client.recv())));
        if host.direct_paths() == 1 && client.direct_paths() == 1 {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert_eq!((host.direct_paths(), client.direct_paths()), (1, 1));
    assert!(got.contains(&(1, b"hi".to_vec())) && got.contains(&(0, b"yo".to_vec())));
    // Data still arrives once it goes direct.
    client.send(0, b"direct");
    std::thread::sleep(std::time::Duration::from_millis(20));
    assert!(std::iter::from_fn(|| host.recv()).any(|m| m == (1, b"direct".to_vec())));
}
