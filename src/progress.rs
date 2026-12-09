//! Practice data: an append-only attempt log (raw material for analytics and
//! spaced repetition) plus a small per-lesson progress file that drives the
//! scaffolding level.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::{BufWriter, Write};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

/// %APPDATA%\QwertyPiano on Windows, ~/.local/share/qwerty-piano elsewhere.
pub fn data_dir() -> PathBuf {
    if let Some(a) = std::env::var_os("APPDATA") {
        return PathBuf::from(a).join("QwertyPiano");
    }
    if let Some(x) = std::env::var_os("XDG_DATA_HOME") {
        return PathBuf::from(x).join("qwerty-piano");
    }
    std::env::var_os("HOME")
        .map(|h| PathBuf::from(h).join(".local/share/qwerty-piano"))
        .unwrap_or_else(|| PathBuf::from("qwerty-piano-data"))
}

/// One key press during a lesson.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Attempt {
    pub ts_ms: u64,
    pub session: u64,
    pub lesson: String,
    pub level: u8,
    pub step: usize,
    pub target: u8,
    pub played: u8,
    pub correct: bool,
    /// time since the previous key press in this run (reaction / fluency)
    pub dt_ms: Option<u64>,
    /// sound device in use, and its checked delay (None if not checked);
    /// missing in lines written before these fields existed
    #[serde(default)]
    pub output: Option<String>,
    #[serde(default)]
    pub delay_ms: Option<f32>,
    /// Shift (peek) was held during this step, showing the hidden aids
    #[serde(default)]
    pub peeked: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
pub struct LessonProgress {
    pub level: u8,
    pub runs: u32,
    pub best_accuracy: f32,
    pub last_accuracy: f32,
    pub last_run_ms: u64,
    /// when the level last dropped for a long break (so one break drops it once)
    #[serde(default)]
    pub last_decay_ms: u64,
}

#[derive(Serialize, Deserialize, Debug, Default)]
pub struct Progress {
    pub lessons: BTreeMap<String, LessonProgress>,
}

/// Mastery rule (a first guess, tune with real data):
/// finish at >= 90% accuracy -> drop one layer of visual aids;
/// below 70% -> bring one back.
pub const LEVEL_UP_AT: f32 = 90.0;
pub const LEVEL_DOWN_BELOW: f32 = 70.0;
/// A lesson not played for this many days starts one level lower (Alfie's
/// choice): reading fades without practice, and one level back is cheap to regain.
pub const DECAY_AFTER_DAYS: u64 = 7;
const DAY_MS: u64 = 24 * 60 * 60 * 1000;

impl Progress {
    pub fn level(&self, lesson: &str) -> u8 {
        self.lessons.get(lesson).map(|p| p.level).unwrap_or(1).clamp(1, 4)
    }

    /// After a break of `DECAY_AFTER_DAYS` or more, drop the lesson one level,
    /// once per break. Returns (old level, new level, days since the last run)
    /// when it dropped.
    pub fn decay(&mut self, lesson: &str, now: u64) -> Option<(u8, u8, u64)> {
        let p = self.lessons.get_mut(lesson)?;
        if p.runs == 0 || p.last_run_ms == 0 || p.last_decay_ms >= p.last_run_ms {
            return None;
        }
        let days = now.saturating_sub(p.last_run_ms) / DAY_MS;
        if days < DECAY_AFTER_DAYS {
            return None;
        }
        p.last_decay_ms = now;
        let old = p.level.clamp(1, 4);
        if old == 1 {
            return None;
        }
        p.level = old - 1;
        Some((old, p.level, days))
    }

    /// Record a finished run; returns (old level, new level). With
    /// `moves_level` false (the learner picked the level by hand) the run is
    /// recorded but the level stays. With `can_rise` false (the learner
    /// peeked at hidden aids) the level can drop but not rise.
    pub fn finish_run(&mut self, lesson: &str, accuracy: f32, moves_level: bool, can_rise: bool) -> (u8, u8) {
        let p = self.lessons.entry(lesson.to_string()).or_insert(LessonProgress { level: 1, ..Default::default() });
        let old = p.level.clamp(1, 4);
        p.runs += 1;
        p.last_accuracy = accuracy;
        p.best_accuracy = p.best_accuracy.max(accuracy);
        p.last_run_ms = now_ms();
        // a finished run ends the break, so the next break can drop a level again
        // even if the clock was set back in between
        p.last_decay_ms = 0;
        p.level = if !moves_level {
            old
        } else if accuracy >= LEVEL_UP_AT && can_rise {
            (old + 1).min(4)
        } else if accuracy < LEVEL_DOWN_BELOW {
            old.saturating_sub(1).max(1)
        } else {
            old
        };
        (old, p.level)
    }
}

/// Per-machine display settings (settings.json).
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(default)]
pub struct Settings {
    /// UI zoom, changed with Ctrl + / Ctrl - / Ctrl 0
    pub zoom: f32,
    /// Sound delay per output device name, from the delay check (F2)
    pub delay_ms: BTreeMap<String, f32>,
    /// title of the lesson picked last, so the app opens on it
    pub last_lesson: Option<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { zoom: 1.0, delay_ms: BTreeMap::new(), last_lesson: None }
    }
}

pub struct Store {
    dir: PathBuf,
    log: Option<BufWriter<File>>,
    pub progress: Progress,
    pub settings: Settings,
    pub session: u64,
}

