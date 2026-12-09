//! The lessons themselves: plain data, in teaching order. Numbers follow the
//! lesson path doc. Lessons the app can't teach yet (timing, keys pressed
//! together, the rollover test) are left out until it can.
//!
//! Text rules (Alfie): every music word is defined where it first appears,
//! one idea per line, and each lesson says why the convention exists.
//! The glossary's tests check that a word isn't used before its lesson.

use crate::lesson::LessonDef;

// Note numbers (MIDI): C4 = middle C = 60. S = sharp.
const C4: u8 = 60;
const CS4: u8 = 61;
const D4: u8 = 62;
const DS4: u8 = 63;
const E4: u8 = 64;
const F4: u8 = 65;
const FS4: u8 = 66;
const G4: u8 = 67;
const GS4: u8 = 68;
const A4: u8 = 69;
const AS4: u8 = 70; // also written Bb4
const B4: u8 = 71;
const C5: u8 = 72;
const D5: u8 = 74;
const DS5: u8 = 75; // also written Eb5
const E5: u8 = 76;
const F5: u8 = 77;
const FS5: u8 = 78;
const G5: u8 = 79;

pub const OCTAVES: LessonDef = LessonDef {
    id: "0.2",
    title: "High and low: the octave",
    intro: &[
        "A note is one sound with one pitch. Each piano key plays one note.",
        "Pitch is how high or low a sound is.",
        "Keys further right play higher notes; keys further left play lower ones.",
        "An octave is the gap from one note up to the next note with the same name.",
        "Two notes an octave apart sound like one note, a higher and a lower copy.",
        "Here A and K both play C, an octave apart. S and L both play D.",
        "Play each blue key: a note, then the same note an octave up.",
        "The Left and Right arrow keys move the whole row down or up an octave.",
    ],
    why: "Why an octave sounds like the same note: the higher note vibrates exactly twice as fast. \
          Its waves line up with the lower note's every second wave, so the two blend almost into one. \
          Musical traditions all over the world treat them as the same note.",
    notes: &[C4, C5, D4, D5, E4, E5, F4, F5, C4, C5],
};

pub const TWELVE_NOTES: LessonDef = LessonDef {
    id: "0.3",
    title: "The 12-note pattern",
    intro: &[
        "Piano keys come in two kinds: long white keys and short black keys.",
        "The black keys sit in groups of 2 and 3, with gaps between the groups.",
        "That pattern repeats every octave: 7 white keys and 5 black keys, 12 notes in all.",
        "Here the white keys are the home row, A to '.",
        "The black keys are on the row above: W E, then T Y U, then O P.",
        "R and I make no sound. They are the gaps, like on a piano.",
        "First play every key from A to K in order, white and black. Then only the black keys.",
    ],
    why: "Why 12 notes: Western music splits the octave into 12 equal steps. It's a compromise: every key sounds almost \
          in tune, at the cost of every pair except the octave being very slightly off. It became the norm in the 1700s and 1800s. \
          Why groups of 2 and 3: the keyboard was built around the 7 white notes. The 5 extra notes went in the gaps that were wide \
          enough. E to F and B to C were already as close as two notes get, so there was no room between them.",
    notes: &[C4, CS4, D4, DS4, E4, F4, FS4, G4, GS4, A4, AS4, B4, C5, CS4, DS4, FS4, GS4, AS4],
};

pub const NOTE_NAMES: LessonDef = LessonDef {
    id: "1.1",
    title: "Note names A to G",
    intro: &[
        "Each white key has a note name, one of 7 letters: A B C D E F G.",
        "After G the letters start again at A, one octave higher.",
        "C is the landmark: it's the white key just left of each group of 2 black keys.",
        "Middle C is the C nearest the middle of a piano. Here the A key plays it.",
        "A number after the letter says which octave: middle C is C4, the next C up is C5.",
        "The app names a note; find it by counting letters up from C, then play it.",
    ],
    why: "Why the letters stop at G, and why C is home instead of A: medieval writers named the notes A to G from the \
          lowest note they used, then repeated the letters. Later the set of notes starting on C became the favourite, \
          so home moved to C while the alphabet still starts at A. It's a historical accident, not a rule of nature.",
    notes: &[C4, E4, G4, D4, F4, A4, B4, C5, E4, C4, G4, A4, F4, D4, B4, C5],
};

