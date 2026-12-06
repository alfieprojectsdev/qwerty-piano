# QWERTY Piano (prototype)

Learn piano and music theory with nothing but a computer keyboard and earphones.

## Run (Windows)
Double-click `qwerty-piano.exe`. No installer. Windows SmartScreen may warn because the exe is unsigned: *More info → Run anyway*.

## Keys
```
  S D   G H J   L ;          2 3   5 6 7   9 0   =      <- black keys
 Z X C V B N M , . /        Q W E R T Y U I O P [ ]    <- white keys
 C D E F G A B C D E        C D E F G A B C D E F G
 (base octave, C4 default)  (one octave up)
```
Left / Right arrow: shift octave. Mapping uses physical key positions, so it works on non-US layouts too.

## Modes
- **Free play**: shows each note you play and the interval from the previous one.
- **Lesson: C major scale**: play the green key; wrong notes flash red with a hint, progress bar, accuracy and time at the end.

## Scaffolding levels
| Level | Shows |
|---|---|
| 1 Guided | QWERTY keyboard picture, piano with key labels, green target key, note names + key letters under the staff, step hints |
| 2 Assisted | piano with labels and target, note names under the staff |
| 3 Reading | staff + unlabelled piano; wrong-note feedback no longer names the answer |
| 4 Notation only | staff only |

Each lesson remembers its level. Finishing a run at >= 90% accuracy drops one layer of aids; under 70% brings one back (thresholds are a first guess). The dropdown overrides it for the current run. Enter restarts a lesson.

## Practice data
Stored in `%APPDATA%\QwertyPiano` (Windows):
- `attempts.jsonl`: one line per key press in a lesson (time, lesson, level, step, target, played, correct, ms since previous press). Raw material for analytics and spaced repetition.
- `progress.json`: per-lesson level, runs, best/last accuracy, last practice time.

## Stack
Rust + [egui/eframe](https://github.com/emilk/egui) (UI) + [cpal](https://github.com/RustAudio/cpal) (audio, WASAPI on Windows). Synth is additive (8 inharmonic partials, per-partial decay) rendered directly in the audio callback; requests a 256-frame buffer (~5 ms @ 48 kHz) and falls back to the device default. The status bar shows the buffer size actually in use.

## Build
```
cargo test
cargo build --release                                   # native
cargo build --release --target x86_64-pc-windows-gnu    # Windows from Linux (needs mingw-w64)
```
