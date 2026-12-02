use super::*;
use crate::{BUILTIN_JSON, Resource};

#[test]
fn builtin_defs_are_valid_and_cross_referenced() {
    let d = Defs::from_json(BUILTIN_JSON).unwrap();
    let worker = d.unit_named("worker").unwrap();
    assert!(d.unit(worker).worker);
    let tc = d.building_named("town_center").unwrap();
    assert_eq!(d.building(tc).trains, vec![worker]);
    assert!(d.building(tc).drop_off);
    assert_eq!(d.start.building, tc);
    assert_eq!(d.start.unit, worker);
    assert_eq!(d.node(d.node_named("tree").unwrap()).resource, Resource::Wood);
}

#[test]
fn unknown_trained_unit_is_rejected() {
    let bad = BUILTIN_JSON.replace("\"trains\": [\"worker\"]", "\"trains\": [\"wizard\"]");
    let err = Defs::from_json(&bad).unwrap_err();
    assert!(matches!(err, DataError::UnknownName { kind: "unit", .. }), "{err}");
}

#[test]
fn unknown_fields_and_bad_stats_are_rejected() {
    assert!(Defs::from_json(&BUILTIN_JSON.replace("\"sight\": 6", "\"sigth\": 6")).is_err());
    assert!(matches!(
        Defs::from_json(&BUILTIN_JSON.replace("\"worker\", \"hp\": 40", "\"worker\", \"hp\": 0")),
        Err(DataError::Invalid(_))
    ));
}

#[test]
fn duplicate_names_are_rejected() {
    let dup = BUILTIN_JSON.replace("\"name\": \"archer\"", "\"name\": \"worker\"");
    assert!(matches!(
        Defs::from_json(&dup),
        Err(DataError::Duplicate { kind: "unit", .. })
    ));
}

#[test]
fn ages_and_techs_are_resolved() {
    let d = Defs::from_json(BUILTIN_JSON).unwrap();
    assert_eq!(d.ages.len(), 14);
    assert_eq!(d.max_age(), 13);
    let rifling = d.tech(d.tech_named("rifling").unwrap());
    assert_eq!(d.building(rifling.at).name, "barracks");
    assert!(rifling.units.contains(&d.unit_named("rifleman").unwrap()));
    // Every unit is trained somewhere, and its building unlocks no later than it does.
    for (i, u) in d.units.iter().enumerate() {
        let at = d.buildings.iter().find(|b| b.trains.contains(&UnitKindId(i as u8)));
        assert!(at.is_some_and(|b| b.age <= u.age), "{}", u.name);
    }
}

#[test]
fn bad_ages_and_techs_are_rejected() {
    let unknown_age = BUILTIN_JSON.replace("\"look\": \"drone\", \"age\": 13", "\"look\": \"drone\", \"age\": 14");
    assert!(matches!(Defs::from_json(&unknown_age), Err(DataError::Invalid(_))));
    let no_time = BUILTIN_JSON.replace("\"research_ticks\": 600 },", "\"research_ticks\": 0 },");
    assert!(matches!(Defs::from_json(&no_time), Err(DataError::Invalid(_))));
    let bad_unit = BUILTIN_JSON.replace("\"units\": [\"cannon\"]", "\"units\": [\"catapult\"]");
    assert!(matches!(
        Defs::from_json(&bad_unit),
        Err(DataError::UnknownName { kind: "unit", .. })
    ));
    let bad_at = BUILTIN_JSON.replace("\"at\": \"stable\"", "\"at\": \"castle\"");
    assert!(matches!(
        Defs::from_json(&bad_at),
        Err(DataError::UnknownName { kind: "building", .. })
    ));
}
