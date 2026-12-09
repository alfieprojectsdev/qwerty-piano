//! Glossary: every music word the app shows, in plain language, with why
//! the convention exists and where it was first taught. Words in lesson
//! text and hints are found automatically and can be clicked to open their
//! entry; Tab opens the panel.

use crate::lessons::{
    BASS_AND_MELODY, CHORDS_OF_C, C_MAJOR_SCALE, F_MAJOR_SCALE, G_MAJOR_SCALE, INTERVAL_NUMBERS, INTERVAL_QUALITY, INVERSIONS,
    KEY_SIGNATURES, NOTE_NAMES, OCTAVES, ODE_TO_JOY, PATTERNS, STEPS, TONIC_DOMINANT, TREBLE_STAFF, TWELVE_NOTES,
};

pub struct Term {
    pub word: &'static str,
    /// other spellings found in text (plurals and so on)
    pub aliases: &'static [&'static str],
    pub plain: &'static str,
    pub why: &'static str,
    /// title of the lesson that teaches it; None: shown on screen from the start
    pub lesson: Option<&'static str>,
    /// notes to light on the QWERTY picture (C4 = 60)
    pub example: &'static [u8],
}

const SCALE: Option<&str> = Some(C_MAJOR_SCALE.title);
const fn taught(d: &crate::lesson::LessonDef) -> Option<&'static str> {
    Some(d.title)
}

