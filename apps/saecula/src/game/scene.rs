//! Turns the snapshot into draw data (sprites, building boxes, outlines) and the matching
//! on-screen rectangles for picking, so what you click is exactly what you see.

use glam::{Vec2, Vec3};
use saecula_math::iso;
use saecula_render::{BuildingSprite, Look, Outline, SPRITE_H, SPRITE_W, UnitSprite};
use saecula_sim::{Activity, BuildingView, NodeView, UnitView};
use saecula_world::TileMap;

use super::Game;
use super::nodes::resource_sprites;
use super::picking::{Kind, ScreenObject};

/// Bronze, brick red, cobalt, moss, plum, teal, gold, rose.
const PLAYER_COLORS: [u32; 8] = [
    0xB0753A, 0xA33B2E, 0x3B6EA8, 0x4E8A3E, 0x7A4E9A, 0x2F8C8A, 0xC9A227, 0xC2567A,
];
const SELECTED: u32 = 0x3FD0D4; // Signal Cyan
const FOUNDATION: u32 = 0x8A7F70;
/// Building materials by era: (from age, wall, roof, pitched roof). Timber and thatch, stone and
/// tile, brick and slate, then concrete with flat roofs.
const ERAS: [(u8, u32, u32, bool); 4] = [
    (0, 0x8B6A45, 0xC9A55A, true),
    (3, 0xA39C8E, 0x8E4B32, true),
    (7, 0x9A5A44, 0x4A4E57, true),
    (11, 0xB9B8B0, 0x6F7478, false),
];
const GHOST_OK: u32 = 0x6BBF59;
const GHOST_BAD: u32 = 0xC0392B;
const HOVER: u32 = 0x7A8C8E;
/// Enemy buildings out of sight: one flat dark tone, no team colour.
const SILHOUETTE: u32 = 0x2C2C30;

#[derive(Default)]
pub struct SceneData {
    pub sprites: Vec<UnitSprite>,
    pub buildings: Vec<BuildingSprite>,
    pub outlines: Vec<Outline>,
}

pub fn player_color(owner: u8) -> u32 {
    PLAYER_COLORS[usize::from(owner) % PLAYER_COLORS.len()]
}

/// A building as a box standing on the lowest corner of its footprint; foundations are drawn
/// low and grow with construction.
fn building_sprite(map: &TileMap, b: &BuildingView, height: u8, age: u8) -> BuildingSprite {
    let corners = (0..=b.size).flat_map(|dy| (0..=b.size).map(move |dx| (b.origin.x + dx, b.origin.y + dy)));
    let heights: Vec<u8> = corners.map(|(x, y)| map.corner(x as u32, y as u32)).collect();
    let (lo, hi) = (
        heights.iter().min().copied().unwrap_or(0),
        heights.iter().max().copied().unwrap_or(0),
    );
    let grown = 0.25 + 0.75 * b.built_pct as f32 / 100.0;
    BuildingSprite {
        origin: Vec3::new(b.origin.x as f32, b.origin.y as f32, f32::from(lo)),
        size: b.size as f32,
        height: f32::from(hi - lo) + f32::from(height) * grown,
        ..building_look(b, age)
    }
}

/// Materials for the owner's era; bare foundations while under construction.
fn building_look(b: &BuildingView, age: u8) -> BuildingSprite {
    let (_, wall, roof, pitched) = ERAS.into_iter().rfind(|e| e.0 <= age).unwrap_or(ERAS[0]);
    let done = b.complete();
    BuildingSprite {
        origin: Vec3::ZERO,
        size: 0.0,
        height: 0.0,
        wall: if done { wall } else { FOUNDATION },
        roof: if done { roof } else { FOUNDATION },
        trim: if done { player_color(b.owner) } else { FOUNDATION },
        pitched: done && pitched,
        door: done,
    }
}

/// A node's sprites, standing on the terrain.
fn node_sprites<'a>(map: &'a TileMap, n: &NodeView) -> impl Iterator<Item = UnitSprite> + 'a {
    resource_sprites(n.tile, n.resource, n.size).map(|mut s| {
        s.pos.z = map.height_at(s.pos.truncate());
        s
    })
}

/// The animation frame: a walk cycle while moving, a strike cycle while working or fighting.
/// `t` is in ticks; the id offsets units so a crowd does not march in step.
fn frame(u: &UnitView, t: f32) -> u8 {
    let t = t + (u.id.0 % 7) as f32 * 0.9;
    match u.activity {
        _ if u.moving => [1, 0, 2, 0][(t * 0.4) as usize % 4],
        Activity::Idle | Activity::Moving => 0,
        Activity::Gathering(_) | Activity::Building | Activity::Attacking => [3, 0][(t * 0.15) as usize % 2],
    }
}

/// Screen rectangle of a sprite standing at `pos` (tile space).
fn sprite_rect(pos: Vec3, size: Vec2) -> (Vec2, Vec2) {
    let feet = iso::world_to_screen(pos);
    (
        feet - Vec2::new(size.x / 2.0, size.y),
        feet + Vec2::new(size.x / 2.0, 0.0),
    )
}

