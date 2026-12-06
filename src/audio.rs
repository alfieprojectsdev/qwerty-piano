//! Audio engine: a small polyphonic additive "piano-ish" synth driven by
//! note events sent over a channel, rendered inside the cpal callback.

use std::f32::consts::TAU;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{BufferSize, FromSample, SampleFormat, SizedSample, StreamConfig, SupportedBufferSize};

#[derive(Debug, Clone, Copy)]
pub enum NoteEvent {
    On(u8),
    Off(u8),
    AllOff,
}

const MAX_VOICES: usize = 24;
const HARMONICS: usize = 8;
/// Requested buffer size in frames. ~5 ms at 48 kHz. The OS may round it up.
const REQUESTED_FRAMES: u32 = 256;

pub fn midi_to_hz(note: u8) -> f32 {
    440.0 * 2f32.powf((note as f32 - 69.0) / 12.0)
}

struct Voice {
    note: u8,
    phase: [f32; HARMONICS],
    inc: [f32; HARMONICS],
    amp: [f32; HARMONICS],
    decay: [f32; HARMONICS],
    env: f32,        // master envelope (attack + release)
    attack_inc: f32, // per-sample attack increment
    released: bool,
    release_mul: f32,
    age: u32,
}

impl Voice {
    fn new(note: u8, sr: f32) -> Self {
        let f0 = midi_to_hz(note);
        // Higher notes decay faster, like a real piano string.
        let base_decay_s = (3.0 * (1.0 - (note as f32 - 21.0) / 110.0)).clamp(0.6, 3.0);
        let b = 0.0004; // string inharmonicity coefficient
        let mut phase = [0.0; HARMONICS];
        let mut inc = [0.0; HARMONICS];
        let mut amp = [0.0; HARMONICS];
        let mut decay = [0.0; HARMONICS];
        let rel = [1.0, 0.55, 0.35, 0.22, 0.14, 0.09, 0.06, 0.04];
        for h in 0..HARMONICS {
            let n = (h + 1) as f32;
            let f = n * f0 * (1.0 + b * n * n).sqrt();
            phase[h] = 0.0;
            inc[h] = if f < sr * 0.45 { f / sr } else { 0.0 };
            amp[h] = if inc[h] > 0.0 { rel[h] } else { 0.0 };
            // upper partials die away faster than the fundamental
            let t60 = base_decay_s / (1.0 + 0.6 * (n - 1.0));
            decay[h] = (-6.9 / (t60 * sr)).exp();
        }
        Voice {
            note,
            phase,
            inc,
            amp,
            decay,
            env: 0.0,
            attack_inc: 1.0 / (0.003 * sr),
            released: false,
            release_mul: (-6.9 / (0.18 * sr)).exp(),
            age: 0,
        }
    }

    #[inline]
    fn sample(&mut self) -> f32 {
        if self.released {
            self.env *= self.release_mul;
        } else if self.env < 1.0 {
            self.env = (self.env + self.attack_inc).min(1.0);
        }
        let mut s = 0.0;
        for h in 0..HARMONICS {
            if self.amp[h] == 0.0 {
                continue;
            }
            s += self.amp[h] * (TAU * self.phase[h]).sin();
            self.phase[h] += self.inc[h];
            if self.phase[h] >= 1.0 {
                self.phase[h] -= 1.0;
            }
            self.amp[h] *= self.decay[h];
        }
        self.age += 1;
        s * self.env
    }

    fn finished(&self) -> bool {
        (self.released && self.env < 1e-4) || self.amp[0] < 1e-4
    }
}

pub struct Synth {
    sr: f32,
    voices: Vec<Voice>,
    rx: Receiver<NoteEvent>,
}

impl Synth {
    pub fn new(sr: f32, rx: Receiver<NoteEvent>) -> Self {
        Synth { sr, voices: Vec::with_capacity(MAX_VOICES), rx }
    }

    fn handle(&mut self, ev: NoteEvent) {
        match ev {
            NoteEvent::On(n) => {
                // Re-striking a held note: release the old one first.
                for v in self.voices.iter_mut().filter(|v| v.note == n) {
                    v.released = true;
                }
                if self.voices.len() >= MAX_VOICES {
                    // steal the oldest voice
                    if let Some(i) = (0..self.voices.len()).max_by_key(|&i| self.voices[i].age) {
                        self.voices.swap_remove(i);
                    }
                }
                self.voices.push(Voice::new(n, self.sr));
            }
            NoteEvent::Off(n) => {
                for v in self.voices.iter_mut().filter(|v| v.note == n) {
                    v.released = true;
                }
            }
            NoteEvent::AllOff => {
                for v in self.voices.iter_mut() {
                    v.released = true;
                }
            }
        }
    }

    /// Render one mono sample per element of `out`.
    pub fn render(&mut self, out: &mut [f32]) {
        while let Ok(ev) = self.rx.try_recv() {
            self.handle(ev);
        }
        for s in out.iter_mut() {
            let mut acc = 0.0;
            for v in self.voices.iter_mut() {
                acc += v.sample();
            }
            // gentle soft clip so chords don't distort harshly
            *s = (acc * 0.25).tanh();
        }
        self.voices.retain(|v| !v.finished());
    }
}

pub struct AudioInfo {
    pub device: String,
    pub sample_rate: u32,
    /// frames per callback actually observed (0 until the first callback)
    pub frames: Arc<AtomicU32>,
}

