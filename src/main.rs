#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod audio;
mod keymap;
mod lesson;
mod notation;
mod progress;
mod qwerty_view;

use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

use eframe::egui::{self, Align2, Color32, FontId, Key, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2};

use audio::{Audio, NoteEvent};
use keymap::{is_black, labels_for, note_name, offset_for, DEFAULT_BASE, MAX_BASE, MIN_BASE, SPAN};
use lesson::{Lesson, Outcome, C_MAJOR_SCALE};
use notation::{State, StaffNote};
use progress::{now_ms, Attempt, Store};

const FLASH: Duration = Duration::from_millis(350);

#[derive(PartialEq)]
enum Mode {
    FreePlay,
    Lesson,
}

struct App {
    audio: Result<Audio, String>,
    base: u8,
    /// physical keys currently held -> the note they started (so octave shifts
    /// while holding don't leave stuck notes)
    held: HashMap<Key, u8>,
    mode: Mode,
    lesson: Lesson,
    feedback: String,
    flashes: Vec<(u8, Color32, Instant)>,
    last_notes: Vec<u8>,
    /// free-play history for the staff
    history: Vec<u8>,
    /// scaffolding level 1..=4 (see `Aids`)
    free_level: u8,
    /// level used for the current lesson run (fixed for the whole run)
    run_level: u8,
    last_press: Option<Instant>,
    last_wrong: Option<(u8, Instant)>,
    store: Store,
}

/// What each scaffolding level shows. Aids are removed one layer at a time
/// as the learner masters a lesson.
struct Aids {
    qwerty: bool,
    piano: bool,
    piano_labels: bool,
    target_on_keys: bool,
    staff_names: bool,
    staff_keys: bool,
}

pub const LEVEL_NAMES: [&str; 4] = ["1 Guided", "2 Assisted", "3 Reading", "4 Notation only"];

fn aids(level: u8) -> Aids {
    Aids {
        qwerty: level <= 1,
        piano: level <= 3,
        piano_labels: level <= 2,
        target_on_keys: level <= 2,
        staff_names: level <= 2,
        staff_keys: level <= 1,
    }
}

impl App {
    fn new() -> Self {
        App {
            audio: Audio::start(),
            base: DEFAULT_BASE,
            held: HashMap::new(),
            mode: Mode::FreePlay,
            lesson: Lesson::new(&C_MAJOR_SCALE),
            feedback: String::new(),
            flashes: Vec::new(),
            last_notes: Vec::new(),
            history: Vec::new(),
            free_level: 1,
            run_level: 1,
            last_press: None,
            last_wrong: None,
            store: Store::open(progress::data_dir()),
        }
    }

