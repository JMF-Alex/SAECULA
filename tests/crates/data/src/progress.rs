use super::*;

#[test]
fn bonuses_add_up_per_unit_kind() {
    let d = Defs::builtin();
    let id = |n| d.tech_named(n).unwrap();
    let swordsman = d.unit_named("swordsman").unwrap();
    let techs = (1 << id("bronze_weapons").0) | (1 << id("iron_armor").0) | (1 << id("plate_armor").0);
    assert_eq!(d.bonus(techs, swordsman), Bonus { hp: 65, damage: 2 });
    assert_eq!(d.bonus(techs, d.unit_named("tank").unwrap()), Bonus::default());
    assert_eq!(d.bonus(0, swordsman), Bonus::default());
}

#[test]
fn carry_grows_with_techs() {
    let d = Defs::builtin();
    let baskets = d.tech_named("baskets").unwrap();
    assert_eq!(d.carry(0), d.gather.carry);
    assert_eq!(d.carry(1 << baskets.0), d.gather.carry + 5);
    assert!(has(1 << baskets.0, baskets) && !has(0, baskets));
}

#[test]
fn civ_bonuses_are_hidden_techs_and_unique_units_are_exclusive() {
    let d = Defs::builtin();
    let high = d.civ_named("highlanders").unwrap();
    let river = d.civ_named("riverfolk").unwrap();
    let bonus = d.civ(high).unwrap().bonus;
    assert!(d.tech(bonus).civ_only);
    let spear = d.unit_named("spearman").unwrap();
    assert_eq!(d.bonus(1 << bonus.0, spear).hp, 15);
    let clansman = d.unit_named("clansman").unwrap();
    assert!(d.civ_allows(Some(high), clansman));
    assert!(!d.civ_allows(Some(river), clansman));
    assert!(!d.civ_allows(None, clansman));
    assert!(d.civ_allows(None, spear));
}
