//! Audio engine: a small polyphonic additive "piano-ish" synth driven by
//! note events sent over a channel, rendered inside the cpal callback.
//!
//! `Output` owns the stream and follows the system's default output device:
//! when Windows switches it (earphones plugged in, Bluetooth connects or
//! drops), the old stream is dropped and a new one opened on the new device.

use std::f32::consts::TAU;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{channel, sync_channel, Receiver, Sender, SyncSender};
use std::sync::Arc;
use std::time::{Duration, Instant};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{BufferSize, FromSample, SampleFormat, SizedSample, StreamConfig, SupportedBufferSize};

#[derive(Debug, Clone, Copy)]
pub enum NoteEvent {
    On(u8),
    Off(u8),
    /// Release every note and lift the sustain pedal.
    AllOff,
    /// Sustain pedal down (true) or up: while down, released keys keep sounding.
    Sustain(bool),
    /// Play `count` metronome clicks, `every` apart, starting with the next
    /// buffer. The time each click is written is sent back on `Audio::beats`.
    Clicks { count: u32, every: Duration },
    StopClicks,
}

/// Called from the audio thread to wake the UI (e.g. `egui::Context::request_repaint`).
pub type Waker = Arc<dyn Fn() + Send + Sync>;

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
    /// the key is still down (false once its Off arrives, even under sustain)
    held: bool,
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
            held: true,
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

/// Metronome state for the delay check.
struct Clicks {
    /// sample index (since the synth started) of the next click
    next_at: u64,
    every: u64,
    left: u32,
}

/// A short, bright tick, distinct from the piano sound.
const CLICK_HZ: f32 = 1760.0;
const CLICK_DECAY_S: f32 = 0.012;
const CLICK_LEN_S: f32 = 0.06;

pub struct Synth {
    sr: f32,
    voices: Vec<Voice>,
    rx: Receiver<NoteEvent>,
    sustain: bool,
    /// samples rendered so far
    clock: u64,
    clicks: Option<Clicks>,
    /// samples into the click that is sounding now
    click_pos: Option<u32>,
    beats: Option<SyncSender<Instant>>,
}

impl Synth {
    pub fn new(sr: f32, rx: Receiver<NoteEvent>) -> Self {
        Synth {
            sr,
            voices: Vec::with_capacity(MAX_VOICES),
            rx,
            sustain: false,
            clock: 0,
            clicks: None,
            click_pos: None,
            beats: None,
        }
    }

    /// Where to report the time of each metronome click.
    pub fn with_beats(mut self, tx: SyncSender<Instant>) -> Self {
        self.beats = Some(tx);
        self
    }

    fn handle(&mut self, ev: NoteEvent) {
        match ev {
            NoteEvent::On(n) => {
                // Re-striking a held note: release the old one first.
                for v in self.voices.iter_mut().filter(|v| v.note == n) {
                    v.released = true;
                }
                if self.voices.len() >= MAX_VOICES {
                    // steal the oldest voice, preferring one whose key is up
                    // (released or only ringing under the pedal) over a held one
                    if let Some(i) = (0..self.voices.len())
                        .max_by_key(|&i| (!self.voices[i].held || self.voices[i].released, self.voices[i].age))
                    {
                        self.voices.swap_remove(i);
                    }
                }
                self.voices.push(Voice::new(n, self.sr));
            }
            NoteEvent::Off(n) => {
                let sustain = self.sustain;
                for v in self.voices.iter_mut().filter(|v| v.note == n) {
                    v.held = false;
                    // under the pedal the string keeps ringing until the pedal lifts
                    if !sustain {
                        v.released = true;
                    }
                }
            }
            NoteEvent::AllOff => {
                self.sustain = false;
                for v in self.voices.iter_mut() {
                    v.held = false;
                    v.released = true;
                }
            }
            NoteEvent::Sustain(down) => {
                self.sustain = down;
                if !down {
                    for v in self.voices.iter_mut().filter(|v| !v.held) {
                        v.released = true;
                    }
                }
            }
            NoteEvent::Clicks { count, every } => {
                let every = ((every.as_secs_f64() * self.sr as f64).round() as u64).max(1);
                self.clicks = (count > 0).then_some(Clicks { next_at: self.clock, every, left: count });
            }
            NoteEvent::StopClicks => {
                self.clicks = None;
                self.click_pos = None;
            }
        }
    }

