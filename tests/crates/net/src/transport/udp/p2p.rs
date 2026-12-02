use std::net::{Ipv4Addr, SocketAddr, UdpSocket};
use std::time::Duration;

use super::*;
use crate::support::{Match, stun_response};
use crate::{Session, code};

/// A STUN server on localhost that answers every Binding request with the sender's address.
fn fake_stun() -> SocketAddr {
    let socket = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let addr = socket.local_addr().unwrap();
    std::thread::spawn(move || {
        let mut buf = [0; 512];
        while let Ok((n, from)) = socket.recv_from(&mut buf) {
            if n == 20 {
                let txid = buf[8..20].try_into().unwrap();
                socket.send_to(&stun_response(txid, from), from).unwrap();
            }
        }
    });
    addr
}

fn public(udp: &mut Udp) -> SocketAddr {
    for _ in 0..200 {
        if let Some(a) = udp.poll_public_addr() {
            return a;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("no answer from STUN");
}

#[test]
fn players_swap_codes_and_play_with_no_server() {
    let stun = fake_stun();
    let (mut host, mut client) = (Udp::p2p(stun).unwrap(), Udp::p2p(stun).unwrap());
    let SocketAddr::V4(host_addr) = public(&mut host) else {
        panic!()
    };
    let SocketAddr::V4(client_addr) = public(&mut client) else {
        panic!()
    };
    // What the players read to each other.
    let (host_code, client_code) = (code::encode(host_addr), code::encode(client_addr));
    host.expect_client(code::decode(&client_code).unwrap().into());
    client.set_host(code::decode(&host_code).unwrap().into());

    let sessions = vec![Session::host(Box::new(host), 2, 7), Session::join(Box::new(client))];
    let results = Match::start(sessions, 64).play(20 * 60 * 30);
    assert_eq!(results[0], results[1]);
}

#[test]
fn a_p2p_host_ignores_strangers() {
    let stun = fake_stun();
    let mut host = Udp::p2p(stun).unwrap();
    public(&mut host);
    let friend = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let stranger = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    host.expect_client(friend.local_addr().unwrap());
    let to = SocketAddr::from((Ipv4Addr::LOCALHOST, host.local_addr().unwrap().port()));
    stranger.send_to(b"let me in", to).unwrap();
    friend.send_to(b"hello", to).unwrap();
    std::thread::sleep(Duration::from_millis(20));
    let got: Vec<_> = std::iter::from_fn(|| host.recv()).collect();
    assert_eq!(got, vec![(1, b"hello".to_vec())]);
}
