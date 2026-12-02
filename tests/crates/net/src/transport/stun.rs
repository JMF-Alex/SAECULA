use std::net::{Ipv4Addr, SocketAddr};

use super::*;
use crate::support::stun_response;

#[test]
fn request_is_a_binding_request() {
    let id = random_txid();
    let r = request(id);
    assert_eq!((r.len(), &r[..4], &r[8..]), (20, &[0, 1, 0, 0][..], &id[..]));
    assert_ne!(random_txid(), id);
}

#[test]
fn the_public_address_is_read_from_the_answer() {
    let id = random_txid();
    let me = SocketAddr::from((Ipv4Addr::new(203, 0, 113, 5), 54012));
    assert_eq!(parse(&stun_response(id, me), id), Some(me));
}

#[test]
fn foreign_or_broken_answers_are_ignored() {
    let id = random_txid();
    let me = SocketAddr::from((Ipv4Addr::new(203, 0, 113, 5), 54012));
    let good = stun_response(id, me);
    assert_eq!(parse(&stun_response(random_txid(), me), id), None, "other transaction");
    assert_eq!(parse(&good[..good.len() - 1], id), None, "truncated");
    assert_eq!(parse(&request(id), id), None, "a request, not an answer");
    assert_eq!(parse(&[], id), None);
}