pub const TERMS: &[Term] = &[
    Term {
        word: "note",
        aliases: &["notes"],
        plain: "One sound with one pitch. Each piano key plays one note, and so does each lit key on the QWERTY picture.",
        why: "On paper a note is also the oval written on the staff, so the word means both the sound and its symbol.",
        lesson: taught(&OCTAVES),
        example: &[60],
    },
    Term {
        word: "pitch",
        aliases: &[],
        plain: "How high or low a sound is. It's set by how fast the sound vibrates: faster is higher.",
        why: "Since 1939 most of the world tunes A4 to 440 vibrations a second, so instruments from different places play together.",
        lesson: taught(&OCTAVES),
        example: &[60, 72],
    },
    Term {
        word: "note name",
        aliases: &["note names"],
        plain: "A letter A to G, sometimes with # (sharp), plus a number for the octave. C4 is the C in octave 4.",
        why: "Only 7 letters are needed because the pattern repeats every octave. The number goes up at each C, so B3 sits right below C4.",
        lesson: taught(&NOTE_NAMES),
        example: &[59, 60],
    },
    Term {
        word: "middle C",
        aliases: &[],
        plain: "C4, the C nearest the middle of a piano. In this app the A key plays it at the start.",
        why: "It sits between the treble and bass staffs on its own short line, which makes it a handy landmark for both hands.",
        lesson: taught(&NOTE_NAMES),
        example: &[60],
    },
    Term {
        word: "piano key",
        aliases: &["piano keys"],
        plain: "One key on a piano keyboard. The app's piano picture shows which computer key plays which piano key.",
        why: "A piano has 88 keys. The app shows about one and a half octaves, the part the home row can reach.",
        lesson: taught(&OCTAVES),
        example: &[],
    },
    Term {
        word: "white key",
        aliases: &["white keys", "white piano keys"],
        plain: "The long keys. They play the 7 plain notes, A B C D E F G, over and over.",
        why: "Keyboards started with only these 7 notes; the black keys were added later for the notes in between.",
        lesson: taught(&TWELVE_NOTES),
        example: &[60, 62, 64, 65, 67, 69, 71],
    },
    Term {
        word: "black key",
        aliases: &["black keys"],
        plain: "The short raised keys, in groups of 2 and 3. Each plays the note between two white keys.",
        why: "The 2-and-3 grouping lets you find any note by feel; C is always just left of a group of 2.",
        lesson: taught(&TWELVE_NOTES),
        example: &[61, 63, 66, 68, 70],
    },
    Term {
        word: "half step",
        aliases: &["half steps"],
        plain: "The smallest step: from one piano key to the very next one, black or white. Also called a semitone.",
        why: "Western music splits each octave into 12 equal half steps. That number fits the most pleasant-sounding pairs of notes closely.",
        lesson: taught(&STEPS),
        example: &[64, 65],
    },
    Term {
        word: "whole step",
        aliases: &["whole steps"],
        plain: "Two half steps: it skips one piano key. Also called a tone.",
        why: "Most steps in a scale are whole steps; the two half steps are what give each scale its character.",
        lesson: taught(&STEPS),
        example: &[60, 62],
    },
    Term {
        word: "scale",
        aliases: &["scales"],
        plain: "A set of notes played in order, one step at a time, usually from one note up to the same letter an octave higher.",
        why: "The word comes from the Latin for ladder. Scales are the raw material of melodies, which is why players drill them.",
        lesson: SCALE,
        example: &[60, 62, 64, 65, 67, 69, 71, 72],
    },
    Term {
        word: "major scale",
        aliases: &["major scales"],
        plain: "A scale that climbs whole, whole, half, whole, whole, whole, half. It sounds bright and settled.",
        why: "Most familiar tunes, from nursery rhymes to wedding marches, are built on it, which is why lessons start here.",
        lesson: SCALE,
        example: &[60, 62, 64, 65, 67, 69, 71, 72],
    },
    Term {
        word: "C major",
        aliases: &[],
        plain: "The major scale that starts on C. It uses only white keys.",
        why: "It's the one major scale with no black keys, so it's the easiest to read and play.",
        lesson: SCALE,
        example: &[60, 62, 64, 65, 67, 69, 71, 72],
    },
    Term {
        word: "octave",
        aliases: &["octaves"],
        plain: "The distance from one note to the next note with the same letter, 12 half steps up or down. They sound like a higher and lower copy of each other.",
        why: "From the Latin for eighth: it's the 8th note of a scale, counting the first. The higher note vibrates exactly twice as fast.",
        lesson: taught(&OCTAVES),
        example: &[60, 72],
    },
    Term {
        word: "interval",
        aliases: &["intervals"],
        plain: "The distance between two notes. It's named by counting letter names, both ends included: C to E is a 3rd (C, D, E).",
        why: "Counting both ends is an old habit from Latin, the same way a week is 'eight days' in French. It stuck in music.",
        lesson: taught(&INTERVAL_NUMBERS),
        example: &[60, 64],
    },
    Term {
        word: "minor 3rd",
        aliases: &[],
        plain: "An interval of 3 half steps, like D to F. A 3rd that sounds a little dark.",
        why: "3rds come in two sizes; 'minor' just means the smaller one.",
        lesson: taught(&INTERVAL_QUALITY),
        example: &[62, 65],
    },
    Term {
        word: "major 3rd",
        aliases: &[],
        plain: "An interval of 4 half steps, like C to E. A 3rd that sounds bright.",
        why: "'Major' means the larger of the two sizes. The first and third notes of a major scale are a major 3rd apart.",
        lesson: None,
        example: &[60, 64],
    },
    Term {
        word: "perfect 4th",
        aliases: &[],
        plain: "An interval of 5 half steps, like C to F.",
        why: "4ths, 5ths and octaves are called perfect because medieval musicians heard them as the purest-sounding pairs.",
        lesson: taught(&INTERVAL_QUALITY),
        example: &[60, 65],
    },
    Term {
        word: "tritone",
        aliases: &[],
        plain: "An interval of 6 half steps (three whole steps), like F to B. It sounds tense and unsettled.",
        why: "It splits the octave exactly in half. Its tension makes music want to move on, which composers use on purpose.",
        lesson: taught(&INTERVAL_QUALITY),
        example: &[65, 71],
    },
    Term {
        word: "perfect 5th",
        aliases: &[],
        plain: "An interval of 7 half steps, like C to G. Open and stable.",
        why: "After the octave it's the simplest-sounding pair: the top note vibrates 3 times for every 2 of the bottom one.",
        lesson: taught(&INTERVAL_QUALITY),
        example: &[60, 67],
    },
    Term {
        word: "minor 6th",
        aliases: &[],
        plain: "An interval of 8 half steps, like E to C.",
        why: "6ths come in two sizes like 3rds; minor is the smaller.",
        lesson: None,
        example: &[64, 72],
    },
    Term {
        word: "major 6th",
        aliases: &[],
        plain: "An interval of 9 half steps, like C to A.",
        why: "The larger of the two 6ths.",
        lesson: None,
        example: &[60, 69],
    },
    Term {
        word: "minor 7th",
        aliases: &[],
        plain: "An interval of 10 half steps, like D to C.",
        why: "7ths come in two sizes; minor is the smaller, one whole step short of an octave.",
        lesson: None,
        example: &[62, 72],
    },
    Term {
        word: "major 7th",
        aliases: &[],
        plain: "An interval of 11 half steps, like C to B: one half step short of an octave.",
        why: "Because it's so close to the octave, it sounds like it wants to climb that last half step.",
        lesson: None,
        example: &[60, 71],
    },
    Term {
        word: "sharp",
        aliases: &["sharps", "#"],
        plain: "The sign # after a letter: one half step higher. C# is the black key just right of C.",
        why: "The sign grew out of a square-shaped letter b that medieval scribes used to mark a changed note.",
        lesson: taught(&G_MAJOR_SCALE),
        example: &[60, 61],
    },
    Term {
        word: "staff",
        aliases: &["staffs", "staves"],
        plain: "The 5 lines music is written on. Each line and each space between lines is one white-key note; higher on the staff means higher pitch.",
        why: "Lines spaced a 3rd apart go back to the monk Guido of Arezzo, around 1025. Five lines became standard by the 1600s.",
        lesson: taught(&TREBLE_STAFF),
        example: &[],
    },
    Term {
        word: "treble clef",
        aliases: &["G clef"],
        plain: "The curly sign at the start of the upper staff. It marks the line its curl wraps around as G4.",
        why: "It began as a fancy letter G written on that line, so readers knew which line was G.",
        lesson: taught(&TREBLE_STAFF),
        example: &[67],
    },
    Term {
        word: "bass clef",
        aliases: &["F clef"],
        plain: "The sign at the start of the lower staff. Its two dots sit either side of the line for F3.",
        why: "It began as a letter F written on that line. The bass staff holds the low notes, usually for the left hand.",
        lesson: None,
        example: &[53],
    },
    Term {
        word: "grand staff",
        aliases: &[],
        plain: "A treble staff and a bass staff joined, so high and low notes can be read together.",
        why: "Piano music needs both ranges at once, one staff per hand in most music.",
        lesson: None,
        example: &[],
    },
    Term {
        word: "sustain pedal",
        aliases: &["sustain"],
        plain: "A piano pedal that keeps notes ringing after you let go of the keys. In this app, hold Space.",
        why: "On a real piano it lifts the felt dampers off every string so they keep vibrating. Pianists use it to join notes the hand can't hold.",
        lesson: None,
        example: &[],
    },
    Term {
        word: "ledger line",
        aliases: &["ledger lines"],
        plain: "A short extra line for a note above or below the 5 staff lines. Middle C sits on one.",
        why: "Short lines keep the staff to 5 lines; adding more full lines would make it hard to tell them apart at a glance.",
        lesson: taught(&TREBLE_STAFF),
        example: &[60],
    },
    Term {
        word: "melody",
        aliases: &["melodies"],
        plain: "A line of single notes, one after another, that you could sing or hum. The tune.",
        why: "From the Greek for song. Most music has one melody on top and other parts supporting it.",
        lesson: taught(&ODE_TO_JOY),
        example: &[64, 64, 65, 67],
    },
    Term {
        word: "bass note",
        aliases: &["bass notes"],
        plain: "The lowest note sounding at a moment. On piano it's usually played by the left hand.",
        why: "The ear hears chords from the bottom up, so the bass note colours everything above it.",
        lesson: taught(&BASS_AND_MELODY),
        example: &[60],
    },
    Term {
        word: "flat",
        aliases: &["flats"],
        plain: "The sign b after a letter: one half step lower. Bb is the black key just left of B.",
        why: "Like the sharp, it grew out of a letter b; a round b marked B lowered in medieval music.",
        lesson: taught(&F_MAJOR_SCALE),
        example: &[71, 70],
    },
    Term {
        word: "key signature",
        aliases: &["key signatures"],
        plain: "The sharps or flats printed once at the start of each line of music. They apply to those notes all the way through.",
        why: "It saves writing the same sharp or flat on every note of the piece.",
        lesson: taught(&KEY_SIGNATURES),
        example: &[],
    },
    Term {
        word: "scale degree",
        aliases: &["scale degrees"],
        plain: "A note's number in a scale, counting from the first note as 1. In C major, G is degree 5.",
        why: "Numbers work the same in every key, so musicians can talk about a tune without naming its key.",
        lesson: taught(&TONIC_DOMINANT),
        example: &[60, 62, 64, 65, 67, 69, 71],
    },
    Term {
        word: "tonic",
        aliases: &[],
        plain: "The home note of a key, scale degree 1. Music feels finished when it lands there.",
        why: "From 'tone': the note the key is built on.",
        lesson: taught(&TONIC_DOMINANT),
        example: &[60],
    },
    Term {
        word: "dominant",
        aliases: &[],
        plain: "Scale degree 5, like G in C major. It pulls strongly back toward the tonic.",
        why: "In medieval chant the 5th above home was often the note sung most, the one that dominated.",
        lesson: taught(&TONIC_DOMINANT),
        example: &[67],
    },
    Term {
        word: "chord",
        aliases: &["chords"],
        plain: "3 or more notes sounding together.",
        why: "Chords give a melody its backing and mood; most piano music is a melody over chords.",
        lesson: taught(&CHORDS_OF_C),
        example: &[60, 64, 67],
    },
    Term {
        word: "triad",
        aliases: &["triads"],
        plain: "The basic 3-note chord: a root, plus the notes a 3rd and a 5th above it, like C E G.",
        why: "From the Latin for a group of three. Stacking 3rds blends well because the notes' vibrations line up in simple ratios.",
        lesson: taught(&CHORDS_OF_C),
        example: &[60, 64, 67],
    },
    Term {
        word: "major chord",
        aliases: &["major chords"],
        plain: "A triad with a major 3rd at the bottom, like C E G. It sounds bright.",
        why: "Partly physics, mostly habit: listeners raised on Western music hear it as bright.",
        lesson: taught(&CHORDS_OF_C),
        example: &[60, 64, 67],
    },
    Term {
        word: "minor chord",
        aliases: &["minor chords"],
        plain: "A triad with a minor 3rd at the bottom, like A C E. It sounds darker.",
        why: "Listeners from other musical traditions don't always hear it as sad; that link is largely learned.",
        lesson: taught(&CHORDS_OF_C),
        example: &[69, 72, 76],
    },
    Term {
        word: "broken chord",
        aliases: &["broken chords"],
        plain: "A chord played one note at a time instead of all together.",
        why: "It keeps sound going and needs only one key at a time, which suits this keyboard too.",
        lesson: taught(&CHORDS_OF_C),
        example: &[60, 64, 67],
    },
    Term {
        word: "root",
        aliases: &["roots"],
        plain: "The note a chord is built on and named after: C in a C chord.",
        why: "Like a plant's root, the chord grows up from it in 3rds.",
        lesson: taught(&CHORDS_OF_C),
        example: &[60],
    },
    Term {
        word: "root position",
        aliases: &[],
        plain: "A chord with its root as the lowest note, like C E G.",
        why: "It's the shape chords are first built in, so it's the reference for the others.",
        lesson: taught(&INVERSIONS),
        example: &[60, 64, 67],
    },
    Term {
        word: "inversion",
        aliases: &["inversions"],
        plain: "A chord with a note other than the root at the bottom, like E G C.",
        why: "It keeps the chord's name and sound but lets hands and voices move less between chords.",
        lesson: taught(&INVERSIONS),
        example: &[64, 67, 72],
    },
    Term {
        word: "voice leading",
        aliases: &[],
        plain: "How each line of notes moves from one chord to the next. Good voice leading moves by small steps.",
        why: "It comes from choir writing, where each singer carries one line and leaps are hard to sing.",
        lesson: taught(&INVERSIONS),
        example: &[],
    },
    Term {
        word: "accompaniment",
        aliases: &[],
        plain: "The backing played under a melody, usually chords or chord patterns.",
        why: "It supports the melody without competing with it, which is why it often sits lower.",
        lesson: taught(&PATTERNS),
        example: &[],
    },
    Term {
        word: "Alberti bass",
        aliases: &[],
        plain: "A broken-chord pattern: low, high, middle, high, repeated. C G E G for a C chord.",
        why: "Named after Domenico Alberti, an Italian composer of the early 1700s who used it constantly.",
        lesson: taught(&PATTERNS),
        example: &[60, 67, 64, 67],
    },
];

