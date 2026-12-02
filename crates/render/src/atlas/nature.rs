//! Resource nodes: trees, berry bushes and ore piles. Fixed colours, no team pixels. Bushes and
//! ores are drawn once per tile of their footprint, so each of the four frames is a slightly
//! different variant (a 2×2 node shows four distinct clumps).

use super::canvas::{Canvas, Px, fixed};

pub(super) fn tree(c: &mut Canvas) {
    c.rect(11, 15, 12, 23, fixed(0x5C4028));
    c.rect(12, 15, 12, 23, fixed(0x463020));
    c.ellipse(12, 10, 8, 7, fixed(0x24502A));
    c.ellipse(11, 8, 7, 6, fixed(0x2F6B34));
    c.ellipse(10, 6, 4, 3, fixed(0x3E8A43));
    c.ellipse(9, 5, 1, 1, fixed(0x5FA65A));
}

/// Small per-variant offsets so neighbouring clumps do not look stamped.
fn jitter(variant: u8) -> (i32, i32) {
    [(0, 0), (1, -1), (-1, 0), (0, 1)][usize::from(variant % 4)]
}

pub(super) fn bush(c: &mut Canvas, variant: u8) {
    let (jx, jy) = jitter(variant);
    c.ellipse(12, 21, 11, 3, fixed(0x24381F)); // shadow on the tile
    c.ellipse(12 + jx, 17 + jy, 10, 5, fixed(0x2F5A2E));
    c.ellipse(11 + jx, 15 + jy, 8, 4, fixed(0x3E7A3C));
    c.ellipse(9 + jx, 14 + jy, 3, 2, fixed(0x4E9248));
    let berries = [
        (5, 17),
        (8, 14),
        (12, 16),
        (16, 18),
        (11, 19),
        (18, 15),
        (14, 13),
        (7, 20),
    ];
    for (i, (x, y)) in berries.into_iter().enumerate() {
        if (i + usize::from(variant)) % 5 == 4 {
            continue;
        }
        c.set(x + jx, y + jy, fixed(0xB8304E));
        c.set(x + jx - 1, y + jy - 1, fixed(0xE06080));
    }
}

/// Rock colours (dark, mid, light) and the ore fleck colours (deep, bright).
pub(super) struct Ore {
    pub rock: [Px; 3],
    pub fleck: [Px; 2],
}

pub(super) const STONE: Ore = Ore {
    rock: [fixed(0x6E6A62), fixed(0x9A968C), fixed(0xC4C0B4)],
    fleck: [fixed(0xB0AC9F), fixed(0xE4E0D4)],
};
pub(super) const GOLD: Ore = Ore {
    rock: [fixed(0x4E463C), fixed(0x6E6458), fixed(0x8C8070)],
    fleck: [fixed(0xD9A521), fixed(0xFFE98A)],
};
pub(super) const IRON: Ore = Ore {
    rock: [fixed(0x4A3C34), fixed(0x6B5A50), fixed(0x8A7466)],
    fleck: [fixed(0x9A4524), fixed(0xD8845A)],
};

/// A pile of three boulders with ore showing through.
pub(super) fn ore(c: &mut Canvas, variant: u8, ore: &Ore) {
    let (jx, jy) = jitter(variant);
    let [dark, mid, light] = ore.rock;
    c.ellipse(12, 21, 11, 3, fixed(0x2A2824)); // shadow on the tile
    for (x, y, rx, ry) in [(7, 17, 5, 4), (16, 17, 5, 4), (12 + jx, 13 + jy, 6, 5)] {
        c.ellipse(x, y + 1, rx, ry, dark);
        c.ellipse(x - 1, y, rx - 1, ry - 1, mid);
        c.ellipse(x - 2, y - 1, rx / 2, ry / 2, light);
    }
    let flecks = [
        (5, 18),
        (9, 16),
        (14, 18),
        (18, 16),
        (11, 12),
        (14, 14),
        (8, 19),
        (17, 19),
    ];
    for (i, (x, y)) in flecks.into_iter().enumerate() {
        if (i + usize::from(variant)) % 4 == 3 {
            continue;
        }
        c.set(x + jx, y, ore.fleck[0]);
        c.set(x + jx - 1, y - 1, ore.fleck[1]);
    }
}
