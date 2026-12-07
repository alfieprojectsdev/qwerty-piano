#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod audio;
mod keymap;
mod keys;
mod lesson;
mod notation;
mod piano_view;
mod progress;
mod qwerty_view;
mod theme;

use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

use eframe::egui::{self, Color32, Key, Sense, Vec2};

use audio::{Audio, NoteEvent};
use keymap::{labels_for, note_name, offset_for, DEFAULT_BASE, MAX_BASE, MIN_BASE, SPAN};
use keys::KeyLook;
use lesson::{Lesson, Outcome, C_MAJOR_SCALE};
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

#[derive(Default)]
struct Feedback {
    mark: Option<Mark>,
    text: String,
}

struct App {
    audio: Result<Audio, String>,
    base: u8,
    /// physical keys currently held -> the note they started (so octave shifts
    /// while holding don't leave stuck notes)
    held: HashMap<Key, u8>,
    mode: Mode,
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
    let staff_max = if bass { STAFF_MAX_GRAND } else { STAFF_MAX_TREBLE };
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

fn plural(n: u32, one: &str, many: &str) -> String {
    if n == 1 { format!("1 {one}") } else { format!("{n} {many}") }
}

impl App {
    fn new(ctx: &egui::Context) -> Self {
        theme::install(ctx);
        let store = Store::open(progress::data_dir());
        // same range as egui's own Ctrl +/- zoom, so a saved size is restored as-is
        ctx.set_zoom_factor(store.settings.zoom.clamp(0.2, 5.0));
        App {
            audio: Audio::start(),
            base: DEFAULT_BASE,
            held: HashMap::new(),
            mode: Mode::FreePlay,
            lesson: Lesson::new(&C_MAJOR_SCALE),
            feedback: Feedback::default(),
            flashes: Vec::new(),
            last_notes: Vec::new(),
            history: Vec::new(),
            free_level: 1,
            run_level: 1,
            last_press: None,
            last_wrong: None,
            show_intro: false,
            store,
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
            };
            self.store.log(&a);
        }
        match self.lesson.play(note) {
            Outcome::Correct => {
                self.last_wrong = None;
                self.flashes.push((note, Mark::Check, now));
                self.feedback = Feedback { mark: Some(Mark::Check), text: format!("Right: {}.", note_name(note)) };
            }
            Outcome::Finished => {
                self.flashes.push((note, Mark::Check, now));
                self.last_wrong = None;
                let secs = self.lesson.elapsed().map(|d| d.as_secs_f32()).unwrap_or(0.0);
                let acc = self.lesson.accuracy();
                let (old, new) = self.store.progress.finish_run(self.lesson.def.title, acc);
                self.store.save_progress();
                let lvl = if new > old {
                    format!("Next run uses fewer aids: {}.", LEVEL_NAMES[new as usize - 1])
                } else if new < old {
                    format!("Next run brings back some aids: {}.", LEVEL_NAMES[new as usize - 1])
                } else if new as usize == LEVEL_NAMES.len() {
                    format!("You are on the last level: {}.", LEVEL_NAMES[new as usize - 1])
                } else {
                    format!("Get {:.0}% right to drop an aid.", progress::LEVEL_UP_AT)
                };
                self.feedback = Feedback {
                    mark: Some(Mark::Check),
                    text: format!(
                        "Done in {}, {} ({acc:.0}% right). {lvl} Press Enter to go again.",
                        plural(secs.round() as u32, "second", "seconds"),
                        plural(self.lesson.mistakes, "wrong note", "wrong notes"),
                    ),
                };
            }
            Outcome::Wrong { expected } => {
                self.last_wrong = Some((note, now));
                self.flashes.push((note, Mark::Cross, now));
                let n = (expected as i32 - note as i32).unsigned_abs();
                let dir = if expected > note { "right" } else { "left" };
                self.feedback = Feedback {
                    mark: Some(Mark::Cross),
                    text: format!(
                        "That was {}. The target is {} to the {dir}.",
                        note_name(note),
                        plural(n, "piano key", "piano keys"),
                    ),
                };
            }
            Outcome::Ignored => {}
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
        let restarting = self.mode == Mode::Lesson;
        self.mode = Mode::Lesson;
        self.lesson = Lesson::new(&C_MAJOR_SCALE);
        self.run_level = self.store.progress.level(self.lesson.def.title);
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
                self.release_all();
                self.mode = Mode::FreePlay;
            }
            if ui.selectable_label(self.mode == Mode::Lesson, "Lesson: C major scale").clicked() {
                self.start_lesson();
            }
            ui.separator();
            ui.label("Aids:");
            let lvl = if self.mode == Mode::Lesson { &mut self.run_level } else { &mut self.free_level };
            egui::ComboBox::from_id_salt("lvl")
                .selected_text(LEVEL_NAMES[*lvl as usize - 1])
                .show_ui(ui, |ui| {
                    for l in 1..=4u8 {
                        ui.selectable_value(lvl, l, LEVEL_NAMES[l as usize - 1]);
                    }
                })
                .response
                .on_hover_text(
                    "In a lesson this is set by how well you play. Finish a run with 90% right to drop one aid. \
                     Below 70% brings one back.",
                );
        });
    }

    fn status_bar(&self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            match &self.audio {
                Ok(a) => {
                    let ms = a.info.buffer_ms();
                    ui.label(format!(
                        "Sound: {} · buffer {}",
                        a.info.device,
                        if ms > 0.0 { format!("{ms:.0} ms") } else { "starting".into() }
                    ))
                    .on_hover_text(format!(
                        "{} Hz. Practice data is saved in {}",
                        a.info.sample_rate,
                        self.store.dir().display()
                    ));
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

    fn feedback_line(&self, ui: &mut egui::Ui, level: u8) {
        ui.horizontal(|ui| {
            let Some(m) = self.feedback.mark else {
                ui.label("");
                return;
            };
            let h = ui.text_style_height(&egui::TextStyle::Body);
            let (r, _) = ui.allocate_exact_size(Vec2::splat(h + 4.0), Sense::hover());
            let color = if m == Mark::Check { theme::ACCENT } else { theme::WRONG };
            theme::mark(ui.painter(), r.center(), h, m, color);
            let text = if level >= 3 && m == Mark::Cross {
                // at higher levels don't name the answer, just say it was wrong
                "Not quite. Read the highlighted note again.".to_string()
            } else {
                self.feedback.text.clone()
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
        self.handle_input(&ctx);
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

        let level = if self.mode == Mode::Lesson { self.run_level } else { self.free_level };
        let aid = aids(level);

        egui::Panel::top("top").show(ui, |ui| self.top_bar(ui));
        egui::Panel::bottom("status").show(ui, |ui| self.status_bar(ui));

        egui::CentralPanel::default().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(format!("A plays {}. Left and Right arrow keys move up or down an octave.", note_name(self.base)));
            });
            if level <= 2 {
                match self.last_notes.as_slice() {
                    [a, b] if a == b => ui.label(format!("Last: {} again.", note_name(*b))),
                    [a, b] => ui.label(format!(
                        "Last: {}, {} from {}.",
                        note_name(*b),
                        keymap::interval_phrase(*a, *b),
                        note_name(*a)
                    )),
                    [a] => ui.label(format!("Last: {}.", note_name(*a))),
                    _ => ui.label("Try the home row: A S D F G H J K plays C D E F G A B C."),
                };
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
                    if level <= 2 {
                        let label = if self.show_intro { "Hide lesson notes (F1)" } else { "About this lesson (F1)" };
                        if ui.button(label).clicked() {
                            self.show_intro = !self.show_intro;
                        }
                        if self.show_intro {
                            // capped height so the staff and keyboards keep their room
                            let max_h = (avail_before_panel * 0.25).max(80.0);
                            egui::ScrollArea::vertical().max_height(max_h).show(ui, |ui| {
                                for line in self.lesson.def.intro {
                                    ui.label(*line);
                                }
                                ui.add_space(4.0);
                                ui.label(egui::RichText::new(self.lesson.def.why).italics());
                            });
                        }
                    }
                    let total = self.lesson.def.notes.len();
                    ui.add(
                        egui::ProgressBar::new(self.lesson.step as f32 / total as f32)
                            .text(format!("{} of {}", self.lesson.step, total)),
                    );
                    if !self.lesson.is_done() && level <= 2 {
                        ui.label(self.lesson.step_hint());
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
                qwerty_view::draw(ui, self.base, unit, &look);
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
        assert!(p.staff <= STAFF_MAX_TREBLE);
    }

    #[test]
    fn plurals() {
        assert_eq!(plural(1, "piano key", "piano keys"), "1 piano key");
        assert_eq!(plural(3, "piano key", "piano keys"), "3 piano keys");
    }
}