    fn send(&self, ev: NoteEvent) {
        if let Ok(a) = &self.audio {
            a.send(ev);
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
        if self.mode == Mode::Lesson {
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
                };
                self.store.log(&a);
            }
            match self.lesson.play(note) {
                Outcome::Correct => {
                    self.last_wrong = None;
                    self.flashes.push((note, GOOD, now));
                    self.feedback = format!("Correct: {}", note_name(note));
                }
                Outcome::Finished => {
                    self.flashes.push((note, GOOD, now));
                    self.last_wrong = None;
                    let secs = self.lesson.elapsed().map(|d| d.as_secs_f32()).unwrap_or(0.0);
                    let acc = self.lesson.accuracy();
                    let (old, new) = self.store.progress.finish_run(self.lesson.def.title, acc);
                    self.store.save_progress();
                    let lvl = if new > old {
                        format!("Mastery up: next run uses fewer aids ({}).", LEVEL_NAMES[new as usize - 1])
                    } else if new < old {
                        format!("Next run brings back some aids ({}).", LEVEL_NAMES[new as usize - 1])
                    } else {
                        format!("Staying at {} (need {:.0}% to move on).", LEVEL_NAMES[new as usize - 1], progress::LEVEL_UP_AT)
                    };
                    self.feedback = format!(
                        "Done! Finished in {secs:.1}s, accuracy {acc:.0}% ({} mistake(s)). {lvl} Press Enter to go again.",
                        self.lesson.mistakes
                    );
                }
                Outcome::Wrong { expected } => {
                    self.last_wrong = Some((note, now));
                    self.flashes.push((note, BAD, now));
                    let hint = if expected > note { "higher" } else { "lower" };
                    self.feedback = format!(
                        "Not quite: that was {}. Target is {} ({} semitone(s) {hint}).",
                        note_name(note),
                        note_name(expected),
                        (expected as i32 - note as i32).abs()
                    );
                }
                Outcome::Ignored => {}
            }
        }
    }

    fn release_all(&mut self) {
        if !self.held.is_empty() {
            self.held.clear();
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
        for ev in events {
            if let egui::Event::Key { key, physical_key, pressed, repeat, modifiers } = ev {
                if modifiers.ctrl || modifiers.alt || modifiers.command {
                    continue;
                }
                let k = physical_key.unwrap_or(key);
                match (k, pressed) {
                    (Key::ArrowLeft, true) => self.shift_octave(-1),
                    (Key::ArrowRight, true) => self.shift_octave(1),
                    (Key::Enter, true) if !repeat && self.mode == Mode::Lesson => self.start_lesson(),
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
        self.mode = Mode::Lesson;
        self.lesson = Lesson::new(&C_MAJOR_SCALE);
        self.run_level = self.store.progress.level(self.lesson.def.title);
        self.base = DEFAULT_BASE;
        self.feedback = String::new();
        self.last_press = None;
        self.last_wrong = None;
    }
}

const GOOD: Color32 = Color32::from_rgb(60, 190, 90);
const BAD: Color32 = Color32::from_rgb(220, 60, 60);
const HELD: Color32 = Color32::from_rgb(70, 140, 240);
const TARGET: Color32 = Color32::from_rgb(140, 230, 150);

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
        self.handle_input(&ctx);
        let now = Instant::now();
        self.flashes.retain(|(_, _, t)| now.duration_since(*t) < FLASH);
        if !self.flashes.is_empty() {
            ctx.request_repaint_after(Duration::from_millis(30));
        }

        let level = if self.mode == Mode::Lesson { self.run_level } else { self.free_level };
        let aid = aids(level);

        egui::Panel::top("top").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.heading("QWERTY Piano");
                ui.separator();
                if ui.selectable_label(self.mode == Mode::FreePlay, "Free play").clicked() {
                    self.release_all();
                    self.mode = Mode::FreePlay;
                }
                if ui.selectable_label(self.mode == Mode::Lesson, "Lesson: C major scale").clicked() {
                    self.start_lesson();
                }
                ui.separator();
                ui.label("Aids:");
                if self.mode == Mode::Lesson {
                    // lesson level comes from mastery; allow manual override for this run
                    egui::ComboBox::from_id_salt("lvl")
                        .selected_text(LEVEL_NAMES[self.run_level as usize - 1])
                        .show_ui(ui, |ui| {
                            for l in 1..=4u8 {
                                ui.selectable_value(&mut self.run_level, l, LEVEL_NAMES[l as usize - 1]);
                            }
                        });
                    ui.label("(set by your mastery)").on_hover_text(
                        "Finish a run at 90%+ accuracy to drop one layer of visual aids; under 70% brings one back.",
                    );
                } else {
                    egui::ComboBox::from_id_salt("lvl")
                        .selected_text(LEVEL_NAMES[self.free_level as usize - 1])
                        .show_ui(ui, |ui| {
                            for l in 1..=4u8 {
                                ui.selectable_value(&mut self.free_level, l, LEVEL_NAMES[l as usize - 1]);
                            }
                        });
                }
            });
        });

        egui::Panel::bottom("status").show(ui, |ui| {
            ui.horizontal(|ui| {
                match &self.audio {
                    Ok(a) => {
                        let ms = a.info.buffer_ms();
                        ui.label(format!(
                            "Audio: {} · {} Hz · buffer {}",
                            a.info.device,
                            a.info.sample_rate,
                            if ms > 0.0 { format!("{ms:.1} ms") } else { "starting…".into() }
                        ));
                    }
                    Err(e) => {
                        ui.colored_label(BAD, format!("Audio unavailable: {e}"));
                    }
                }
                ui.separator();
                ui.label(format!("Practice data: {}", self.store.dir().display()));
            });
        });

        egui::CentralPanel::default().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(format!("Octave: A = {}   (Left / Right arrow keys shift octave)", note_name(self.base)));
                ui.separator();
                match if level <= 2 { self.last_notes.as_slice() } else { &[] } {
                    [a, b] => ui.label(format!(
                        "Last: {}  ·  {} to {}: {}",
                        note_name(*b),
                        note_name(*a),
                        note_name(*b),
                        keymap::interval_name(*a, *b)
                    )),
                    [a] => ui.label(format!("Last: {}", note_name(*a))),
                    _ if level <= 2 => ui.label("Play something: home row A S D F G H J K is C D E F G A B C"),
                    _ => ui.label(""),
                };
            });
            ui.add_space(6.0);

            let mut staff: Vec<StaffNote> = Vec::new();
            let cols = notation::columns_for(ui.available_width());
            let caption = |n: u8, base: u8| -> String {
                let mut c = String::new();
                if aid.staff_names {
                    c.push_str(&note_name(n));
                }
                if aid.staff_keys && n >= base && n <= base + SPAN {
                    if let Some(k) = labels_for(n - base).first() {
                        c.push_str(&format!(" [{k}]"));
                    }
                }
                c
            };

            if self.mode == Mode::Lesson {
                let p = self.store.progress.lessons.get(self.lesson.def.title).cloned();
                ui.group(|ui| {
                    ui.horizontal(|ui| {
                        ui.strong(self.lesson.def.title);
                        if let Some(p) = p {
                            ui.weak(format!(
                                "runs {} · best {:.0}% · last {:.0}%",
                                p.runs, p.best_accuracy, p.last_accuracy
                            ));
                        }
                    });
                    if level <= 2 {
                        ui.label(self.lesson.def.intro);
                    }
                    let total = self.lesson.def.notes.len();
                    ui.add(
                        egui::ProgressBar::new(self.lesson.step as f32 / total as f32)
                            .text(format!("{}/{}", self.lesson.step, total)),
                    );
                    if !self.lesson.is_done() && level <= 2 {
                        ui.label(self.lesson.step_hint());
                    }
                    if let Some(t) = self.lesson.target() {
                        if t < self.base || t > self.base + SPAN {
                            ui.colored_label(BAD, "Target is off the keyboard: shift octave with the Left / Right arrow keys");
                        }
                    }
                    let col = if self.feedback.starts_with("Not quite") { BAD } else { GOOD };
                    let fb = if level >= 3 && self.feedback.starts_with("Not quite") {
                        // at higher levels don't name the answer, just say it was wrong
                        "Not quite: read the highlighted note again.".to_string()
                    } else {
                        self.feedback.clone()
                    };
                    ui.horizontal(|ui| {
                        if ui.button("Restart (Enter)").clicked() {
                            self.start_lesson();
                        }
                        ui.colored_label(col, fb);
                    });
                });
                ui.add_space(6.0);

                // staff window: keep the current note near the left
                let notes = self.lesson.def.notes;
                let start = self.lesson.step.saturating_sub(2).min(notes.len().saturating_sub(cols));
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
                            if t.elapsed() < Duration::from_millis(1200) {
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
            notation::draw(ui, &staff, true);
            ui.add_space(8.0);

            let target = if self.mode == Mode::Lesson && aid.target_on_keys { self.lesson.target() } else { None };
            if aid.qwerty {
                let held_keys: HashSet<Key> = self.held.keys().copied().collect();
                qwerty_view::draw(ui, self.base, &held_keys, target, HELD, TARGET);
                ui.add_space(8.0);
            }
            if aid.piano {
                draw_keyboard(ui, self, target, aid.piano_labels);
            }
        });
    }
}

