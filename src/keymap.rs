//! QWERTY -> piano mapping: both hands on the home row.
//!
//! The home row is the white keys from the base C; the row above holds the
//! black keys, sitting between the white keys they belong to. R and I have no
//! black key (there is none between E-F or B-C), so they stay silent.
//!
//!    W E   T Y U   O P
//!   A S D F G H J K L ; '
//!   C D E F G A B C D E F
//!   left hand: A-F (C-F)   right hand: G-' (G-F, an octave up)

use eframe::egui::Key;

/// (physical key, semitones above the base C, label shown on screen)
pub const KEYMAP: &[(Key, u8, &str)] = &[
    (Key::A, 0, "A"),
    (Key::W, 1, "W"),
    (Key::S, 2, "S"),
    (Key::E, 3, "E"),
    (Key::D, 4, "D"),
    (Key::F, 5, "F"),
    (Key::T, 6, "T"),
    (Key::G, 7, "G"),
    (Key::Y, 8, "Y"),
    (Key::H, 9, "H"),
    (Key::U, 10, "U"),
    (Key::J, 11, "J"),
    (Key::K, 12, "K"),
    (Key::O, 13, "O"),
    (Key::L, 14, "L"),
    (Key::P, 15, "P"),
    (Key::Semicolon, 16, ";"),
    (Key::Quote, 17, "'"),
];

/// Highest offset reachable, i.e. the visible range is base..=base+SPAN.
pub const SPAN: u8 = 17;
pub const MIN_BASE: u8 = 24; // C1
pub const MAX_BASE: u8 = 84; // C6
pub const DEFAULT_BASE: u8 = 60; // C4 (middle C) on A

pub fn offset_for(key: Key) -> Option<u8> {
    KEYMAP.iter().find(|(k, _, _)| *k == key).map(|(_, o, _)| *o)
}

/// Labels of the keys that play the given offset.
pub fn labels_for(offset: u8) -> Vec<&'static str> {
    KEYMAP.iter().filter(|(_, o, _)| *o == offset).map(|(_, _, l)| *l).collect()
}

const NAMES: [&str; 12] = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];

pub fn note_name(midi: u8) -> String {
    let octave = midi as i32 / 12 - 1;
    format!("{}{}", NAMES[(midi % 12) as usize], octave)
}

pub fn is_black(midi: u8) -> bool {
    matches!(midi % 12, 1 | 3 | 6 | 8 | 10)
}

/// Name of the interval between two notes (simple intervals, octave-folded above 12).
pub fn interval_name(from: u8, to: u8) -> String {
    let d = (to as i32 - from as i32).unsigned_abs();
    const N: [&str; 13] = [
        "same note", "half step", "whole step", "minor 3rd", "major 3rd",
        "perfect 4th", "tritone", "perfect 5th", "minor 6th", "major 6th", "minor 7th",
        "major 7th", "octave",
    ];
    let dir = if to > from { " up" } else if to < from { " down" } else { "" };
    let base = match d {
        0..=12 => N[d as usize].to_string(),
        _ if d % 12 == 0 => format!("{} octaves", d / 12),
        _ if d / 12 == 1 => format!("{} plus an octave", N[(d % 12) as usize]),
        _ => format!("{} plus {} octaves", N[(d % 12) as usize], d / 12),
    };
    format!("{base}{dir}")
}

/// `interval_name` with the article a sentence needs: "a whole step up",
/// "an octave down", "2 octaves up".
pub fn interval_phrase(from: u8, to: u8) -> String {
    let name = interval_name(from, to);
    if from == to {
        format!("the {name}")
    } else if name.starts_with(|c: char| c.is_ascii_digit()) {
        name
    } else if name.starts_with(['a', 'e', 'i', 'o', 'u']) {
        format!("an {name}")
    } else {
        format!("a {name}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        assert_eq!(note_name(60), "C4");
        assert_eq!(note_name(69), "A4");
        assert_eq!(note_name(61), "C#4");
    }

    #[test]
    fn layout_is_consistent() {
        // white/black pattern of each offset must match the row it sits in
        for (k, o, _) in KEYMAP {
            let black = is_black(*o);
            let black_row = matches!(k, Key::W | Key::E | Key::T | Key::Y | Key::U | Key::O | Key::P);
            assert_eq!(black, black_row, "{k:?} -> {o}");
            assert!(*o <= SPAN);
        }
        // each white key is on the home row, in order
        let home = [Key::A, Key::S, Key::D, Key::F, Key::G, Key::H, Key::J, Key::K, Key::L, Key::Semicolon, Key::Quote];
        let whites: Vec<u8> = home.iter().map(|k| offset_for(*k).unwrap()).collect();
        assert_eq!(whites, vec![0, 2, 4, 5, 7, 9, 11, 12, 14, 16, 17]);
        assert_eq!(offset_for(Key::R), None);
        assert_eq!(offset_for(Key::I), None);
        // every semitone in range is playable
        for o in 0..=SPAN {
            assert!(!labels_for(o).is_empty(), "offset {o} unmapped");
        }
    }

    #[test]
    fn intervals() {
        assert_eq!(interval_name(60, 64), "major 3rd up");
        assert_eq!(interval_name(64, 65), "half step up");
        assert_eq!(interval_name(62, 60), "whole step down");
        assert_eq!(interval_name(60, 76), "major 3rd plus an octave up");
        assert_eq!(interval_name(60, 84), "2 octaves up");
        assert_eq!(interval_name(72, 60), "octave down");
        assert_eq!(interval_phrase(62, 64), "a whole step up");
        assert_eq!(interval_phrase(72, 60), "an octave down");
        assert_eq!(interval_phrase(60, 84), "2 octaves up");
    }
}
