use std::net::{Ipv4Addr, SocketAddr};

use super::*;
use crate::relay::{join_packet, parse_members};

fn addr(port: u16) -> SocketAddr {
    SocketAddr::from((Ipv4Addr::LOCALHOST, port))
}

fn forward(r: &mut Relay, from: SocketAddr, data: &[u8]) -> Option<(SocketAddr, Vec<u8>)> {
    r.handle(from, data, Instant::now()).pop()
}

#[test]
fn forwards_between_room_members_with_the_source_index() {
    let mut r = Relay::default();
    let (host, client) = (addr(1000), addr(2000));
    forward(&mut r, host, &join_packet(7, true));
    forward(&mut r, client, &join_packet(7, false));
    assert_eq!(forward(&mut r, client, &[0, 42]), Some((host, vec![1, 42])));
    assert_eq!(forward(&mut r, host, &[1, 43]), Some((client, vec![0, 43])));
}

#[test]
fn joins_are_answered_with_everyones_public_address() {
    let mut r = Relay::default();
    forward(&mut r, addr(1000), &join_packet(7, true));
    let (to, reply) = forward(&mut r, addr(2000), &join_packet(7, false)).unwrap();
    assert_eq!(to, addr(2000));
    assert_eq!(parse_members(&reply), Some((1, vec![(0, addr(1000)), (1, addr(2000))])));
}

#[test]
fn strangers_and_early_joiners_are_ignored() {
    let mut r = Relay::default();
    // Joining before the host opened the room does nothing; the client's keep-alive retries.
    assert_eq!(forward(&mut r, addr(2000), &join_packet(7, false)), None);
    forward(&mut r, addr(1000), &join_packet(7, true));
    assert_eq!(forward(&mut r, addr(2000), &[0, 1]), None);
    assert_eq!(forward(&mut r, addr(3000), &[0, 1]), None);
}

#[test]
fn a_restarted_host_resets_its_room() {
    let mut r = Relay::default();
    forward(&mut r, addr(1000), &join_packet(7, true));
    forward(&mut r, addr(2000), &join_packet(7, false));
    forward(&mut r, addr(1001), &join_packet(7, true));
    assert_eq!(forward(&mut r, addr(2000), &[0, 1]), None);
}

#[test]
fn idle_rooms_expire() {
    let (mut r, now) = (Relay::default(), Instant::now());
    r.handle(addr(1000), &join_packet(7, true), now);
    r.handle(addr(2000), &join_packet(7, false), now);
    r.expire(now + Duration::from_secs(3600));
    assert_eq!(forward(&mut r, addr(2000), &[0, 1]), None);
}
