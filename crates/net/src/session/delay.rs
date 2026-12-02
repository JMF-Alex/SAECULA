//! Adaptive input delay: enough turns for a round trip to the slowest player, re-measured
//! continuously. It rises at once and falls one turn at a time after it has been too high for
//! a while, so a single slow packet does not make it flap.

use std::time::{Duration, Instant};

/// The smallest online delay (ADR-4).
pub(super) const NET_DELAY: u64 = 2;
pub(super) const MAX_DELAY: u64 = 10;
const TURN_MS: u32 = 100;
/// Slack on top of the round trip for frame timing and jitter.
const MARGIN_MS: u32 = 60;
/// How long a lower target must hold before the delay comes down a turn.
const LOWER_AFTER: Duration = Duration::from_secs(5);

/// Turns of delay that cover a round trip of `rtt_ms`.
pub(super) fn delay_for(rtt_ms: u32) -> u64 {
    u64::from((rtt_ms + MARGIN_MS).div_ceil(TURN_MS)).clamp(NET_DELAY, MAX_DELAY)
}

/// Smooths round-trip samples (integer EWMA, 1/4 weight for the new sample).
pub(super) fn smooth(old: Option<u32>, sample: u32) -> u32 {
    old.map_or(sample, |o| (o * 3 + sample) / 4)
}

#[derive(Default)]
pub(super) struct Adapter {
    lower_since: Option<Instant>,
}

impl Adapter {
    /// The delay to use now, given the current one and the slowest smoothed round trip.
    pub(super) fn next(&mut self, current: u64, rtt_ms: u32, now: Instant) -> u64 {
        let target = delay_for(rtt_ms);
        if target >= current {
            self.lower_since = None;
            return target;
        }
        let since = *self.lower_since.get_or_insert(now);
        if now.duration_since(since) >= LOWER_AFTER {
            self.lower_since = None;
            return current - 1;
        }
        current
    }
}

#[cfg(test)]
#[path = "../../../../tests/crates/net/src/session/delay.rs"]
mod tests;
