#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod audio;
mod keymap;
mod lesson;

use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

use eframe::egui::{self, Align2, Color32, FontId, Key, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2};

use audio::{Audio, NoteEvent};
use keymap::{is_black, labels_for, note_name, offset_for, DEFAULT_BASE, MAX_BASE, MIN_BASE, SPAN};
use lesson::{Lesson, Outcome, C_MAJOR_SCALE};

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
    show_labels: bool,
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
            show_labels: true,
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
        if self.mode == Mode::Lesson {
            let now = Instant::now();
            match self.lesson.play(note) {
                Outcome::Correct => {
                    self.flashes.push((note, GOOD, now));
                    self.feedback = format!("Correct: {}", note_name(note));
                }
                Outcome::Finished => {
                    self.flashes.push((note, GOOD, now));
                    let secs = self.lesson.elapsed().map(|d| d.as_secs_f32()).unwrap_or(0.0);
                    self.feedback = format!(
                        "Done! Finished in {secs:.1}s, accuracy {:.0}% ({} mistake(s)). Press Restart to go again.",
                        self.lesson.accuracy(),
                        self.lesson.mistakes
                    );
                }
                Outcome::Wrong { expected } => {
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
        self.base = DEFAULT_BASE;
        self.feedback = String::new();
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

        egui::Panel::top("top").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.heading("QWERTY Piano");
                ui.separator();
                ui.selectable_value(&mut self.mode, Mode::FreePlay, "Free play");
                if ui.selectable_label(self.mode == Mode::Lesson, "Lesson: C major scale").clicked() {
                    self.start_lesson();
                }
                ui.separator();
                ui.checkbox(&mut self.show_labels, "Show key labels");
            });
        });

        egui::Panel::bottom("status").show(ui, |ui| {
            ui.horizontal(|ui| match &self.audio {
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
            });
        });

        egui::CentralPanel::default().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(format!(
                    "Octave: Z = {}   (Left / Right arrow keys shift octave)",
                    note_name(self.base)
                ));
                ui.separator();
                match self.last_notes.as_slice() {
                    [a, b] => ui.label(format!(
                        "Last: {}  ·  {} to {}: {}",
                        note_name(*b),
                        note_name(*a),
                        note_name(*b),
                        keymap::interval_name(*a, *b)
                    )),
                    [a] => ui.label(format!("Last: {}", note_name(*a))),
                    _ => ui.label("Play something: bottom row Z X C V B N M is C D E F G A B"),
                };
            });
            ui.add_space(8.0);

            if self.mode == Mode::Lesson {
                ui.group(|ui| {
                    ui.strong(self.lesson.def.title);
                    ui.label(self.lesson.def.intro);
                    ui.add_space(4.0);
                    let total = self.lesson.def.notes.len();
                    ui.add(
                        egui::ProgressBar::new(self.lesson.step as f32 / total as f32)
                            .text(format!("{}/{}", self.lesson.step, total)),
                    );
                    // the whole sequence, with the current one highlighted
                    ui.horizontal_wrapped(|ui| {
                        for (i, n) in self.lesson.def.notes.iter().enumerate() {
                            let txt = egui::RichText::new(note_name(*n)).monospace();
                            let txt = if i < self.lesson.step {
                                txt.color(GOOD)
                            } else if i == self.lesson.step {
                                txt.strong().background_color(TARGET).color(Color32::BLACK)
                            } else {
                                txt.weak()
                            };
                            ui.label(txt);
                        }
                    });
                    if !self.lesson.is_done() {
                        ui.label(self.lesson.step_hint());
                        if let Some(t) = self.lesson.target() {
                            if t < self.base || t > self.base + SPAN {
                                ui.colored_label(BAD, "Target is off the visible keyboard: shift octave with the Left / Right arrow keys");
                            }
                        }
                    }
                    let col = if self.feedback.starts_with("Not quite") { BAD } else { GOOD };
                    ui.colored_label(col, &self.feedback);
                    if ui.button("Restart").clicked() {
                        self.start_lesson();
                    }
                });
                ui.add_space(8.0);
            }

            let target = if self.mode == Mode::Lesson { self.lesson.target() } else { None };
            draw_keyboard(ui, self, target);
        });
    }
}

fn draw_keyboard(ui: &mut egui::Ui, app: &App, target: Option<u8>) {
    let held: HashSet<u8> = app.held.values().copied().collect();
    let lo = app.base;
    let hi = app.base + SPAN;
    let whites: Vec<u8> = (lo..=hi).filter(|n| !is_black(*n)).collect();
    let avail = ui.available_size();
    let ww = (avail.x / whites.len() as f32).min(60.0);
    let wh = (avail.y - 10.0).clamp(120.0, ww * 4.5);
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
        if app.show_labels {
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
            .with_inner_size([1100.0, 560.0])
            .with_min_inner_size([700.0, 400.0]),
        ..Default::default()
    };
    eframe::run_native("QWERTY Piano", options, Box::new(|_cc| Ok(Box::new(App::new()))))
}
