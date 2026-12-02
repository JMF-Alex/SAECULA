//! Runs AI-vs-AI matches without a window and prints the results.
//! Usage: `saecula-headless [first_seed] [matches] [players]` (defaults: 1, 5, 2).

/// 60 game-minutes at 20 ticks per second.
const MAX_TICKS: u64 = 20 * 60 * 60;

fn main() {
    let mut args = std::env::args().skip(1).map(|a| a.parse::<u32>());
    let first = args.next().and_then(Result::ok).unwrap_or(1);
    let count = args.next().and_then(Result::ok).unwrap_or(5);
    let players = args.next().and_then(Result::ok).unwrap_or(2).clamp(2, 8) as u8;
    for seed in first..first + count {
        let start = std::time::Instant::now();
        let r = saecula_ai::run_match(saecula_sim::map_size(players), seed, players, MAX_TICKS);
        let winner = r
            .winner
            .map_or_else(|| "none (time limit)".to_owned(), |p| format!("player {p}"));
        println!(
            "seed {seed}: winner {winner} after {}:{:02} game time, hash {:#018x}, {:.2?} real time",
            r.ticks / 20 / 60,
            r.ticks / 20 % 60,
            r.hash,
            start.elapsed()
        );
    }
}
