//! ECS components. Private to the sim; the outside world sees the views in `view.rs`.
//!
//! Units: `ObjectId, Owner, UnitKind, Position, Movement, Health, Task, Carry, Cooldown`.
//! Buildings: `ObjectId, Owner, Building, Health, Production`. Resource nodes: `ObjectId, Node`.

use bevy_ecs::prelude::Component;
use saecula_data::{BuildingKindId, NodeKindId, Resource, UnitKindId};
use saecula_math::{TilePos, WorldPos};

use crate::progress::Queued;
use crate::{ObjectId, PlayerId};

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Owner(pub PlayerId);

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Position(pub WorldPos);

#[derive(Component, Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Movement {
    /// Destination waiting for a path search.
    pub goal: Option<TilePos>,
    /// Remaining waypoints, next one last.
    pub path: Vec<TilePos>,
    /// Earliest tick at which a task may ask for another path (throttles chasing).
    pub retry_at: u64,
    /// Following a group flow field (its id) toward its own goal tile.
    pub flow: Option<(u32, TilePos)>,
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct UnitKind(pub UnitKindId);

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Health {
    pub hp: i32,
    pub max: i32,
}

/// Ticks until the unit may hit or harvest again.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Cooldown(pub u32);

/// Resources a worker is carrying back to a drop-off.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Carry {
    pub resource: Option<Resource>,
    pub amount: u32,
}

/// What a unit is doing. Movement toward the task's object is requested by the task systems.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Task {
    #[default]
    Idle,
    /// Ordered walk: ignores enemies until it arrives.
    Move,
    /// Harvest `node`; when it runs out, look for more `resource` near `at`.
    Gather {
        node: ObjectId,
        resource: Resource,
        at: TilePos,
    },
    Build {
        site: ObjectId,
    },
    /// Attack `target`, then go back to attacking `resume` (a building interrupted by defenders).
    Attack {
        target: ObjectId,
        resume: Option<ObjectId>,
    },
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Building {
    pub kind: BuildingKindId,
    /// Top corner (smallest x and y) of the square footprint.
    pub origin: TilePos,
    pub size: i32,
    /// Ticks of construction work done; complete at `build_ticks`.
    pub built: u32,
    pub build_ticks: u32,
}

impl Building {
    pub fn complete(&self) -> bool {
        self.built >= self.build_ticks
    }
}

#[derive(Component, Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Production {
    pub queue: Vec<Queued>,
    /// Ticks spent on the front of the queue.
    pub progress: u32,
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Node {
    pub kind: NodeKindId,
    pub resource: Resource,
    /// Top corner of the footprint.
    pub tile: TilePos,
    /// Footprint side in tiles.
    pub size: i32,
    pub remaining: u32,
}
