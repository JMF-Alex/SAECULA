//! A tiny pixel canvas for drawing one atlas frame in code.

use super::CELL;

/// One atlas pixel. Team pixels are a grey shade that the shader multiplies by the player's
/// colour (stored with alpha 128); fixed pixels keep their colour (alpha 255).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Px {
    Clear,
    Fixed(u32),
    Team(u8),
}

/// Team shades: lit, mid, shadowed.
pub(crate) const T1: Px = Px::Team(255);
pub(crate) const T2: Px = Px::Team(215);
pub(crate) const T3: Px = Px::Team(165);
const OUTLINE: u32 = 0x1A1612;

pub(crate) const fn fixed(c: u32) -> Px {
    Px::Fixed(c)
}

pub(crate) struct Canvas {
    pub px: [[Px; CELL]; CELL],
}

impl Canvas {
    pub fn new() -> Self {
        Self {
            px: [[Px::Clear; CELL]; CELL],
        }
    }

    pub fn set(&mut self, x: i32, y: i32, p: Px) {
        if (0..CELL as i32).contains(&x) && (0..CELL as i32).contains(&y) {
            self.px[y as usize][x as usize] = p;
        }
    }

    /// Inclusive rectangle.
    pub fn rect(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, p: Px) {
        for y in y0..=y1 {
            for x in x0..=x1 {
                self.set(x, y, p);
            }
        }
    }

    pub fn ellipse(&mut self, cx: i32, cy: i32, rx: i32, ry: i32, p: Px) {
        let (rx2, ry2) = ((rx as f32 + 0.5).powi(2), (ry as f32 + 0.5).powi(2));
        for y in cy - ry..=cy + ry {
            for x in cx - rx..=cx + rx {
                let (dx, dy) = ((x - cx) as f32, (y - cy) as f32);
                if dx * dx / rx2 + dy * dy / ry2 <= 1.0 {
                    self.set(x, y, p);
                }
            }
        }
    }

    /// A one-pixel line (Bresenham).
    pub fn line(&mut self, (mut x0, mut y0): (i32, i32), (x1, y1): (i32, i32), p: Px) {
        let (dx, dy) = ((x1 - x0).abs(), -(y1 - y0).abs());
        let (sx, sy) = ((x1 - x0).signum(), (y1 - y0).signum());
        let mut err = dx + dy;
        loop {
            self.set(x0, y0, p);
            if (x0, y0) == (x1, y1) {
                return;
            }
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                x0 += sx;
            }
            if e2 <= dx {
                err += dx;
                y0 += sy;
            }
        }
    }

    /// A dark one-pixel outline around everything drawn, so sprites read on any terrain.
    pub fn outline(&mut self) {
        let solid = |c: &Self, x: i32, y: i32| {
            (0..CELL as i32).contains(&x)
                && (0..CELL as i32).contains(&y)
                && !matches!(c.px[y as usize][x as usize], Px::Clear | Px::Fixed(OUTLINE))
        };
        let mut edge = Vec::new();
        for y in 0..CELL as i32 {
            for x in 0..CELL as i32 {
                let near = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                    .iter()
                    .any(|(dx, dy)| solid(self, x + dx, y + dy));
                if self.px[y as usize][x as usize] == Px::Clear && near {
                    edge.push((x, y));
                }
            }
        }
        for (x, y) in edge {
            self.set(x, y, fixed(OUTLINE));
        }
    }

    #[cfg(test)]
    pub fn opaque(&self) -> usize {
        self.px.iter().flatten().filter(|p| **p != Px::Clear).count()
    }
}
