//! Attackers close in on their target and hit it every `cooldown` ticks once in range.

use bevy_ecs::prelude::{Query, Res, ResMut};
use saecula_math::SUB;

use super::{halt, seek, shape_of};
use crate::components::{Building, Cooldown, Health, Movement, Owner, Position, Task, UnitKind};
use crate::progress::Progresses;
use crate::resources::{GameDefs, Map, ObjectIndex, PathQueue, Tick};
use crate::{ObjectId, PlayerId};

type Targets<'w, 's> = Query<
    'w,
    's,
    (
        &'static Owner,
        Option<&'static Position>,
        Option<&'static Building>,
        &'static mut Health,
    ),
>;

pub(crate) fn fight(
    tick: Res<Tick>,
    defs: Res<GameDefs>,
    progress: Res<Progresses>,
    map: Res<Map>,
    index: Res<ObjectIndex>,
    mut queue: ResMut<PathQueue>,
    mut attackers: Query<(&Owner, &UnitKind, &Position, &mut Task, &mut Movement, &mut Cooldown)>,
    mut targets: Targets,
) {
    let alive_enemy = |targets: &Targets, me: PlayerId, t: ObjectId| {
        index
            .0
            .get(&t)
            .copied()
            .filter(|&e| targets.get(e).is_ok_and(|(o, _, _, h)| h.hp > 0 && o.0 != me))
    };
    // Id order: whether a target is already dead depends on who hit it earlier this tick.
    for (&id, &e) in &index.0 {
        let Ok((owner, kind, pos, mut task, mut mv, mut cd)) = attackers.get_mut(e) else {
            continue;
        };
        let Task::Attack { target, resume } = *task else {
            continue;
        };
        let Some(attack) = defs.0.unit(kind.0).attack else {
            *task = Task::Idle;
            continue;
        };
        let Some(te) = alive_enemy(&targets, owner.0, target) else {
            let next = resume.filter(|&r| alive_enemy(&targets, owner.0, r).is_some());
            *task = next.map_or(Task::Idle, |r| Task::Attack {
                target: r,
                resume: None,
            });
            halt(&mut mv);
            continue;
        };
        let Ok((_, tpos, tb, mut health)) = targets.get_mut(te) else {
            continue;
        };
        let Some(shape) = shape_of(tb, None, tpos) else {
            continue;
        };
        if shape.distance(pos.0) <= i64::from(attack.range) + i64::from(SUB / 2) {
            halt(&mut mv);
            if cd.0 == 0 {
                health.hp -= attack.damage + defs.0.bonus(progress.of(owner.0).techs, kind.0).damage;
                cd.0 = attack.cooldown;
            }
        } else {
            seek(&map, &mut queue, tick.0, id, pos.0, &mut mv, shape);
        }
    }
}

#[cfg(test)]
#[path = "../../../../tests/crates/sim/src/systems/combat.rs"]
mod tests;
