use std::net::{Ipv4Addr, SocketAddrV4};

use super::*;

#[test]
fn codes_round_trip() {
    for addr in [
        SocketAddrV4::new(Ipv4Addr::new(203, 0, 113, 5), 54012),
        SocketAddrV4::new(Ipv4Addr::BROADCAST, 65535),
        SocketAddrV4::new(Ipv4Addr::new(1, 2, 3, 4), 1),
    ] {
        let code = encode(addr);
        assert_eq!(code.len(), 11, "{code}");
        assert_eq!(decode(&code), Some(addr));
    }
}

#[test]
fn sloppy_typing_is_forgiven() {
    let addr = SocketAddrV4::new(Ipv4Addr::new(10, 1, 2, 3), 27015);
    let code = encode(addr);
    assert_eq!(
        decode(&format!("  {}  ", code.to_lowercase().replace('-', " "))),
        Some(addr)
    );
    assert_eq!(decode(&code.replace('0', "o").replace('1', "l")), Some(addr));
    assert_eq!(decode("10.1.2.3:27015"), Some(addr));
}

#[test]
fn bad_codes_are_rejected() {
    for bad in [
        "",
        "ABCDE",
        "ABCDE-FGHJK-M",
        "ABCDE-FGHJU",
        "ZZZZZ-ZZZZZ",
        "00000-00000",
    ] {
        assert_eq!(decode(bad), None, "{bad}");
    }
}