impl Game {
    pub fn scene_data(&self) -> SceneData {
        let defs = self.sim.defs();
        let mut s = SceneData::default();
        let t = self.sim.tick_count() as f32 + self.alpha();
        for (u, pos) in self.view.interpolated(self.alpha()) {
            let color = if self.selection.contains(u.id) {
                SELECTED
            } else {
                player_color(u.owner)
            };
            let look = Look::from_name(&defs.unit(u.kind).look).unwrap_or(Look::Spearman);
            let mut sprite = UnitSprite::unit(pos, color, look, frame(u, t));
            sprite.flip = self.view.left.contains(&u.id);
            s.sprites.push(sprite);
        }
        for n in &self.view.nodes {
            s.sprites.extend(node_sprites(&self.map, n));
        }
        // Cull what is off screen: with thousands of units most are, and the GPU never needs them.
        let (lo, hi) = self.camera.visible_rect();
        (s.sprites).retain(|sp| {
            let (min, max) = sprite_rect(sp.pos, sp.size);
            max.cmpge(lo).all() && min.cmple(hi).all()
        });
        for b in &self.view.buildings {
            let age = self.sim.age(b.owner);
            let mut sprite = building_sprite(&self.map, b, defs.building(b.kind).height, age);
            if self.fog.silhouettes.contains(&b.id) {
                (sprite.wall, sprite.roof, sprite.trim, sprite.door) = (SILHOUETTE, SILHOUETTE, SILHOUETTE, false);
            }
            if b.kind == defs.start.building && b.complete() {
                s.buildings.extend(super::hall::citadel(&mut sprite));
            }
            s.buildings.push(sprite);
            if self.selection.building == Some(b.id) {
                s.outlines.push(Outline::footprint(
                    &self.map,
                    (b.origin.x, b.origin.y),
                    b.size,
                    SELECTED,
                ));
            }
        }
        if let Some(n) = self.selection.node.and_then(|id| self.view.node(id)) {
            s.outlines
                .push(Outline::footprint(&self.map, (n.tile.x, n.tile.y), n.size, SELECTED));
        }
        if let Some(t) = self.hovered_tile() {
            match self.placing {
                Some(kind) => {
                    let origin = self.placement_origin(kind, t);
                    let color = if self.sim.can_place(kind, origin) {
                        GHOST_OK
                    } else {
                        GHOST_BAD
                    };
                    let size = defs.building(kind).size;
                    s.outlines
                        .push(Outline::footprint(&self.map, (origin.x, origin.y), size, color));
                }
                None => s.outlines.push(Outline::footprint(&self.map, (t.x, t.y), 1, HOVER)),
            }
        }
        s
    }

    /// Every object's screen rectangle this frame (world-screen px), for picking and health bars.
    pub fn screen_objects(&self) -> Vec<ScreenObject> {
        let defs = self.sim.defs();
        let mut out = Vec::new();
        for (u, pos) in self.view.interpolated(self.alpha()) {
            let (min, max) = sprite_rect(pos, Vec2::new(SPRITE_W, SPRITE_H));
            out.push(ScreenObject {
                id: u.id,
                owner: Some(u.owner),
                kind: Kind::Unit,
                min,
                max,
                nearness: pos.x + pos.y,
            });
        }
        for n in &self.view.nodes {
            // The whole node is one target: the union of its clumps.
            let (min, max) = node_sprites(&self.map, n)
                .map(|s| sprite_rect(s.pos, s.size))
                .fold((Vec2::MAX, Vec2::MIN), |(lo, hi), (a, b)| (lo.min(a), hi.max(b)));
            let half = n.size as f32 / 2.0;
            let pos = Vec3::new(n.tile.x as f32 + half, n.tile.y as f32 + half, 0.0);
            out.push(ScreenObject {
                id: n.id,
                owner: None,
                kind: Kind::Node,
                min,
                max,
                nearness: pos.x + pos.y,
            });
        }
        for b in (self.view.buildings.iter()).filter(|b| !self.fog.silhouettes.contains(&b.id)) {
            let s = building_sprite(&self.map, b, defs.building(b.kind).height, 0);
            let (o, n) = (s.origin, s.size);
            let corners = [(0.0, 0.0), (n, 0.0), (n, n), (0.0, n)]
                .into_iter()
                .flat_map(|(dx, dy)| [0.0, s.height].map(|h| iso::world_to_screen(o + Vec3::new(dx, dy, h))));
            let (min, max) = corners.fold((Vec2::MAX, Vec2::MIN), |(lo, hi), p| (lo.min(p), hi.max(p)));
            let nearness = o.x + o.y + 2.0 * n;
            out.push(ScreenObject {
                id: b.id,
                owner: Some(b.owner),
                kind: Kind::Building,
                min,
                max,
                nearness,
            });
        }
        out
    }

    /// Footprint origin that centres a building of `kind` on the hovered tile.
    pub fn placement_origin(
        &self,
        kind: saecula_data::BuildingKindId,
        hovered: saecula_math::TilePos,
    ) -> saecula_math::TilePos {
        let size = self.sim.defs().building(kind).size;
        saecula_math::TilePos::new(hovered.x - size / 2, hovered.y - size / 2)
    }
}
