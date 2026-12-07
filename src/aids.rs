//! Scaffolding levels: what each level shows, and how a change is announced.
//! Aids fade one layer at a time, per lesson, so the screen gets quieter as
//! reading gets stronger (UX doc, "Scaffolding fade").
//!
//! The QWERTY picture outlasts the piano picture on purpose: the computer
//! keyboard is the instrument here, so its picture is the aid that helps;
//! the piano picture only shows where the note would be on a real piano.

pub const LEVEL_NAMES: [&str; 4] = ["1 Guided", "2 Assisted", "3 Reading", "4 Notation only"];

/// What a wrong note says, by level.
#[derive(Debug, PartialEq, Clone, Copy)]
pub enum WrongSays {
    /// "That was G. The target is 3 piano keys to the right."
    NameAndDirection,
    /// "That was G."
    Name,
    /// "Not that one."
    NotThatOne,
    /// nothing in words: the wrong note shows on the staff
    Nothing,
}

#[derive(Debug, PartialEq)]
pub struct Aids {
    pub qwerty: bool,
    /// note names on the QWERTY picture's keys
    pub qwerty_names: bool,
    pub piano: bool,
    pub piano_labels: bool,
    /// the target key is lit on the pictures
    pub target_on_keys: bool,
    pub staff_names: bool,
    /// key letter beside each note on the staff
    pub staff_keys: bool,
    /// one-line hint: the next note and the step to it, and the last notes played
    pub hint: bool,
    pub wrong: WrongSays,
}

pub fn aids(level: u8) -> Aids {
    let level = level.clamp(1, 4);
    Aids {
        qwerty: level <= 3,
        qwerty_names: level <= 2,
        piano: level <= 1,
        piano_labels: level <= 1,
        target_on_keys: level <= 2,
        staff_names: level <= 2,
        staff_keys: level <= 1,
        hint: level <= 2,
        wrong: match level {
            1 => WrongSays::NameAndDirection,
            2 => WrongSays::Name,
            3 => WrongSays::NotThatOne,
            _ => WrongSays::Nothing,
        },
    }
}

/// What the next run looks like after a level change, in words.
pub fn change_text(old: u8, new: u8) -> String {
    let name = LEVEL_NAMES[new.clamp(1, 4) as usize - 1];
    let what = match (old, new) {
        (1, 2) => "the piano picture and the key letters under the notes are hidden. You find the key from the note name now",
        (2, 3) => "note names and step hints are hidden and the target key isn't lit. You read each note from the staff now",
        (3, 4) => "the keyboard picture is hidden too. Only the staff is left",
        (2, 1) => "the piano picture and the key letters under the notes are back",
        (3, 2) => "note names, step hints and the lit target key are back",
        (4, 3) => "the keyboard picture is back",
        _ => return format!("Next time: {name}."),
    };
    format!("Next time ({name}): {what}.")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_level_removes_something() {
        let count = |a: &Aids| {
            [a.qwerty, a.qwerty_names, a.piano, a.piano_labels, a.target_on_keys, a.staff_names, a.staff_keys, a.hint]
                .iter()
                .filter(|b| **b)
                .count()
        };
        for l in 1..4 {
            assert!(count(&aids(l)) > count(&aids(l + 1)), "level {l}");
        }
        assert_eq!(count(&aids(4)), 0);
        assert_eq!(aids(4).wrong, WrongSays::Nothing);
    }

    #[test]
    fn matches_the_ux_doc_table() {
        // Assisted: no piano picture and no key letters, QWERTY picture with the target lit
        let a = aids(2);
        assert!(a.qwerty && a.target_on_keys && a.staff_names && !a.piano && !a.staff_keys);
        // Reading: QWERTY keys only, no target, no names
        let r = aids(3);
        assert!(r.qwerty && !r.qwerty_names && !r.target_on_keys && !r.staff_names && !r.hint);
    }

    #[test]
    fn every_one_step_change_has_words() {
        for (o, n) in [(1, 2), (2, 3), (3, 4), (2, 1), (3, 2), (4, 3)] {
            let t = change_text(o, n);
            assert!(t.contains(": ") && t.ends_with('.'), "{t}");
            assert!(!t.contains("(s)"), "{t}");
        }
    }
}
