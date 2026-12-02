//! Connection codes: a public IPv4 address and port as 10 easy-to-type characters, like
//! `3KX9A-QW2M7`. Players swap codes (chat, voice) instead of running a server.

use std::net::{Ipv4Addr, SocketAddrV4};

/// Crockford base32: no I, L, O or U, so nothing is ambiguous when read aloud.
const ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
const SYMBOLS: usize = 10; // 50 bits hold the 48 of an address and port

pub fn encode(addr: SocketAddrV4) -> String {
    let n = (u64::from(addr.ip().to_bits()) << 16) | u64::from(addr.port());
    let s: String = (0..SYMBOLS)
        .rev()
        .map(|i| char::from(ALPHABET[((n >> (i * 5)) & 31) as usize]))
        .collect();
    format!("{}-{}", &s[..5], &s[5..])
}

/// Accepts any case, dashes and spaces, the usual look-alikes (O for 0, I or L for 1), and a
/// plain `ip:port` too.
pub fn decode(code: &str) -> Option<SocketAddrV4> {
    if let Ok(addr) = code.trim().parse() {
        return Some(addr);
    }
    let mut n = 0u64;
    let mut count = 0;
    for c in code.chars().filter(|c| !c.is_whitespace() && *c != '-') {
        let c = match c.to_ascii_uppercase() {
            'O' => '0',
            'I' | 'L' => '1',
            c => c,
        };
        n = (n << 5) | ALPHABET.iter().position(|&a| char::from(a) == c)? as u64;
        count += 1;
        if count > SYMBOLS {
            return None;
        }
    }
    if count != SYMBOLS || n >> 48 != 0 {
        return None;
    }
    let addr = SocketAddrV4::new(Ipv4Addr::from_bits((n >> 16) as u32), n as u16);
    (!addr.ip().is_unspecified() && addr.port() != 0).then_some(addr)
}

#[cfg(test)]
#[path = "../../../tests/crates/net/src/code.rs"]
mod tests;
