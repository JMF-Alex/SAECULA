use saecula_math::TilePos;

use crate::test_support::{build, give, match_sim, run, spawn, town_center};
use crate::{Command, Queued, Sim};

fn queue(s: &mut Sim, building: crate::ObjectId) -> Vec<Queued> {
    s.buildings().into_iter().find(|b| b.id == building).unwrap().queue
}

fn advance(s: &mut Sim, player: u8) {
    let tc = town_center(s, player).id;
    s.submit(player, Command::Advance { building: tc });
    s.tick();
}

#[test]
fn every_age_can_be_reached_in_order() {
    let mut s = match_sim();
    give(&mut s, 0, 1_000_000, 1_000_000);
    let max = s.defs().max_age();
    for age in 1..=max {
        advance(&mut s, 0);
        assert_eq!(town_center(&mut s, 0).queue, vec![Queued::Age(age)]);
        let ticks = s.defs().ages[usize::from(age)].research_ticks;
        run(&mut s, ticks);
        assert_eq!(s.age(0), age);
    }
    advance(&mut s, 0); // past the last age: ignored
    assert_eq!(town_center(&mut s, 0).queue, vec![]);
    assert_eq!(s.age(1), 0, "the other player is unaffected");
}

#[test]
fn advancing_costs_the_age_price_and_is_not_queued_twice() {
    let mut s = match_sim();
    give(&mut s, 0, 5000, 5000);
    let price = s.defs().ages[1].cost;
    let tc = town_center(&mut s, 0).id;
    s.submit(0, Command::Advance { building: tc });
    s.submit(0, Command::Advance { building: tc });
    s.tick();
    assert_eq!(town_center(&mut s, 0).queue.len(), 1);
    assert_eq!(
        (s.stock(0).food, s.stock(0).wood),
        (5000 - price.food, 5000 - price.wood)
    );
}

#[test]
fn units_and_buildings_wait_for_their_age() {
    let mut s = match_sim();
    give(&mut s, 0, 5000, 5000);
    let barracks = build(&mut s, 0, "barracks", TilePos::new(2, 2));
    let swordsman = s.defs().unit_named("swordsman").unwrap();
    s.submit(
        0,
        Command::Train {
            building: barracks,
            unit: swordsman,
        },
    );
    s.tick();
    assert_eq!(queue(&mut s, barracks), vec![]);
    s.world.resource_mut::<crate::progress::Progresses>().0[0].age = 3;
    s.submit(
        0,
        Command::Train {
            building: barracks,
            unit: swordsman,
        },
    );
    s.tick();
    assert_eq!(queue(&mut s, barracks), vec![Queued::Unit(swordsman)]);
}

#[test]
fn techs_strengthen_old_and_new_units_once() {
    let mut s = match_sim();
    give(&mut s, 0, 5000, 5000);
    s.world.resource_mut::<crate::progress::Progresses>().0[0].age = 3;
    let barracks = build(&mut s, 0, "barracks", TilePos::new(2, 2));
    let armor = s.defs().tech_named("iron_armor").unwrap();
    let old = spawn(&mut s, 0, "spearman", TilePos::new(8, 2));
    let base = s.units().into_iter().find(|u| u.id == old).unwrap().max_hp;
    s.submit(
        0,
        Command::Research {
            building: barracks,
            tech: armor,
        },
    );
    s.submit(
        0,
        Command::Research {
            building: barracks,
            tech: armor,
        },
    );
    s.tick();
    let ticks = s.defs().tech(armor).research_ticks;
    run(&mut s, ticks);
    assert!(saecula_data::has(s.techs(0), armor));
    let hp = |s: &mut Sim, id| s.units().into_iter().find(|u| u.id == id).unwrap().max_hp;
    assert_eq!(hp(&mut s, old), base + 25, "researched once, applied once");
    let new = spawn(&mut s, 0, "spearman", TilePos::new(8, 4));
    assert_eq!(hp(&mut s, new), base + 25);
    s.submit(
        0,
        Command::Research {
            building: barracks,
            tech: armor,
        },
    );
    s.tick();
    assert_eq!(queue(&mut s, barracks), vec![], "already known");
}

#[test]
fn techs_need_their_age_and_building() {
    let mut s = match_sim();
    give(&mut s, 0, 5000, 5000);
    let tc = town_center(&mut s, 0).id;
    let baskets = s.defs().tech_named("baskets").unwrap();
    let rifling = s.defs().tech_named("rifling").unwrap();
    s.submit(
        0,
        Command::Research {
            building: tc,
            tech: baskets,
        },
    ); // age 1 tech in age 0
    s.submit(
        0,
        Command::Research {
            building: tc,
            tech: rifling,
        },
    ); // wrong building
    s.tick();
    assert_eq!(town_center(&mut s, 0).queue, vec![]);
    s.world.resource_mut::<crate::progress::Progresses>().0[0].age = 1;
    s.submit(
        0,
        Command::Research {
            building: tc,
            tech: baskets,
        },
    );
    s.tick();
    assert_eq!(town_center(&mut s, 0).queue, vec![Queued::Tech(baskets)]);
}
