use saecula_data::CivId;
use saecula_math::TilePos;

use crate::test_support::{build, give, match_sim, run, town_center};
use crate::{Command, Queued, Sim};

fn civ(s: &Sim, name: &str) -> CivId {
    s.defs().civ_named(name).unwrap()
}

#[test]
fn a_civ_brings_its_bonus_and_starting_resources_once() {
    let mut s = match_sim();
    let before = s.stock(0);
    let high = civ(&s, "highlanders");
    s.set_civ(0, high);
    s.set_civ(0, civ(&s, "riverfolk")); // the civ is fixed for the match
    assert_eq!(s.civ(0), Some(high));
    assert_eq!(s.civ(1), None);
    assert_eq!(s.stock(0).wood, before.wood + 100);
    assert_eq!(s.stock(0).food, before.food);
    let bonus = s.defs().civ(high).unwrap().bonus;
    assert!(saecula_data::has(s.techs(0), bonus));
}

#[test]
fn a_civ_picked_in_the_match_applies_at_the_next_tick_once() {
    let mut s = match_sim();
    let before = s.stock(0);
    let river = civ(&s, "riverfolk");
    s.submit(0, Command::ChooseCiv { civ: river });
    s.submit(
        0,
        Command::ChooseCiv {
            civ: civ(&s, "highlanders"),
        },
    );
    assert_eq!(s.civ(0), None, "not before the tick");
    s.tick();
    assert_eq!((s.civ(0), s.civ(1)), (Some(river), None));
    assert!(s.stock(0).food >= before.food + 150);
    assert_eq!(s.stock(0).wood, before.wood, "the second pick is ignored");
}

#[test]
fn unique_units_belong_to_their_civ() {
    let mut s = match_sim();
    s.set_civ(0, civ(&s, "highlanders"));
    s.set_civ(1, civ(&s, "riverfolk"));
    let clansman = s.defs().unit_named("clansman").unwrap();
    let queue = |s: &mut Sim, player: u8, origin| {
        give(s, player, 5000, 5000);
        s.world.resource_mut::<crate::progress::Progresses>().0[usize::from(player)].age = 3;
        let barracks = build(s, player, "barracks", origin);
        s.submit(
            player,
            Command::Train {
                building: barracks,
                unit: clansman,
            },
        );
        s.tick();
        s.buildings().into_iter().find(|b| b.id == barracks).unwrap().queue
    };
    assert_eq!(queue(&mut s, 0, TilePos::new(2, 2)), vec![Queued::Unit(clansman)]);
    assert_eq!(queue(&mut s, 1, TilePos::new(2, 8)), vec![]);
}

#[test]
fn civ_bonuses_cannot_be_researched() {
    let mut s = match_sim();
    give(&mut s, 0, 5000, 5000);
    let bonus = s.defs().civ(civ(&s, "riverfolk")).unwrap().bonus;
    let tc = town_center(&mut s, 0).id;
    s.submit(
        0,
        Command::Research {
            building: tc,
            tech: bonus,
        },
    );
    run(&mut s, 3);
    assert!(!saecula_data::has(s.techs(0), bonus));
}