#[cfg(test)]
fn index_of(word: &str) -> Option<usize> {
    TERMS.iter().position(|t| t.word.eq_ignore_ascii_case(word))
}

/// Every spelling (ASCII-lowercased) with its term index, longest first, so
/// at any one position the longest word wins ("major scale" over "scale").
/// Built once: `find` runs on lesson text every frame.
fn spellings() -> &'static [(String, usize)] {
    static SP: std::sync::OnceLock<Vec<(String, usize)>> = std::sync::OnceLock::new();
    SP.get_or_init(|| {
        let mut v: Vec<(String, usize)> = TERMS
            .iter()
            .enumerate()
            .flat_map(|(i, t)| {
                std::iter::once(t.word).chain(t.aliases.iter().copied()).map(move |w| (w.to_ascii_lowercase(), i))
            })
            .collect();
        v.sort_by_key(|(w, _)| std::cmp::Reverse(w.len()));
        v
    })
}

fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '#'
}

/// Glossary words in `text`: (byte start, byte end, term index), in order,
/// not overlapping. Matching ignores case and needs word boundaries.
pub fn find(text: &str) -> Vec<(usize, usize, usize)> {
    // ASCII lowercasing keeps every byte offset, so matches index `text` too
    let lower = text.to_ascii_lowercase();
    let sp = spellings();
    let mut out = Vec::new();
    let mut i = 0;
    while i < lower.len() {
        if !lower.is_char_boundary(i) {
            i += 1;
            continue;
        }
        let before_ok = lower[..i].chars().next_back().is_none_or(|c| !is_word_char(c));
        let mut hit = None;
        if before_ok {
            for (w, t) in sp {
                if lower[i..].starts_with(w.as_str()) {
                    let end = i + w.len();
                    let after_ok = w == "#" || lower[end..].chars().next().is_none_or(|c| !is_word_char(c));
                    if after_ok {
                        hit = Some((i, end, *t));
                        break;
                    }
                }
            }
        }
        match hit {
            Some(h) => {
                out.push(h);
                i = h.1;
            }
            None => i += lower[i..].chars().next().map_or(1, |c| c.len_utf8()),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keymap::interval_name;
    use crate::lessons::LESSONS;

    #[test]
    fn finds_longest_words_on_boundaries() {
        let f = find("A major scale climbs. C major uses white keys, notes and a half step.");
        let words: Vec<&str> = f.iter().map(|(_, _, t)| TERMS[*t].word).collect();
        assert_eq!(words, ["major scale", "C major", "white key", "note", "half step"]);
        // no match inside other words
        assert!(find("keynotes stepping").is_empty());
        // C# names a note, not the sharp sign
        assert!(find("C#4").is_empty());
    }

    #[test]
    fn every_term_is_plain_and_has_a_why() {
        for t in TERMS {
            assert!(!t.plain.is_empty() && !t.why.is_empty(), "{}", t.word);
            assert!(!t.plain.contains("(s)") && !t.why.contains("(s)"), "{}", t.word);
            assert_eq!(index_of(t.word).map(|i| TERMS[i].word), Some(t.word), "duplicate {}", t.word);
        }
    }

    #[test]
    fn taught_in_names_a_real_lesson() {
        for t in TERMS {
            if let Some(l) = t.lesson {
                assert!(LESSONS.iter().any(|d| d.title == l), "{} names unknown lesson {l}", t.word);
            }
        }
    }

    #[test]
    fn lesson_words_are_taught_in_or_before_that_lesson() {
        for (n, def) in LESSONS.iter().enumerate() {
            let earlier: Vec<&str> = LESSONS[..=n].iter().map(|d| d.title).collect();
            for line in def.intro.iter().chain(std::iter::once(&def.why)) {
                for (_, _, t) in find(line) {
                    let term = &TERMS[t];
                    if let Some(l) = term.lesson {
                        assert!(earlier.contains(&l), "'{}' in {} is taught later, in {l}", term.word, def.title);
                    }
                }
            }
        }
    }

    #[test]
    fn hint_interval_names_are_all_defined() {
        for d in 1..=24u8 {
            let name = interval_name(60, 60 + d);
            assert!(!find(&name).is_empty(), "no glossary entry for '{name}'");
        }
    }
}
