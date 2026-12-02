use super::*;

/// Parses a grid where `#` is blocked.
fn grid(rows: &[&str]) -> (u32, u32, impl Fn(TilePos) -> bool) {
    let cells: Vec<Vec<bool>> = rows.iter().map(|r| r.chars().map(|c| c != '#').collect()).collect();
    let (w, h) = (cells[0].len() as u32, cells.len() as u32);
    (w, h, move |t: TilePos| cells[t.y as usize][t.x as usize])
}

#[test]
fn straight_and_diagonal() {
    let (w, h, f) = grid(&["....", "....", "...."]);
    let p = find_path(w, h, &f, TilePos::new(0, 0), TilePos::new(3, 2));
    assert_eq!(p.len(), 3); // 2 diagonals + 1 straight
    assert_eq!(p.last(), Some(&TilePos::new(3, 2)));
}

#[test]
fn routes_around_walls_without_cutting_corners() {
    let (w, h, f) = grid(&[".#..", ".#..", "...."]);
    let p = find_path(w, h, &f, TilePos::new(0, 0), TilePos::new(2, 0));
    assert_eq!(p.last(), Some(&TilePos::new(2, 0)));
    assert!(p.iter().all(|&t| f(t)));
    // Must pass below the wall through row 2.
    assert!(p.iter().any(|t| t.y == 2));
    let mut prev = TilePos::new(0, 0);
    for &t in &p {
        assert!(t.x.abs_diff(prev.x) <= 1 && t.y.abs_diff(prev.y) <= 1);
        if t.x != prev.x && t.y != prev.y {
            assert!(
                f(TilePos::new(t.x, prev.y)) && f(TilePos::new(prev.x, t.y)),
                "cut a corner"
            );
        }
        prev = t;
    }
}

#[test]
fn unreachable_goal_gets_nearest_tile() {
    let (w, h, f) = grid(&["..#.", "..#.", "..#."]);
    let p = find_path(w, h, &f, TilePos::new(0, 1), TilePos::new(3, 1));
    assert_eq!(p.last(), Some(&TilePos::new(1, 1)));
}

#[test]
fn deterministic() {
    let (w, h, f) = grid(&["........", "..##....", "..#..#..", "........"]);
    let a = find_path(w, h, &f, TilePos::new(0, 0), TilePos::new(7, 3));
    assert_eq!(a, find_path(w, h, &f, TilePos::new(0, 0), TilePos::new(7, 3)));
}
