use super::*;

#[test]
fn names_read_like_words() {
    assert_eq!(pretty("town_center"), "Town center");
    assert_eq!(pretty("archer"), "Archer");
    assert_eq!(pretty(""), "");
}

#[test]
fn costs_skip_zero_resources() {
    use saecula_data::Cost;
    assert_eq!(
        cost_label(Cost {
            food: 50,
            wood: 0,
            ..Cost::default()
        }),
        "50 food"
    );
    assert_eq!(
        cost_label(Cost {
            food: 0,
            wood: 150,
            ..Cost::default()
        }),
        "150 wood"
    );
    assert_eq!(
        cost_label(Cost {
            food: 60,
            wood: 20,
            ..Cost::default()
        }),
        "60 food, 20 wood"
    );
}
