use crate::test_support::{ids, match_sim, run, town_center};
use crate::{Command, MAX_QUEUE};

#[test]
fn town_center_trains_a_worker_for_its_price() {
    let mut s = match_sim();
    let worker = s.defs().unit_named("worker").unwrap();
    let def = s.defs().unit(worker).clone();
    let tc = town_center(&mut s, 0);
    let before = ids(&mut s, 0).len();
    s.submit(
        0,
        Command::Train {
            building: tc.id,
            unit: worker,
        },
    );
    s.tick();
    assert_eq!(s.stock(0).food, s.defs().start.resources.food - def.cost.food);
    run(&mut s, def.train_ticks);
    assert_eq!(ids(&mut s, 0).len(), before + 1);
    assert_eq!(town_center(&mut s, 0).queue, vec![]);
}

#[test]
fn queue_is_capped_and_only_lists_trainable_units() {
    let mut s = match_sim();
    s.world.resource_mut::<crate::resources::Players>().0[0].food = 10_000;
    let worker = s.defs().unit_named("worker").unwrap();
    let spear = s.defs().unit_named("spearman").unwrap();
    let tc = town_center(&mut s, 0);
    let enemy_tc = town_center(&mut s, 1);
    for _ in 0..MAX_QUEUE + 2 {
        s.submit(
            0,
            Command::Train {
                building: tc.id,
                unit: worker,
            },
        );
    }
    s.submit(
        0,
        Command::Train {
            building: tc.id,
            unit: spear,
        },
    ); // town centers do not train soldiers
    s.submit(
        0,
        Command::Train {
            building: enemy_tc.id,
            unit: worker,
        },
    ); // not ours
    s.tick();
    assert_eq!(town_center(&mut s, 0).queue.len(), MAX_QUEUE);
    assert_eq!(town_center(&mut s, 1).queue, vec![]);
    assert_eq!(s.stock(0).food, 10_000 - 50 * MAX_QUEUE as u32);
}

#[test]
fn trained_units_do_not_stack_on_one_tile() {
    let mut s = match_sim();
    s.world.resource_mut::<crate::resources::Players>().0[0].food = 10_000;
    let worker = s.defs().unit_named("worker").unwrap();
    let ticks = s.defs().unit(worker).train_ticks;
    let tc = town_center(&mut s, 0);
    for _ in 0..3 {
        s.submit(
            0,
            Command::Train {
                building: tc.id,
                unit: worker,
            },
        );
    }
    run(&mut s, 3 * ticks + 3);
    let mut tiles: Vec<_> = s
        .units()
        .iter()
        .filter(|u| u.owner == 0)
        .map(|u| u.pos.tile())
        .collect();
    let n = tiles.len();
    tiles.sort_unstable_by_key(|t| (t.x, t.y));
    tiles.dedup();
    assert_eq!(tiles.len(), n, "every unit on its own tile");
}
