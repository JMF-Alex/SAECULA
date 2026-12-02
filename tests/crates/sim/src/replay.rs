use super::*;
use crate::test_support::{SEED, SIZE, match_sim, scripted_match};

#[test]
fn replay_reproduces_the_live_hash() {
    let mut live = match_sim();
    let civs = vec![CivId(1), CivId(2)];
    live.set_civ(0, civs[0]);
    live.set_civ(1, civs[1]);
    scripted_match(&mut live, 600);
    let replay = Replay {
        map_size: SIZE,
        map_seed: SEED,
        players: 2,
        custom: None,
        civs,
        commands: live.log().to_vec(),
        ticks: 600,
    };
    assert_eq!(replay.run(), live.state_hash());
    assert_eq!(replay.run(), replay.run());
}

/// Pinned hash of the scripted match. It must be identical on every OS and CPU (this is the
/// cross-platform determinism check once Linux CI exists). If a sim change alters behaviour on
/// purpose, update the constant and say so in the commit.
#[test]
fn golden_hash() {
    let mut s = match_sim();
    scripted_match(&mut s, 600);
    assert_eq!(s.state_hash(), GOLDEN, "state hash changed: {:#x}", s.state_hash());
}

// Changed: gathering is 1 unit per 2 s, 15 per load, at most 6 workers per 2x2 berry bush; two
// bushes per base and no wild berries; trees hold 500 wood.
const GOLDEN: u64 = 0xf21c_3e58_b0c8_3619;
