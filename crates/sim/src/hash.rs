//! Canonical state hash, compared between peers to detect desyncs.

use crate::Sim;
use crate::components::{Building, Carry, Cooldown, Health, Movement, Node, Owner, Position, Production, Task};
use crate::progress::Progresses;
use crate::resources::{ObjectIndex, Outcome, PathQueue, Players};

/// 64-bit FNV-1a. Hand-written: tiny, dependency-free, and byte-order explicit.
pub(crate) struct Fnv(pub u64);

impl Default for Fnv {
    fn default() -> Self {
        Self(0xcbf2_9ce4_8422_2325)
    }
}

impl Fnv {
    pub fn bytes(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 = (self.0 ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
        }
    }

    pub fn u64(&mut self, v: u64) {
        self.bytes(&v.to_le_bytes());
    }

    pub fn i32(&mut self, v: i32) {
        self.bytes(&v.to_le_bytes());
    }

    pub fn u32(&mut self, v: u32) {
        self.bytes(&v.to_le_bytes());
    }
}

impl Sim {
    /// Hash of a canonical little-endian encoding of the sim state, so equal states give
    /// equal hashes on every platform. Objects are visited in id order.
    pub fn state_hash(&mut self) -> u64 {
        let mut h = Fnv::default();
        h.u64(self.tick_count());
        h.u64(self.world.resource::<PathQueue>().0.len() as u64);
        h.u32(self.world.resource::<Outcome>().0.map_or(u32::MAX, u32::from));
        for stock in &self.world.resource::<Players>().0 {
            h.u32(stock.food);
            h.u32(stock.wood);
            h.u32(stock.stone);
            h.u32(stock.gold);
            h.u32(stock.iron);
        }
        for p in &self.world.resource::<Progresses>().0 {
            h.bytes(&[p.age, p.civ.map_or(u8::MAX, |c| c.0)]);
            h.u64(p.techs);
        }
        for (id, &e) in &self.world.resource::<ObjectIndex>().0 {
            let o = self.world.entity(e);
            h.u32(id.0);
            if let Some(owner) = o.get::<Owner>() {
                h.bytes(&[owner.0]);
            }
            if let Some(p) = o.get::<Position>() {
                for v in [p.0.x, p.0.y, p.0.z] {
                    h.i32(v);
                }
            }
            if let Some(hp) = o.get::<Health>() {
                h.i32(hp.hp);
            }
            if let Some(mv) = o.get::<Movement>() {
                h.u64(mv.retry_at);
                h.u32(mv.path.len() as u32);
                h.u32(u32::from(mv.goal.is_some()));
                for t in mv.goal.iter().chain(&mv.path) {
                    h.i32(t.x);
                    h.i32(t.y);
                }
                // Only flow followers add bytes, so matches without big groups hash as before.
                if let Some((field, goal)) = mv.flow {
                    h.u32(field);
                    h.i32(goal.x);
                    h.i32(goal.y);
                }
            }
            if let Some(task) = o.get::<Task>() {
                for v in task_words(*task) {
                    h.u32(v);
                }
            }
            if let (Some(c), Some(cd)) = (o.get::<Carry>(), o.get::<Cooldown>()) {
                h.u32(c.resource.map_or(u32::MAX, |r| r as u32));
                h.u32(c.amount);
                h.u32(cd.0);
            }
            if let Some(b) = o.get::<Building>() {
                h.u32(b.built);
            }
            if let Some(p) = o.get::<Production>() {
                h.u32(p.progress);
                for q in &p.queue {
                    h.u32(q.word());
                }
            }
            if let Some(n) = o.get::<Node>() {
                h.u32(n.remaining);
            }
        }
        h.0
    }
}

fn task_words(task: Task) -> [u32; 4] {
    match task {
        Task::Idle => [0; 4],
        Task::Move => [1, 0, 0, 0],
        Task::Gather { node, resource, at } => [2, node.0, resource as u32, ((at.x as u32) << 16) ^ at.y as u32],
        Task::Build { site } => [3, site.0, 0, 0],
        Task::Attack { target, resume } => [4, target.0, resume.map_or(u32::MAX, |r| r.0), 0],
    }
}

#[cfg(test)]
#[path = "../../../tests/crates/sim/src/hash.rs"]
mod tests;
