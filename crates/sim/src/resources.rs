//! ECS resources: the map, game data, player stockpiles, queued input, and bookkeeping.

use std::collections::{BTreeMap, VecDeque};
use std::sync::Arc;

use bevy_ecs::prelude::{Entity, Resource};
use saecula_data::{Cost, Defs};

use crate::{Command, ObjectId, PlayerId};

pub(crate) use crate::map::Map;

#[derive(Resource)]
pub(crate) struct GameDefs(pub Arc<Defs>);

/// Each player's resource stockpile, indexed by [`PlayerId`].
#[derive(Resource)]
pub(crate) struct Players(pub Vec<Cost>);

/// The winning player, once every other player has lost all buildings.
#[derive(Resource, Default)]
pub(crate) struct Outcome(pub Option<PlayerId>);

/// Commands submitted since the last tick, as `(player, sequence number, command)`.
#[derive(Resource, Default)]
pub(crate) struct Pending(pub Vec<(PlayerId, u32, Command)>);

/// Units waiting for a path search, in order.
#[derive(Resource, Default)]
pub(crate) struct PathQueue(pub VecDeque<ObjectId>);

/// Every live object by id. Sorted, so iterating it is the deterministic object order.
#[derive(Resource, Default)]
pub(crate) struct ObjectIndex(pub BTreeMap<ObjectId, Entity>);

#[derive(Resource, Default)]
pub(crate) struct NextId(pub u32);

impl NextId {
    pub fn take(&mut self) -> ObjectId {
        self.0 += 1;
        ObjectId(self.0 - 1)
    }
}

#[derive(Resource, Default)]
pub(crate) struct Tick(pub u64);
