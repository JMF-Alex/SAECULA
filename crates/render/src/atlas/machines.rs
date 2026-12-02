//! Mounted units and machines. Same frame meaning as the foot units: 0 idle, 1-2 moving,
//! 3 acting.

use super::canvas::{Canvas, Px, T1, T2, T3, fixed};
use super::people::{DARK_WOOD, FLASH, FLASH_CORE, IRON, STEEL, WOOD};

const HORSE: Px = fixed(0x7A5232);
const HORSE_DARK: Px = fixed(0x5E3E26);
const MANE: Px = fixed(0x3A2A1C);
const SKIN: Px = fixed(0xE0AC7E);
const SMOKE: Px = fixed(0xC8C8C0);
const SMOKE_DARK: Px = fixed(0xA0A09A);

/// A horse facing right, body centred on `cx`; legs swing with the frame.
fn horse(c: &mut Canvas, cx: i32, frame: u8) {
    c.ellipse(cx, 14, 6, 3, HORSE);
    c.rect(cx - 5, 16, cx + 5, 16, HORSE_DARK);
    c.rect(cx + 5, 8, cx + 7, 12, HORSE); // neck
    c.rect(cx + 7, 7, cx + 9, 9, HORSE); // head
    c.set(cx + 10, 9, HORSE_DARK);
    c.set(cx + 7, 6, HORSE);
    c.rect(cx + 4, 8, cx + 5, 11, MANE);
    c.set(cx + 8, 8, fixed(0x1A1612));
    c.rect(cx - 7, 12, cx - 7, 16, MANE); // tail
    let swing = match frame {
        1 => 1,
        2 => -1,
        _ => 0,
    };
    for (x, s) in [(cx - 4, -swing), (cx - 2, swing), (cx + 3, swing), (cx + 5, -swing)] {
        c.rect(x, 17, x, 21, HORSE_DARK);
        c.rect(x + s, 22, x + s, 23, MANE);
    }
}

/// A rider sitting on a horse centred on `cx`.
fn rider(c: &mut Canvas, cx: i32) {
    c.rect(cx - 2, 12, cx + 2, 13, T2); // saddle cloth
    c.rect(cx - 1, 6, cx + 2, 11, T2);
    c.rect(cx - 1, 6, cx - 1, 11, T1);
    c.rect(cx, 12, cx + 1, 14, T3); // leg
    c.rect(cx - 1, 2, cx + 1, 5, SKIN);
    c.rect(cx - 1, 1, cx + 1, 2, IRON);
}

pub(super) fn cavalry(c: &mut Canvas, frame: u8, bow: bool) {
    horse(c, 10, frame);
    rider(c, 10);
    match (bow, frame == 3) {
        (false, false) => c.rect(13, 0, 13, 7, STEEL),
        (false, true) => c.rect(13, 7, 21, 7, STEEL),
        (true, shooting) => {
            c.line((14, 3), (15, 5), WOOD);
            c.line((15, 6), (14, 8), WOOD);
            if shooting {
                c.rect(12, 5, 19, 5, fixed(0xD8C8A0));
            }
        }
    }
}

/// A spoked wheel; the spokes turn between moving frames.
fn wheel(c: &mut Canvas, cx: i32, cy: i32, r: i32, frame: u8) {
    c.ellipse(cx, cy, r, r, DARK_WOOD);
    c.ellipse(cx, cy, r - 1, r - 1, Px::Clear);
    if frame == 1 {
        c.line((cx - r + 1, cy - r + 1), (cx + r - 1, cy + r - 1), WOOD);
        c.line((cx - r + 1, cy + r - 1), (cx + r - 1, cy - r + 1), WOOD);
    } else {
        c.rect(cx - r + 1, cy, cx + r - 1, cy, WOOD);
        c.rect(cx, cy - r + 1, cx, cy + r - 1, WOOD);
    }
    c.set(cx, cy, IRON);
}

