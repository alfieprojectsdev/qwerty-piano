#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod aids;
mod audio;
mod delay;
mod glossary;
mod keymap;
mod keys;
mod lesson;
mod lessons;
mod notation;
mod piano_view;
mod progress;
mod qwerty_view;
mod stats;
mod theme;
mod winkeys;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::{Duration, Instant};

use eframe::egui::{self, Color32, Key, Sense, Vec2};

use aids::{aids, WrongSays, LEVEL_NAMES};
use audio::{Change, NoteEvent, Output};
use keymap::{labels_for, note_name, offset_for, DEFAULT_BASE, MAX_BASE, MIN_BASE, SPAN};
use keys::KeyLook;
use lesson::{Lesson, Outcome};
use lessons::LESSONS;
use notation::{State, StaffNote};
use progress::{now_ms, Attempt, Store};
use theme::Mark;

/// How long the check / cross stays on a key after a press.
const FLASH: Duration = Duration::from_millis(500);
/// How long a wrong note stays on the staff next to the current one.
const WRONG_GHOST: Duration = Duration::from_millis(1200);

#[derive(PartialEq)]
enum Mode {
    FreePlay,
    Lesson,
}

/// A message about the sound device, shown above the lesson until dismissed.
struct Notice {
    text: String,
    error: bool,
    /// offer the delay check (the device hasn't been checked)
    offer_check: bool,
}

/// The Results screen after a finished run.
struct Results {
    verdict: String,
    level: String,
    secs: u32,
    week: stats::Week,
}

#[derive(Default)]
struct Feedback {
    mark: Option<Mark>,
    text: String,
    /// (played, expected) for a wrong note: its words follow the level shown now
    wrong: Option<(u8, u8)>,
}

/// What a wrong note says at a level that says something in words.
fn wrong_text(says: WrongSays, note: u8, expected: u8) -> String {
    let n = (expected as i32 - note as i32).unsigned_abs();
    let dir = if expected > note { "right" } else { "left" };
    match says {
        WrongSays::NameAndDirection => format!(
            "That was {}. The target is {} to the {dir}.",
            note_name(note),
            plural(n, "piano key", "piano keys"),
        ),
        WrongSays::Name => format!("That was {}.", note_name(note)),
        WrongSays::NotThatOne => "Not that one.".to_string(),
        WrongSays::Nothing => String::new(),
    }
}

struct App {
    out: Output,
    /// the delay check (F2), while it's open
    check: Option<delay::Check>,
    notice: Option<Notice>,
    base: u8,
    /// physical keys currently held -> the note they started (so octave shifts
    /// while holding don't leave stuck notes)
    held: HashMap<Key, u8>,
    mode: Mode,
    /// index into `LESSONS` of the lesson picked last
    lesson_idx: usize,
    lesson: Lesson,
    feedback: Feedback,
    flashes: Vec<(u8, Mark, Instant)>,
    last_notes: Vec<u8>,
    /// free-play history for the staff
    history: Vec<u8>,
    /// scaffolding level 1..=4 (see `Aids`)
    free_level: u8,
    /// level used for the current lesson run (fixed for the whole run)
    run_level: u8,
    last_press: Option<Instant>,
    last_wrong: Option<(u8, Instant)>,
    /// the lesson's "About" card; F1 toggles it
    show_intro: bool,
    /// the glossary side panel (Tab), and the word it shows
    show_glossary: bool,
    glossary_sel: usize,
    /// a note about this run's level (back from a break, or picked by hand)
    level_note: Option<String>,
    /// the level was changed by hand at some point in this run
    picked_by_hand: bool,
    /// Space is down: the sustain pedal
    sustain: bool,
    /// Shift was held (peek) at some point during the current step
    peeked_step: bool,
    /// steps in this run that needed a peek
    peek_steps: u32,
    /// shown after a finished run, until Repeat or Done
    results: Option<Results>,
    store: Store,
}

/// Heights for the three pictures, given the space left under the lesson panel.
#[derive(Debug, PartialEq)]
struct Plan {
    staff: f32,
    qwerty_unit: Option<f32>,
    piano: Option<f32>,
}

const GAP: f32 = 8.0;
const STAFF_MAX_TREBLE: f32 = 200.0;
const STAFF_MAX_GRAND: f32 = 290.0;
const PIANO_MAX: f32 = 260.0;

/// Share the height between staff, QWERTY picture and piano so all of them
/// fit. When there isn't room for everything the piano goes first, then the
/// QWERTY picture shrinks; the staff (the thing being learned) never drops.
fn plan_layout(avail: f32, width: f32, qwerty: bool, piano: bool, bass: bool, captions: bool, range: Option<(u8, u8)>) -> Plan {
    let staff_min = notation::Layout::fit(0.0, bass, captions, range).height();
    // fewer pictures, bigger staff: the notes grow as the aids go away
    let grow = match (qwerty, piano) {
        (true, true) => 1.0,
        (false, false) => 1.8,
        _ => 1.3,
    };
    let staff_max = grow * if bass { STAFF_MAX_GRAND } else { STAFF_MAX_TREBLE };
    let q_min = qwerty_view::height_for(qwerty_view::MIN_UNIT);
    let (ws, wq) = match (qwerty, piano) {
        (true, true) => (0.38, 0.32),
        (true, false) => (0.55, 0.45),
        (false, true) => (0.5, 0.0),
        (false, false) => (1.0, 0.0),
    };
    let staff = (avail * ws).clamp(staff_min, staff_max);
    let mut rest = avail - staff - GAP;
    let mut qwerty_unit = None;
    let mut piano_h = None;
    if qwerty {
        let want = (avail * wq).max(q_min);
        // leave the piano its minimum if both can fit
        let room_for_both = rest - want - GAP >= piano_view::MIN_HEIGHT;
        let q_h = if piano && !room_for_both {
            (rest - GAP - piano_view::MIN_HEIGHT).max(q_min)
        } else {
            want.min(rest)
        };
        if q_h >= q_min && rest >= q_min {
            let unit = qwerty_view::unit_for(width, q_h);
            qwerty_unit = Some(unit);
            rest -= qwerty_view::height_for(unit) + GAP;
        }
    }
    if piano && rest >= piano_view::MIN_HEIGHT {
        piano_h = Some(rest.min(PIANO_MAX));
    }
    Plan { staff, qwerty_unit, piano: piano_h }
}

/// Glossary entries sorted A to Z (ignoring case).
fn glossary_order() -> Vec<usize> {
    let mut v: Vec<usize> = (0..glossary::TERMS.len()).collect();
    v.sort_by_key(|&i| glossary::TERMS[i].word.to_lowercase());
    v
}

