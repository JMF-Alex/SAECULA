//! The SAECULA relay server: forwards game datagrams between players in the same room so
//! nobody has to open ports. Run it on any machine with a public IP and open its UDP port there.
//! Usage: `saecula-relay [port]` (default 27015).

// shortcut: one thread, std UDP; move to tokio and split rendezvous/relay if load ever needs it.

const DEFAULT_PORT: u16 = 27015;

fn main() {
    let port = std::env::args()
        .nth(1)
        .and_then(|p| p.parse().ok())
        .unwrap_or(DEFAULT_PORT);
    let socket = match std::net::UdpSocket::bind(("0.0.0.0", port)) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("cannot listen on UDP port {port}: {e}");
            std::process::exit(1);
        }
    };
    println!("saecula relay listening on UDP port {port}");
    if let Err(e) = saecula_net::relay::Relay::serve(&socket) {
        eprintln!("relay stopped: {e}");
        std::process::exit(1);
    }
}
