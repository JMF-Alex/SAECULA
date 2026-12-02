//! Sound: effects and music, synthesised at startup and mixed on the audio thread. With no
//! output device the game runs silent.

pub mod cues;
mod mixer;
mod music;
mod synth;

use std::sync::{Arc, Mutex, PoisonError};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use mixer::Mixer;
pub use synth::Sfx;

pub struct Audio {
    /// Kept alive: dropping the stream stops the sound.
    _stream: Option<cpal::Stream>,
    mixer: Arc<Mutex<Mixer>>,
    /// Rendered effects, indexed like [`Sfx::ALL`].
    sounds: Vec<Arc<[f32]>>,
    volume: f32,
    /// Output sample rate; 0 with no device.
    rate: f32,
    /// The music has been started (it is composed once, on first use).
    music_on: bool,
}

fn lock(m: &Mutex<Mixer>) -> std::sync::MutexGuard<'_, Mixer> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Audio {
    /// `volume` and `music` are 0-100. The music is composed on a background thread and fades
    /// in when ready.
    pub fn new(volume: u8, music: u8) -> Self {
        let mixer = Arc::new(Mutex::new(Mixer::default()));
        let (stream, rate) = match open(mixer.clone()) {
            Ok(ok) => ok,
            Err(e) => {
                log::warn!("no sound: {e}");
                return Self {
                    _stream: None,
                    mixer,
                    sounds: Vec::new(),
                    volume: 0.0,
                    rate: 0.0,
                    music_on: false,
                };
            }
        };
        let rate = rate as f32;
        let sounds = Sfx::ALL.iter().map(|s| Arc::from(synth::sfx(*s, rate))).collect();
        let mut audio = Self {
            _stream: Some(stream),
            mixer,
            sounds,
            volume: 0.0,
            rate,
            music_on: false,
        };
        audio.set_levels(volume, music);
        audio
    }

    /// Effects and music volume, 0-100, applied right away.
    pub fn set_levels(&mut self, volume: u8, music: u8) {
        let gain = f32::from(music.min(100)) / 100.0;
        self.volume = if self.rate > 0.0 {
            f32::from(volume.min(100)) / 100.0
        } else {
            0.0
        };
        if self.music_on {
            lock(&self.mixer).set_loop_gain(gain);
        } else if music > 0 && self.rate > 0.0 {
            self.music_on = true;
            let (m, rate) = (self.mixer.clone(), self.rate);
            std::thread::spawn(move || lock(&m).play(Arc::from(music::render(rate)), gain, true));
        }
    }

    pub fn play(&self, s: Sfx) {
        let Some(samples) = Sfx::ALL.iter().position(|x| *x == s).and_then(|i| self.sounds.get(i)) else {
            return;
        };
        // Frequent sounds stay quieter than rare, important ones.
        let gain = match s {
            Sfx::Hit => 0.35,
            Sfx::Death => 0.45,
            Sfx::Select | Sfx::Order => 0.5,
            _ => 0.8,
        };
        lock(&self.mixer).play(samples.clone(), gain * self.volume, false);
    }
}

/// Opens the default output device; returns the stream and its sample rate.
fn open(mixer: Arc<Mutex<Mixer>>) -> Result<(cpal::Stream, u32), String> {
    let device = cpal::default_host().default_output_device().ok_or("no output device")?;
    let supported = device.default_output_config().map_err(|e| e.to_string())?;
    let config = supported.config();
    let (channels, rate) = (usize::from(config.channels), config.sample_rate);
    let stream = match supported.sample_format() {
        cpal::SampleFormat::F32 => device.build_output_stream(
            config,
            move |out: &mut [f32], _: &_| lock(&mixer).fill(out, channels),
            |e| log::warn!("audio: {e}"),
            None,
        ),
        // Common on Linux (ALSA).
        cpal::SampleFormat::I16 => {
            let mut buf = Vec::new();
            device.build_output_stream(
                config,
                move |out: &mut [i16], _: &_| {
                    buf.resize(out.len(), 0.0);
                    lock(&mixer).fill(&mut buf, channels);
                    for (o, s) in out.iter_mut().zip(&buf) {
                        *o = (s * f32::from(i16::MAX)) as i16;
                    }
                },
                |e| log::warn!("audio: {e}"),
                None,
            )
        }
        f => return Err(format!("unsupported sample format {f:?}")),
    }
    .map_err(|e| e.to_string())?;
    stream.play().map_err(|e| e.to_string())?;
    Ok((stream, rate))
}
