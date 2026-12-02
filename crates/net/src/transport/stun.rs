//! A minimal STUN client (RFC 5389 Binding): asks a public STUN server which address our UDP
//! socket has on the internet, as seen from outside the home router. That is all we need from
//! a third party; no game data ever goes there.

use std::hash::{BuildHasher, Hasher};
use std::net::{Ipv4Addr, SocketAddr};

const COOKIE: u32 = 0x2112_A442;
const BINDING_REQUEST: [u8; 2] = [0x00, 0x01];
const BINDING_SUCCESS: [u8; 2] = [0x01, 0x01];
const MAPPED_ADDRESS: u16 = 0x0001;
const XOR_MAPPED_ADDRESS: u16 = 0x0020;
const IPV4: u8 = 0x01;

pub(crate) type TxId = [u8; 12];

pub(crate) fn random_txid() -> TxId {
    let mut id = [0; 12];
    for chunk in id.chunks_mut(8) {
        let r = std::collections::hash_map::RandomState::new().build_hasher().finish();
        chunk.copy_from_slice(&r.to_le_bytes()[..chunk.len()]);
    }
    id
}

pub(crate) fn request(txid: TxId) -> Vec<u8> {
    let mut p = BINDING_REQUEST.to_vec();
    p.extend([0, 0]); // no attributes
    p.extend(COOKIE.to_be_bytes());
    p.extend(txid);
    p
}

/// Our public address from a Binding success response to `txid` (IPv4 only).
pub(crate) fn parse(data: &[u8], txid: TxId) -> Option<SocketAddr> {
    if data.len() < 20 || data[..2] != BINDING_SUCCESS || data[4..8] != COOKIE.to_be_bytes() || data[8..20] != txid {
        return None;
    }
    let len = usize::from(u16::from_be_bytes([data[2], data[3]]));
    let mut attrs = data.get(20..20 + len)?;
    let mut plain = None;
    while attrs.len() >= 4 {
        let kind = u16::from_be_bytes([attrs[0], attrs[1]]);
        let n = usize::from(u16::from_be_bytes([attrs[2], attrs[3]]));
        let value = attrs.get(4..4 + n)?;
        if let [_, IPV4, p0, p1, a, b, c, d] = *value {
            let (port, ip) = (u16::from_be_bytes([p0, p1]), u32::from_be_bytes([a, b, c, d]));
            match kind {
                XOR_MAPPED_ADDRESS => {
                    let ip = Ipv4Addr::from_bits(ip ^ COOKIE);
                    return Some(SocketAddr::from((ip, port ^ (COOKIE >> 16) as u16)));
                }
                MAPPED_ADDRESS => plain = Some(SocketAddr::from((Ipv4Addr::from_bits(ip), port))),
                _ => {}
            }
        }
        attrs = attrs.get((4 + n).next_multiple_of(4)..).unwrap_or(&[]);
    }
    plain
}

#[cfg(test)]
#[path = "../../../../tests/crates/net/src/transport/stun.rs"]
mod tests;