/// Text with its glossary words underlined: hovering shows the definition,
/// a click returns the word so the glossary can open on it. A word is
/// underlined only the first time it appears in the block `seen` tracks.
fn term_text(
    ui: &mut egui::Ui,
    text: &str,
    seen: &mut HashSet<usize>,
    style: impl Fn(egui::RichText) -> egui::RichText,
) -> Option<usize> {
    let mut clicked = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        let mut last = 0;
        for (s, e, t) in glossary::find(text) {
            if !seen.insert(t) {
                continue;
            }
            if s > last {
                ui.label(style(egui::RichText::new(&text[last..s])));
            }
            let r = ui
                .add(egui::Label::new(style(egui::RichText::new(&text[s..e]).underline())).sense(Sense::click()))
                .on_hover_text(glossary::TERMS[t].plain);
            if r.clicked() {
                clicked = Some(t);
            }
            last = e;
        }
        if last < text.len() {
            ui.label(style(egui::RichText::new(&text[last..])));
        }
    });
    clicked
}

/// Show a glossary word's definition when pointing at `r`.
fn term_hover(r: &egui::Response, word: &str) {
    if let Some(t) = glossary::TERMS.iter().find(|t| t.word == word) {
        r.clone().on_hover_text(t.plain);
    }
}

fn plural(n: u32, one: &str, many: &str) -> String {
    if n == 1 { format!("1 {one}") } else { format!("{n} {many}") }
}

impl App {
    fn new(ctx: &egui::Context) -> Self {
        theme::install(ctx);
        let store = Store::open(progress::data_dir());
        // same range as egui's own Ctrl +/- zoom, so a saved size is restored as-is
        ctx.set_zoom_factor(store.settings.zoom.clamp(0.2, 5.0));
        // before the picker existed, the C major scale was the only lesson: reopen it
        // for anyone who already practised it rather than jumping back to the start
        let lesson_idx = match store.settings.last_lesson.as_deref() {
            Some(t) => lessons::index_of(t),
            None if store.progress.lessons.contains_key(lessons::C_MAJOR_SCALE.title) => {
                lessons::index_of(lessons::C_MAJOR_SCALE.title)
            }
            None => 0,
        };
        let waker = {
            let ctx = ctx.clone();
            Arc::new(move || ctx.request_repaint()) as audio::Waker
        };
        App {
            out: Output::open(waker),
            check: None,
            notice: None,
            base: DEFAULT_BASE,
            held: HashMap::new(),
            mode: Mode::FreePlay,
            lesson_idx,
            lesson: Lesson::new(LESSONS[lesson_idx]),
            feedback: Feedback::default(),
            flashes: Vec::new(),
            last_notes: Vec::new(),
            history: Vec::new(),
            free_level: 1,
            run_level: 1,
            last_press: None,
            last_wrong: None,
            show_intro: false,
            level_note: None,
            picked_by_hand: false,
            sustain: false,
            peeked_step: false,
            peek_steps: 0,
            results: None,
            show_glossary: false,
            glossary_sel: 0,
            store,
        }
    }

    fn send(&self, ev: NoteEvent) {
        if let Ok(a) = &self.out.audio {
            a.send(ev);
        }
    }

    fn device(&self) -> Option<&str> {
        self.out.audio.as_ref().ok().map(|a| a.info.device.as_str())
    }

    /// The checked delay of the device in use, if it was checked.
    fn delay_ms(&self) -> Option<f32> {
        self.device().and_then(|d| self.store.settings.delay_ms.get(d).copied())
    }

    /// The stream was reopened: say where the sound goes now.
    fn device_changed(&mut self, change: Change) {
        // the new stream has no voices; forget keys held on the old one
        self.release_all();
        if let Change::Restarted = change {
            // same device, but the new stream never got the clicks: a running
            // check would wait for them forever
            if self.check.as_ref().is_some_and(|c| c.result.is_none()) {
                self.close_check();
                self.notice = Some(Notice {
                    text: "The sound restarted, so the delay check stopped. Press F2 to run it again.".into(),
                    error: false,
                    offer_check: false,
                });
            }
            return;
        }
        if self.check.take().is_some() {
            self.send(NoteEvent::StopClicks);
        }
        self.notice = Some(match change {
            Change::Moved { from, to } => {
                let saved = self.store.settings.delay_ms.get(&to).copied();
                let head = if from.is_some() { format!("Sound moved to {to}.") } else { format!("Sound is back, on {to}.") };
                let tail = match saved {
                    Some(ms) => format!(" Its delay was checked before: about {} ms.", delay::shown(ms)),
                    None => " Its delay hasn't been checked yet.".to_string(),
                };
                Notice { text: head + &tail, error: false, offer_check: saved.is_none() }
            }
            Change::Lost(e) => Notice {
                text: format!(
                    "Sound stopped ({e}). Plug in earphones or speakers, or reconnect Bluetooth: \
                     the app switches to them by itself."
                ),
                error: true,
                offer_check: false,
            },
            Change::Restarted => unreachable!("handled above"),
        });
    }

    /// Start (or restart) the delay check on the device in use.
    fn start_check(&mut self) {
        let Some(dev) = self.device().map(str::to_string) else {
            self.notice = Some(Notice {
                text: "The delay check needs sound. Plug in earphones or speakers first.".into(),
                error: true,
                offer_check: false,
            });
            return;
        };
        self.release_all();
        // the time spent in the check is not thinking time before the next lesson note
        self.last_press = None;
        if let Ok(a) = &self.out.audio {
            // drop click times left over from an earlier check
            while a.beats.try_recv().is_ok() {}
        }
        self.send(NoteEvent::Clicks { count: delay::CLICKS, every: delay::EVERY });
        self.check = Some(delay::Check::new(dev));
    }

    fn close_check(&mut self) {
        if self.check.take().is_some() {
            self.send(NoteEvent::StopClicks);
        }
    }

    /// Keys while the delay check is open: any key is a tap, Esc stops,
    /// and after the result Enter closes and F2 goes again.
    fn check_input(&mut self, events: &[egui::Event]) {
        let now = Instant::now();
        for ev in events {
            let egui::Event::Key { key, physical_key, pressed: true, repeat: false, modifiers } = ev else {
                continue;
            };
            if modifiers.ctrl || modifiers.alt || modifiers.command {
                continue;
            }
            let k = physical_key.unwrap_or(*key);
            let finished = self.check.as_ref().is_some_and(|c| c.result.is_some());
            match k {
                Key::Escape => self.close_check(),
                Key::Enter if finished => self.close_check(),
                Key::F2 if finished => self.start_check(),
                _ if !finished => {
                    if let Some(c) = self.check.as_mut() {
                        c.taps.push(now);
                    }
                }
                _ => {}
            }
        }
    }

