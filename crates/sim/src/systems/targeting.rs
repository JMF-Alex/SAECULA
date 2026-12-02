//! Ends finished walks and lets idle soldiers pick fights: the nearest enemy unit in sight,
//! else the nearest enemy building. Soldiers attacking a building turn on defenders in sight.

use bevy_ecs::prelude::{Query, Res};
use saecula_math::SUB;

use super::shape_of;
use crate::components::{Building, Health, Movement, Owner, Position, Task, UnitKind};
use crate::geometry::Shape;
use crate::resources::{GameDefs, Tick};
use crate::{ObjectId, PlayerId, SCAN_TICKS};

type Others<'w, 's> = Query<
    'w,
    's,
    (
        &'static ObjectId,
        &'static Owner,
        Option<&'static Position>,
        Option<&'static Building>,
        &'static Health,
    ),
>;

struct Target {
    id: ObjectId,
    owner: PlayerId,
    shape: Shape,
    building: bool,
}

pub(crate) fn acquire(
    tick: Res<Tick>,
    defs: Res<GameDefs>,
    mut units: Query<(&ObjectId, &Owner, &UnitKind, &Position, &mut Task, &Movement)>,
    others: Others,
) {
    let mut targets: Vec<Target> = others
        .iter()
        .filter(|o| o.4.hp > 0)
        .filter_map(|(id, owner, pos, b, _)| {
            Some(Target {
                id: *id,
                owner: owner.0,
                shape: shape_of(b, None, pos)?,
                building: b.is_some(),
            })
        })
        .collect();
    targets.sort_by_key(|t| t.id);

    // Every unit decides from the same snapshot, so iteration order cannot change the result.
    for (id, owner, kind, pos, mut task, mv) in &mut units {
        if *task == Task::Move && mv.path.is_empty() && mv.goal.is_none() && mv.flow.is_none() {
            *task = Task::Idle;
        }
        let def = defs.0.unit(kind.0);
        if def.worker || def.attack.is_none() || !(u64::from(id.0) + tick.0).is_multiple_of(SCAN_TICKS) {
            continue;
        }
        let sieging = match *task {
            Task::Attack { target, .. } => targets
                .binary_search_by_key(&target, |t| t.id)
                .is_ok_and(|i| targets[i].building),
            _ => false,
        };
        if *task != Task::Idle && !sieging {
            continue;
        }
        let sight = i64::from(def.sight) * i64::from(SUB);
        let nearest = |buildings: bool| {
            targets
                .iter()
                .filter(|t| t.owner != owner.0 && t.building == buildings)
                .map(|t| (t.shape.distance(pos.0), t.id))
                .filter(|&(d, _)| d <= sight)
                .min()
                .map(|(_, id)| id)
        };
        if let Some(enemy) = nearest(false) {
            let resume = match *task {
                Task::Attack { target, .. } => Some(target),
                _ => None,
            };
            *task = Task::Attack { target: enemy, resume };
        } else if *task == Task::Idle
            && let Some(b) = nearest(true)
        {
            *task = Task::Attack {
                target: b,
                resume: None,
            };
        }
    }
}
