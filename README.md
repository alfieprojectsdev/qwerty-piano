# QWERTY Piano (prototype)

Learn piano and music theory with nothing but a computer keyboard and earphones.

## Run (Windows)
Double-click `qwerty-piano.exe`. No installer. Windows SmartScreen may warn because the exe is unsigned: *More info → Run anyway*.

## Keys
Both hands on the home row:
```
   W E   T Y U   O P        <- black keys (R and I are silent: no black key there)
  A S D F G H J K L ; '     <- white keys
  C D E F G A B C D E F     (C4 to F5 by default)
  left hand A-F, right hand G-'
```
Left / Right arrow: shift octave. Enter: restart the lesson. F1: show or hide the lesson notes. F2: check the sound delay. Tab: open or close the glossary (Up/Down move through it). Hold Shift: peek at the aids hidden at this level. Hold Space: sustain pedal. Ctrl + / Ctrl - / Ctrl 0: make everything bigger, smaller or default (remembered). Mapping uses physical key positions, so it works on non-US layouts too.

The screen splits its height between the staff, the keyboard picture and the piano so all three fit. If the window is too short, the piano picture is dropped first; if even the keyboard picture can't fit, the piano is shown alone when it fits. A one-line hint says what is hidden.

## Keyboard notes
- An **external keyboard is recommended**. Laptop keyboards often can't register more than 3 or 4 keys at once, so chords may drop notes.
- **Key remappers (AutoHotkey, etc.) can swallow notes.** The app reads raw key presses, so a script that turns a key combination into another key will eat those notes. Example: a script that maps K+J to `I` will block the B4+C5 pair. Pause the script while you play, or limit it to the built-in keyboard. `I` itself plays nothing in this layout, so you don't need to restore it for the app.

## Modes
- **Free play**: shows each note you play and the interval from the previous one.
- **Lesson: C major scale**: play the blue key; wrong notes flash orange with a cross and a hint, progress bar, accuracy and time at the end.

## Scaffolding levels
| Level | Shows |
|---|---|
| 1 Guided | QWERTY picture with note names and the target lit, piano picture with labels, note names + key letters under the staff, step hints; a wrong note says what it was and which way to go |
| 2 Assisted | QWERTY picture with note names and the target lit, note names under the staff, step hints; a wrong note says what it was |
| 3 Reading | staff + QWERTY picture with key letters only (no names, no target); a wrong note says "Not that one." |
| 4 Notation only | staff only; a wrong note shows on the staff only |

The QWERTY picture outlasts the piano picture because the computer keyboard is the instrument here. The staff grows as the pictures go away.

Each lesson remembers its level. Finishing a run at >= 90% accuracy drops one layer of aids; under 70% brings one back (thresholds are a first guess). A lesson not played for 7 days or more starts one level lower, once per break, and says so. The dropdown overrides the level for the current run; such a run is recorded but doesn't change the earned level. Enter restarts a lesson.

## Results screen
After a run: a one-line verdict ("13 of 15 right first time."), what changes next time, the run drawn on the staff with each miss in orange and the note actually played crossed beside it, then Repeat (Enter) and Done for today (Esc, back to free play). Escape does nothing during a run. A "This week" box shows minutes practised (gaps over 10 s count as 10 s) and sessions over the last 7 days against the plan's ~2 hours a week, and the 3 notes most often missed on the first press (`src/stats.rs`, read from `attempts.jsonl`).

Accuracy now counts only the first press of each note, for both the verdict and the level rule (UX doc): three misses on one note cost that one note, not three.

## Peek and sustain
Holding Shift shows the layer of aids most recently hidden (at Reading, the note names and the lit target come back). A step where Shift was held is logged with `peeked: true`, and a run with any peek can't raise the level (it can still lower it), so peeking never hides a gap in reading. Holding Space is the sustain pedal: released keys keep ringing until Space goes up.

On Windows, pressing Shift 5 times opens the Sticky Keys prompt and holding right Shift for 8 seconds opens Filter Keys, which would steal the window mid-run. While the app runs, those two shortcuts are turned off and put back on exit (`src/winkeys.rs`, the method Microsoft documents for games). Someone who uses Sticky Keys or Filter Keys keeps them as they were, and the change isn't saved to the profile.

## Glossary
`src/glossary.rs` holds every music word the app shows: a plain definition, why the convention exists, the lesson that teaches it, and notes to light on a small QWERTY picture. Glossary words in lesson notes and hints are found automatically (longest match, whole words) and underlined the first time they appear in a block: pointing at one shows its meaning, clicking opens the glossary on it. Tests check that every word in a lesson's text is taught in that lesson or earlier, and that every interval name a hint can produce has an entry.

## Fonts
Clefs and sharps use a renamed subset of the Bravura music font (SIL Open Font License); see `assets/fonts/`.

## Practice data
Stored in `%APPDATA%\QwertyPiano` (Windows):
- `attempts.jsonl`: one line per key press in a lesson (time, lesson, level, step, target, played, correct, ms since previous press, sound device, its checked delay). Raw material for analytics and spaced repetition.
- `progress.json`: per-lesson level, runs, best/last accuracy, last practice time.
- `settings.json`: display zoom, and the checked delay per sound device.

## Stack
Rust + [egui/eframe](https://github.com/emilk/egui) (UI) + [cpal](https://github.com/RustAudio/cpal) (audio, WASAPI on Windows). Synth is additive (8 inharmonic partials, per-partial decay) rendered directly in the audio callback; requests a 256-frame buffer (~5 ms @ 48 kHz) and falls back to the device default. The status bar shows the buffer size actually in use.

### Sound devices and delay
The app follows Windows' default output device. When it changes (earphones plugged in, Bluetooth connects or drops), the old stream is dropped and a new one opened on the new device; a band above the lesson says where the sound went. The app opens the device itself (not Windows' follow-the-default handle, which failed to reopen during a switch), so a once-a-second check of the default device notices the switch; a device that goes away also reports through the stream's error callback. If Windows refuses the new device for a moment, the app retries quietly and only says sound stopped after 2 failed tries in a row, or at once when no output device is left.

F2 (or the status bar button) runs the delay check: 12 clicks a second apart, tap along, the first 4 don't count. The median gap between each click being written and the tap nearest it is saved per device name. It measures the whole loop (device, earphones, keyboard, the player's own timing), which is what a timing score has to allow for. Taps are matched to the nearest click, so delays up to 0.5 s can be measured. A tap is timed when its frame runs (egui events carry no timestamp), which adds about half a frame (~8 ms at 60 Hz) and some jitter; the median keeps the jitter out. Nothing scores timing yet; the value is shown and logged with each attempt.

## Icon
Sources are SVGs in `assets/icon/` (`icon.svg` for 40 px and up, pixel-snapped `icon-16/20/24/32.svg` for small sizes). Run `scripts/make-icons.sh` after editing them (or `app.rc`) to regenerate `icon.ico`, `icon-256.png` (window icon) and the precompiled Windows resources `app.res` (MSVC) / `app-gnu.o` (MinGW). `build.rs` links those into the exe, so building on Windows needs no resource compiler.

## Build
```
cargo test
cargo build --release                                   # native
cargo build --release --target x86_64-pc-windows-gnu    # Windows from Linux (needs mingw-w64)
```