    /// Collect click times; when the clicks are over, work out the delay and save it.
    fn update_check(&mut self) {
        let Some(c) = self.check.as_mut() else { return };
        if c.result.is_some() {
            return;
        }
        if let Ok(a) = &self.out.audio {
            c.beats.extend(a.beats.try_iter());
        }
        if c.stalled(Instant::now()) {
            c.result = Some(Err("The clicks stopped coming from the sound device. Try again (F2).".into()));
            return;
        }
        if c.clicks_done(Instant::now()) {
            let r = delay::measure(&c.beats, &c.taps);
            if let Ok(ms) = r {
                self.store.settings.delay_ms.insert(c.device.clone(), ms);
                self.store.save_settings();
                if self.notice.as_ref().is_some_and(|n| n.offer_check) {
                    self.notice = None;
                }
            }
            c.result = Some(r);
        }
    }

    fn check_window(&mut self, ctx: &egui::Context) {
        let Some(c) = &self.check else { return };
        let finished = c.result.is_some();
        let now = Instant::now();
        let mut close = false;
        let mut again = false;
        let resp = egui::Modal::new(egui::Id::unique("delay-check")).show(ctx, |ui| {
            ui.set_max_width(560.0);
            ui.heading("Check the sound delay");
            ui.label(format!("Sound device: {}", c.device));
            ui.add_space(6.0);
            match &c.result {
                None => {
                    ui.label(
                        "Delay (also called latency) is the time between a key press and hearing the note. \
                         Wired earphones add almost none. Bluetooth earphones often add 0.15 to 0.3 seconds, \
                         because the sound is packed into small radio bursts and has to wait for each one.",
                    );
                    ui.add_space(6.0);
                    ui.label(format!(
                        "You'll hear {} clicks, one a second. Press Space (or any key) on each click, \
                         in time with it, like clapping along to a song. The first {} are for finding \
                         the beat and don't count.",
                        delay::CLICKS,
                        delay::WARMUP
                    ));
                    ui.add_space(6.0);
                    let heard = c.beats.iter().filter(|b| **b <= now).count();
                    ui.strong(if heard == 0 {
                        "Listen...".to_string()
                    } else if heard <= delay::WARMUP {
                        format!("Click {heard} of {}: finding the beat", delay::CLICKS)
                    } else {
                        format!("Click {heard} of {}: counting", delay::CLICKS)
                    });
                    ui.add(egui::ProgressBar::new(heard as f32 / delay::CLICKS as f32));
                    ui.weak("Esc stops.");
                }
                Some(Ok(ms)) => {
                    ui.strong(format!("Delay: about {} ms.", delay::shown(*ms)));
                    ui.label(delay::verdict(*ms));
                    ui.weak(
                        "This counts everything between the app and your tap: the earphones, the keyboard, \
                         and your own timing. It's saved for this device, and used when the app scores timing.",
                    );
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        close = ui.button("Done (Enter)").clicked();
                        again = ui.button("Check again (F2)").clicked();
                    });
                }
                Some(Err(e)) => {
                    ui.colored_label(theme::WRONG, e);
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        again = ui.button("Try again (F2)").clicked();
                        close = ui.button("Close (Enter)").clicked();
                    });
                }
            }
        });
        // while the clicks play, a stray mouse click on the backdrop must not
        // throw the check away (Esc still stops it, through `check_input`)
        if close || (finished && resp.should_close()) {
            self.close_check();
        } else if again {
            self.start_check();
        }
    }

    fn note_on(&mut self, key: Key, note: u8) {
        self.held.insert(key, note);
        self.send(NoteEvent::On(note));
        self.last_notes.push(note);
        if self.last_notes.len() > 2 {
            self.last_notes.remove(0);
        }
        self.history.push(note);
        if self.history.len() > 64 {
            self.history.remove(0);
        }
        if self.mode != Mode::Lesson {
            return;
        }
        let now = Instant::now();
        let step = self.lesson.step;
        let target = self.lesson.target();
        let dt_ms = self.last_press.map(|t| now.duration_since(t).as_millis() as u64);
        self.last_press = Some(now);
        if let Some(t) = target {
            let a = Attempt {
                ts_ms: now_ms(),
                session: self.store.session,
                lesson: self.lesson.def.title.to_string(),
                level: self.run_level,
                step,
                target: t,
                played: note,
                correct: t == note,
                dt_ms,
                output: self.device().map(str::to_string),
                delay_ms: self.delay_ms(),
                peeked: self.peeked_step,
            };
            self.store.log(&a);
        }
        let outcome = self.lesson.play(note);
        if matches!(outcome, Outcome::Correct | Outcome::Finished) && std::mem::take(&mut self.peeked_step) {
            self.peek_steps += 1;
        }
        match outcome {
            Outcome::Correct => {
                self.last_wrong = None;
                self.flashes.push((note, Mark::Check, now));
                self.feedback = Feedback { mark: Some(Mark::Check), text: format!("Right: {}.", note_name(note)), wrong: None };
            }
            Outcome::Finished => {
                self.flashes.push((note, Mark::Check, now));
                self.last_wrong = None;
                let secs = self.lesson.elapsed().map(|d| d.as_secs_f32()).unwrap_or(0.0);
                let acc = self.lesson.accuracy();
                let earned = self.store.progress.level(self.lesson.def.title);
                let by_hand = self.picked_by_hand || self.run_level != earned;
                let peeks = self.peek_steps;
                let (old, new) = self.store.progress.finish_run(self.lesson.def.title, acc, !by_hand, peeks == 0);
                self.store.save_progress();
                let lvl = if by_hand {
                    format!("Picked by hand, so the level stays at {}.", LEVEL_NAMES[new as usize - 1])
                } else if new != old {
                    aids::change_text(old, new)
                } else if peeks > 0 && acc >= progress::LEVEL_UP_AT && (new as usize) < LEVEL_NAMES.len() {
                    format!(
                        "You peeked on {}, so the level stays. A run without Shift drops an aid.",
                        plural(peeks, "note", "notes")
                    )
                } else if new as usize == LEVEL_NAMES.len() {
                    format!("You are on the last level: {}.", LEVEL_NAMES[new as usize - 1])
                } else {
                    format!("Get {:.0}% right first time to drop an aid.", progress::LEVEL_UP_AT)
                };
                let total = self.lesson.def.notes.len() as u32;
                self.results = Some(Results {
                    verdict: format!("{} of {total} right first time.", self.lesson.first_try()),
                    level: lvl,
                    secs: secs.round() as u32,
                    week: stats::load_week(self.store.dir(), now_ms()),
                });
                self.feedback = Feedback::default();
            }
            Outcome::Wrong { expected } => {
                self.last_wrong = Some((note, now));
                self.flashes.push((note, Mark::Cross, now));
                let text = wrong_text(aids(self.run_level).wrong, note, expected);
                self.feedback = Feedback { mark: Some(Mark::Cross), text, wrong: Some((note, expected)) };
            }
            Outcome::Ignored => {}
        }
    }

    fn release_all(&mut self) {
        if !self.held.is_empty() || self.sustain {
            self.held.clear();
            self.sustain = false;
            // also lifts the sustain pedal
            self.send(NoteEvent::AllOff);
        }
    }

    fn handle_input(&mut self, ctx: &egui::Context) {
        let (events, focused) = ctx.input(|i| (i.events.clone(), i.focused));
        if !focused {
            // window lost focus: we won't see key-ups, so don't leave notes hanging
            self.release_all();
            return;
        }
        if self.check.is_some() {
            self.check_input(&events);
            return;
        }
        for (i, ev) in events.iter().cloned().enumerate() {
            if let egui::Event::Key { key, physical_key, pressed, repeat, modifiers } = ev {
                // Ctrl/Alt combos belong to the app (Ctrl +/- is zoom). Key-ups still
                // go through, or a note held while pressing Ctrl would stick.
                if pressed && (modifiers.ctrl || modifiers.alt || modifiers.command) {
                    continue;
                }
                let k = physical_key.unwrap_or(key);
                match (k, pressed) {
                    (Key::ArrowLeft, true) => self.shift_octave(-1),
                    (Key::ArrowRight, true) => self.shift_octave(1),
                    (Key::Enter, true) if !repeat && self.mode == Mode::Lesson => self.start_lesson(),
                    // Escape acts only on the Results screen, never during a run
                    (Key::Escape, true) if !repeat && self.mode == Mode::Lesson && self.results.is_some() => {
                        self.leave_results()
                    }
                    (Key::Space, true) if !repeat => {
                        self.sustain = true;
                        self.send(NoteEvent::Sustain(true));
                    }
                    (Key::Space, false) => {
                        if std::mem::take(&mut self.sustain) {
                            self.send(NoteEvent::Sustain(false));
                        }
                    }
                    (Key::Tab, true) if !repeat => self.show_glossary = !self.show_glossary,
                    (Key::ArrowUp, true) if self.show_glossary => self.move_glossary(-1),
                    (Key::ArrowDown, true) if self.show_glossary => self.move_glossary(1),
                    (Key::F2, true) if !repeat => {
                        self.start_check();
                        if self.check.is_some() {
                            // the rest of this frame's keys are taps, not notes
                            self.check_input(&events[i + 1..]);
                            return;
                        }
                    }
                    (Key::F1, true) if !repeat && self.mode == Mode::Lesson && self.run_level <= 2 => self.show_intro = !self.show_intro,
                    (_, true) if !repeat && !self.held.contains_key(&k) => {
                        if let Some(o) = offset_for(k) {
                            self.note_on(k, self.base + o);
                        }
                    }
                    (_, false) => {
                        if let Some(n) = self.held.remove(&k) {
                            self.send(NoteEvent::Off(n));
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    fn shift_octave(&mut self, dir: i32) {
        let nb = (self.base as i32 + 12 * dir).clamp(MIN_BASE as i32, MAX_BASE as i32) as u8;
        self.base = nb;
    }

    fn start_lesson(&mut self) {
        self.release_all();
        let def = LESSONS[self.lesson_idx];
        // the same lesson again; picking another one counts as a fresh start
        let restarting = self.mode == Mode::Lesson && self.lesson.def.title == def.title;
        self.mode = Mode::Lesson;
        self.lesson = Lesson::new(def);
        let title = def.title;
        if self.store.settings.last_lesson.as_deref() != Some(title) {
            self.store.settings.last_lesson = Some(title.to_string());
            self.store.save_settings();
        }
        self.picked_by_hand = false;
        self.peeked_step = false;
        self.peek_steps = 0;
        self.results = None;
        // a restart keeps the "welcome back" note: the break's drop happens only once
        if !restarting {
            self.level_note = None;
        }
        if let Some((_, new, days)) = self.store.progress.decay(title, progress::now_ms()) {
            self.store.save_progress();
            self.level_note = Some(format!(
                "Welcome back. It's been {days} days, so one aid is back for now: {}. \
                 Reading fades a little without practice; a good run takes the aid away again.",
                LEVEL_NAMES[new as usize - 1]
            ));
        }
        self.run_level = self.store.progress.level(title);
        // open the About card automatically until the lesson has been finished once;
        // a restart keeps whatever the learner chose with F1
        if !restarting {
            self.show_intro = self.store.progress.lessons.get(self.lesson.def.title).map(|p| p.runs == 0).unwrap_or(true);
        }
        self.base = DEFAULT_BASE;
        self.feedback = Feedback::default();
        self.last_press = None;
        self.last_wrong = None;
    }

    fn flash_for(&self, note: u8, now: Instant) -> Option<(Mark, f32)> {
        self.flashes
            .iter()
            .rev()
            .find(|(n, _, _)| *n == note)
            .map(|(_, m, t)| (*m, 1.0 - now.duration_since(*t).as_secs_f32() / FLASH.as_secs_f32()))
    }

    fn top_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.heading("QWERTY Piano");
            ui.separator();
            if ui.selectable_label(self.mode == Mode::FreePlay, "Free play").clicked() {
                self.leave_results();
            }
            if ui.selectable_label(self.mode == Mode::Lesson, "Lesson").clicked() {
                self.start_lesson();
            }
            // any lesson, in any order: nothing is locked
            let cur = LESSONS[self.lesson_idx];
            let mut picked = None;
            egui::ComboBox::from_id_salt("lesson")
                .selected_text(format!("{} {}", cur.id, cur.title))
                .height(f32::INFINITY)
                .show_ui(ui, |ui| {
                    for (i, d) in LESSONS.iter().enumerate() {
                        let runs = self.store.progress.lessons.get(d.title).map_or(0, |p| p.runs);
                        let done = if runs > 0 { format!("  ({})", plural(runs, "run", "runs")) } else { String::new() };
                        if ui.selectable_label(i == self.lesson_idx, format!("{} {}{done}", d.id, d.title)).clicked() {
                            picked = Some(i);
                        }
                    }
                })
                .response
                .on_hover_text("Pick any lesson. They follow the lesson plan's order, but none is locked.");
            if let Some(i) = picked {
                self.lesson_idx = i;
                self.start_lesson();
            }
            ui.separator();
            ui.label("Aids:");
            let in_lesson = self.mode == Mode::Lesson;
            let lvl = if in_lesson { &mut self.run_level } else { &mut self.free_level };
            let before = *lvl;
            egui::ComboBox::from_id_salt("lvl")
                .selected_text(LEVEL_NAMES[*lvl as usize - 1])
                .show_ui(ui, |ui| {
                    for l in 1..=4u8 {
                        ui.selectable_value(lvl, l, LEVEL_NAMES[l as usize - 1]);
                    }
                })
                .response
                .on_hover_text(
                    "In a lesson this is set by how well you play. Finish a run with 90% right first time to drop one aid. \
                     Below 70% brings one back, and so does a break of 7 days or more. \
                     Picking a level here doesn't change the one you've earned.",
                );
            if in_lesson && *lvl != before {
                self.picked_by_hand = true;
            }
        });
    }

    fn status_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            match &self.out.audio {
                Ok(a) => {
                    let ms = a.info.buffer_ms();
                    let delay = match self.delay_ms() {
                        Some(d) => format!("delay about {} ms", delay::shown(d)),
                        None => "delay not checked".into(),
                    };
                    ui.label(format!(
                        "Sound: {} · buffer {} · {delay}",
                        a.info.device,
                        if ms > 0.0 { format!("{ms:.0} ms") } else { "starting".into() }
                    ))
                    .on_hover_text(format!(
                        "Buffer: the slice of sound the app hands over at a time. Delay: measured by the \
                         delay check (F2) for this device.\n{} Hz. Practice data is saved in {}",
                        a.info.sample_rate,
                        self.store.dir().display()
                    ));
                    if ui.small_button("Check delay (F2)").clicked() {
                        self.start_check();
                    }
                }
                Err(e) => {
                    ui.colored_label(theme::WRONG, format!("No sound: {e}"))
                        .on_hover_text(format!("Practice data is saved in {}", self.store.dir().display()));
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.weak("Ctrl + and Ctrl - change the size");
            });
        });
    }

    fn open_term(&mut self, t: usize) {
        self.glossary_sel = t;
        self.show_glossary = true;
    }

    /// Up/Down in the glossary: step through the words A to Z.
    fn move_glossary(&mut self, dir: i32) {
        let order = glossary_order();
        let at = order.iter().position(|&i| i == self.glossary_sel).unwrap_or(0) as i32;
        let next = (at + dir).clamp(0, order.len() as i32 - 1) as usize;
        self.glossary_sel = order[next];
    }

    fn glossary_panel(&mut self, ui: &mut egui::Ui) {
        let mut pick = None;
        egui::Panel::right("glossary").default_size(380.0).resizable(true).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.heading("Glossary");
                ui.weak("Tab closes. Up and Down move through the words.");
            });
            ui.separator();
            let t = &glossary::TERMS[self.glossary_sel];
            ui.label(egui::RichText::new(t.word).size(22.0).strong());
            ui.label(t.plain);
            ui.add_space(4.0);
            ui.label(egui::RichText::new(t.why).italics());
            ui.add_space(4.0);
            ui.weak(match t.lesson {
                Some(l) => format!("Taught in: {l}"),
                None => "Shown on screen from the start; no lesson of its own yet.".to_string(),
            });
            if !t.example.is_empty() {
                ui.add_space(6.0);
                let lo = t.example.iter().copied().min().unwrap_or(DEFAULT_BASE);
                let hi = t.example.iter().copied().max().unwrap_or(DEFAULT_BASE);
                // the home row starts on a C; pick the C that shows every lit note
                let base = (lo / 12 * 12).clamp(MIN_BASE, MAX_BASE);
                if lo >= base && hi <= base + SPAN {
                    let unit = (ui.available_width() / 14.5).min(32.0);
                    let look = |_: Key, n: Option<u8>| KeyLook {
                        pressed: false,
                        target: n.is_some_and(|n| t.example.contains(&n)),
                        flash: None,
                    };
                    qwerty_view::draw(ui, base, unit, false, &look);
                    let lit: Vec<String> = t
                        .example
                        .iter()
                        .map(|&n| match labels_for(n - base).first() {
                            Some(k) => format!("{} ({k})", note_name(n)),
                            None => note_name(n),
                        })
                        .collect();
                    let octave =
                        if base == DEFAULT_BASE { String::new() } else { format!(" with A on {}", note_name(base)) };
                    ui.weak(format!("Lit{octave}: {}", lit.join(", ")));
                }
            }
            ui.separator();
            let moved = ui.input(|i| i.key_pressed(Key::ArrowUp) || i.key_pressed(Key::ArrowDown));
            egui::ScrollArea::vertical().show(ui, |ui| {
                if self.mode == Mode::Lesson {
                    let def = self.lesson.def;
                    let mut here: Vec<usize> = Vec::new();
                    for line in def.intro.iter().chain(std::iter::once(&def.why)) {
                        for (_, _, i) in glossary::find(line) {
                            if !here.contains(&i) {
                                here.push(i);
                            }
                        }
                    }
                    ui.strong("In this lesson");
                    ui.horizontal_wrapped(|ui| {
                        for i in here {
                            if ui.selectable_label(i == self.glossary_sel, glossary::TERMS[i].word).clicked() {
                                pick = Some(i);
                            }
                        }
                    });
                    ui.add_space(6.0);
                }
                ui.strong("All words, A to Z");
                for i in glossary_order() {
                    let r = ui.selectable_label(i == self.glossary_sel, glossary::TERMS[i].word);
                    if i == self.glossary_sel && moved {
                        r.scroll_to_me(None);
                    }
                    if r.clicked() {
                        pick = Some(i);
                    }
                }
            });
        });
        if let Some(i) = pick {
            self.glossary_sel = i;
        }
    }

    /// After a run: the verdict, the run on the staff with each miss shown,
    /// what to do next, and this week's numbers.
    fn results_view(&mut self, ui: &mut egui::Ui) {
        let Some(r) = &self.results else { return };
        let mut again = false;
        let mut done = false;
        let mut next = false;
        ui.add_space(4.0);
        ui.label(egui::RichText::new(&r.verdict).size(26.0).strong());
        ui.label(egui::RichText::new(&r.level).size(19.0));
        ui.weak(format!(
            "Took {}. Only the first press of each note counts: finding it after a miss is part of learning.",
            plural(r.secs, "second", "seconds")
        ));
        ui.add_space(GAP);

        // the run again: misses in orange, with the note actually played beside it
        let notes = self.lesson.def.notes;
        let misses = &self.lesson.misses;
        let mut all: Vec<u8> = notes.to_vec();
        all.extend(misses.iter().filter_map(|m| m.first().copied()));
        // the staff fits the wrong notes too, so a miss far off the scale is drawn where it lies
        let bass = notation::needs_bass(&all);
        let range = all.iter().copied().min().zip(all.iter().copied().max());
        let lay = notation::Layout::fit(STAFF_MAX_TREBLE, bass, true, range);
        let cols = lay.columns(ui.available_width());
        // the whole run, wrapped onto further staves when the window is too narrow for one
        let steps: Vec<(u8, &Vec<u8>)> = notes.iter().copied().zip(misses).collect();
        for row in steps.chunks(cols) {
            let mut staff = Vec::new();
            for (col, &(n, m)) in row.iter().enumerate() {
                match m.first() {
                    None => staff.push(StaffNote { midi: n, state: State::Played, caption: note_name(n), col }),
                    Some(&w) => {
                        staff.push(StaffNote { midi: n, state: State::Missed, caption: note_name(n), col });
                        staff.push(StaffNote { midi: w, state: State::Wrong, caption: String::new(), col });
                    }
                }
            }
            notation::draw(ui, &staff, &lay, bass);
        }
        if misses.iter().any(|m| !m.is_empty()) {
            ui.weak("Orange name: missed on the first press. The crossed note beside it is what was played.");
        }
        ui.add_space(GAP);

        ui.horizontal(|ui| {
            again = ui.button(egui::RichText::new("Repeat (Enter)").size(18.0)).clicked();
            done = ui.button(egui::RichText::new("Done for today (Esc)").size(18.0)).clicked();
            if let Some(n) = LESSONS.get(self.lesson_idx + 1) {
                next = ui.button(egui::RichText::new(format!("Next: {} {}", n.id, n.title)).size(18.0)).clicked();
            }
        });
        ui.add_space(GAP);

        let w = &r.week;
        ui.group(|ui| {
            ui.strong("This week");
            ui.label(format!(
                "{} of practice over {}. The lesson plan asks for about {} hours a week.",
                plural(w.minutes, "minute", "minutes"),
                plural(w.sessions, "session", "sessions"),
                stats::WEEKLY_PLAN_MIN / 60
            ));
            if w.missed.is_empty() {
                ui.label("No missed notes this week.");
            } else {
                let list: Vec<String> = w
                    .missed
                    .iter()
                    .map(|&(n, times)| {
                        let key = n
                            .checked_sub(DEFAULT_BASE)
                            .filter(|o| *o <= SPAN)
                            .and_then(|o| labels_for(o).first().copied())
                            .map(|k| format!(", key {k}"))
                            .unwrap_or_default();
                        format!("{} ({}{key})", note_name(n), plural(times, "time", "times"))
                    })
                    .collect();
                ui.label(format!("Missed most on the first press: {}.", list.join("; ")));
            }
        });
        if again {
            self.start_lesson();
        } else if next {
            self.lesson_idx += 1;
            self.start_lesson();
        } else if done {
            self.leave_results();
        }
    }

    fn leave_results(&mut self) {
        self.results = None;
        self.release_all();
        self.mode = Mode::FreePlay;
    }

    fn notice_band(&mut self, ui: &mut egui::Ui) {
        let Some(n) = &self.notice else { return };
        let mut dismiss = false;
        let mut check = false;
        ui.group(|ui| {
            ui.horizontal_wrapped(|ui| {
                if n.error {
                    ui.colored_label(theme::WRONG, &n.text);
                } else {
                    ui.strong(&n.text);
                }
                if n.offer_check {
                    check = ui.button("Check its delay (F2)").clicked();
                }
                dismiss = ui.button("OK").clicked();
            });
        });
        ui.add_space(GAP);
        if check {
            self.start_check();
        } else if dismiss {
            self.notice = None;
        }
    }

    fn feedback_line(&self, ui: &mut egui::Ui, level: u8) {
        ui.horizontal(|ui| {
            let Some(m) = self.feedback.mark else {
                ui.label("");
                return;
            };
            if m == Mark::Cross && aids(level).wrong == WrongSays::Nothing {
                // Notation only: the wrong note shows on the staff, nothing here
                ui.label("");
                return;
            }
            let h = ui.text_style_height(&egui::TextStyle::Body);
            let (r, _) = ui.allocate_exact_size(Vec2::splat(h + 4.0), Sense::hover());
            let color = if m == Mark::Check { theme::ACCENT } else { theme::WRONG };
            theme::mark(ui.painter(), r.center(), h, m, color);
            // a wrong note's words follow the level shown now, not the one it was played at
            let text = match self.feedback.wrong {
                Some((note, expected)) if m == Mark::Cross => wrong_text(aids(level).wrong, note, expected),
                _ => self.feedback.text.clone(),
            };
            let right = if ui.visuals().dark_mode { Color32::from_rgb(120, 170, 255) } else { theme::ACCENT };
            ui.label(egui::RichText::new(text).color(if m == Mark::Check { right } else { theme::WRONG }));
        });
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        // Buttons keep keyboard focus after a click, and egui would then treat
        // keys like Space/Enter as clicks. The keyboard belongs to the piano.
        ctx.memory_mut(|m| {
            if let Some(id) = m.focused() {
                m.surrender_focus(id);
            }
        });
        if let Some(change) = self.out.poll() {
            self.device_changed(change);
        }
        // keep polling the sound device while idle
        ctx.request_repaint_after(audio::CHECK_EVERY);
        // Mark a peek before this frame's notes are played: Shift going down in
        // the same frame as a note must still count for that note's step.
        if self.mode == Mode::Lesson
            && self.run_level > 1
            && self.check.is_none()
            && !self.lesson.is_done()
            && ctx.input(|i| i.modifiers.shift && i.focused)
        {
            self.peeked_step = true;
        }
        self.handle_input(&ctx);
        self.update_check();
        if self.check.as_ref().is_some_and(|c| c.result.is_none()) {
            // taps are timed when their frame runs, so keep frames coming
            ctx.request_repaint();
        }
        let zoom = ctx.zoom_factor();
        if (zoom - self.store.settings.zoom).abs() > 0.001 {
            self.store.settings.zoom = zoom;
            self.store.save_settings();
        }
        let now = Instant::now();
        self.flashes.retain(|(_, _, t)| now.duration_since(*t) < FLASH);
        if !self.flashes.is_empty() {
            ctx.request_repaint_after(Duration::from_millis(30));
        }

        let real_level = if self.mode == Mode::Lesson { self.run_level } else { self.free_level };
        // Peek: holding Shift shows the layer of aids most recently hidden
        let peek = real_level > 1 && ctx.input(|i| i.modifiers.shift && i.focused) && self.check.is_none();
        if peek && self.mode == Mode::Lesson && !self.lesson.is_done() {
            self.peeked_step = true;
        }
        let level = if peek { real_level - 1 } else { real_level };
        let aid = aids(level);

        egui::Panel::top("top").show(ui, |ui| self.top_bar(ui));
        egui::Panel::bottom("status").show(ui, |ui| self.status_bar(ui));

        self.check_window(&ctx);
        if self.show_glossary {
            self.glossary_panel(ui);
        }

        egui::CentralPanel::default().show(ui, |ui| {
            self.notice_band(ui);
            if self.mode == Mode::Lesson && self.results.is_some() {
                egui::ScrollArea::vertical().show(ui, |ui| self.results_view(ui));
                return;
            }
            ui.horizontal(|ui| {
                ui.label(format!("A plays {}. Left and Right arrow keys move up or down an octave.", note_name(self.base)));
                if peek {
                    ui.strong(format!("Peeking (Shift): showing {}.", LEVEL_NAMES[level as usize - 1]));
                }
                if self.sustain {
                    let r = ui.strong("Sustain pedal down (Space).");
                    term_hover(&r, "sustain pedal");
                }
            });
            let mut term_click = None;
            if aid.hint {
                let last = match self.last_notes.as_slice() {
                    [a, b] if a == b => format!("Last: {} again.", note_name(*b)),
                    [a, b] => format!(
                        "Last: {}, {} from {}.",
                        note_name(*b),
                        keymap::interval_phrase(*a, *b),
                        note_name(*a)
                    ),
                    [a] => format!("Last: {}.", note_name(*a)),
                    _ => "Try the home row: A S D F G H J K plays C D E F G A B C.".to_string(),
                };
                term_click = term_text(ui, &last, &mut HashSet::new(), |t| t).or(term_click);
            }

            let avail_before_panel = ui.available_height();
            if self.mode == Mode::Lesson {
                let p = self.store.progress.lessons.get(self.lesson.def.title).cloned();
                ui.group(|ui| {
                    ui.horizontal(|ui| {
                        ui.strong(self.lesson.def.title);
                        if let Some(p) = &p {
                            ui.weak(format!(
                                "{} · best {:.0}% · last {:.0}%",
                                plural(p.runs, "run", "runs"),
                                p.best_accuracy,
                                p.last_accuracy
                            ));
                        }
                    });
                    let earned = self.store.progress.level(self.lesson.def.title);
                    if self.picked_by_hand || self.run_level != earned {
                        ui.label(format!(
                            "Practising at {} by hand. Runs still count, but won't change your level ({}).",
                            LEVEL_NAMES[self.run_level as usize - 1],
                            LEVEL_NAMES[earned as usize - 1]
                        ));
                    } else if let Some(n) = &self.level_note {
                        ui.label(n);
                    }
                    if level <= 2 {
                        let label = if self.show_intro { "Hide lesson notes (F1)" } else { "About this lesson (F1)" };
                        if ui.button(label).clicked() {
                            self.show_intro = !self.show_intro;
                        }
                        if self.show_intro {
                            // capped height so the staff and keyboards keep their room
                            let max_h = (avail_before_panel * 0.25).max(80.0);
                            egui::ScrollArea::vertical().max_height(max_h).show(ui, |ui| {
                                let mut seen = HashSet::new();
                                for line in self.lesson.def.intro {
                                    term_click = term_text(ui, line, &mut seen, |t| t).or(term_click);
                                }
                                ui.add_space(4.0);
                                let why = self.lesson.def.why;
                                term_click = term_text(ui, why, &mut seen, |t| t.italics()).or(term_click);
                                ui.weak("Underlined words: point at one for its meaning, click it (or press Tab) for the glossary.");
                            });
                        }
                    }
                    let total = self.lesson.def.notes.len();
                    ui.add(
                        egui::ProgressBar::new(self.lesson.step as f32 / total as f32)
                            .text(format!("{} of {}", self.lesson.step, total)),
                    );
                    if !self.lesson.is_done() && aid.hint {
                        term_click = term_text(ui, &self.lesson.step_hint(), &mut HashSet::new(), |t| t).or(term_click);
                    }
                    if let Some(t) = self.lesson.target() {
                        if t < self.base || t > self.base + SPAN {
                            ui.colored_label(theme::WRONG, "The target is off the keyboard. Use the Left or Right arrow key.");
                        }
                    }
                    ui.horizontal(|ui| {
                        if ui.button("Restart (Enter)").clicked() {
                            self.start_lesson();
                        }
                        self.feedback_line(ui, level);
                    });
                });
            }
            ui.add_space(GAP);

            // The notes the staff can show decide its shape (bass staff, room for
            // ledger notes). A wrong note is left out on purpose: the layout must
            // not jump while playing, so the staff pins an out-of-range wrong note
            // to its edge instead. In free play only recent notes count, so one
            // old low note doesn't keep the bass staff forever.
            let captions = aid.staff_names || aid.staff_keys;
            let staff_notes: Vec<u8> = if self.mode == Mode::Lesson {
                self.lesson.def.notes.to_vec()
            } else {
                // narrowest column the staff can use (Layout::col_w: 60 px with
                // captions, otherwise 8 half-spaces at the 4 px minimum), so every
                // note that ends up drawn is counted here
                let min_col_w = if captions { 60.0 } else { 32.0 };
                let most_cols = ((ui.available_width() / min_col_w).ceil() as usize).max(4);
                self.history[self.history.len().saturating_sub(most_cols)..].to_vec()
            };
            let bass = notation::needs_bass(&staff_notes);
            let range = staff_notes.iter().copied().min().zip(staff_notes.iter().copied().max());
            // egui adds item spacing below the staff and the QWERTY picture on top of GAP
            let spacing = 2.0 * ui.spacing().item_spacing.y;
            let avail = (ui.available_height() - spacing).max(0.0);
            let width = ui.available_width();
            let mut plan = plan_layout(avail, width, aid.qwerty, aid.piano, bass, captions, range);
            let dropped = (aid.qwerty && plan.qwerty_unit.is_none()) || (aid.piano && plan.piano.is_none());
            if dropped {
                // keep room for the one-line hint that explains what's missing
                let hint_h = ui.text_style_height(&egui::TextStyle::Body) + GAP + ui.spacing().item_spacing.y;
                plan = plan_layout((avail - hint_h).max(0.0), width, aid.qwerty, aid.piano, bass, captions, range);
            }
            let lay = notation::Layout::fit(plan.staff, bass, captions, range);
            let cols = lay.columns(ui.available_width());

            let caption = |n: u8, base: u8| -> String {
                let mut c = String::new();
                if aid.staff_names {
                    c.push_str(&note_name(n));
                }
                if aid.staff_keys && n >= base && n <= base + SPAN {
                    if let Some(k) = labels_for(n - base).first() {
                        c.push_str(&format!(" {k}"));
                    }
                }
                c
            };
            let mut staff: Vec<StaffNote> = Vec::new();
            if self.mode == Mode::Lesson {
                // keep the current note about a quarter of the way in
                let notes = self.lesson.def.notes;
                let lead = (cols / 4).max(1);
                let start = self.lesson.step.saturating_sub(lead).min(notes.len().saturating_sub(cols));
                for (col, i) in (start..notes.len()).take(cols).enumerate() {
                    let state = if i < self.lesson.step {
                        State::Done
                    } else if i == self.lesson.step {
                        State::Current
                    } else {
                        State::Upcoming
                    };
                    staff.push(StaffNote { midi: notes[i], state, caption: caption(notes[i], self.base), col });
                    if i == self.lesson.step {
                        if let Some((w, t)) = self.last_wrong {
                            if t.elapsed() < WRONG_GHOST {
                                staff.push(StaffNote { midi: w, state: State::Wrong, caption: String::new(), col });
                                ctx.request_repaint_after(Duration::from_millis(100));
                            }
                        }
                    }
                }
            } else {
                let start = self.history.len().saturating_sub(cols);
                for (col, n) in self.history[start..].iter().enumerate() {
                    staff.push(StaffNote { midi: *n, state: State::Played, caption: caption(*n, self.base), col });
                }
            }
            notation::draw(ui, &staff, &lay, bass);

            let target = if self.mode == Mode::Lesson && aid.target_on_keys { self.lesson.target() } else { None };
            let held_notes: HashSet<u8> = self.held.values().copied().collect();
            if let Some(unit) = plan.qwerty_unit {
                ui.add_space(GAP);
                let look = |k: Key, note: Option<u8>| KeyLook {
                    pressed: self.held.contains_key(&k),
                    target: note.is_some() && note == target,
                    flash: note.and_then(|n| self.flash_for(n, now)),
                };
                qwerty_view::draw(ui, self.base, unit, aid.qwerty_names, &look);
            }
            if let Some(h) = plan.piano {
                ui.add_space(GAP);
                let look = |n: u8| KeyLook {
                    pressed: held_notes.contains(&n),
                    target: target == Some(n),
                    flash: self.flash_for(n, now),
                };
                piano_view::draw(ui, self.base, h, aid.piano_labels, &look);
            }
            let qwerty_dropped = aid.qwerty && plan.qwerty_unit.is_none();
            let piano_dropped = aid.piano && plan.piano.is_none();
            if qwerty_dropped || piano_dropped {
                ui.add_space(GAP);
                let what = match (qwerty_dropped, piano_dropped) {
                    (true, true) => "the keyboard pictures",
                    (true, false) => "the computer keyboard picture",
                    _ => "the piano",
                };
                ui.weak(format!("Make the window taller, or press Ctrl - to shrink everything, to see {what}."));
            }
            if let Some(t) = term_click {
                self.open_term(t);
            }
        });
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("QWERTY Piano")
            .with_inner_size([1100.0, 760.0])
            .with_min_inner_size([800.0, 560.0])
            .with_icon(std::sync::Arc::new(
                eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon/icon-256.png"))
                    .expect("bundled icon is a valid PNG"),
            )),
        ..Default::default()
    };
    // turn off the Sticky Keys / Filter Keys shortcuts (Shift is the peek
    // key) until the window closes
    let _keys = winkeys::Guard::new();
    eframe::run_native("QWERTY Piano", options, Box::new(|cc| Ok(Box::new(App::new(&cc.egui_ctx)))))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_fits_on_a_1080p_laptop_at_125_percent() {
        // ~1536x864 logical, minus title bar, top bar, status bar and the
        // lesson panel with the intro collapsed leaves roughly 520 px.
        let p = plan_layout(520.0, 1500.0, true, true, false, true, None);
        assert!(p.qwerty_unit.is_some(), "{p:?}");
        assert!(p.piano.is_some(), "{p:?}");
        let used = p.staff + qwerty_view::height_for(p.qwerty_unit.unwrap()) + p.piano.unwrap() + 2.0 * GAP;
        assert!(used <= 520.0 + 0.5, "{p:?} uses {used}");
    }

    #[test]
    fn piano_goes_first_when_tight() {
        let p = plan_layout(300.0, 1200.0, true, true, false, true, None);
        assert!(p.qwerty_unit.is_some());
        assert!(p.piano.is_none());
    }

    #[test]
    fn staff_alone_never_exceeds_its_max() {
        let p = plan_layout(2000.0, 1200.0, false, false, false, true, None);
        assert!(p.staff <= 1.8 * STAFF_MAX_TREBLE);
    }

    #[test]
    fn staff_grows_as_pictures_go() {
        let both = plan_layout(800.0, 1500.0, true, true, false, true, None).staff;
        let one = plan_layout(800.0, 1500.0, true, false, false, true, None).staff;
        let none = plan_layout(800.0, 1500.0, false, false, false, false, None).staff;
        assert!(both < one && one < none, "{both} {one} {none}");
        // and the staff drawing really gets bigger, not just its box
        let lay = |h| notation::Layout::fit(h, false, false, None).height();
        assert!(lay(none) > lay(both) + 50.0);
    }

    #[test]
    fn plurals() {
        assert_eq!(plural(1, "piano key", "piano keys"), "1 piano key");
        assert_eq!(plural(3, "piano key", "piano keys"), "3 piano keys");
    }
}