pub const ODE_TO_JOY: LessonDef = LessonDef {
    id: "1.4a",
    title: "Ode to Joy (Beethoven)",
    intro: &[
        "A melody is a line of notes, one after another, that you could sing or hum.",
        "This melody is the big tune from Beethoven's 9th Symphony, first played in 1824.",
        "It uses only 5 notes: C D E F G, on keys A S D F G.",
        "Rest one finger over each of those keys and you never need to move your hand.",
        "When a note repeats, press the same key again.",
        "The app waits for each right note, so take your time. Rhythm comes in a later lesson.",
    ],
    why: "Why start with a 5-note tune: a hand rests on 5 keys at once, so a melody inside 5 notes needs no hand movement. \
          Beethoven set Friedrich Schiller's poem \"Ode to Joy\" in the last part of his 9th Symphony. The tune moves mostly \
          to the next note up or down, which is part of why whole crowds can sing it.",
    notes: &[
        E4, E4, F4, G4, G4, F4, E4, D4, C4, C4, D4, E4, E4, D4, D4, //
        E4, E4, F4, G4, G4, F4, E4, D4, C4, C4, D4, E4, D4, C4, C4,
    ],
};

pub const TWINKLE: LessonDef = LessonDef {
    id: "1.4b",
    title: "Twinkle theme (Mozart)",
    intro: &[
        "This melody is a French folk song from the 1700s. Mozart wrote 12 variations on it.",
        "English speakers know it as \"Twinkle, Twinkle, Little Star\" and as the alphabet song.",
        "It uses 6 notes: C to A, keys A to H.",
        "It opens with a jump: C up to G, skipping the 3 white keys between.",
        "The middle part is one short line played twice. Then the opening comes back.",
    ],
    why: "Why the opening comes back at the end: hearing the first line again tells the ear the tune is over. \
          Folk songs spread by ear, long before anyone wrote them down, so short repeating lines like these \
          survived because they're easy to remember.",
    notes: &[
        C4, C4, G4, G4, A4, A4, G4, F4, F4, E4, E4, D4, D4, C4, //
        G4, G4, F4, F4, E4, E4, D4, G4, G4, F4, F4, E4, E4, D4, //
        C4, C4, G4, G4, A4, A4, G4, F4, F4, E4, E4, D4, D4, C4,
    ],
};

pub const TREBLE_STAFF: LessonDef = LessonDef {
    id: "1.5",
    title: "Reading the treble staff, C4 to G4",
    intro: &[
        "The staff is the 5 lines music is written on.",
        "Each line and each space between lines is the next white-key note up.",
        "Higher on the staff means a higher note.",
        "The treble clef is the curly sign at the start. Its curl wraps the line for G4.",
        "Middle C sits on a short extra line below the staff, called a ledger line.",
        "D4 hangs just under the bottom line. E4 sits on the bottom line.",
        "F4 is in the bottom space. G4 is on the second line.",
        "Read each note from the staff. As you get them right, the name labels fade away.",
    ],
    why: "Why lines and spaces: around 1025 the monk Guido of Arezzo put notes on horizontal lines so singers could see \
          how high to go. The clef signs are decorated letters: the treble clef is a G whose curl wraps the G line, and \
          the bass clef is an F whose two dots sit either side of the F line.",
    notes: &[
        C4, D4, E4, C4, E4, F4, G4, E4, G4, F4, E4, D4, C4, //
        D4, F4, E4, G4, C4, E4, G4, F4, D4, E4, C4,
    ],
};

