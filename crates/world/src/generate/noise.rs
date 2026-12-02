//! Integer value noise.

/// Integer hash of a lattice point to `0..65536`.
fn hash(x: u32, y: u32, seed: u32) -> u32 {
    let mut h = x.wrapping_mul(0x8DA6_B343) ^ y.wrapping_mul(0xD816_3841) ^ seed.wrapping_mul(0xCB1A_B31F);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h >> 16
}

/// Smoothed value noise with lattice spacing `cell`, in `0..65536`.
fn value_noise(x: u32, y: u32, cell: u32, seed: u32) -> u32 {
    let smooth = |f: i64| (f * f * (3 * 65536 - 2 * f)) >> 32; // smoothstep in 16.16
    let (cx, cy) = (x / cell, y / cell);
    let fx = smooth(i64::from(x % cell) * 65536 / i64::from(cell));
    let fy = smooth(i64::from(y % cell) * 65536 / i64::from(cell));
    let v = |dx, dy| i64::from(hash(cx + dx, cy + dy, seed));
    let lerp = |a: i64, b: i64, t: i64| a + (((b - a) * t) >> 16);
    lerp(lerp(v(0, 0), v(1, 0), fx), lerp(v(0, 1), v(1, 1), fx), fy) as u32
}

/// Four octaves of value noise, in `0..65536`.
pub(super) fn fbm(x: u32, y: u32, seed: u32) -> u32 {
    let octaves = [(32, 8), (16, 4), (8, 2), (4, 1)];
    let sum: u32 = octaves
        .iter()
        .enumerate()
        .map(|(i, &(cell, amp))| value_noise(x, y, cell, seed.wrapping_add(i as u32)) * amp)
        .sum();
    sum / 15
}

#[cfg(test)]
#[path = "../../../../tests/crates/world/src/generate/noise.rs"]
mod tests;
