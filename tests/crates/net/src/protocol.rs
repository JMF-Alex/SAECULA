use saecula_math::TilePos;
use saecula_sim::ObjectId;

use super::*;

#[test]
fn messages_round_trip() {
    let msg = Msg::Bundles {
        from: 12,
        bundles: vec![vec![(
            1,
            vec![Command::Move {
                units: vec![ObjectId(3), ObjectId(9)],
                target: TilePos::new(-4, 70),
            }],
        )]],
        desync: Some(40),
        delay: 3,
        ping: 1234,
    };
    assert_eq!(decode(&encode(&msg)), Some(msg));
}

#[test]
fn garbage_and_oversized_packets_are_rejected() {
    assert_eq!(decode(&[0xFF, 0xFF, 0xFF, 0xFF, 0x0F]), None);
    assert_eq!(decode(&[]), None);
    assert_eq!(decode(&vec![0; MAX_PACKET + 1]), None);
    // A length prefix claiming billions of commands must fail, not allocate.
    assert_eq!(decode(&[3, 0, 0xFF, 0xFF, 0xFF, 0xFF, 0x0F]), None);
}