    /// Render one mono sample per element of `out`.
    #[cfg(test)]
    pub fn render(&mut self, out: &mut [f32]) {
        self.render_at(out, Instant::now());
    }

    /// Render, with `t0` the moment this buffer was asked for. A click that
    /// starts `i` samples in is reported as written at `t0 + i / sample rate`.
    pub fn render_at(&mut self, out: &mut [f32], t0: Instant) {
        while let Ok(ev) = self.rx.try_recv() {
            self.handle(ev);
        }
        let click_len = (CLICK_LEN_S * self.sr) as u32;
        for (i, s) in out.iter_mut().enumerate() {
            let mut acc = 0.0;
            for v in self.voices.iter_mut() {
                acc += v.sample();
            }
            if let Some(c) = self.clicks.as_mut() {
                if self.clock >= c.next_at {
                    self.click_pos = Some(0);
                    if let Some(tx) = &self.beats {
                        let _ = tx.try_send(t0 + Duration::from_secs_f64(i as f64 / self.sr as f64));
                    }
                    c.left -= 1;
                    c.next_at += c.every;
                    if c.left == 0 {
                        self.clicks = None;
                    }
                }
            }
            let mut click = 0.0;
            if let Some(p) = self.click_pos {
                let t = p as f32 / self.sr;
                click = 0.6 * (-t / CLICK_DECAY_S).exp() * (TAU * CLICK_HZ * t).sin();
                self.click_pos = (p + 1 < click_len).then_some(p + 1);
            }
            // gentle soft clip so chords don't distort harshly
            *s = (acc * 0.25 + click).tanh();
            self.clock += 1;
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
    /// metronome click times, see `NoteEvent::Clicks`
    pub beats: Receiver<Instant>,
    /// the system's id for the device, to notice when the default changes
    id: Option<String>,
    /// set by the stream's error callback when the stream can't go on
    broken: Arc<AtomicBool>,
    _stream: cpal::Stream,
}

impl Audio {
    pub fn send(&self, ev: NoteEvent) {
        let _ = self.tx.send(ev);
    }

    pub fn start(waker: Waker) -> Result<Audio, String> {
        let host = cpal::default_host();
        let default = host.default_output_device().ok_or(NO_DEVICE)?;
        let dev_id = default.id().ok();
        // Open the endpoint itself, not Windows' "follow the default" handle.
        // On Windows, cpal opens that handle with ActivateAudioInterfaceAsync,
        // which failed on reopen during a device switch ("Cannot change thread
        // mode after it is set"); the endpoint path (IMMDevice::Activate) is the
        // long-standing one. Following the default is done by Output::poll.
        let device = dev_id.as_ref().and_then(|i| host.device_by_id(i)).unwrap_or(default);
        let id = dev_id.map(|i| i.to_string());
        let name = device
            .description()
            .map(|d| d.name().to_string())
            .unwrap_or_else(|_| "default output".into());
        let supported = device.default_output_config().map_err(|e| e.to_string())?;
        let format = supported.sample_format();
        let mut config: StreamConfig = supported.config();

        let (tx, rx) = channel();
        // bounded, so sending from the audio callback never allocates
        let (beat_tx, beats) = sync_channel(64);
        let frames = Arc::new(AtomicU32::new(0));
        let broken = Arc::new(AtomicBool::new(false));
        let ctx = Ctx { frames, broken: broken.clone(), waker };

        // First try a small fixed buffer; fall back to the device default.
        let small = match supported.buffer_size() {
            SupportedBufferSize::Range { min, max } => REQUESTED_FRAMES.clamp(*min, *max),
            SupportedBufferSize::Unknown => REQUESTED_FRAMES,
        };
        config.buffer_size = BufferSize::Fixed(small);
        let synth = Synth::new(config.sample_rate as f32, rx).with_beats(beat_tx);
        let stream = match build(&device, config.clone(), format, synth, ctx.clone()) {
            Ok(s) => s,
            Err((_, synth)) => {
                config.buffer_size = BufferSize::Default;
                build(&device, config.clone(), format, synth, ctx.clone()).map_err(|(e, _)| e)?
            }
        };
        stream.play().map_err(|e| e.to_string())?;
        Ok(Audio {
            tx,
            info: AudioInfo { device: name, sample_rate: config.sample_rate, frames: ctx.frames },
            beats,
            id,
            broken,
            _stream: stream,
        })
    }
}

const NO_DEVICE: &str = "no audio output device found";

/// The system's current default output device id, if there is one.
fn default_id() -> Option<String> {
    cpal::default_host().default_output_device().and_then(|d| d.id().ok()).map(|i| i.to_string())
}

/// How often to compare the default device with the one in use. The stream
/// is opened on the endpoint itself, so a switch of the default is noticed
/// here; a device that goes away also reports through the stream's error
/// callback, which wakes the UI at once. This check also retries when there
/// was no device at all.
pub const CHECK_EVERY: Duration = Duration::from_secs(1);
/// Least time between two attempts to reopen the same device.
const RETRY_EVERY: Duration = Duration::from_secs(1);

/// What changed after `Output::poll` reopened the stream.
#[derive(Debug, PartialEq)]
pub enum Change {
    /// sound now goes to `to` (`from` is None when there was no sound before)
    Moved { from: Option<String>, to: String },
    /// sound stopped and no device could be opened
    Lost(String),
    /// the stream was reopened on the same device: anything sent to the old
    /// stream (held notes, metronome clicks) is gone
    Restarted,
}

/// After a failed reopen, how many tries in a row before saying sound
/// stopped. Windows can refuse a device for a moment while it switches.
const FAILS_BEFORE_LOST: u32 = 2;

/// Decides what to tell the learner after each attempt to (re)open sound.
/// Kept apart from the device calls so it can be tested.
#[derive(Default)]
struct Tracker {
    /// failed attempts in a row
    fails: u32,
    /// the device sound was on before the failures started
    pending: Option<String>,
    /// "sound stopped" has been shown and not yet answered by "sound is back"
    lost_shown: bool,
}

impl Tracker {
    /// `from`: the device open before this attempt (None if none was).
    /// `result`: the device opened, or the error. `any_device`: Windows has a
    /// default output right now.
    fn after_open(&mut self, from: Option<String>, result: Result<&str, &str>, any_device: bool) -> Option<Change> {
        match result {
            Ok(to) => {
                let from = from.or(self.pending.take());
                self.fails = 0;
                if std::mem::take(&mut self.lost_shown) {
                    Some(Change::Moved { from: None, to: to.to_string() })
                } else if from.as_deref() != Some(to) {
                    Some(Change::Moved { from, to: to.to_string() })
                } else {
                    Some(Change::Restarted)
                }
            }
            Err(e) => {
                self.fails += 1;
                if from.is_some() {
                    self.pending = from;
                }
                let had_sound = self.pending.is_some();
                if had_sound && !self.lost_shown && (!any_device || self.fails >= FAILS_BEFORE_LOST) {
                    self.lost_shown = true;
                    Some(Change::Lost(e.to_string()))
                } else {
                    None
                }
            }
        }
    }
}

/// The audio stream plus the logic that keeps it on the default device.
pub struct Output {
    pub audio: Result<Audio, String>,
    waker: Waker,
    last_check: Instant,
    last_try: Instant,
    tracker: Tracker,
}

impl Output {
    pub fn open(waker: Waker) -> Output {
        let now = Instant::now();
        Output { audio: Audio::start(waker.clone()), waker, last_check: now, last_try: now, tracker: Tracker::default() }
    }

    /// Call every frame, and at least every `CHECK_EVERY`. Reopens the stream
    /// when the default device changed or the stream broke, and retries
    /// while there's a device but it wouldn't open.
    pub fn poll(&mut self) -> Option<Change> {
        let now = Instant::now();
        let broken = matches!(&self.audio, Ok(a) if a.broken.load(Ordering::Relaxed));
        let due = now.duration_since(self.last_check) >= CHECK_EVERY;
        let retry_ok = now.duration_since(self.last_try) >= RETRY_EVERY;
        // a broken stream that was just reopened waits for the regular check,
        // rather than asking the system for its devices on every frame
        if !(broken && retry_ok) && !due {
            return None;
        }
        self.last_check = now;
        let want = default_id();
        let reopen = match &self.audio {
            // a new default device: switch at once; same device but broken: retry, rate-limited
            Ok(a) => want != a.id || (broken && retry_ok),
            Err(_) => want.is_some() && retry_ok,
        };
        if !reopen {
            // a quiet failed retry followed by the last device going away:
            // nothing will be retried, so say sound stopped now
            if self.audio.is_err() && want.is_none() {
                return self.tracker.after_open(None, Err(NO_DEVICE), false);
            }
            return None;
        }
        let from = self.audio.as_ref().ok().map(|a| a.info.device.clone());
        // drop the old stream before opening the new one
        self.audio = Err(NO_DEVICE.into());
        self.last_try = now;
        self.audio = Audio::start(self.waker.clone());
        let result = match &self.audio {
            Ok(a) => Ok(a.info.device.as_str()),
            Err(e) => Err(e.as_str()),
        };
        self.tracker.after_open(from, result, default_id().is_some())
    }
}

/// What the audio callbacks share with the UI.
#[derive(Clone)]
struct Ctx {
    /// frames per callback actually observed
    frames: Arc<AtomicU32>,
    broken: Arc<AtomicBool>,
    waker: Waker,
}

fn build(
    device: &cpal::Device,
    config: StreamConfig,
    format: SampleFormat,
    synth: Synth,
    ctx: Ctx,
) -> Result<cpal::Stream, (String, Synth)> {
    // The synth must move into the callback, but we need it back if building fails.
    // Wrap it so a failed attempt can return ownership.
    let cell = Arc::new(std::sync::Mutex::new(Some(synth)));
    let res = match format {
        SampleFormat::F32 => build_typed::<f32>(device, &config, cell.clone(), ctx.clone()),
        SampleFormat::I16 => build_typed::<i16>(device, &config, cell.clone(), ctx.clone()),
        SampleFormat::U16 => build_typed::<u16>(device, &config, cell.clone(), ctx.clone()),
        SampleFormat::I32 => build_typed::<i32>(device, &config, cell.clone(), ctx.clone()),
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
    ctx: Ctx,
) -> Result<cpal::Stream, String> {
    let Ctx { frames, broken, waker } = ctx;
    let channels = config.channels as usize;
    let mut synth: Option<Synth> = None;
    let mut mono: Vec<f32> = Vec::with_capacity(4096);
    device
        .build_output_stream::<T, _, _>(
            config.clone(),
            move |data: &mut [T], _| {
                let t0 = Instant::now();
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
                    Some(s) => s.render_at(&mut mono[..n], t0),
                    None => mono[..n].fill(0.0),
                }
                for (frame, &v) in data.chunks_mut(channels).zip(mono.iter()) {
                    for out in frame.iter_mut() {
                        *out = T::from_sample(v);
                    }
                }
            },
            move |e: cpal::Error| {
                eprintln!("audio stream error: {e}");
                match e.kind() {
                    // a glitch, or no real-time priority: the stream still plays
                    cpal::ErrorKind::Xrun | cpal::ErrorKind::RealtimeDenied => {}
                    // anything else (the device went away, Windows switched the
                    // default device) needs a new stream
                    _ => {
                        broken.store(true, Ordering::Relaxed);
                        waker();
                    }
                }
            },
            None,
        )
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn brief_refusal_during_a_switch_stays_quiet() {
        let mut t = Tracker::default();
        // Windows refuses once while switching, then the new device opens
        assert_eq!(t.after_open(Some("Speakers".into()), Err("busy"), true), None);
        assert_eq!(
            t.after_open(None, Ok("Headphones"), true),
            Some(Change::Moved { from: Some("Speakers".into()), to: "Headphones".into() })
        );
    }

    #[test]
    fn repeated_refusal_or_no_device_says_sound_stopped_once() {
        let mut t = Tracker::default();
        assert_eq!(t.after_open(Some("Speakers".into()), Err("busy"), true), None);
        assert_eq!(t.after_open(None, Err("busy"), true), Some(Change::Lost("busy".into())));
        assert_eq!(t.after_open(None, Err("busy"), true), None);
        assert_eq!(t.after_open(None, Ok("Speakers"), true), Some(Change::Moved { from: None, to: "Speakers".into() }));
        // unplugged with nothing left: at once
        let mut t = Tracker::default();
        assert_eq!(t.after_open(Some("Speakers".into()), Err("none"), false), Some(Change::Lost("none".into())));
    }

    #[test]
    fn no_sound_at_start_is_not_reported_as_lost() {
        let mut t = Tracker::default();
        assert_eq!(t.after_open(None, Err("none"), false), None);
        assert_eq!(t.after_open(None, Ok("Speakers"), true), Some(Change::Moved { from: None, to: "Speakers".into() }));
    }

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
    fn clicks_are_evenly_spaced_and_reported() {
        let (tx, rx) = channel();
        let (btx, brx) = sync_channel(64);
        let sr = 48_000.0;
        let mut s = Synth::new(sr, rx).with_beats(btx);
        tx.send(NoteEvent::Clicks { count: 3, every: Duration::from_millis(100) }).unwrap();
        let t0 = Instant::now();
        let mut buf = vec![0.0; 480];
        let mut peak = 0f32;
        // 21 buffers of 10 ms = 210 ms, enough for clicks at 0, 100 and 200 ms
        for k in 0..21 {
            s.render_at(&mut buf, t0 + Duration::from_millis(10 * k));
            peak = peak.max(buf.iter().fold(0f32, |m, v| m.max(v.abs())));
        }
        let beats: Vec<Instant> = brx.try_iter().collect();
        assert_eq!(beats.len(), 3);
        for (i, b) in beats.iter().enumerate() {
            let ms = b.duration_since(t0).as_secs_f64() * 1000.0;
            assert!((ms - 100.0 * i as f64).abs() < 0.1, "beat {i} at {ms} ms");
        }
        assert!(peak > 0.2, "click too quiet: {peak}");
        assert!(s.clicks.is_none());
    }

    #[test]
    fn stop_clicks_silences_the_metronome() {
        let (tx, rx) = channel();
        let (btx, brx) = sync_channel(64);
        let mut s = Synth::new(48_000.0, rx).with_beats(btx);
        tx.send(NoteEvent::Clicks { count: 5, every: Duration::from_millis(50) }).unwrap();
        let mut buf = vec![0.0; 480];
        s.render(&mut buf);
        tx.send(NoteEvent::StopClicks).unwrap();
        for _ in 0..30 {
            s.render(&mut buf);
        }
        assert_eq!(brx.try_iter().count(), 1);
        assert!(buf.iter().all(|v| v.abs() < 1e-6));
    }

    #[test]
    fn sustain_keeps_released_notes_until_the_pedal_lifts() {
        let (tx, rx) = channel();
        let mut s = Synth::new(48_000.0, rx);
        let mut buf = vec![0.0; 480];
        tx.send(NoteEvent::Sustain(true)).unwrap();
        tx.send(NoteEvent::On(60)).unwrap();
        tx.send(NoteEvent::Off(60)).unwrap();
        tx.send(NoteEvent::On(64)).unwrap();
        s.render(&mut buf);
        assert!(s.voices.iter().all(|v| !v.released), "pedal down: nothing released");
        // lifting the pedal releases 60 (key up) but not 64 (still held)
        tx.send(NoteEvent::Sustain(false)).unwrap();
        s.render(&mut buf);
        let r: Vec<(u8, bool)> = s.voices.iter().map(|v| (v.note, v.released)).collect();
        assert!(r.contains(&(60, true)) && r.contains(&(64, false)), "{r:?}");
        // AllOff lifts the pedal too
        tx.send(NoteEvent::Sustain(true)).unwrap();
        tx.send(NoteEvent::AllOff).unwrap();
        tx.send(NoteEvent::On(67)).unwrap();
        tx.send(NoteEvent::Off(67)).unwrap();
        s.render(&mut buf);
        assert!(s.voices.iter().filter(|v| v.note == 67).all(|v| v.released));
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
