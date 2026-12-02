use super::*;

/// Phase 3 exit criterion: an AI-vs-AI match finishes headless, and identically every time.
#[test]
fn ai_vs_ai_match_finishes_deterministically() {
    let a = run_match(64, 7, 2, 20 * 60 * 60);
    assert!(a.winner.is_some(), "no winner after {} ticks", a.ticks);
    assert_eq!(run_match(64, 7, 2, 20 * 60 * 60), a);
}

/// Phase 5b exit criterion: two different civs play a full match.
#[test]
fn different_civs_play_a_full_match() {
    let defs = saecula_data::Defs::builtin();
    let (a, b) = (random_civ(&defs, 7, 0), random_civ(&defs, 7, 1));
    assert!(a.is_some() && a != b, "{a:?} {b:?}");
    let r = run_match(64, 7, 2, 20 * 60 * 60);
    assert!(r.winner.is_some(), "no winner after {} ticks", r.ticks);
}

#[test]
fn an_eight_player_free_for_all_finishes() {
    let r = run_match(saecula_sim::map_size(8), 3, 8, 20 * 60 * 120);
    assert!(r.winner.is_some(), "no winner after {} ticks", r.ticks);
}