impl Store {
    pub fn open(dir: PathBuf) -> Store {
        let _ = fs::create_dir_all(&dir);
        let progress = fs::read_to_string(dir.join("progress.json"))
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        let settings = fs::read_to_string(dir.join("settings.json"))
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        let log = OpenOptions::new()
            .create(true)
            .append(true)
            .open(dir.join("attempts.jsonl"))
            .ok()
            .map(BufWriter::new);
        Store { dir, log, progress, settings, session: now_ms() }
    }

    pub fn log(&mut self, a: &Attempt) {
        if let Some(w) = self.log.as_mut() {
            if let Ok(line) = serde_json::to_string(a) {
                let _ = writeln!(w, "{line}");
                let _ = w.flush();
            }
        }
    }

    pub fn save_progress(&self) {
        if let Ok(s) = serde_json::to_string_pretty(&self.progress) {
            let tmp = self.dir.join("progress.json.tmp");
            if fs::write(&tmp, s).is_ok() {
                let _ = fs::rename(tmp, self.dir.join("progress.json"));
            }
        }
    }

    pub fn save_settings(&self) {
        if let Ok(s) = serde_json::to_string_pretty(&self.settings) {
            let tmp = self.dir.join("settings.json.tmp");
            if fs::write(&tmp, s).is_ok() {
                let _ = fs::rename(tmp, self.dir.join("settings.json"));
            }
        }
    }

    pub fn dir(&self) -> &PathBuf {
        &self.dir
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels_move_with_accuracy() {
        let mut p = Progress::default();
        assert_eq!(p.level("x"), 1);
        assert_eq!(p.finish_run("x", 95.0, true, true), (1, 2));
        assert_eq!(p.finish_run("x", 80.0, true, true), (2, 2));
        assert_eq!(p.finish_run("x", 50.0, true, true), (2, 1));
        assert_eq!(p.finish_run("x", 50.0, true, true), (1, 1));
        for _ in 0..10 {
            p.finish_run("x", 100.0, true, true);
        }
        assert_eq!(p.level("x"), 4);
        assert_eq!(p.lessons["x"].runs, 14);
        // picked by hand: recorded, level stays
        assert_eq!(p.finish_run("x", 10.0, false, true), (4, 4));
        assert_eq!(p.lessons["x"].runs, 15);
        // peeked: can drop, can't rise
        let mut q = Progress::default();
        assert_eq!(q.finish_run("y", 100.0, true, false), (1, 1));
        q.finish_run("y", 100.0, true, true);
        assert_eq!(q.finish_run("y", 50.0, true, false), (2, 1));
    }

    #[test]
    fn long_break_drops_one_level_once() {
        let mut p = Progress::default();
        assert_eq!(p.decay("x", 0), None);
        p.finish_run("x", 95.0, true, true);
        p.finish_run("x", 95.0, true, true);
        let last = p.lessons["x"].last_run_ms;
        assert_eq!(p.decay("x", last + 6 * DAY_MS), None);
        assert_eq!(p.decay("x", last + 9 * DAY_MS), Some((3, 2, 9)));
        // same break, lesson started again without finishing a run: no second drop
        assert_eq!(p.decay("x", last + 20 * DAY_MS), None);
        assert_eq!(p.level("x"), 2);
        // a run after the break, then another break: drops again
        p.finish_run("x", 80.0, true, true);
        // (the test's clock ran ahead above; put this run after that break)
        p.lessons.get_mut("x").unwrap().last_run_ms = last + 21 * DAY_MS;
        let last = last + 21 * DAY_MS;
        assert_eq!(p.decay("x", last + 7 * DAY_MS), Some((2, 1, 7)));
    }

    #[test]
    fn store_roundtrip() {
        let dir = std::env::temp_dir().join(format!("qp-test-{}", now_ms()));
        {
            let mut s = Store::open(dir.clone());
            s.log(&Attempt {
                ts_ms: 1, session: 1, lesson: "L".into(), level: 1, step: 0,
                target: 60, played: 62, correct: false, dt_ms: None,
                output: Some("Speakers".into()), delay_ms: Some(31.0), peeked: false,
            });
            s.progress.finish_run("L", 100.0, true, true);
            s.save_progress();
            s.settings.zoom = 1.25;
            s.settings.delay_ms.insert("Headphones (BT)".into(), 212.0);
            s.save_settings();
        }
        let s = Store::open(dir.clone());
        assert_eq!(s.progress.level("L"), 2);
        assert_eq!(s.settings.zoom, 1.25);
        assert_eq!(s.settings.delay_ms.get("Headphones (BT)"), Some(&212.0));
        let log = fs::read_to_string(dir.join("attempts.jsonl")).unwrap();
        let a: Attempt = serde_json::from_str(log.lines().next().unwrap()).unwrap();
        assert_eq!(a.played, 62);
        assert_eq!(a.output.as_deref(), Some("Speakers"));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn old_files_still_load() {
        let a: Attempt = serde_json::from_str(
            r#"{"ts_ms":1,"session":1,"lesson":"L","level":1,"step":0,"target":60,"played":60,"correct":true,"dt_ms":null}"#,
        )
        .unwrap();
        assert_eq!(a.output, None);
        let s: Settings = serde_json::from_str(r#"{"zoom":1.5}"#).unwrap();
        assert_eq!(s.zoom, 1.5);
        assert!(s.delay_ms.is_empty());
    }
}