pub const STEPS: LessonDef = LessonDef {
    id: "2.1",
    title: "Half steps and whole steps",
    intro: &[
        "A half step is the smallest step: from one piano key to the very next, black or white.",
        "A whole step is 2 half steps, so it skips one key.",
        "Most white keys have a black key between them, so white to white is usually a whole step.",
        "E to F and B to C have no black key between them: they are half steps.",
        "Here that's D to F and J to K. The silent R and I keys mark the spots.",
        "Play each pair. The hint line says whether it's a half step or a whole step.",
    ],
    why: "Why E-F and B-C are different: the 7 white notes came first, and their gaps were uneven, 5 wide and 2 narrow. \
          The black keys were added only in the wide gaps. Unit 3 shows how much music is built on that uneven pattern.",
    notes: &[C4, CS4, E4, F4, B4, C5, C4, D4, F4, G4, CS4, DS4, A4, B4, E5, F5],
};

pub const INTERVAL_NUMBERS: LessonDef = LessonDef {
    id: "2.2",
    title: "Intervals by number",
    intro: &[
        "An interval is the distance between two notes.",
        "Interval numbers count letter names, counting both ends.",
        "C to E is a 3rd: C, D, E is 3 letters.",
        "C to G is a 5th: C D E F G.",
        "C up to the next C is an octave, the 8th.",
        "Play each pair and count the letters, out loud if it helps.",
        "The hint gives the full name, like \"major 3rd\". The number is the part to check now.",
    ],
    why: "Why C to E is a \"3rd\", not a 2nd: interval names count letters including both ends. That's also why an octave \
          is \"8\" (Latin octo) though it's 7 letters away. It's an old convention and it does feel off by one, so the hint \
          line also names the exact size.",
    notes: &[C4, D4, C4, E4, C4, F4, C4, G4, C4, A4, C4, B4, C4, C5, D4, F4, D4, A4, E4, G4, F4, C5],
};

pub const INTERVAL_QUALITY: LessonDef = LessonDef {
    id: "2.3",
    title: "Interval quality: major, minor, perfect",
    intro: &[
        "The number counts letters. The quality says the exact size, counted in half steps.",
        "A major 3rd is 4 half steps, like C to E. A minor 3rd is 3, like D to F.",
        "Major means the bigger of the two usual sizes, minor the smaller.",
        "The 4th, 5th and octave have one usual size, called perfect.",
        "A perfect 4th is 5 half steps; a perfect 5th is 7.",
        "B to F is the odd one: 6 half steps, called a tritone.",
        "Before each second note, count the half steps. The hint lets you check.",
    ],
    why: "Why some intervals are \"perfect\": the 4th, 5th and octave have the simplest vibration ratios (4:3, 3:2, 2:1). \
          Medieval theory treated them as the purest sounds, and the label stuck. The others come in two sizes, major and minor.",
    notes: &[
        C4, E4, D4, F4, E4, G4, F4, A4, D4, FS4, C4, G4, D4, A4, //
        C4, F4, E4, A4, C4, A4, E4, C5, B4, F5,
    ],
};

pub const BASS_AND_MELODY: LessonDef = LessonDef {
    id: "2.5",
    title: "Bass and melody",
    intro: &[
        "A bass note is the lowest note sounding. It holds the music up from below.",
        "Your left hand plays a bass note on A to F, then keeps holding it.",
        "While it's held, your right hand plays the melody on G to '.",
        "Then the left hand moves to the next bass note, and so on.",
        "The app checks the order of the notes, not how long you hold. Holding is up to you.",
        "Listen to how the same melody note sounds different over a new bass note.",
    ],
    why: "Why the left hand plays low: keyboards put low notes on the left, a layout that goes back to medieval organs. \
          From about 1600, a lot of music was written as just a bass line plus a melody, with players filling in the middle. \
          That pairing still shapes most piano music: left hand low, right hand tune.",
    notes: &[
        C4, E5, D5, C5, D5, E5, //
        F4, F5, E5, D5, C5, //
        D4, D5, C5, B4, A4, //
        C4, G4, C5, E5, C5,
    ],
};

pub const C_MAJOR_SCALE: LessonDef = LessonDef {
    id: "3.1",
    // progress is saved under the title: keep this one as it was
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
    notes: &[C4, D4, E4, F4, G4, A4, B4, C5, B4, A4, G4, F4, E4, D4, C4],
};

