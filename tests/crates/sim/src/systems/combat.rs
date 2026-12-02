use saecula_math::TilePos;

use crate::test_support::{match_sim, run, spawn, town_center};
use crate::{Activity, Command};

#[test]
fn ordered_attack_kills_the_target() {
    let mut s = match_sim();
    let tc = town_center(&mut s, 0).origin;
    let at = TilePos::new(tc.x + 6, tc.y + 6);
    let spear = spawn(&mut s, 0, "spearman", at);
    let victim = spawn(&mut s, 1, "worker", TilePos::new(at.x + 3, at.y));
    s.submit(
        0,
        Command::Target {
            units: vec![spear],
            target: victim,
        },
    );
    run(&mut s, 200);
    assert!(s.units().iter().all(|u| u.id != victim), "victim should be dead");
    let me = s.units().into_iter().find(|u| u.id == spear).unwrap();
    assert_eq!(me.hp, me.max_hp, "workers do not fight back on their own");
}

#[test]
fn idle_soldiers_engage_enemies_in_sight() {
    let mut s = match_sim();
    let tc = town_center(&mut s, 0).origin;
    let at = TilePos::new(tc.x + 6, tc.y + 6);
    let archer = spawn(&mut s, 0, "archer", at);
    let intruder = spawn(&mut s, 1, "spearman", TilePos::new(at.x + 4, at.y));
    run(&mut s, 20);
    let a = s.units().into_iter().find(|u| u.id == archer).unwrap();
    assert_eq!(a.activity, Activity::Attacking);
    let hurt = s.units().into_iter().find(|u| u.id == intruder).unwrap();
    assert!(hurt.hp < hurt.max_hp, "{hurt:?}");
}

#[test]
fn friendly_targets_are_not_attacked() {
    let mut s = match_sim();
    let tc = town_center(&mut s, 0);
    let spear = spawn(&mut s, 0, "spearman", TilePos::new(tc.origin.x + 6, tc.origin.y));
    s.submit(
        0,
        Command::Target {
            units: vec![spear],
            target: tc.id,
        },
    );
    run(&mut s, 100);
    assert_eq!(town_center(&mut s, 0).hp, tc.hp);
}
