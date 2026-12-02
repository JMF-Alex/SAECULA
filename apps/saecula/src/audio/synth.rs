//! Every sound in the game, synthesised from oscillators and noise (no sample files, so no
//! licences). Rendered once at startup into mono buffers.

use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Sfx {
    Select,
    Order,
    Trained,
    Built,
    Age,
    Hit,
    Death,
    Victory,
    Defeat,
}

impl Sfx {
    pub const ALL: [Sfx; 9] = [
        Sfx::Select,
        Sfx::Order,
        Sfx::Trained,
        Sfx::Built,
        Sfx::Age,
        Sfx::Hit,
        Sfx::Death,
        Sfx::Victory,
        Sfx::Defeat,
    ];
}

#[derive(Clone, Copy)]
pub(super) enum Wave {
    Sine,
    Triangle,
    Saw,
    Noise,
}

/// One note: starts `at` s, lasts `dur` s, glides `freq` → `to` Hz, rises over `attack` s and
/// decays with time constant `tau` s (fading out over `attack` at the end, too).
#[derive(Clone, Copy)]
pub(super) struct Note {
    pub at: f32,
    pub dur: f32,
    pub freq: f32,
    pub to: f32,
    pub wave: Wave,
    pub amp: f32,
    pub attack: f32,
    pub tau: f32,
}

pub(super) const fn note(at: f32, dur: f32, freq: f32, wave: Wave, amp: f32, tau: f32) -> Note {
    Note {
        at,
        dur,
        freq,
        to: freq,
        wave,
        amp,
        attack: 0.004,
        tau,
    }
}

/// Adds `n` to `out`; with `wrap`, a tail past the end continues at the start (seamless loops).
pub(super) fn add(out: &mut [f32], rate: f32, n: Note, wrap: bool, seed: &mut u32) {
    let (start, len) = ((n.at * rate) as usize, (n.dur * rate) as usize);
    let (mut phase, release) = (0.0_f32, n.attack.max(0.01));
    for i in 0..len {
        let t = i as f32 / rate;
        let freq = n.freq + (n.to - n.freq) * t / n.dur;
        phase = (phase + freq / rate).fract();
        let osc = match n.wave {
            Wave::Sine => (phase * TAU).sin(),
            Wave::Triangle => 4.0 * (phase - 0.5).abs() - 1.0,
            Wave::Saw => 2.0 * phase - 1.0,
            Wave::Noise => {
                *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                (*seed >> 8) as f32 / (1 << 23) as f32 - 1.0
            }
        };
        let env = (t / n.attack).min(1.0) * (-t / n.tau).exp() * ((n.dur - t) / release).min(1.0);
        let j = if wrap { (start + i) % out.len() } else { start + i };
        if let Some(s) = out.get_mut(j) {
            *s += osc * env * n.amp;
        }
    }
}

/// One-pole low-pass: softens saws and noise.
pub(super) fn low_pass(out: &mut [f32], rate: f32, cutoff: f32) {
    let k = 1.0 - (-TAU * cutoff / rate).exp();
    let mut y = 0.0;
    for s in out {
        y += k * (*s - y);
        *s = y;
    }
}

fn render(rate: f32, secs: f32, notes: &[Note], cutoff: Option<f32>) -> Vec<f32> {
    let mut out = vec![0.0; (secs * rate) as usize];
    let mut seed = 0x005E_C01A;
    for n in notes {
        add(&mut out, rate, *n, false, &mut seed);
    }
    if let Some(c) = cutoff {
        low_pass(&mut out, rate, c);
    }
    out
}

pub fn sfx(s: Sfx, rate: f32) -> Vec<f32> {
    use Wave::{Noise, Saw, Sine, Triangle};
    let chord = |at: f32, dur, freqs: &[f32], wave, amp, tau| -> Vec<Note> {
        freqs.iter().map(|&f| note(at, dur, f, wave, amp, tau)).collect()
    };
    match s {
        Sfx::Select => render(
            rate,
            0.1,
            &[Note {
                to: 1320.0,
                ..note(0.0, 0.08, 1180.0, Sine, 0.3, 0.03)
            }],
            None,
        ),
        Sfx::Order => render(
            rate,
            0.2,
            &[
                note(0.0, 0.06, 520.0, Triangle, 0.3, 0.05),
                note(0.06, 0.1, 780.0, Triangle, 0.3, 0.05),
            ],
            None,
        ),
        Sfx::Trained => render(
            rate,
            0.7,
            &[
                note(0.0, 0.7, 1046.0, Sine, 0.28, 0.25),
                note(0.0, 0.5, 1568.0, Sine, 0.12, 0.18),
                note(0.0, 0.3, 2093.0, Sine, 0.08, 0.08),
            ],
            None,
        ),
        Sfx::Built => {
            let mut notes = vec![
                note(0.0, 0.05, 0.0, Noise, 0.6, 0.02),
                note(0.13, 0.05, 0.0, Noise, 0.6, 0.02),
            ];
            notes.extend(chord(0.26, 0.9, &[523.0, 659.0, 784.0], Triangle, 0.14, 0.35));
            render(rate, 1.2, &notes, Some(3000.0))
        }
        Sfx::Age => {
            let mut notes: Vec<Note> = [(523.0, 0.0), (659.0, 0.16), (784.0, 0.32)]
                .iter()
                .map(|&(f, at)| note(at, 0.17, f, Saw, 0.3, 0.4))
                .collect();
            notes.extend(chord(0.48, 1.0, &[523.0, 784.0, 1046.0], Saw, 0.2, 0.6));
            render(rate, 1.6, &notes, Some(2400.0))
        }
        Sfx::Hit => render(
            rate,
            0.15,
            &[
                note(0.0, 0.04, 0.0, Noise, 0.3, 0.015),
                Note {
                    to: 1250.0,
                    ..note(0.0, 0.12, 1500.0, Sine, 0.12, 0.04)
                },
            ],
            None,
        ),
        Sfx::Death => {
            let notes = [
                Note {
                    to: 55.0,
                    ..note(0.0, 0.32, 170.0, Sine, 0.5, 0.12)
                },
                note(0.0, 0.12, 0.0, Noise, 0.35, 0.04),
            ];
            render(rate, 0.35, &notes, Some(1500.0))
        }
        Sfx::Victory => {
            let mut notes: Vec<Note> = [523.0, 659.0, 784.0]
                .iter()
                .enumerate()
                .map(|(i, &f)| note(i as f32 * 0.2, 0.22, f, Saw, 0.25, 0.5))
                .collect();
            notes.extend(chord(0.6, 2.2, &[523.0, 659.0, 784.0, 1046.0], Saw, 0.14, 1.2));
            render(rate, 2.9, &notes, Some(2200.0))
        }
        Sfx::Defeat => {
            let notes: Vec<Note> = [
                (392.0, 0.0, 0.42),
                (349.0, 0.42, 0.42),
                (311.0, 0.84, 0.42),
                (262.0, 1.26, 1.4),
            ]
            .iter()
            .map(|&(f, at, d)| note(at, d, f, Triangle, 0.28, 0.6))
            .collect();
            render(rate, 2.8, &notes, Some(1800.0))
        }
    }
}

#[cfg(test)]
#[path = "../../../../tests/apps/saecula/src/audio/synth.rs"]
mod tests;
