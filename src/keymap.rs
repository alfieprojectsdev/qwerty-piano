//! QWERTY -> piano mapping (the common "tracker/DAW" layout).
//!
//! Bottom letter row = white keys starting at the base C; the row above it
//! holds the black keys. The Q row repeats the pattern one octave higher,
//! with the number row as its black keys.
//!
//!   S D   G H J   L ;             2 3   5 6 7   9 0   =
//!  Z X C V B N M , . /           Q W E R T Y U I O P [ ]

use eframe::egui::Key;

/// (physical key, semitones above the base C, label shown on screen)
pub const KEYMAP: &[(Key, u8, &str)] = &[
    // lower octave
    (Key::Z, 0, "Z"),
    (Key::S, 1, "S"),
    (Key::X, 2, "X"),
    (Key::D, 3, "D"),
    (Key::C, 4, "C"),
    (Key::V, 5, "V"),
    (Key::G, 6, "G"),
    (Key::B, 7, "B"),
    (Key::H, 8, "H"),
    (Key::N, 9, "N"),
    (Key::J, 10, "J"),
    (Key::M, 11, "M"),
    (Key::Comma, 12, ","),
    (Key::L, 13, "L"),
    (Key::Period, 14, "."),
    (Key::Semicolon, 15, ";"),
    (Key::Slash, 16, "/"),
    // upper octave
    (Key::Q, 12, "Q"),
    (Key::Num2, 13, "2"),
    (Key::W, 14, "W"),
    (Key::Num3, 15, "3"),
    (Key::E, 16, "E"),
    (Key::R, 17, "R"),
    (Key::Num5, 18, "5"),
    (Key::T, 19, "T"),
    (Key::Num6, 20, "6"),
    (Key::Y, 21, "Y"),
    (Key::Num7, 22, "7"),
    (Key::U, 23, "U"),
    (Key::I, 24, "I"),
    (Key::Num9, 25, "9"),
    (Key::O, 26, "O"),
    (Key::Num0, 27, "0"),
    (Key::P, 28, "P"),
    (Key::OpenBracket, 29, "["),
    (Key::Equals, 30, "="),
    (Key::CloseBracket, 31, "]"),
];

/// Highest offset reachable, i.e. the visible range is base..=base+SPAN.
pub const SPAN: u8 = 31;
pub const MIN_BASE: u8 = 24; // C1
pub const MAX_BASE: u8 = 84; // C6
pub const DEFAULT_BASE: u8 = 60; // C4 (middle C) on Z

pub fn offset_for(key: Key) -> Option<u8> {
    KEYMAP.iter().find(|(k, _, _)| *k == key).map(|(_, o, _)| *o)
}

/// Labels of the keys that play the given offset ("," and "Q" both give C5).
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
        "unison", "minor 2nd (half step)", "major 2nd (whole step)", "minor 3rd", "major 3rd",
        "perfect 4th", "tritone", "perfect 5th", "minor 6th", "major 6th", "minor 7th",
        "major 7th", "octave",
    ];
    let dir = if to > from { "up" } else if to < from { "down" } else { "" };
    let base = if d <= 12 {
        N[d as usize].to_string()
    } else {
        format!("{} + {} octave(s)", N[(d % 12) as usize], d / 12)
    };
    format!("{base} {dir}").trim().to_string()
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
            let black_row = matches!(
                k,
                Key::S | Key::D | Key::G | Key::H | Key::J | Key::L | Key::Semicolon
                    | Key::Num2 | Key::Num3 | Key::Num5 | Key::Num6 | Key::Num7 | Key::Num9
                    | Key::Num0 | Key::Equals
            );
            assert_eq!(black, black_row, "{k:?} -> {o}");
            assert!(*o <= SPAN);
        }
        // every semitone in range is playable
        for o in 0..=SPAN {
            assert!(!labels_for(o).is_empty(), "offset {o} unmapped");
        }
    }

    #[test]
    fn intervals() {
        assert_eq!(interval_name(60, 64), "major 3rd up");
        assert_eq!(interval_name(64, 65), "minor 2nd (half step) up");
        assert_eq!(interval_name(72, 60), "octave down");
    }
}
