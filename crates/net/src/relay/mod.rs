//! The relay: forwards opaque datagrams between the members of a room, so players behind NAT
//! can play without opening ports. It never decodes or simulates game data. It also tells
//! members each other's public addresses, so they can try a direct path (hole punching) and
//! keep the relay as the fallback.
//!
//! Wire format (one UDP datagram each):
//! - join: `[JOIN, room (u32 LE), is_host]`, re-sent every second as a keep-alive
//! - join reply: `[JOIN, your index, postcard Vec<(index, address)>]`
//! - to the relay: `[destination peer, payload..]`; from the relay: `[source peer, payload..]`
//! - punch (peer to peer, direct): `[PUNCH, room (u32 LE), sender index]`
//! - direct data (peer to peer): `[sender index, payload..]`
//!
//! The host is always member 0 of its room.

mod server;

use std::net::SocketAddr;

pub use server::Relay;

/// First byte of a join packet (never a peer id).
pub const JOIN: u8 = 0xFF;
/// First byte of a hole-punching packet (never a peer id).
pub const PUNCH: u8 = 0xFE;

pub fn join_packet(room: u32, host: bool) -> Vec<u8> {
    let mut p = vec![JOIN];
    p.extend_from_slice(&room.to_le_bytes());
    p.push(u8::from(host));
    p
}

pub fn punch_packet(room: u32, me: u8) -> Vec<u8> {
    let mut p = vec![PUNCH];
    p.extend_from_slice(&room.to_le_bytes());
    p.push(me);
    p
}

pub(crate) fn members_packet(me: u8, members: &[(u8, SocketAddr)]) -> Vec<u8> {
    let mut p = vec![JOIN, me];
    p.extend(postcard::to_stdvec(members).expect("encoding into memory cannot fail"));
    p
}

/// Parses a join reply: our index and every member's public address.
pub(crate) fn parse_members(data: &[u8]) -> Option<(u8, Vec<(u8, SocketAddr)>)> {
    match data {
        [JOIN, me, rest @ ..] => postcard::from_bytes(rest).ok().map(|m| (*me, m)),
        _ => None,
    }
}
