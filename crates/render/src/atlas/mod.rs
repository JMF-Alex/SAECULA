//! The sprite atlas: pixel art drawn in code at startup (no image files, no licences). Each
//! look has [`FRAMES`] frames of [`CELL`]×[`CELL`] pixels in one row: 0 idle, 1-2 moving,
//! 3 acting. Team-coloured pixels are tinted per player by the sprite shader.
//
// shortcut: art is generated, not hand-drawn; to ship painted art, load a PNG with the same
// layout (one row per look, FRAMES cells) in `pixels` instead.

mod canvas;
mod machines;
mod nature;
mod people;

use canvas::{Canvas, Px};

/// Frame size in texels (and in world-screen pixels at scale 1).
pub const CELL: usize = 24;
pub const FRAMES: usize = 4;

/// What a sprite looks like.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    Worker,
    Spearman,
    Archer,
    Swordsman,
    Gunner,
    Cavalry,
    HorseArcher,
    Chariot,
    Cannon,
    Tank,
    Drone,
    Tree,
    Bush,
    Stone,
    Gold,
    Iron,
}

impl Look {
    pub const ALL: [Look; 16] = [
        Look::Worker,
        Look::Spearman,
        Look::Archer,
        Look::Swordsman,
        Look::Gunner,
        Look::Cavalry,
        Look::HorseArcher,
        Look::Chariot,
        Look::Cannon,
        Look::Tank,
        Look::Drone,
        Look::Tree,
        Look::Bush,
        Look::Stone,
        Look::Gold,
        Look::Iron,
    ];

    /// The look named in the game data (`"look"` of a unit), e.g. `"horse_archer"`.
    pub fn from_name(name: &str) -> Option<Look> {
        let names = [
            "worker",
            "spearman",
            "archer",
            "swordsman",
            "gunner",
            "cavalry",
            "horse_archer",
            "chariot",
            "cannon",
            "tank",
            "drone",
            "tree",
            "bush",
            "stone",
            "gold",
            "iron",
        ];
        names.iter().position(|n| *n == name).map(|i| Look::ALL[i])
    }

    fn row(self) -> usize {
        Look::ALL.iter().position(|l| *l == self).unwrap_or(0)
    }

    fn draw(self, c: &mut Canvas, frame: u8) {
        match self {
            Look::Worker => people::worker(c, frame),
            Look::Spearman => people::spearman(c, frame),
            Look::Archer => people::archer(c, frame),
            Look::Swordsman => people::swordsman(c, frame),
            Look::Gunner => people::gunner(c, frame),
            Look::Cavalry => machines::cavalry(c, frame, false),
            Look::HorseArcher => machines::cavalry(c, frame, true),
            Look::Chariot => machines::chariot(c, frame),
            Look::Cannon => machines::cannon(c, frame),
            Look::Tank => machines::tank(c, frame),
            Look::Drone => machines::drone(c, frame),
            Look::Tree => nature::tree(c),
            Look::Bush => nature::bush(c, frame),
            Look::Stone => nature::ore(c, frame, &nature::STONE),
            Look::Gold => nature::ore(c, frame, &nature::GOLD),
            Look::Iron => nature::ore(c, frame, &nature::IRON),
        }
    }
}

pub(crate) const WIDTH: u32 = (CELL * FRAMES) as u32;
pub(crate) const HEIGHT: u32 = (CELL * Look::ALL.len()) as u32;

/// The frame drawn on its own canvas, outlined.
fn frame_canvas(look: Look, frame: u8) -> Canvas {
    let mut c = Canvas::new();
    look.draw(&mut c, frame);
    c.outline();
    c
}

/// The whole atlas as RGBA8 (sRGB colour; alpha 255 fixed, 128 team, 0 clear).
pub(crate) fn pixels() -> Vec<u8> {
    let mut out = vec![0; (WIDTH * HEIGHT * 4) as usize];
    for look in Look::ALL {
        for frame in 0..FRAMES {
            let c = frame_canvas(look, frame as u8);
            for (y, row) in c.px.iter().enumerate() {
                for (x, p) in row.iter().enumerate() {
                    let rgba = match *p {
                        Px::Clear => [0; 4],
                        Px::Fixed(v) => [(v >> 16) as u8, (v >> 8) as u8, v as u8, 255],
                        Px::Team(s) => [s, s, s, 128],
                    };
                    let (ax, ay) = (frame * CELL + x, look.row() * CELL + y);
                    let i = (ay * WIDTH as usize + ax) * 4;
                    out[i..i + 4].copy_from_slice(&rgba);
                }
            }
        }
    }
    out
}

/// The idle frame of `look` as CELL×CELL RGBA8 for UI icons, team pixels tinted by `team`
/// (0xRRGGBB) the way the sprite shader tints them.
pub fn portrait(look: Look, team: u32) -> Vec<u8> {
    let c = frame_canvas(look, 0);
    let tint = |s: u8, shift: u32| ((u32::from(s) * ((team >> shift) & 0xFF)) / 255) as u8;
    c.px.iter()
        .flatten()
        .flat_map(|p| match *p {
            Px::Clear => [0; 4],
            Px::Fixed(v) => [(v >> 16) as u8, (v >> 8) as u8, v as u8, 255],
            Px::Team(s) => [tint(s, 16), tint(s, 8), tint(s, 0), 255],
        })
        .collect()
}

/// Texture coordinates `[u0, v0, u1, v1]` of a frame (frames past the last wrap).
pub(crate) fn uv(look: Look, frame: u8) -> [f32; 4] {
    let (w, h) = (WIDTH as f32, HEIGHT as f32);
    let (x, y) = ((usize::from(frame) % FRAMES * CELL) as f32, (look.row() * CELL) as f32);
    [x / w, y / h, (x + CELL as f32) / w, (y + CELL as f32) / h]
}

#[cfg(test)]
#[path = "../../../../tests/crates/render/src/atlas/mod.rs"]
mod tests;