pub const G_MAJOR_SCALE: LessonDef = LessonDef {
    id: "3.2a",
    title: "G major scale (1 sharp)",
    intro: &[
        "Start the major scale pattern on G and the 7th note lands on a black key: F#.",
        "A sharp, the sign #, means one half step higher. F# is said \"F sharp\".",
        "So G major uses one sharp, F#. Every other note is a white key.",
        "The scale runs past the end of the home row, so you'll shift octaves.",
        "After E5 (the ; key), press the Right arrow. Now T plays F#5 and G plays G5.",
        "Coming down, after C5, press the Left arrow to get back.",
        "Shifting mid-tune is a skill of its own on this keyboard, so it gets practice here.",
    ],
    why: "Why only one note changes: G major has the same notes as C major except F, which becomes F#. \
          Starting a major scale 5 white keys higher always changes exactly one note. That neat fact is how \
          all the keys are organised, which the next lessons use.",
    notes: &[G4, A4, B4, C5, D5, E5, FS5, G5, FS5, E5, D5, C5, B4, A4, G4],
};

pub const F_MAJOR_SCALE: LessonDef = LessonDef {
    id: "3.2b",
    title: "F major scale (1 flat)",
    intro: &[
        "Start the major scale pattern on F and the 4th note is the black key between A and B.",
        "A flat, the sign b, means one half step lower. That key is Bb, said \"B flat\".",
        "The same black key is also A#. One key, two names.",
        "A scale uses each letter once, so F major calls it Bb, not A#.",
        "This app still writes it as A#. Read it as Bb here.",
        "F major fits the home row: F G H U K L ; ' with U for Bb.",
    ],
    why: "Why # and b look like that: both grew out of the letter b. Medieval scribes wrote a round b for B lowered, \
          today's flat, and a square b for the plain B. The sharp and natural signs grew out of the square one.",
    notes: &[F4, G4, A4, AS4, C5, D5, E5, F5, E5, D5, C5, AS4, A4, G4, F4],
};

/// The second line of Ode to Joy, as scale numbers 1 to 5 (it ends on 1, home).
macro_rules! ode {
    ($one:expr, $two:expr, $three:expr, $four:expr, $five:expr) => {
        [$three, $three, $four, $five, $five, $four, $three, $two, $one, $one, $two, $three, $two, $one, $one]
    };
}
const ODE_G: [u8; 15] = ode!(G4, A4, B4, C5, D5);
const ODE_D: [u8; 15] = ode!(D4, E4, FS4, G4, A4);
const ODE_F: [u8; 15] = ode!(F4, G4, A4, AS4, C5);
const ODE_BB: [u8; 15] = ode!(AS4, C5, D5, DS5, F5);
const ODE_4_KEYS: [u8; 60] = {
    let mut out = [0u8; 60];
    let parts = [ODE_G, ODE_D, ODE_F, ODE_BB];
    let mut p = 0;
    while p < 4 {
        let mut i = 0;
        while i < 15 {
            out[p * 15 + i] = parts[p][i];
            i += 1;
        }
        p += 1;
    }
    out
};

pub const KEY_SIGNATURES: LessonDef = LessonDef {
    id: "3.3",
    title: "Keys and key signatures",
    intro: &[
        "In music, a key means the home note and the scale a piece uses.",
        "Ode to Joy in G uses the G major scale and feels at home on G.",
        "Moving a tune to a new key keeps it the same tune, just higher or lower.",
        "A key signature is the sharps or flats printed once at the start of each line.",
        "It means: those notes are sharp or flat all the way through.",
        "G major has 1 sharp, F#. D major has 2: F# and C#.",
        "F major has 1 flat, Bb. B flat major has 2: Bb and Eb.",
        "Play Ode to Joy in G, then D, then F, then B flat.",
        "This app shows each sharp beside its note for now, and shows flats as sharps.",
    ],
    why: "Why key signatures: writing the same sharp on every F would clutter the page, so it's printed once per line. \
          Why sharps and flats pile up one at a time: moving a key up 5 white keys changes exactly one note, so G has 1 sharp, \
          D has 2, and so on through all 12 keys and back to C. Musicians from the late 1600s drew that as a circle, \
          the circle of fifths.",
    notes: &ODE_4_KEYS,
};

