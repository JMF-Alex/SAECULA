//! The background music: an epic 38-second loop composed in code. Brassy string pads play
//! Dm-Bb-F-C, a saw bass drives eighth notes, war drums pound, and a horn theme enters after a
//! 4-bar intro, rising an octave for the climax. Tails wrap around so the loop has no seam.

use super::synth::{Note, Wave, add, low_pass, note};

const BEAT: f32 = 0.6;
const BAR: f32 = 4.0 * BEAT;
const BARS: usize = 16;
pub const LOOP_SECS: f32 = BAR * BARS as f32;

/// Chord roots and triads (Hz): D minor, B flat, F, C.
const CHORDS: [(f32, [f32; 3]); 4] = [
    (73.4, [293.7, 349.2, 440.0]),
    (58.3, [233.1, 293.7, 349.2]),
    (87.3, [261.6, 349.2, 440.0]),
    (65.4, [261.6, 329.6, 392.0]),
];

/// The horn theme over one chord cycle: (start beat, length in beats, Hz).
const THEME: [(f32, f32, f32); 10] = [
    (0.0, 2.0, 293.7),
    (2.0, 1.5, 440.0),
    (3.5, 0.5, 392.0),
    (4.0, 2.0, 349.2),
    (6.0, 1.0, 293.7),
    (7.0, 1.0, 349.2),
    (8.0, 3.0, 440.0),
    (11.0, 1.0, 523.3),
    (12.0, 3.0, 392.0),
    (15.0, 1.0, 329.6),
];

/// Drum hits per bar (beats): sparse in the intro, a war rhythm once the theme enters.
const DRUMS_INTRO: [f32; 2] = [0.0, 2.0];
const DRUMS_FULL: [f32; 5] = [0.0, 1.5, 2.0, 3.0, 3.5];

pub fn render(rate: f32) -> Vec<f32> {
    let mut out = vec![0.0; (LOOP_SECS * rate) as usize];
    let mut noise = 0;
    let mut put = |out: &mut Vec<f32>, n: Note| add(out, rate, n, true, &mut noise);
    for bar in 0..BARS {
        let (root, triad) = CHORDS[bar % CHORDS.len()];
        let (at, cycle) = (bar as f32 * BAR, bar / CHORDS.len());
        // Pad: detuned saws, swelling in.
        for f in triad {
            for detune in [0.995, 1.005] {
                put(
                    &mut out,
                    Note {
                        attack: 0.5,
                        ..note(at, BAR + 0.3, f * detune, Wave::Saw, 0.02, 100.0)
                    },
                );
            }
        }
        // Bass: driving eighths, root and octave.
        for i in 0..8 {
            let f = if i % 4 == 3 { root * 2.0 } else { root };
            put(
                &mut out,
                note(at + i as f32 * BEAT / 2.0, BEAT / 2.0, f, Wave::Saw, 0.09, 0.15),
            );
        }
        // War drums: a pitched-down thump plus a noise slap; a roll closes each full cycle.
        let hits: &[f32] = if cycle == 0 { &DRUMS_INTRO } else { &DRUMS_FULL };
        let roll: &[f32] = if cycle > 0 && bar % 4 == 3 { &[3.75] } else { &[] };
        for &b in hits.iter().chain(roll) {
            let t = at + b * BEAT;
            put(
                &mut out,
                Note {
                    to: 42.0,
                    ..note(t, 0.5, 120.0, Wave::Sine, 0.4, 0.2)
                },
            );
            put(&mut out, note(t, 0.1, 0.0, Wave::Noise, 0.15, 0.03));
        }
    }
    // Horn theme: saw plus a triangle an octave down; the last cycle climbs an octave.
    for cycle in 1..BARS / CHORDS.len() {
        let (start, lift) = (cycle as f32 * 4.0 * BAR, if cycle == 3 { 2.0 } else { 1.0 });
        for (beat, len, f) in THEME {
            let (t, d) = (start + beat * BEAT, len * BEAT + 0.1);
            put(
                &mut out,
                Note {
                    attack: 0.05,
                    ..note(t, d, f * lift, Wave::Saw, 0.06, 1.5)
                },
            );
            put(
                &mut out,
                Note {
                    attack: 0.05,
                    ..note(t, d, f * lift / 2.0, Wave::Triangle, 0.07, 1.5)
                },
            );
        }
    }
    low_pass(&mut out, rate, 2800.0);
    // Normalise so the stacked layers never clip in the mixer.
    let peak = out.iter().fold(0.0_f32, |m, s| m.max(s.abs()));
    if peak > 0.0 {
        for s in &mut out {
            *s *= 0.45 / peak;
        }
    }
    out
}
