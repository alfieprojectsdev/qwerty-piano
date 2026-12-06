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

## Stack
Rust + [egui/eframe](https://github.com/emilk/egui) (UI) + [cpal](https://github.com/RustAudio/cpal) (audio, WASAPI on Windows). Synth is additive (8 inharmonic partials, per-partial decay) rendered directly in the audio callback; requests a 256-frame buffer (~5 ms @ 48 kHz) and falls back to the device default. The status bar shows the buffer size actually in use.

## Build
```
cargo test
cargo build --release                                   # native
cargo build --release --target x86_64-pc-windows-gnu    # Windows from Linux (needs mingw-w64)
```