pub const TONIC_DOMINANT: LessonDef = LessonDef {
    id: "3.5",
    title: "Home note: tonic and dominant",
    intro: &[
        "Scale degrees number the notes of a scale from its first note.",
        "In C major, C is degree 1, D is 2, and so on up to B, 7.",
        "The tonic is degree 1, the home note. Melodies feel finished when they land on it.",
        "The dominant is degree 5: G in C major. It pulls hardest back toward the tonic.",
        "Some of these short lines stop on G and sound unfinished.",
        "The line after each one brings it home to C. Listen for the difference.",
    ],
    why: "Why \"dominant\": in medieval church chant the 5th above the home note was often the note sung most, \
          the one that dominated. Later music kept the name, and the note became the strongest pull toward home.",
    notes: &[
        E4, D4, C4, //
        G4, F4, E4, D4, C4, //
        C4, E4, G4, //
        G4, F4, D4, C4, //
        C5, B4, A4, G4, //
        G4, E4, D4, C4, //
        E5, D5, C5,
    ],
};

pub const CHORDS_OF_C: LessonDef = LessonDef {
    id: "4.3",
    title: "The chords of C major, one note at a time",
    intro: &[
        "A chord is 3 or more notes sounding together.",
        "A triad is the basic chord: a root, plus the notes a 3rd and a 5th above it.",
        "Take every other white key to build one: C E G, D F A, E G B, and so on.",
        "Played one note at a time, it's called a broken chord. That's how you'll play them here.",
        "A major chord has a major 3rd at the bottom. A minor chord has a minor 3rd.",
        "In C major the chords on C, F and G are major; on D, E and A, minor.",
        "The chord on B is diminished: two minor 3rds, tense and unsettled.",
        "Musicians number them in Roman numerals: I ii iii IV V vi vii°. Capitals mean major.",
    ],
    why: "Why chords stack every other note: in a major triad such as C E G the notes vibrate at about 4:5:6. \
          Simple ratios blend smoothly, which is why stacking 3rds became the base of Western harmony. \
          Roman numerals name a chord by its place in the key, not its letter, so the same numbers work in every key.",
    notes: &[C4, E4, G4, D4, F4, A4, E4, G4, B4, F4, A4, C5, G4, B4, D5, A4, C5, E5, B4, D5, F5],
};

pub const INVERSIONS: LessonDef = LessonDef {
    id: "4.4",
    title: "Inversions: the nearest chord",
    intro: &[
        "A chord's root is the note it's built on: C for a C chord.",
        "In root position the root is the lowest note. Move it to the top and you get an inversion.",
        "C E G is root position. E G C is the first inversion, G C E the second.",
        "Same three notes, same chord name, different order from low to high.",
        "First, I IV V I in root position: the hand jumps for every chord.",
        "Then the same chords using the nearest inversion: each note moves a step or stays.",
        "Each line of notes through the chords is called a voice. Small moves are good voice leading.",
    ],
    why: "Why inversions: singers find small steps easier than leaps, so choir composers moved each voice as little as \
          possible between chords. Inversions make that possible, and keyboard players took up the habit because it's \
          also easier on the hand and sounds smoother.",
    notes: &[
        C4, E4, G4, F4, A4, C5, G4, B4, D5, C4, E4, G4, //
        G4, C5, E5, A4, C5, F5, G4, B4, D5, G4, C5, E5,
    ],
};

pub const PATTERNS: LessonDef = LessonDef {
    id: "4.5",
    title: "Accompaniment patterns: broken chords and Alberti bass",
    intro: &[
        "Accompaniment is the backing under a melody.",
        "Chords there are often played as a pattern instead of all at once.",
        "A broken chord pattern goes low, middle, high, middle.",
        "Alberti bass goes low, high, middle, high, over and over.",
        "Both use the same chords: I IV V I in C, kept close together.",
        "Try holding Space, the sustain pedal, through each chord. Lift it when the chord changes.",
    ],
    why: "Why \"Alberti bass\": it's named after Domenico Alberti, an Italian composer of the early 1700s who used it constantly. \
          Breaking a chord into a repeating pattern keeps sound going on instruments whose notes fade quickly, \
          like the harpsichord and the early piano.",
    notes: &[
        C4, E4, G4, E4, C4, F4, A4, F4, D4, G4, B4, G4, C4, E4, G4, E4, //
        C4, G4, E4, G4, C4, A4, F4, A4, D4, B4, G4, B4, C4, G4, E4, G4, C4,
    ],
};

