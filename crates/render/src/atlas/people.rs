//! Foot soldiers and workers: one body, different headgear and weapons. Frames: 0 idle,
//! 1 and 2 walking (alternate legs, body raised a pixel), 3 acting (strike, shoot, work).

use super::canvas::{Canvas, Px, T1, T2, T3, fixed};

const SKIN: Px = fixed(0xE0AC7E);
const SKIN_DARK: Px = fixed(0xC08A60);
const EYE: Px = fixed(0x2A2018);
const TROUSERS: Px = fixed(0x4A3F33);
const BOOTS: Px = fixed(0x2A2018);
const BELT: Px = fixed(0x5A3E24);
pub(super) const WOOD: Px = fixed(0x8B5A2B);
pub(super) const DARK_WOOD: Px = fixed(0x5A3A22);
pub(super) const STEEL: Px = fixed(0xC8CED4);
pub(super) const IRON: Px = fixed(0x6E7378);
pub(super) const BRONZE: Px = fixed(0xB8893E);
pub(super) const FLASH: Px = fixed(0xFFD36A);
pub(super) const FLASH_CORE: Px = fixed(0xFFF4C0);

/// Draws the body and returns its vertical offset (-1 while stepping).
fn body(c: &mut Canvas, frame: u8) -> i32 {
    let b = if matches!(frame, 1 | 2) { -1 } else { 0 };
    // Legs: the lifted one is a pixel shorter and swung out.
    let leg = |c: &mut Canvas, x: i32, lifted: bool, out: i32| {
        let (x, bottom) = if lifted { (x + out, 22) } else { (x, 23) };
        c.rect(x, 17 + b, x + 1, bottom - 1, TROUSERS);
        c.rect(x, bottom, x + 1, bottom, BOOTS);
    };
    leg(c, 10, frame == 1, -1);
    leg(c, 13, frame == 2, 1);
    c.rect(9, 11 + b, 14, 16 + b, T2);
    c.rect(9, 11 + b, 9, 16 + b, T1);
    c.rect(14, 11 + b, 14, 16 + b, T3);
    c.rect(9, 15 + b, 14, 15 + b, BELT);
    c.rect(15, 12 + b, 15, 14 + b, T3); // arm
    c.set(15, 15 + b, SKIN); // hand
    c.rect(10, 6 + b, 13, 10 + b, SKIN);
    c.rect(13, 7 + b, 13, 10 + b, SKIN_DARK);
    c.set(12, 8 + b, EYE);
    b
}

pub(super) fn worker(c: &mut Canvas, frame: u8) {
    let b = body(c, frame);
    let straw = fixed(0xC9A55A);
    c.rect(9, 5 + b, 14, 5 + b, straw);
    c.rect(10, 3 + b, 13, 4 + b, straw);
    c.rect(10, 4 + b, 13, 4 + b, fixed(0xA88540));
    if frame == 3 {
        c.line((15, 15), (19, 7), WOOD);
        c.rect(19, 6, 21, 7, IRON);
    } else {
        c.rect(16, 8 + b, 16, 17 + b, WOOD);
        c.rect(17, 8 + b, 18, 9 + b, IRON);
    }
}

fn helmet(c: &mut Canvas, b: i32, metal: Px, crest: bool) {
    c.rect(10, 4 + b, 13, 6 + b, metal);
    c.rect(9, 6 + b, 10, 8 + b, metal);
    c.rect(10, 4 + b, 11, 4 + b, fixed(0xF0E6D2));
    if crest {
        c.rect(10, 2 + b, 13, 3 + b, T1);
    }
}

fn round_shield(c: &mut Canvas, b: i32) {
    c.ellipse(7, 13 + b, 2, 3, T2);
    c.rect(6, 11 + b, 6, 15 + b, T1);
    c.set(7, 13 + b, BRONZE);
}

pub(super) fn spearman(c: &mut Canvas, frame: u8) {
    let b = body(c, frame);
    helmet(c, b, BRONZE, false);
    round_shield(c, b);
    if frame == 3 {
        c.rect(8, 13, 20, 13, WOOD);
        c.rect(21, 12, 22, 14, STEEL);
        c.set(23, 13, STEEL);
    } else {
        c.rect(16, 3 + b, 16, 20 + b, WOOD);
        c.rect(16, b, 16, 2 + b, STEEL);
        c.set(15, 2 + b, STEEL);
        c.set(17, 2 + b, STEEL);
    }
}

pub(super) fn archer(c: &mut Canvas, frame: u8) {
    let b = body(c, frame);
    c.rect(10, 4 + b, 13, 6 + b, T3); // hood
    c.rect(9, 5 + b, 10, 9 + b, T3);
    c.rect(7, 8 + b, 8, 13 + b, DARK_WOOD); // quiver
    c.rect(7, 6 + b, 8, 7 + b, fixed(0xE8E0C8));
    let string = fixed(0xE6E2D0);
    for (x, y) in [(16, 8), (17, 9), (17, 17), (16, 18)] {
        c.set(x, y + b, WOOD);
    }
    c.rect(18, 10 + b, 18, 16 + b, WOOD);
    if frame == 3 {
        c.line((16, 9), (13, 13), string);
        c.line((13, 13), (16, 17), string);
        c.rect(13, 13, 20, 13, fixed(0xD8C8A0));
        c.set(21, 13, STEEL);
    } else {
        c.rect(16, 9 + b, 16, 17 + b, string);
    }
}

pub(super) fn swordsman(c: &mut Canvas, frame: u8) {
    let b = body(c, frame);
    helmet(c, b, fixed(0x9AA0A6), true);
    c.rect(5, 10 + b, 8, 17 + b, T2); // tower shield
    c.rect(5, 10 + b, 8, 10 + b, T1);
    c.rect(8, 10 + b, 8, 17 + b, T3);
    c.rect(6, 12 + b, 7, 15 + b, fixed(0xE0C060));
    if frame == 3 {
        c.rect(16, 11, 16, 13, fixed(0xC9A040));
        c.rect(17, 12, 22, 12, STEEL);
        c.set(23, 12, fixed(0xF4F8FA));
    } else {
        c.rect(16, 6 + b, 16, 14 + b, STEEL);
        c.set(17, 7 + b, fixed(0xF4F8FA));
        c.rect(15, 15 + b, 17, 15 + b, fixed(0xC9A040));
    }
}

pub(super) fn gunner(c: &mut Canvas, frame: u8) {
    let b = body(c, frame);
    let hat = fixed(0x2E2A26);
    c.rect(9, 5 + b, 14, 5 + b, hat);
    c.rect(10, 3 + b, 13, 4 + b, hat);
    c.set(11, 3 + b, T1); // cockade
    c.line((9, 11 + b), (14, 16 + b), fixed(0xE8E0C8)); // cross-belt
    if frame == 3 {
        c.rect(10, 12, 14, 12, DARK_WOOD);
        c.rect(15, 12, 21, 12, IRON);
        c.rect(22, 11, 22, 13, FLASH);
        c.set(23, 12, FLASH_CORE);
    } else {
        c.rect(16, 9 + b, 16, 19 + b, DARK_WOOD);
        c.rect(16, 2 + b, 16, 8 + b, IRON);
    }
}
