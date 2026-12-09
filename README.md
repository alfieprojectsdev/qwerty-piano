# QWERTY Piano (prototype)

Learn piano and music theory with nothing but a computer keyboard and earphones.

## Run (Windows)
Build it (see [Build](#build)) and run `target\release\qwerty-piano.exe`, or double-click a prebuilt `qwerty-piano.exe`. No installer. Windows SmartScreen may warn because the exe is unsigned: *More info → Run anyway*.

## Keys
Both hands on the home row:
```
   W E   T Y U   O P        <- black keys (R and I are silent: no black key there)
  A S D F G H J K L ; '     <- white keys
  C D E F G A B C D E F     (C4 to F5 by default)
  left hand A-F, right hand G-'
```
Mapping uses physical key positions, so it works on non-US layouts too.

| Key | Does |
|---|---|
| Left / Right arrow | Shift down or up an octave |
| Enter | Restart the lesson (instant, also mid-run); Repeat on the Results screen |
| Esc | Leave the Results screen (back to free play). Does nothing during a run |
| F1 | Show or hide the lesson notes (in a lesson, at levels 1 and 2) |
| F2 | Check the sound delay of the current device |
| Tab | Open or close the glossary; Up / Down move through it while it's open |
| Hold Shift | Peek: show the aids hidden at this level |
| Hold Space | Sustain pedal |
| Ctrl + / Ctrl - / Ctrl 0 | Make everything bigger, smaller or default (remembered) |

In the delay check, every key is a tap; Esc stops it, and once the result shows, Enter closes it and F2 runs it again.

## Keyboard notes
- An **external keyboard is recommended**. Laptop keyboards often can't register more than 3 or 4 keys at once, so chords may drop notes.
- **Key remappers (AutoHotkey, etc.) can swallow notes.** The app reads raw key presses, so a script that turns a key combination into another key will eat those notes. Example: a script that maps K+J to `I` will block the B4+C5 pair. Pause the script while you play, or limit it to the built-in keyboard. `I` itself plays nothing in this layout, so you don't need to restore it for the app.

## Modes
- **Free play**: shows each note you play on the staff and, at levels 1 and 2, the interval from the previous one.
- **Lesson**: pick any lesson from the dropdown next to it (none is locked; the app reopens on the last one picked). Play the blue key. A wrong note flashes orange with a cross, with words that depend on the level (below). The lesson notes open by themselves until the lesson has been finished once. A finished run goes to the Results screen. The Results screen also offers the next lesson in order.

The screen splits its height between the staff, the keyboard picture and the piano so all of them fit. If the window is too short, the piano picture is dropped first; if even the keyboard picture can't fit, the piano is shown alone when it fits. A one-line hint says what is hidden.

## Scaffolding levels
| Level | Shows |
|---|---|
| 1 Guided | QWERTY picture with note names and the target lit, piano picture with labels, note names + key letters under the staff, step hints; a wrong note says what it was and which way to go |
| 2 Assisted | QWERTY picture with note names and the target lit, note names under the staff, step hints; a wrong note says what it was |
| 3 Reading | staff + QWERTY picture with key letters only (no names, no target); a wrong note says "Not that one." |
| 4 Notation only | staff only; a wrong note shows on the staff only |

The QWERTY picture outlasts the piano picture because the computer keyboard is the instrument here. The staff grows as the pictures go away.

Each lesson remembers its level (`src/aids.rs`, `src/progress.rs`):
- Finishing a run with 90% or more of the notes right first time drops one layer of aids; under 70% brings one back (thresholds are a first guess).
- A run where you peeked (Shift) can't raise the level, but can still lower it.
- A lesson not played for 7 days or more starts one level lower, once per break, and says so.
- The Aids dropdown overrides the level for the current run; such a run is recorded but doesn't change the earned level, and the lesson panel says so.
- A level change after a run is announced in words on the Results screen; the break drop is explained in the lesson panel.

## Results screen
After a run: a one-line verdict ("13 of 15 right first time."), what changes next time, the run drawn on the staff with each miss in orange and the note actually played crossed beside it, then Repeat (Enter) and Done for today (Esc, back to free play). A "This week" box shows minutes practised (gaps over 10 s count as 10 s) and sessions over the last 7 days against the plan's ~2 hours a week, and the 3 notes most often missed on the first press (`src/stats.rs`, read from `attempts.jsonl`).

Accuracy counts only the first press of each note, for both the verdict and the level rule (UX doc): three misses on one note cost that one note, not three.

## Peek and sustain
Holding Shift shows the layer of aids most recently hidden (at Reading, the note names and the lit target come back). A step where Shift was held is logged with `peeked: true`, and a run with any peek can't raise the level, so peeking never hides a gap in reading. Holding Space is the sustain pedal: released keys keep ringing until Space goes up. Losing focus, restarting or switching mode lifts it.

On Windows, pressing Shift 5 times opens the Sticky Keys prompt and holding right Shift for 8 seconds opens Filter Keys, which would steal the window mid-run. While the app runs, those two shortcuts are turned off and put back on exit (`src/winkeys.rs`, the method Microsoft documents for games). Someone who uses Sticky Keys or Filter Keys keeps them as they were, and the change isn't saved to the profile.

## Glossary
`src/glossary.rs` holds every music word the app shows: a plain definition, why the convention exists, the lesson that teaches it, and notes to light on a small QWERTY picture. Glossary words in lesson notes and hints are found automatically (longest match, whole words) and underlined the first time they appear in a block: pointing at one shows its meaning, clicking opens the glossary on it. In a lesson the panel lists that lesson's words first. Tests check that every word in a lesson's text is taught in that lesson or earlier, and that every interval name a hint can produce has an entry.

## Sound devices and delay
The status bar shows the sound device, its buffer and its checked delay, with a Check delay button.

The app follows Windows' default output device. When it changes (earphones plugged in, Bluetooth connects or drops), the old stream is dropped and a new one opened on the new device; a band above the lesson says where the sound went and whether that device's delay was checked before. The app opens the device itself (not Windows' follow-the-default handle, which failed to reopen during a switch), so a once-a-second check of the default device notices the switch; a device that goes away also reports through the stream's error callback. If Windows refuses the new device for a moment, the app retries quietly and only says sound stopped after 2 failed tries in a row, or at once when no output device is left.

F2 (or the status bar button) runs the delay check: 12 clicks a second apart, tap along, the first 4 don't count. The median gap between each click being written and the tap nearest it is saved per device name. It measures the whole loop (device, earphones, keyboard, the player's own timing), which is what a timing score has to allow for. Taps are matched to the nearest click, so delays up to 0.5 s can be measured. A tap is timed when its frame runs (egui events carry no timestamp), which adds about half a frame (~8 ms at 60 Hz) and some jitter; the median keeps the jitter out. Nothing scores timing yet; the value is shown and logged with each attempt.

## Practice data
Stored in `%APPDATA%\QwertyPiano` (Windows; `$XDG_DATA_HOME/qwerty-piano` or `~/.local/share/qwerty-piano` elsewhere):
- `attempts.jsonl`: one line per key press in a lesson (time, session, lesson, level, step, target, played, correct, ms since previous press, sound device, its checked delay, whether Shift was held). Raw material for analytics and spaced repetition.
- `progress.json`: per-lesson level, runs, best/last accuracy, last practice time, and when the level last dropped for a break.
- `settings.json`: display zoom, the checked delay per sound device, and the lesson picked last.

Files written before a field existed still load; missing fields get defaults.

## Code layout
| File | What it holds |
|---|---|
| `src/main.rs` | The app: input, modes, layout planning, lesson panel, Results screen, glossary panel, delay-check window |
| `src/audio.rs` | Synth (additive, rendered in the audio callback), sustain pedal, metronome clicks, opening and following the sound device |
| `src/delay.rs` | Delay check: matching taps to clicks, the result and what it means |
| `src/aids.rs` | What each scaffolding level shows, and how a change is announced |
| `src/progress.rs` | Practice data files, level rules, the 7-day decay |
| `src/stats.rs` | This week's minutes, sessions and most-missed notes |
| `src/lesson.rs` | Lesson format and scoring |
| `src/lessons.rs` | The lessons, as data, numbered as in the lesson path doc. Lessons that need timing or keys pressed together aren't there yet |
| `src/glossary.rs` | Glossary entries and finding them in text |
| `src/keymap.rs` | QWERTY to piano mapping, note and interval names |
| `src/notation.rs` | The staff: layout and drawing |
| `src/qwerty_view.rs`, `src/piano_view.rs`, `src/keys.rs` | The keyboard pictures |
| `src/theme.rs` | Colours, fonts, check and cross marks |
| `src/winkeys.rs` | Windows: Sticky Keys / Filter Keys shortcut guard |
| `assets/fonts/` | Music font (Bravura subset) and its licence |
| `assets/icon/`, `scripts/make-icons.sh`, `build.rs` | App icon and Windows resources |

## Stack
Rust + [egui/eframe](https://github.com/emilk/egui) 0.38 (UI) + [cpal](https://github.com/RustAudio/cpal) 0.18 (audio, WASAPI on Windows) + `windows-sys` (Sticky Keys guard). The synth uses 8 inharmonic partials with per-partial decay; it requests a 256-frame buffer (~5 ms at 48 kHz) and falls back to the device default. The status bar shows the buffer size actually in use.

## Fonts
Clefs and sharps use a renamed subset of the Bravura music font (SIL Open Font License); see `assets/fonts/`.

## Icon
Sources are SVGs in `assets/icon/` (`icon.svg` for 40 px and up, pixel-snapped `icon-16/20/24/32.svg` for small sizes). Run `scripts/make-icons.sh` after editing them (or `app.rc`) to regenerate `icon.ico`, `icon-256.png` (window icon) and the precompiled Windows resources `app.res` (MSVC) / `app-gnu.o` (MinGW). `build.rs` links those into the exe, so building on Windows needs no resource compiler. It warns if the version in `app.rc` drifts from `Cargo.toml`.

## Build
```
cargo test
cargo build --release                                   # native; on Windows: target\release\qwerty-piano.exe
cargo build --release --target x86_64-pc-windows-gnu    # Windows from Linux (needs mingw-w64)
```
To update a local clone: `git pull`, then `cargo build --release`.
