//! The town center drawn as a small citadel: the main hall gets a flat courtyard roof, a keep
//! rising from its middle and a turret at each corner. Built from plain building boxes, so the
//! renderer needs nothing new.

use glam::Vec3;
use saecula_render::BuildingSprite;

/// The keep and four corner turrets for `hall`, in its colours; flattens `hall`'s own roof.
pub fn citadel(hall: &mut BuildingSprite) -> [BuildingSprite; 5] {
    hall.pitched = false;
    let (o, n, h) = (hall.origin, hall.size, hall.height);
    let part = |origin: Vec3, size: f32, height: f32| BuildingSprite {
        origin,
        size,
        height,
        pitched: true,
        door: false,
        ..*hall
    };
    let keep = n * 0.45;
    let turret = n * 0.24;
    let corner = |dx: f32, dy: f32| {
        let at = |d: f32| d * (n - turret * 0.7) - turret * 0.15;
        part(o + Vec3::new(at(dx), at(dy), 0.0), turret, h + 0.8)
    };
    [
        part(o + Vec3::new((n - keep) / 2.0, (n - keep) / 2.0, h), keep, h * 0.5),
        corner(0.0, 0.0),
        corner(1.0, 0.0),
        corner(0.0, 1.0),
        corner(1.0, 1.0),
    ]
}

#[cfg(test)]
#[path = "../../../../tests/apps/saecula/src/game/hall.rs"]
mod tests;
