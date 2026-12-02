use saecula_math::TilePos;

use crate::test_support::{build, give, match_sim, run};

#[test]
fn a_farm_pays_food_every_income_period() {
    let mut s = match_sim();
    give(&mut s, 0, 0, 0);
    give(&mut s, 1, 0, 0);
    build(&mut s, 0, "farm", TilePos::new(2, 2));
    let period = s.defs().income_ticks;
    run(&mut s, period * 3 + 1);
    assert_eq!(s.stock(0).food, 30);
    assert_eq!(s.stock(1).food, 0);
}
