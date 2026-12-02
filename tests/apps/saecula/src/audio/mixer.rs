use std::sync::Arc;

use super::*;

#[test]
fn sounds_mix_to_every_channel_and_finish() {
    let mut m = Mixer::default();
    m.play(Arc::from(vec![0.5; 3]), 1.0, false);
    m.play(Arc::from(vec![0.5; 1]), 1.0, false);
    let mut out = [9.0; 8];
    m.fill(&mut out, 2);
    assert_eq!(out[0], out[1]);
    assert!(out[0] > out[2], "two voices are louder than one");
    assert!(out[0] < 1.0, "soft-clipped");
    assert_eq!(out[6], 0.0, "silent after the sounds end");
    assert_eq!(m.playing(), 0);
}

#[test]
fn music_loops_and_voices_are_capped() {
    let mut m = Mixer::default();
    m.play(Arc::from(vec![0.25; 2]), 1.0, true);
    let mut out = [0.0; 5];
    m.fill(&mut out, 1);
    assert!(out.iter().all(|s| *s > 0.0));
    for _ in 0..100 {
        m.play(Arc::from(vec![0.1; 10]), 1.0, false);
    }
    assert_eq!(m.playing(), MAX_VOICES);
}

#[test]
fn the_music_volume_changes_while_playing() {
    let mut m = Mixer::default();
    m.play(Arc::from(vec![0.5_f32; 8]), 1.0, true);
    m.play(Arc::from(vec![0.5_f32; 8]), 0.0, false);
    m.set_loop_gain(0.0);
    let mut out = [1.0_f32; 2];
    m.fill(&mut out, 1);
    assert_eq!(out, [0.0, 0.0], "music muted, the effect was silent already");
}