pub(super) fn chariot(c: &mut Canvas, frame: u8) {
    horse(c, 15, frame);
    c.rect(8, 15, 11, 15, DARK_WOOD); // pole
    c.rect(2, 11, 9, 16, T2);
    c.rect(2, 11, 9, 11, T1);
    c.rect(9, 11, 9, 16, T3);
    c.rect(4, 5, 7, 10, T2); // driver
    c.rect(5, 1, 7, 4, SKIN);
    c.rect(5, 0, 7, 1, fixed(0xB8893E));
    if frame == 3 {
        c.rect(8, 6, 16, 6, WOOD);
        c.rect(17, 5, 18, 7, STEEL);
    } else {
        c.rect(8, 0, 8, 9, WOOD);
        c.set(8, 0, STEEL);
    }
    wheel(c, 5, 19, 4, frame);
}

pub(super) fn cannon(c: &mut Canvas, frame: u8) {
    let recoil = if frame == 3 { -1 } else { 0 };
    c.line((3, 21), (11, 16), DARK_WOOD); // trail
    c.line((3, 22), (11, 17), DARK_WOOD);
    c.rect(9, 14, 14, 17, T2);
    c.rect(9, 14, 14, 14, T1);
    for dy in 0..3 {
        let shade = if dy == 0 { fixed(0x5B6066) } else { fixed(0x34373B) };
        c.line((8 + recoil, 14 + dy), (20 + recoil, 10 + dy), shade);
    }
    c.rect(20 + recoil, 9, 21 + recoil, 13, fixed(0x34373B)); // muzzle ring
    c.rect(3, 13, 3, 20, DARK_WOOD); // pennant on the trail
    if frame == 2 {
        c.rect(4, 14, 7, 14, T1); // fluttering
        c.rect(4, 15, 6, 15, T2);
    } else {
        c.rect(4, 13, 6, 14, T1);
        c.rect(4, 15, 5, 15, T2);
    }
    wheel(c, 11, 18, 5, frame);
    if frame == 3 {
        c.ellipse(21, 6, 2, 2, SMOKE_DARK);
        c.ellipse(20, 5, 2, 1, SMOKE);
        c.rect(22, 10, 23, 12, FLASH);
        c.set(23, 11, FLASH_CORE);
    }
}

pub(super) fn tank(c: &mut Canvas, frame: u8) {
    c.rect(2, 18, 21, 22, fixed(0x2E302C)); // tracks
    c.rect(3, 23, 20, 23, fixed(0x2E302C));
    for (i, x) in [4, 8, 12, 16, 20].into_iter().enumerate() {
        let lit = (i + usize::from(frame)) % 3 == 0; // the lit wheel rolls along
        c.set(x, 20, if lit { fixed(0x7A7D77) } else { fixed(0x5A5D57) });
    }
    c.rect(3, 14, 20, 17, T2);
    c.rect(3, 14, 20, 14, T1);
    c.rect(20, 15, 21, 17, T3);
    c.rect(8, 10, 14, 13, T2);
    c.rect(8, 10, 14, 10, T1);
    c.rect(10, 9, 11, 9, fixed(0x3E423C)); // hatch
    let recoil = if frame == 3 { -1 } else { 0 };
    c.rect(15 + recoil, 11, 21 + recoil, 11, fixed(0x5A5E58));
    c.rect(15 + recoil, 12, 21 + recoil, 12, fixed(0x3E423C));
    if frame == 3 {
        c.rect(21, 10, 22, 13, FLASH);
        c.set(23, 11, FLASH_CORE);
    }
}

pub(super) fn drone(c: &mut Canvas, frame: u8) {
    let b = if matches!(frame, 1 | 2) { -1 } else { 0 };
    c.ellipse(12, 22, 4, 1, fixed(0x2A2A24)); // shadow on the ground
    c.line((8, 10 + b), (4, 7 + b), fixed(0x3E423C));
    c.line((16, 10 + b), (20, 7 + b), fixed(0x3E423C));
    c.ellipse(12, 10 + b, 4, 2, fixed(0x6E747A));
    c.rect(9, 10 + b, 15, 10 + b, T1);
    c.set(15, 11 + b, fixed(0xE04040));
    let blade = fixed(0xB8C0C8);
    if frame.is_multiple_of(2) {
        c.rect(1, 6 + b, 7, 6 + b, blade);
        c.rect(17, 6 + b, 23, 6 + b, blade);
    } else {
        c.rect(3, 6 + b, 5, 6 + b, blade);
        c.rect(19, 6 + b, 21, 6 + b, blade);
    }
    if frame == 3 {
        c.line((14, 13 + b), (18, 19), fixed(0xFF5050));
    }
}
