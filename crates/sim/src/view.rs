//! Read-only views of sim objects for rendering, UI and AI. Each list is sorted by id.

use saecula_data::{BuildingKindId, NodeKindId, Resource, UnitKindId};

use crate::progress::Queued;
use saecula_math::{TilePos, WorldPos};

use crate::components::{Building, Carry, Health, Movement, Node, Owner, Position, Production, Task, UnitKind};
use crate::{ObjectId, PlayerId, Sim};

/// What a unit is busy with, coarsely.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Activity {
    Idle,
    Moving,
    Gathering(Resource),
    Building,
    Attacking,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnitView {
    pub id: ObjectId,
    pub owner: PlayerId,
    pub kind: UnitKindId,
    pub pos: WorldPos,
    pub hp: i32,
    pub max_hp: i32,
    pub activity: Activity,
    pub carrying: u32,
    /// What `carrying` is of (kept while the worker does something else).
    pub cargo: Option<Resource>,
    /// Has waypoints left this tick.
    pub moving: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BuildingView {
    pub id: ObjectId,
    pub owner: PlayerId,
    pub kind: BuildingKindId,
    pub origin: TilePos,
    pub size: i32,
    pub hp: i32,
    pub max_hp: i32,
    /// Construction progress, 0..=100.
    pub built_pct: u32,
    pub queue: Vec<Queued>,
    /// Progress of the front of the queue, 0..=100.
    pub train_pct: u32,
}

impl BuildingView {
    pub fn complete(&self) -> bool {
        self.built_pct >= 100
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NodeView {
    pub id: ObjectId,
    pub kind: NodeKindId,
    pub resource: Resource,
    /// Top corner of the footprint.
    pub tile: TilePos,
    /// Footprint side in tiles.
    pub size: i32,
    pub remaining: u32,
}

impl Sim {
    pub fn units(&mut self) -> Vec<UnitView> {
        let mut q = self.world.query::<(
            &ObjectId,
            &Owner,
            &UnitKind,
            &Position,
            &Health,
            &Task,
            &Carry,
            &Movement,
        )>();
        let mut v: Vec<UnitView> = q
            .iter(&self.world)
            .map(|(id, owner, kind, pos, health, task, carry, mv)| UnitView {
                id: *id,
                owner: owner.0,
                kind: kind.0,
                pos: pos.0,
                hp: health.hp,
                max_hp: health.max,
                activity: match task {
                    Task::Idle => Activity::Idle,
                    Task::Move => Activity::Moving,
                    Task::Gather { resource, .. } => Activity::Gathering(*resource),
                    Task::Build { .. } => Activity::Building,
                    Task::Attack { .. } => Activity::Attacking,
                },
                carrying: carry.amount,
                cargo: carry.resource.filter(|_| carry.amount > 0),
                moving: !mv.path.is_empty() || mv.flow.is_some(),
            })
            .collect();
        v.sort_by_key(|u| u.id);
        v
    }

    pub fn buildings(&mut self) -> Vec<BuildingView> {
        let defs = self.defs().clone();
        let mut q = self
            .world
            .query::<(&ObjectId, &Owner, &Building, &Health, &Production)>();
        let mut v: Vec<BuildingView> = q
            .iter(&self.world)
            .map(|(id, owner, b, health, prod)| BuildingView {
                id: *id,
                owner: owner.0,
                kind: b.kind,
                origin: b.origin,
                size: b.size,
                hp: health.hp,
                max_hp: health.max,
                built_pct: (b.built.min(b.build_ticks) * 100) / b.build_ticks,
                queue: prod.queue.clone(),
                train_pct: prod
                    .queue
                    .first()
                    .map_or(0, |q| (prod.progress * 100 / q.ticks(&defs)).min(100)),
            })
            .collect();
        v.sort_by_key(|b| b.id);
        v
    }

    pub fn nodes(&mut self) -> Vec<NodeView> {
        let mut q = self.world.query::<(&ObjectId, &Node)>();
        let mut v: Vec<NodeView> = q
            .iter(&self.world)
            .map(|(id, n)| NodeView {
                id: *id,
                kind: n.kind,
                resource: n.resource,
                tile: n.tile,
                size: n.size,
                remaining: n.remaining,
            })
            .collect();
        v.sort_by_key(|n| n.id);
        v
    }
}
