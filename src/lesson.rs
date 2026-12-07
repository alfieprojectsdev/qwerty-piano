//! Guided lessons: a sequence of target notes plus a little theory per step.

use crate::keymap::{interval_phrase, note_name};
use std::time::{Duration, Instant};

pub struct LessonDef {
    pub title: &'static str,
    /// One idea per line. Every music word is defined where it first appears.
    pub intro: &'static [&'static str],
    /// Why the convention exists: history or a practical reason.
    pub why: &'static str,
    pub notes: &'static [u8],
}

pub const C_MAJOR_SCALE: LessonDef = LessonDef {
    title: "C major scale (up and down)",
    intro: &[
        "A note is one sound with one pitch. Each piano key plays one note.",
        "A scale is a set of notes played in order, one step at a time.",
        "A half step is the smallest step: from one piano key to the very next one, black or white.",
        "A whole step is 2 half steps, so it skips one piano key.",
        "A major scale climbs whole, whole, half, whole, whole, whole, half.",
        "C major follows that pattern using only white piano keys.",
        "Play the blue key each time: A S D F G H J K, then back down.",
        "Your left hand plays A S D F, which are C D E F.",
        "Your right hand plays G H J K, which are G A B C.",
    ],
    why: "Why only white keys? Early keyboards had only the 7 plain notes, named A to G. \
          Black keys were added later, bit by bit, for the notes in between. \
          Starting on C happens to give the major pattern with no black keys at all.",
    notes: &[60, 62, 64, 65, 67, 69, 71, 72, 71, 69, 67, 65, 64, 62, 60],
};

/// Every lesson, in teaching order.
#[cfg_attr(not(test), allow(dead_code))]
pub const LESSONS: &[&LessonDef] = &[&C_MAJOR_SCALE];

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
    /// wrong notes played at each step, in order
    pub misses: Vec<Vec<u8>>,
    started: Option<Instant>,
    finished_after: Option<Duration>,
}

impl Lesson {
    pub fn new(def: &'static LessonDef) -> Self {
        Lesson {
            def,
            step: 0,
            correct: 0,
            mistakes: 0,
            misses: vec![Vec::new(); def.notes.len()],
            started: None,
            finished_after: None,
        }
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
            self.misses[self.step].push(note);
            Outcome::Wrong { expected: t }
        }
    }

    /// Steps played right on the first press.
    pub fn first_try(&self) -> u32 {
        self.misses[..self.step.min(self.misses.len())].iter().filter(|m| m.is_empty()).count() as u32
    }

    /// Percent of the steps played so far that were right first time. Only
    /// the first press of a step counts (UX doc): hunting around for a key
    /// after a miss shouldn't pile up extra penalty, and one number then
    /// means the same thing on the results line and for the level.
    pub fn accuracy(&self) -> f32 {
        let done = self.step.min(self.misses.len());
        if done == 0 { 100.0 } else { 100.0 * self.first_try() as f32 / done as f32 }
    }

    pub fn elapsed(&self) -> Option<Duration> {
        self.finished_after
    }

    /// Theory hint for the current step: the interval from the previous target.
    pub fn step_hint(&self) -> String {
        match (self.step.checked_sub(1).and_then(|p| self.def.notes.get(p)), self.target()) {
            (Some(&prev), Some(t)) if prev == t => format!("Next: {} again.", note_name(t)),
            (Some(&prev), Some(t)) => format!(
                "Next: {}, {} from {}.",
                note_name(t),
                interval_phrase(prev, t),
                note_name(prev)
            ),
            (None, Some(t)) => format!("Start on {}.", note_name(t)),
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
    fn intro_lines_are_short() {
        // UX rule: one idea per line, sentences under ~20 words
        for line in C_MAJOR_SCALE.intro {
            assert!(line.split_whitespace().count() <= 20, "{line}");
            assert!(!line.contains("(s)"), "{line}");
        }
    }

    #[test]
    fn only_the_first_press_of_a_step_counts() {
        let mut l = Lesson::new(&C_MAJOR_SCALE);
        for wrong in [61, 63, 65] {
            l.play(wrong);
        }
        for &n in C_MAJOR_SCALE.notes {
            l.play(n);
        }
        // three misses on one step cost that one step only
        assert_eq!(l.first_try(), 14);
        assert!((l.accuracy() - 100.0 * 14.0 / 15.0).abs() < 0.01);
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
        assert_eq!(l.first_try(), 14);
        assert_eq!(l.misses[0], vec![61]);
        assert!((l.accuracy() - 100.0 * 14.0 / 15.0).abs() < 0.01);
        assert_eq!(l.play(60), Outcome::Ignored);
    }
}
