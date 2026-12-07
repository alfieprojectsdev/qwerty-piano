//! The weekly numbers on the Results screen, worked out from attempts.jsonl.
//! Kept to what a tired learner can act on: how much practice this week,
//! and which notes keep getting missed.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::progress::Attempt;

const WEEK_MS: u64 = 7 * 24 * 60 * 60 * 1000;
/// A gap between key presses longer than this is a break, not practice;
/// only this much of it counts.
const MAX_GAP_MS: u64 = 10_000;
/// The lesson plan's weekly load (about 2 hours a week).
pub const WEEKLY_PLAN_MIN: u32 = 120;

#[derive(Debug, Default, PartialEq)]
pub struct Week {
    pub minutes: u32,
    /// times the app was opened and a lesson played
    pub sessions: u32,
    /// target notes missed on the first press, most often first (note, times)
    pub missed: Vec<(u8, u32)>,
}

pub fn week<'a>(attempts: impl Iterator<Item = &'a Attempt>, now_ms: u64) -> Week {
    let from = now_ms.saturating_sub(WEEK_MS);
    let mut ms = 0u64;
    let mut sessions = BTreeSet::new();
    let mut missed: BTreeMap<u8, u32> = BTreeMap::new();
    // Only the first press of each step counts as a miss. Steps only go up
    // within a run, so a step lower than the last one starts a new run; so does
    // a press with no gap before it (a run's first press), which also catches a
    // restart while still on step 0.
    let mut last_step: BTreeMap<u64, usize> = BTreeMap::new();
    let mut seen: BTreeSet<(u64, usize)> = BTreeSet::new();
    for a in attempts.filter(|a| a.ts_ms >= from && a.ts_ms <= now_ms) {
        sessions.insert(a.session);
        ms += a.dt_ms.unwrap_or(0).min(MAX_GAP_MS);
        if a.dt_ms.is_none() || last_step.get(&a.session).is_some_and(|&prev| a.step < prev) {
            seen.retain(|&(s, _)| s != a.session);
        }
        last_step.insert(a.session, a.step);
        if seen.insert((a.session, a.step)) && !a.correct {
            *missed.entry(a.target).or_default() += 1;
        }
    }
    let mut missed: Vec<(u8, u32)> = missed.into_iter().collect();
    missed.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    missed.truncate(3);
    Week { minutes: (ms / 60_000) as u32, sessions: sessions.len() as u32, missed }
}

pub fn load_week(dir: &Path, now_ms: u64) -> Week {
    let attempts: Vec<Attempt> = std::fs::read_to_string(dir.join("attempts.jsonl"))
        .unwrap_or_default()
        .lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect();
    week(attempts.iter(), now_ms)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(ts_ms: u64, session: u64, step: usize, target: u8, played: u8, dt_ms: Option<u64>) -> Attempt {
        Attempt {
            ts_ms,
            session,
            lesson: "L".into(),
            level: 1,
            step,
            target,
            played,
            correct: target == played,
            dt_ms,
            output: None,
            delay_ms: None,
            peeked: false,
        }
    }

    #[test]
    fn counts_minutes_sessions_and_first_press_misses() {
        let now = 100 * WEEK_MS;
        let t = now - 1000;
        let log = vec![
            // last week: ignored
            at(now - WEEK_MS - 1, 1, 0, 60, 61, None),
            // run 1: E4 missed twice on its step (counts once), long pause capped
            at(t, 2, 0, 60, 60, None),
            at(t, 2, 1, 62, 62, Some(800)),
            at(t, 2, 2, 64, 65, Some(60_000)),
            at(t, 2, 2, 64, 63, Some(500)),
            at(t, 2, 2, 64, 64, Some(500)),
            // run 2 in the same session: E4 missed again
            at(t, 2, 0, 60, 60, Some(2000)),
            at(t, 2, 1, 62, 62, Some(700)),
            at(t, 2, 2, 64, 65, Some(700)),
            // another session: D4 missed
            at(t, 3, 0, 60, 60, None),
            at(t, 3, 1, 62, 64, Some(1000)),
        ];
        let w = week(log.iter(), now);
        assert_eq!(w.sessions, 2);
        assert_eq!(w.missed, vec![(64, 2), (62, 1)]);
        let ms = 800 + 10_000 + 500 + 500 + 2000 + 700 + 700 + 1000;
        assert_eq!(w.minutes, (ms / 60_000) as u32);
    }
}
