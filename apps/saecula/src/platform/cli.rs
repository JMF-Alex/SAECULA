//! Command-line options: skip the menu and start a match directly.

pub const USAGE: &str = "usage: saecula [--single | --host | --host-room CODE | --join HOST:PORT | --join-room CODE | --p2p-host | --p2p-join]
  (no option)       open the main menu
  --single          play against the computer
  --host            host a 2-player game, listening on the configured UDP port
  --host-room CODE  host through the relay in saecula.toml under room CODE (a number)
  --join HOST:PORT  join a game hosted with --host
  --join-room CODE  join a game hosted with --host-room CODE
  --p2p-host        host peer-to-peer: swap connection codes, no server
  --p2p-join        join peer-to-peer";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Mode {
    Single,
    Host,
    HostRoom(u32),
    Join(String),
    JoinRoom(u32),
    /// Peer-to-peer by connection code, no server.
    PeerHost,
    PeerJoin,
}

/// `None` means "show the menu".
pub fn parse(args: impl Iterator<Item = String>) -> Result<Option<Mode>, String> {
    let args: Vec<String> = args.collect();
    let room = |code: &str| {
        code.trim()
            .parse::<u32>()
            .map_err(|_| format!("room code must be a number, got {code:?}"))
    };
    let mode = match args.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        [] => return Ok(None),
        ["--single"] => Mode::Single,
        ["--host"] => Mode::Host,
        ["--host-room", code] => Mode::HostRoom(room(code)?),
        ["--join", addr] => Mode::Join((*addr).to_owned()),
        ["--join-room", code] => Mode::JoinRoom(room(code)?),
        ["--p2p-host"] => Mode::PeerHost,
        ["--p2p-join"] => Mode::PeerJoin,
        _ => return Err(format!("unrecognised arguments: {}", args.join(" "))),
    };
    Ok(Some(mode))
}

#[cfg(test)]
#[path = "../../../../tests/apps/saecula/src/platform/cli.rs"]
mod tests;