impl AudioInfo {
    pub fn buffer_ms(&self) -> f32 {
        self.frames.load(Ordering::Relaxed) as f32 * 1000.0 / self.sample_rate as f32
    }
}

pub struct Audio {
    pub tx: Sender<NoteEvent>,
    pub info: AudioInfo,
    _stream: cpal::Stream,
}

impl Audio {
    pub fn send(&self, ev: NoteEvent) {
        let _ = self.tx.send(ev);
    }

    pub fn start() -> Result<Audio, String> {
        let host = cpal::default_host();
        let device = host.default_output_device().ok_or("no audio output device found")?;
        let name = device
            .description()
            .map(|d| d.name().to_string())
            .unwrap_or_else(|_| "default output".into());
        let supported = device.default_output_config().map_err(|e| e.to_string())?;
        let format = supported.sample_format();
        let mut config: StreamConfig = supported.config();

        let (tx, rx) = channel();
        let frames = Arc::new(AtomicU32::new(0));

        // First try a small fixed buffer; fall back to the device default.
        let small = match supported.buffer_size() {
            SupportedBufferSize::Range { min, max } => REQUESTED_FRAMES.clamp(*min, *max),
            SupportedBufferSize::Unknown => REQUESTED_FRAMES,
        };
        config.buffer_size = BufferSize::Fixed(small);
        let synth = Synth::new(config.sample_rate as f32, rx);
        let stream = match build(&device, config.clone(), format, synth, frames.clone()) {
            Ok(s) => s,
            Err((_, synth)) => {
                config.buffer_size = BufferSize::Default;
                build(&device, config.clone(), format, synth, frames.clone()).map_err(|(e, _)| e)?
            }
        };
        stream.play().map_err(|e| e.to_string())?;
        Ok(Audio {
            tx,
            info: AudioInfo { device: name, sample_rate: config.sample_rate, frames },
            _stream: stream,
        })
    }
}

fn build(
    device: &cpal::Device,
    config: StreamConfig,
    format: SampleFormat,
    synth: Synth,
    frames: Arc<AtomicU32>,
) -> Result<cpal::Stream, (String, Synth)> {
    // The synth must move into the callback, but we need it back if building fails.
    // Wrap it so a failed attempt can return ownership.
    let cell = Arc::new(std::sync::Mutex::new(Some(synth)));
    let res = match format {
        SampleFormat::F32 => build_typed::<f32>(device, &config, cell.clone(), frames),
        SampleFormat::I16 => build_typed::<i16>(device, &config, cell.clone(), frames),
        SampleFormat::U16 => build_typed::<u16>(device, &config, cell.clone(), frames),
        SampleFormat::I32 => build_typed::<i32>(device, &config, cell.clone(), frames),
        other => Err(format!("unsupported sample format {other:?}")),
    };
    res.map_err(|e| {
        let s = cell.lock().unwrap().take().expect("synth taken by failed stream");
        (e, s)
    })
}

fn build_typed<T: SizedSample + FromSample<f32>>(
    device: &cpal::Device,
    config: &StreamConfig,
    cell: Arc<std::sync::Mutex<Option<Synth>>>,
    frames: Arc<AtomicU32>,
) -> Result<cpal::Stream, String> {
    let channels = config.channels as usize;
    let mut synth: Option<Synth> = None;
    let mut mono: Vec<f32> = Vec::with_capacity(4096);
    device
        .build_output_stream::<T, _, _>(
            config.clone(),
            move |data: &mut [T], _| {
                // Take the synth out of the shared cell on the first callback only.
                if synth.is_none() {
                    synth = cell.lock().ok().and_then(|mut c| c.take());
                }
                let n = data.len() / channels;
                frames.store(n as u32, Ordering::Relaxed);
                if mono.len() < n {
                    mono.resize(n, 0.0);
                }
                match synth.as_mut() {
                    Some(s) => s.render(&mut mono[..n]),
                    None => mono[..n].fill(0.0),
                }
                for (frame, &v) in data.chunks_mut(channels).zip(mono.iter()) {
                    for out in frame.iter_mut() {
                        *out = T::from_sample(v);
                    }
                }
            },
            |e| eprintln!("audio stream error: {e}"),
            None,
        )
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a4_is_440() {
        assert!((midi_to_hz(69) - 440.0).abs() < 1e-3);
        assert!((midi_to_hz(60) - 261.63).abs() < 0.01);
    }

    #[test]
    fn note_sounds_then_releases_to_silence() {
        let (tx, rx) = channel();
        let mut s = Synth::new(48_000.0, rx);
        tx.send(NoteEvent::On(60)).unwrap();
        let mut buf = vec![0.0; 4800];
        s.render(&mut buf);
        let peak = buf.iter().fold(0f32, |m, v| m.max(v.abs()));
        assert!(peak > 0.05 && peak <= 1.0, "peak {peak}");
        assert!(buf.iter().all(|v| v.is_finite()));
        tx.send(NoteEvent::Off(60)).unwrap();
        for _ in 0..20 {
            s.render(&mut buf);
        }
        assert!(s.voices.is_empty());
        assert!(buf.iter().all(|v| v.abs() < 1e-3));
    }

    #[test]
    fn voice_stealing_caps_polyphony() {
        let (tx, rx) = channel();
        let mut s = Synth::new(48_000.0, rx);
        for n in 40..90 {
            tx.send(NoteEvent::On(n)).unwrap();
        }
        let mut buf = vec![0.0; 64];
        s.render(&mut buf);
        assert!(s.voices.len() <= MAX_VOICES);
    }
}
