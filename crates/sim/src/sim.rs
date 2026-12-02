//! The public simulation handle.

use std::sync::Arc;

use bevy_ecs::prelude::{Schedule, World};
use saecula_data::{BuildingKindId, Cost, Defs};
use saecula_math::TilePos;
use saecula_world::TileMap;

use crate::progress::{Progress, Progresses};
use crate::resources::{GameDefs, Map, NextId, ObjectIndex, Outcome, PathQueue, Pending, Players, Tick};
use crate::{Command, LoggedCommand, MAX_PLAYERS, PlayerId, systems};

pub struct Sim {
    pub(crate) world: World,
    schedule: Schedule,
    next_seq: u32,
    log: Vec<LoggedCommand>,
}

impl Sim {
    /// An empty world on `map` with the built-in game data. Add objects with
    /// [`Sim::setup_match`] (or [`Sim::spawn_start_units`] for movement tests).
    pub fn new(map: Arc<TileMap>) -> Self {
        let mut world = World::new();
        world.insert_resource(Map::new(map));
        world.insert_resource(GameDefs(Arc::new(Defs::builtin())));
        world.insert_resource(Players(vec![Cost::default(); MAX_PLAYERS]));
        world.insert_resource(Progresses(vec![Progress::default(); MAX_PLAYERS]));
        world.init_resource::<Outcome>();
        world.init_resource::<Pending>();
        world.init_resource::<PathQueue>();
        world.init_resource::<crate::systems::flow::Flows>();
        world.init_resource::<ObjectIndex>();
        world.init_resource::<NextId>();
        world.init_resource::<Tick>();
        Self {
            world,
            schedule: systems::schedule(),
            next_seq: 0,
            log: Vec::new(),
        }
    }

    pub fn map(&self) -> &Arc<TileMap> {
        &self.world.resource::<Map>().tiles
    }

    pub fn defs(&self) -> &Arc<Defs> {
        &self.world.resource::<GameDefs>().0
    }

    /// Queues a command; it is applied at the start of the next [`Self::tick`].
    pub fn submit(&mut self, player: PlayerId, command: Command) {
        let tick = self.tick_count();
        self.log.push(LoggedCommand {
            tick,
            player,
            command: command.clone(),
        });
        self.world
            .resource_mut::<Pending>()
            .0
            .push((player, self.next_seq, command));
        self.next_seq += 1;
    }

    pub fn tick(&mut self) {
        // A civ touches stock, techs and unit health at once, so it applies outside the systems.
        let mut chosen = Vec::new();
        self.world.resource_mut::<Pending>().0.retain(|(player, _, c)| match c {
            Command::ChooseCiv { civ } => {
                chosen.push((*player, *civ));
                false
            }
            _ => true,
        });
        for (player, civ) in chosen {
            self.set_civ(player, civ);
        }
        self.schedule.run(&mut self.world);
    }

    pub fn tick_count(&self) -> u64 {
        self.world.resource::<Tick>().0
    }

    /// Every command submitted so far, for replays.
    pub fn log(&self) -> &[LoggedCommand] {
        &self.log
    }

    /// A player's resource stockpile (zero for unknown players).
    pub fn stock(&self, player: PlayerId) -> Cost {
        self.world
            .resource::<Players>()
            .0
            .get(usize::from(player))
            .copied()
            .unwrap_or_default()
    }

    /// The winner, once every other player has lost all their buildings.
    pub fn winner(&self) -> Option<PlayerId> {
        self.world.resource::<Outcome>().0
    }

    /// Whether `building` fits with its top corner at `origin` (for placement previews; the sim
    /// checks again when the command arrives).
    pub fn can_place(&self, building: BuildingKindId, origin: TilePos) -> bool {
        let defs = self.defs();
        usize::from(building.0) < defs.buildings.len() && self.area_free(origin, defs.building(building).size)
    }

    /// Ground units can walk from tile `a` to tile `b`, or next to it when `b` is occupied (a
    /// tree, a building). Buildings and trees count as walls.
    pub fn reachable(&self, a: TilePos, b: TilePos) -> bool {
        let map = self.world.resource::<Map>();
        map.region_near(a).is_some() && map.region_near(a) == map.region_near(b)
    }

    /// A `size`×`size` square at `origin` is walkable, unoccupied, and in one connected region.
    pub fn area_free(&self, origin: TilePos, size: i32) -> bool {
        self.world.resource::<Map>().can_place(origin, size)
    }
}

#[cfg(test)]
#[path = "../../../tests/crates/sim/src/sim.rs"]
mod tests;
