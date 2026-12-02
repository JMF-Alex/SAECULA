use super::*;

fn args(s: &str) -> Result<Option<Mode>, String> {
    parse(s.split_whitespace().map(str::to_owned))
}

#[test]
fn modes_parse() {
    assert_eq!(args(""), Ok(None));
    assert_eq!(args("--single"), Ok(Some(Mode::Single)));
    assert_eq!(args("--host"), Ok(Some(Mode::Host)));
    assert_eq!(args("--host-room 42"), Ok(Some(Mode::HostRoom(42))));
    assert_eq!(
        args("--join 10.0.0.2:27015"),
        Ok(Some(Mode::Join("10.0.0.2:27015".to_owned())))
    );
    assert_eq!(args("--join-room 7"), Ok(Some(Mode::JoinRoom(7))));
    assert_eq!(args("--p2p-host"), Ok(Some(Mode::PeerHost)));
    assert_eq!(args("--p2p-join"), Ok(Some(Mode::PeerJoin)));
}

#[test]
fn bad_input_is_an_error() {
    assert!(args("--join").is_err());
    assert!(args("--host-room abc").is_err());
    assert!(args("--fly").is_err());
    assert!(args("--host extra").is_err());
}
