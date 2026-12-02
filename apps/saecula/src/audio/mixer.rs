//! Mixes the playing sounds into the output buffer. Runs on the audio thread, so it only adds
//! and copies: every sound is rendered ahead of time.

use std::sync::Arc;

/// More voices than this and new sounds are dropped (a big battle must not drown the mix).
const MAX_VOICES: usize = 24;

struct Voice {
    samples: Arc<[f32]>,
    pos: usize,
    gain: f32,
    looped: bool,
}

#[derive(Default)]
pub struct Mixer {
    voices: Vec<Voice>,
}

impl Mixer {
    pub fn play(&mut self, samples: Arc<[f32]>, gain: f32, looped: bool) {
        if self.voices.len() < MAX_VOICES && !samples.is_empty() {
            self.voices.push(Voice {
                samples,
                pos: 0,
                gain,
                looped,
            });
        }
    }

    /// Sets the gain of looping sounds (the music).
    pub fn set_loop_gain(&mut self, gain: f32) {
        for v in self.voices.iter_mut().filter(|v| v.looped) {
            v.gain = gain;
        }
    }

    /// Fills interleaved `out` (every channel gets the same mono signal).
    pub fn fill(&mut self, out: &mut [f32], channels: usize) {
        for frame in out.chunks_mut(channels.max(1)) {
            let mut s = 0.0;
            for v in &mut self.voices {
                if v.pos < v.samples.len() {
                    s += v.samples[v.pos] * v.gain;
                    v.pos += 1;
                    if v.looped && v.pos == v.samples.len() {
                        v.pos = 0;
                    }
                }
            }
            // Soft clip: loud moments squash instead of crackling.
            frame.fill(s / (1.0 + s.abs()));
        }
        self.voices.retain(|v| v.pos < v.samples.len());
    }

    #[cfg(test)]
    pub fn playing(&self) -> usize {
        self.voices.len()
    }
}

#[cfg(test)]
#[path = "../../../../tests/apps/saecula/src/audio/mixer.rs"]
mod tests;
