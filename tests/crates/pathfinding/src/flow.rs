use super::*;

/// A 10×10 grid with a wall at x = 5 from y = 0 to 7 (a gap at the bottom).
fn walkable(t: TilePos) -> bool {
    (0..10).contains(&t.x) && (0..10).contains(&t.y) && !(t.x == 5 && t.y <= 7)
}

fn walk(f: &FlowField, mut t: TilePos) -> Vec<TilePos> {
    let mut path = vec![t];
    while let Some(n) = f.step(walkable, t) {
        t = n;
        path.push(t);
        assert!(path.len() < 100, "loops");
    }
    path
}

#[test]
fn following_the_field_matches_the_a_star_length() {
    let goal = TilePos::new(9, 0);
    let f = FlowField::new(10, 10, walkable, goal);
    assert_eq!(f.cost(goal), 0);
    let start = TilePos::new(0, 0);
    let path = walk(&f, start);
    assert_eq!(*path.last().unwrap(), goal);
    assert_eq!(path.len() - 1, crate::find_path(10, 10, walkable, start, goal).len());
    assert!(path.iter().all(|&t| walkable(t)));
}

#[test]
fn blocked_and_cut_off_tiles_are_unreachable() {
    let island = |t: TilePos| walkable(t) && !(t.y == 8 || t.y == 9) || t == TilePos::new(0, 9);
    let f = FlowField::new(10, 10, island, TilePos::new(9, 0));
    assert_eq!(f.cost(TilePos::new(5, 3)), UNREACHABLE, "a wall tile");
    assert_eq!(f.cost(TilePos::new(0, 9)), UNREACHABLE, "an island");
    assert_eq!(f.cost(TilePos::new(-1, 0)), UNREACHABLE, "off the map");
    assert_eq!(f.step(island, TilePos::new(0, 9)), None);
}

#[test]
fn a_blocked_goal_still_draws_units_next_to_it() {
    let goal = TilePos::new(5, 3); // in the wall
    let f = FlowField::new(10, 10, walkable, goal);
    let end = *walk(&f, TilePos::new(0, 3)).last().unwrap();
    assert_eq!(end, TilePos::new(4, 3));
}
