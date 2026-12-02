//! Which sounds a frame calls for, from what changed since the last frame: units trained,
//! buildings finished, the age, fights and deaths on screen, selection and orders, the end.

use std::collections::{BTreeMap, BTreeSet};

use glam::Vec2;
use saecula_math::iso;
use saecula_sim::{Activity, ObjectId};

use super::Sfx;
use crate::game::Game;

/// Minimum ticks between two hit (or two death) sounds, so battles do not machine-gun.
const HIT_GAP: u64 = 8;
const DEATH_GAP: u64 = 4;

#[derive(Default)]
pub struct Cues {
    started: bool,
    mine: BTreeSet<ObjectId>,
    finished: BTreeSet<ObjectId>,
    age: u8,
    /// Every unit's last screen position, to place deaths.
    seen: BTreeMap<ObjectId, Vec2>,
    selection: (usize, Option<ObjectId>, Option<ObjectId>),
    issued: u32,
    next_hit: u64,
    next_death: u64,
    ended: bool,
}

impl Cues {
    pub fn update(&mut self, game: &Game) -> Vec<Sfx> {
        let (v, me, tick) = (&game.view, game.me, game.sim.tick_count());
        let (lo, hi) = game.camera.visible_rect();
        let on_screen = |p: Vec2| p.cmpge(lo).all() && p.cmple(hi).all();
        let seen: BTreeMap<ObjectId, Vec2> = (v.units.iter())
            .map(|u| (u.id, iso::world_to_screen(u.pos.to_tiles())))
            .collect();
        let mine: BTreeSet<ObjectId> = (v.units.iter()).filter(|u| u.owner == me).map(|u| u.id).collect();
        let finished: BTreeSet<ObjectId> = (v.buildings.iter())
            .filter(|b| b.owner == me && b.complete())
            .map(|b| b.id)
            .collect();
        let s = &game.selection;
        let selection = (s.units.len(), s.building, s.node);
        let mut out = Vec::new();
        if self.started {
            let mut cue = |on: bool, s| {
                if on {
                    out.push(s);
                }
            };
            cue(mine.difference(&self.mine).next().is_some(), Sfx::Trained);
            cue(finished.difference(&self.finished).next().is_some(), Sfx::Built);
            cue(v.age > self.age, Sfx::Age);
            cue(selection != self.selection && selection != (0, None, None), Sfx::Select);
            cue(game.issued != self.issued, Sfx::Order);
            let died = (self.seen.iter()).any(|(id, p)| !seen.contains_key(id) && on_screen(*p));
            cue(died && tick >= self.next_death, Sfx::Death);
            if died && tick >= self.next_death {
                self.next_death = tick + DEATH_GAP;
            }
            let fighting = (v.units.iter()).any(|u| u.activity == Activity::Attacking && on_screen(seen[&u.id]));
            cue(fighting && tick >= self.next_hit, Sfx::Hit);
            if fighting && tick >= self.next_hit {
                self.next_hit = tick + HIT_GAP;
            }
            if let Some(w) = v.winner.filter(|_| !self.ended) {
                out.push(if w == me { Sfx::Victory } else { Sfx::Defeat });
            }
        }
        *self = Self {
            started: true,
            mine,
            finished,
            age: v.age,
            seen,
            selection,
            issued: game.issued,
            ended: v.winner.is_some(),
            ..*self
        };
        out
    }
}

#[cfg(test)]
#[path = "../../../../tests/apps/saecula/src/audio/cues.rs"]
mod tests;
