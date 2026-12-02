use super::*;

#[test]
fn pay_only_when_affordable() {
    let mut bank = Cost {
        food: 100,
        wood: 50,
        ..Cost::default()
    };
    assert!(!bank.pay(&Cost {
        food: 10,
        wood: 60,
        ..Cost::default()
    }));
    assert_eq!(
        bank,
        Cost {
            food: 100,
            wood: 50,
            ..Cost::default()
        }
    );
    assert!(bank.pay(&Cost {
        food: 60,
        wood: 50,
        ..Cost::default()
    }));
    assert_eq!(
        bank,
        Cost {
            food: 40,
            wood: 0,
            ..Cost::default()
        }
    );
}

#[test]
fn add_and_get_by_resource() {
    let mut bank = Cost::default();
    bank.add(Resource::Wood, 7);
    assert_eq!(bank.get(Resource::Wood), 7);
    assert_eq!(bank.get(Resource::Food), 0);
}

#[test]
fn prices_check_every_resource() {
    let bank = Cost {
        food: 10,
        gold: 5,
        ..Cost::default()
    };
    assert!(bank.covers(&Cost {
        gold: 5,
        ..Cost::default()
    }));
    assert!(!bank.covers(&Cost {
        iron: 1,
        ..Cost::default()
    }));
    assert_eq!(Resource::Iron.name(), "iron");
}