fn draw_keyboard(ui: &mut egui::Ui, app: &App, target: Option<u8>, show_labels: bool) {
    let held: HashSet<u8> = app.held.values().copied().collect();
    let lo = app.base;
    let hi = app.base + SPAN;
    let whites: Vec<u8> = (lo..=hi).filter(|n| !is_black(*n)).collect();
    let avail = ui.available_size();
    let ww = (avail.x / whites.len() as f32).min(60.0);
    let wh = (avail.y - 10.0).clamp(110.0, ww * 4.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ww * whites.len() as f32, wh), Sense::hover());
    let p = ui.painter_at(rect);
    let now = Instant::now();

    let fill_for = |n: u8, base: Color32| -> Color32 {
        // a fading "correct" flash must not hide the next target on the same key
        let flash = app.flashes.iter().rev().find(|(m, c, _)| *m == n && !(target == Some(n) && *c == GOOD));
        if let Some((_, c, t)) = flash {
            let k = 1.0 - now.duration_since(*t).as_secs_f32() / FLASH.as_secs_f32();
            return lerp(base, *c, k.clamp(0.0, 1.0));
        }
        if held.contains(&n) {
            HELD
        } else if target == Some(n) {
            TARGET
        } else {
            base
        }
    };
    let label = |n: u8, pos: Pos2, color: Color32| {
        let mut y = pos.y;
        if show_labels {
            for l in labels_for(n - lo) {
                p.text(Pos2::new(pos.x, y), Align2::CENTER_BOTTOM, l, FontId::proportional(15.0), color);
                y -= 17.0;
            }
        }
        if n % 12 == 0 {
            p.text(Pos2::new(pos.x, pos.y + 4.0), Align2::CENTER_TOP, note_name(n), FontId::proportional(11.0), Color32::GRAY);
        }
    };

    let mut x_of = HashMap::new();
    for (i, n) in whites.iter().enumerate() {
        let r = Rect::from_min_size(rect.min + Vec2::new(i as f32 * ww, 0.0), Vec2::new(ww, wh));
        x_of.insert(*n, r.left());
        p.rect_filled(r.shrink(1.0), 3.0, fill_for(*n, Color32::from_gray(245)));
        p.rect_stroke(r.shrink(1.0), 3.0, Stroke::new(1.0, Color32::from_gray(80)), StrokeKind::Inside);
        label(*n, Pos2::new(r.center().x, r.bottom() - 22.0), Color32::from_gray(40));
    }
    let bw = ww * 0.6;
    let bh = wh * 0.6;
    for n in (lo..=hi).filter(|n| is_black(*n)) {
        let Some(x) = x_of.get(&(n + 1)) else { continue };
        let r = Rect::from_min_size(Pos2::new(x - bw / 2.0, rect.top()), Vec2::new(bw, bh));
        p.rect_filled(r, 3.0, fill_for(n, Color32::from_gray(30)));
        label(n, Pos2::new(r.center().x, r.bottom() - 6.0), Color32::from_gray(230));
    }
}

fn lerp(a: Color32, b: Color32, t: f32) -> Color32 {
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t) as u8;
    Color32::from_rgb(f(a.r(), b.r()), f(a.g(), b.g()), f(a.b(), b.b()))
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("QWERTY Piano")
            .with_inner_size([1100.0, 820.0])
            .with_min_inner_size([800.0, 600.0])
            .with_icon(std::sync::Arc::new(
                eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon/icon-256.png"))
                    .expect("bundled icon is a valid PNG"),
            )),
        ..Default::default()
    };
    eframe::run_native("QWERTY Piano", options, Box::new(|_cc| Ok(Box::new(App::new()))))
}
