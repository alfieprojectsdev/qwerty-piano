//! Guided lessons: a sequence of target notes plus a little theory per step.

use crate::keymap::{interval_name, note_name};
use std::time::{Duration, Instant};

pub struct LessonDef {
    pub title: &'static str,
    pub intro: &'static str,
    pub notes: &'static [u8],
}

pub const C_MAJOR_SCALE: LessonDef = LessonDef {
    title: "C major scale (up and down)",
    intro: "A major scale follows the step pattern W-W-H-W-W-W-H \
            (W = whole step = 2 semitones, H = half step = 1 semitone). \
            C major uses only white keys, so it's the easiest place to start. \
            Play the green key each time. On the home row this is A S D F G H J K and back: left hand plays C-F, right hand G-C.",
    notes: &[60, 62, 64, 65, 67, 69, 71, 72, 71, 69, 67, 65, 64, 62, 60],
};

#[derive(Debug, PartialEq)]
pub enum Outcome {
    Correct,
    Wrong { expected: u8 },
    Finished,
    Ignored,
}

pub struct Lesson {
    pub def: &'static LessonDef,
    pub step: usize,
    pub correct: u32,
    pub mistakes: u32,
    started: Option<Instant>,
    finished_after: Option<Duration>,
}

impl Lesson {
    pub fn new(def: &'static LessonDef) -> Self {
        Lesson { def, step: 0, correct: 0, mistakes: 0, started: None, finished_after: None }
    }

    pub fn target(&self) -> Option<u8> {
        self.def.notes.get(self.step).copied()
    }

    pub fn is_done(&self) -> bool {
        self.step >= self.def.notes.len()
    }

    pub fn play(&mut self, note: u8) -> Outcome {
        let Some(t) = self.target() else { return Outcome::Ignored };
        self.started.get_or_insert_with(Instant::now);
        if note == t {
            self.correct += 1;
            self.step += 1;
            if self.is_done() {
                self.finished_after = self.started.map(|s| s.elapsed());
                Outcome::Finished
            } else {
                Outcome::Correct
            }
        } else {
            self.mistakes += 1;
            Outcome::Wrong { expected: t }
        }
    }

    pub fn accuracy(&self) -> f32 {
        let total = self.correct + self.mistakes;
        if total == 0 { 100.0 } else { 100.0 * self.correct as f32 / total as f32 }
    }

    pub fn elapsed(&self) -> Option<Duration> {
        self.finished_after
    }

    /// Theory hint for the current step: the interval from the previous target.
    pub fn step_hint(&self) -> String {
        match (self.step.checked_sub(1).and_then(|p| self.def.notes.get(p)), self.target()) {
            (Some(&prev), Some(t)) => format!(
                "Next: {} ({} from {})",
                note_name(t),
                interval_name(prev, t),
                note_name(prev)
            ),
            (None, Some(t)) => format!("Start on {}", note_name(t)),
            _ => String::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scale_follows_major_pattern() {
        let n = C_MAJOR_SCALE.notes;
        let steps: Vec<i32> = n[..8].windows(2).map(|w| w[1] as i32 - w[0] as i32).collect();
        assert_eq!(steps, vec![2, 2, 1, 2, 2, 2, 1]);
    }

    #[test]
    fn scoring() {
        let mut l = Lesson::new(&C_MAJOR_SCALE);
        assert_eq!(l.play(61), Outcome::Wrong { expected: 60 });
        assert_eq!(l.play(60), Outcome::Correct);
        assert_eq!(l.step, 1);
        let rest: Vec<u8> = C_MAJOR_SCALE.notes[1..].to_vec();
        let mut last = Outcome::Ignored;
        for n in rest {
            last = l.play(n);
        }
        assert_eq!(last, Outcome::Finished);
        assert!(l.is_done());
        assert_eq!(l.mistakes, 1);
        assert!((l.accuracy() - 100.0 * 15.0 / 16.0).abs() < 0.01);
        assert_eq!(l.play(60), Outcome::Ignored);
    }
}
