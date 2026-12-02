use super::*;

const RATE: f32 = 48_000.0;

fn peak(s: &[f32]) -> f32 {
    s.iter().fold(0.0, |m, x| m.max(x.abs()))
}

#[test]
fn every_effect_is_audible_short_and_not_clipping() {
    for s in Sfx::ALL {
        let b = sfx(s, RATE);
        assert!(
            !b.is_empty() && b.len() < (3.0 * RATE) as usize,
            "{s:?}: {} samples",
            b.len()
        );
        let p = peak(&b);
        assert!((0.05..=1.0).contains(&p), "{s:?} peak {p}");
        assert!(b.last().unwrap().abs() < 0.05, "{s:?} ends with a click");
    }
}

#[test]
fn music_is_a_quiet_seamless_loop_and_the_same_every_time() {
    let rate = 8000.0; // keeps the test fast
    let m = super::super::music::render(rate);
    assert_eq!(m.len(), (super::super::music::LOOP_SECS * rate) as usize);
    let p = peak(&m);
    assert!((0.05..0.9).contains(&p), "peak {p}");
    let seam = (m[m.len() - 1] - m[0]).abs();
    assert!(seam < 0.05, "a jump of {seam} at the loop point");
    assert_eq!(m, super::super::music::render(rate));
}