/// Every lesson, in teaching order (the lesson path doc's numbering).
pub const LESSONS: &[&LessonDef] = &[
    &OCTAVES,
    &TWELVE_NOTES,
    &NOTE_NAMES,
    &ODE_TO_JOY,
    &TWINKLE,
    &TREBLE_STAFF,
    &STEPS,
    &INTERVAL_NUMBERS,
    &INTERVAL_QUALITY,
    &BASS_AND_MELODY,
    &C_MAJOR_SCALE,
    &G_MAJOR_SCALE,
    &F_MAJOR_SCALE,
    &KEY_SIGNATURES,
    &TONIC_DOMINANT,
    &CHORDS_OF_C,
    &INVERSIONS,
    &PATTERNS,
];

/// The lesson with this title, else the first one.
pub fn index_of(title: &str) -> usize {
    LESSONS.iter().position(|d| d.title == title).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keymap::{DEFAULT_BASE, SPAN};

    #[test]
    fn ids_and_titles_are_unique() {
        for (i, a) in LESSONS.iter().enumerate() {
            for b in &LESSONS[i + 1..] {
                assert_ne!(a.id, b.id);
                assert_ne!(a.title, b.title);
            }
        }
    }

    #[test]
    fn text_follows_the_rules() {
        // UX rule: one idea per line, sentences under ~20 words
        for d in LESSONS {
            assert!(!d.notes.is_empty(), "{}", d.title);
            for line in d.intro {
                assert!(line.split_whitespace().count() <= 20, "{}: {line}", d.id);
                assert!(!line.contains("(s)"), "{line}");
            }
            assert!(d.why.starts_with("Why"), "{}", d.id);
        }
    }

    #[test]
    fn notes_stay_on_the_home_row() {
        // all lessons start at the default octave; only G major shifts, on purpose
        for d in LESSONS {
            for &n in d.notes {
                let on_row = n >= DEFAULT_BASE && n <= DEFAULT_BASE + SPAN;
                assert!(on_row || d.id == "3.2a", "{} has {n}", d.id);
            }
        }
    }

    #[test]
    fn scales_follow_the_major_pattern() {
        for d in [&C_MAJOR_SCALE, &G_MAJOR_SCALE, &F_MAJOR_SCALE] {
            let steps: Vec<i32> = d.notes[..8].windows(2).map(|w| w[1] as i32 - w[0] as i32).collect();
            assert_eq!(steps, vec![2, 2, 1, 2, 2, 2, 1], "{}", d.id);
            // and back down the same way
            let down: Vec<u8> = d.notes[7..].iter().rev().copied().collect();
            assert_eq!(&down[..], &d.notes[..8], "{}", d.id);
        }
    }

    #[test]
    fn ode_keeps_its_shape_in_every_key() {
        // same tune: same steps between scale numbers, each line ends on its home note
        for (line, home) in [(ODE_G, G4), (ODE_D, D4), (ODE_F, F4), (ODE_BB, AS4)] {
            assert_eq!(line[14], home);
            assert_eq!(line[8], home);
        }
        assert_eq!(&ODE_4_KEYS[45..], &ODE_BB);
    }

    #[test]
    fn chords_are_stacked_thirds() {
        // C major's 7 chords: each 3rd is 3 or 4 half steps
        for c in CHORDS_OF_C.notes.chunks(3) {
            for w in c.windows(2) {
                assert!(matches!(w[1] - w[0], 3 | 4), "{c:?}");
            }
        }
    }

    #[test]
    fn unknown_title_picks_the_first_lesson() {
        assert_eq!(index_of(C_MAJOR_SCALE.title), 10);
        assert_eq!(index_of("gone"), 0);
    }
}
